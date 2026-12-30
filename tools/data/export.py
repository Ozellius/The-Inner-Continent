"""Export the game data sources to data/game/, and check them (roadmap M0, MD1).

    py tools/data/export.py           export to data/game/ and check
    py tools/data/export.py --check   check only, write nothing; fails if data/game/ is out of date

The sources are the CSV files under data/source/ (one per table, the source of truth since
TRANSMISSION 228). Reads the files named in data/schema/tables.json, writes one JSON file per
table under data/game/, and checks:
  - every source file and column is there, and no file or column is unlisted;
  - every row has an ID that matches its pattern, and no ID repeats;
  - every reference names a real row (other tables) or a known word (data/schema/vocab.json);
  - IDs quoted inside texts name real rows;
  - the writing standard (.claude/rules/writing.md) and each library's own limits
    (data/source/text/fields.csv).
Every error names the file, the line and the column. Exit code 1 if any.

Cells: TRUE and FALSE become booleans, plain numbers become numbers, the rest is text.
JSON keys are the column names in snake_case, without the part in brackets:
"Priority (3 wins)" becomes "priority". Empty cells are left out of a row.
"""

from __future__ import annotations

import csv
import json
import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCHEMA = ROOT / "data" / "schema"
OUT = ROOT / "data" / "game"


class Report:
    """Collects errors so one run shows all of them, not only the first."""

    def __init__(self) -> None:
        self.errors: list[str] = []
        self.warnings: list[str] = []

    def error(self, where: str, message: str) -> None:
        self.errors.append(f"{where}: {message}")

    def warning(self, where: str, message: str) -> None:
        """Shown but never fails the run: for rules with no number set by a decision."""
        self.warnings.append(f"{where}: {message}")


# ---------------------------------------------------------------- reading


def snake(header: str) -> str:
    """Column name to JSON key: 'Also needs (facts the line asserts)' -> 'also_needs'."""
    text = re.sub(r"\(.*?\)", "", header).replace("'", "")
    return re.sub(r"[^a-z0-9]+", "_", text.lower()).strip("_")


INT = re.compile(r"-?\d+")
FLOAT = re.compile(r"-?\d+\.\d+")


def clean(value):
    """Cell value as stored in JSON: trimmed text, booleans, numbers; empty is None."""
    if isinstance(value, float) and value.is_integer():
        return int(value)
    if not isinstance(value, str):
        return value
    value = value.strip()
    if not value:
        return None
    if value in ("TRUE", "FALSE"):
        return value == "TRUE"
    if INT.fullmatch(value) and not (len(value) > 1 and value.lstrip("-").startswith("0")):
        return int(value)
    if FLOAT.fullmatch(value):
        return float(value)
    return value


def read_csv(path: Path):
    """Header and data rows of a CSV source, each row with the line it starts on.
    A cell may hold line breaks (quoted), so a row can span several lines."""
    with open(path, encoding="utf-8", newline="") as f:
        reader = csv.reader(f)
        header = [h.strip() for h in next(reader, [])]
        rows, start = [], reader.line_num + 1
        for cells in reader:
            if any(c.strip() for c in cells):
                rows.append((start, cells + [""] * (len(header) - len(cells))))
            start = reader.line_num + 1
    return header, rows


# ---------------------------------------------------------------- text lint

# Self-orders the thoughts and Look libraries refuse (Text Library, Fields: Style check).
# Same list as tools/text_lint/thoughts_lint.py.
IMPERATIVE = {
    "find", "stay", "check", "watch", "eat", "drink", "stop", "look", "take", "leave", "face",
    "keep", "go", "be", "breathe", "clean", "get", "move", "hold", "wait", "follow", "slow",
    "don't", "dont", "mind", "careful", "cut", "avoid", "never", "use", "dig", "do", "try",
    "boil", "cook", "pick", "touch",
}
INTERJECTIONS = {"wow", "damn", "ugh", "huh", "okay", "oh", "shit", "fuck"}
LOOK_MAX_WORDS = {"Look": 16, "Observe": 20, "Analyse": 20}


def sentences(text: str) -> list[str]:
    return [s for s in re.split(r"(?<=[.!?])\s+", text.strip()) if s]


# A keyword marked in a text: {bad:thin ice} (design, KW3).
MARK = re.compile(r"\{(bad|good|imp):([^{}]*)\}")


def unmarked(text: str) -> str:
    """The text as it is read, without the marks of its keywords."""
    return MARK.sub(r"\2", text)


def mark_problems(text: str, most: int) -> list[str]:
    """What is wrong with the marks: at most two a sentence, never a whole one, none empty (KW4);
    `most`: how many the whole text may have."""
    problems = []
    if any(not m[1].strip() for m in MARK.findall(text)):
        problems.append("a mark without a word")
    if len(MARK.findall(text)) > most:
        problems.append(f"{len(MARK.findall(text))} marked keywords ({most} at most)")
    for s in sentences(text):
        marks = MARK.findall(s)
        if len(marks) > 2:
            problems.append(f"{len(marks)} marked keywords in a sentence (2 at most): {s}")
        # (the name of what is new may stand alone: "Leek leaf.")
        if any(k != "imp" for k, _ in marks) and not words(MARK.sub("", s)):
            problems.append(f"a whole sentence is marked: {s}")
    if any(re.search(r"[.!?]\s", m[1]) for m in MARK.findall(text)):
        problems.append("a mark over two sentences")
    return problems


def words(text: str) -> list[str]:
    """Words, with a {slot} counted as one word."""
    return re.findall(r"\{[^}]*\}|[A-Za-z0-9'’-]+", text)


def lint_text(text: str, lint: str | None, row: dict, placeholders: set[str]) -> list[str]:
    """Problems in one text. Rules every library shares, then the library's own."""
    problems = mark_problems(text, 1 if lint == "thoughts" else 99)
    text = unmarked(text)
    for slot in re.findall(r"\{([^}]*)\}", text):
        if slot not in placeholders:
            problems.append(f"unknown placeholder {{{slot}}}")
    if re.search(r"(^|[.!?]\s+)[\"“]?Then\b", text):
        problems.append('"Then" opens a sentence')

    if lint == "thoughts":
        if len(words(text)) > 12:
            problems.append(f"{len(words(text))} words (12 at most)")
        problems += self_orders(text)
    elif lint == "look":
        kind = row.get("Kind")
        limit = LOOK_MAX_WORDS.get(kind)
        if limit and len(words(text)) > limit:
            problems.append(f"{len(words(text))} words ({kind}: {limit} at most)")
        if re.search(r"\bI\b|\bI'm\b|\bmy\b", text):
            problems.append("first person (the field unit speaks, not the character)")
        problems += self_orders(text)
    elif lint == "journal":
        for s in sentences(text):
            n = len(words(s))
            if n < 7:
                problems.append(f"sentence of {n} words (7 at least): {s}")
            elif n > 30:
                problems.append(f"sentence of {n} words (30 at most)")
        if len(words(text)) < 10:
            problems.append(f"fragment of {len(words(text))} words (10 at least)")
    return problems


def self_orders(text: str) -> list[str]:
    problems = []
    for s in sentences(text):
        w = words(s)
        if not w:
            continue
        # A question ("Do I even want to go back?") is not an order.
        if w[0].lower() in IMPERATIVE and not s.rstrip("\"”").endswith("?"):
            problems.append(f"order to oneself: {s}")
        if len(w) == 1 and s.endswith(".") and w[0].lower() not in INTERJECTIONS:
            problems.append(f"one-word sentence: {s}")
    return problems


def rate_checks(name: str, texts: list[str], lint: str | None) -> list[str]:
    """Library-wide rarity of 'then', 'than', 'as if'. The numbers are decided only for
    thoughts (about 1 line in 30, Fields: Style check) and the journal ('than' 1 in 40,
    'more than' 1 in 100, Fields: Journal variety). Other libraries are "very rare" with no
    number (writing standard): the caller reports them against 1 in 30 as warnings."""
    problems = []
    limits = [("then", r"\bthen\b", 30), ("than", r"\bthan\b", 40 if lint == "journal" else 30),
              ("as if", r"\bas (if|though)\b", 30)]
    if lint == "journal":
        limits.append(("more than", r"\bmore than\b", 100))
    for word, pattern, one_in in limits:
        n = sum(1 for t in texts if re.search(pattern, t, re.I))
        allowed = max(1, len(texts) // one_in)
        if n > allowed:
            problems.append(f'"{word}" in {n} texts of {len(texts)} (at most {allowed}, 1 in {one_in})')
    return problems


# ---------------------------------------------------------------- checks and export


def split_values(cell, ref: dict) -> list[str]:
    """The values a reference cell names, after split, allow and extract."""
    if cell is None:
        return []
    parts = re.split(ref["split"], str(cell)) if "split" in ref else [str(cell)]
    values = []
    for part in (p.strip() for p in parts):
        if not part or part in ref.get("allow", []):
            continue
        if "extract" in ref:
            m = re.match(ref["extract"], part)
            part = m.group(1) if m else part  # no match: checked as it is, so the error shows it
        values.append(clean(part) if not part.isdigit() else int(part))
    return values


def run(write: bool) -> int:
    schema = json.loads((SCHEMA / "tables.json").read_text(encoding="utf-8"))
    vocab = {k: set(v["values"]) for k, v in json.loads((SCHEMA / "vocab.json").read_text(encoding="utf-8")).items() if not k.startswith("_")}
    report = Report()

    # 1. Read every table: files, columns, IDs.
    tables: dict[str, list[tuple[str, dict]]] = {}  # table -> [(where, row by column name)]
    for name, t in schema["tables"].items():
        src = t["source"]
        if not (ROOT / src).exists():
            report.error(src, "source file is missing")
            continue
        header, rows = read_csv(ROOT / src)
        for col in t["columns"]:
            if col not in header:
                report.error(src, f'column "{col}" is missing')
        for col in header:
            if col and col not in t["columns"]:
                report.error(src, f'unexpected column "{col}" (add it to data/schema/tables.json)')
        computed = t.get("computed", {})
        keys = Counter(snake(c) for c in list(t["columns"]) + list(computed) if c not in t.get("drop", []))
        for key, n in keys.items():
            if n > 1:
                report.error("data/schema/tables.json", f'{name}: two columns give the key "{key}"')
        tables[name] = []
        for line, cells in rows:
            as_text = set(t.get("as_text", []))
            row = {h: (c.strip() or None) if h in as_text else clean(c) for h, c in zip(header, cells) if h}
            for col, factors in computed.items():
                values = [row.get(f) for f in factors]
                if all(isinstance(v, (int, float)) and not isinstance(v, bool) for v in values):
                    product = 1
                    for v in values:
                        product *= v
                    row[col] = clean(float(product))
            tables[name].append((f"{src} line {line}", row))

    ids: dict[str, set] = {}
    for name, t in schema["tables"].items():
        seen: Counter = Counter()
        for where, row in tables.get(name, []):
            rid = row.get(t["id"])
            if rid is None:
                report.error(where, f'no {t["id"]}')
                continue
            if not re.match(t["id_pattern"], str(rid)):
                report.error(where, f'{t["id"]} "{rid}" does not match {t["id_pattern"]}')
            seen[rid] += 1
        for rid, n in seen.items():
            if n > 1:
                report.error(t["source"], f'{t["id"]} "{rid}" is used {n} times')
        ids[name] = set(seen)

    # 2. References between tables, and to the word lists.
    for name, t in schema["tables"].items():
        for where, row in tables.get(name, []):
            for ref in t.get("refs", []):
                for value in split_values(row.get(ref["column"]), ref):
                    if "to" in ref and not any(value in ids.get(target, ()) for target in ref["to"]):
                        report.error(f'{where} "{ref["column"]}"', f'"{value}" is not a row of {" or ".join(ref["to"])}')
                    if "vocab" in ref and value not in vocab[ref["vocab"]]:
                        hint = " (old skill name)" if value in vocab["old_skill_names"] else ""
                        report.error(f'{where} "{ref["column"]}"', f'"{value}" is not in the {ref["vocab"]} list{hint}')

    # 3. IDs quoted inside any cell.
    mentions = {p: target for p, target in schema["id_mentions"].items() if not p.startswith("_")}
    for name, rows in tables.items():
        for where, row in rows:
            for col, cell in row.items():
                if not isinstance(cell, str) or col == schema["tables"][name]["id"]:
                    continue
                for pattern, target in mentions.items():
                    for found in re.findall(pattern, cell):
                        if found not in ids.get(target, ()):
                            report.error(f'{where} "{col}"', f'quotes {found}, which is not a row of {target}')

    # 4. Files nobody listed: a new source file must be added to the schema.
    known = {t["source"] for t in schema["tables"].values()}
    for path in sorted((ROOT / "data" / "source").rglob("*")):
        rel = path.relative_to(ROOT).as_posix()
        if path.is_file() and rel not in known and path.name != "fields.csv":
            report.error(rel, "not a table in data/schema/tables.json (only CSV tables and fields.csv belong here)")

    # 5. Writing standard and library limits.
    for name, t in schema["tables"].items():
        all_texts = []
        for where, row in tables.get(name, []):
            for col in t.get("text", []):
                text = row.get(col)
                if not isinstance(text, str):
                    continue
                all_texts.append(unmarked(text))
                for problem in lint_text(text, t.get("lint"), row, vocab["placeholders"]):
                    report.error(f'{where} "{col}"', problem)
        flag = report.error if t.get("lint") in ("thoughts", "journal") else report.warning
        for problem in rate_checks(name, all_texts, t.get("lint")):
            flag(t["source"], problem)

    # 6. Write (or compare) data/game/.
    stale = []
    for name, t in schema["tables"].items():
        drop = set(t.get("drop", []))
        records = [{snake(k): v for k, v in row.items() if v is not None and k not in drop} for _, row in tables.get(name, [])]
        text = json.dumps(records, ensure_ascii=False, indent=1) + "\n"
        path = OUT / t["out"]
        if write:
            path.parent.mkdir(parents=True, exist_ok=True)
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                path.write_text(text, encoding="utf-8", newline="\n")
        elif not path.exists() or path.read_text(encoding="utf-8") != text:
            stale.append(str(path.relative_to(ROOT)))
    for path in stale:
        report.error(path, "out of date with data/source: run py tools/data/export.py")

    for line in report.warnings:
        print(f"warning: {line}")
    for line in report.errors:
        print(f"error: {line}")
    total = sum(len(r) for r in tables.values())
    print(f"{len(tables)} tables, {total} rows, {len(report.errors)} errors, {len(report.warnings)} warnings")
    return 1 if report.errors else 0


if __name__ == "__main__":
    sys.exit(run(write="--check" not in sys.argv[1:]))
