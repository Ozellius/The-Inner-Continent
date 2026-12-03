"""Export the Sheet snapshots to game data, and check them (roadmap M0, MD1).

    py tools/data/export.py           export to data/game/ and check
    py tools/data/export.py --check   check only, write nothing; fails if data/game/ is out of date

Reads the .xlsx snapshots named in data/schema/tables.json, writes one JSON file per
table under data/game/, and checks:
  - every expected tab and column is there (a renamed column is an error);
  - every row has an ID that matches its pattern, and no ID repeats;
  - every reference names a real row (other tables) or a known word (data/schema/vocab.json);
  - IDs quoted inside texts name real rows;
  - reading tabs (one per biome) still match the rows they repeat;
  - the writing standard (.claude/rules/writing.md) and each library's own limits
    (Text Library, "Fields" tab).
Every error names the file, the tab, the row and the column. Exit code 1 if any.

JSON keys are the Sheet's column names in snake_case, without the part in brackets:
"Priority (3 wins)" becomes "priority". Empty cells are left out of a row.
"""

from __future__ import annotations

import json
import re
import sys
from collections import Counter
from pathlib import Path

try:
    import openpyxl
except ImportError:
    sys.exit("openpyxl is missing: py -m pip install openpyxl")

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


def clean(value):
    """Cell value as stored in JSON: trimmed text, whole floats as integers."""
    if isinstance(value, str):
        value = value.strip()
        return value or None
    if isinstance(value, float) and value.is_integer():
        return int(value)
    return value


def read_tab(ws):
    """Header row and data rows of a tab, each data row with its row number in the Sheet."""
    header, rows = None, []
    for number, cells in enumerate(ws.iter_rows(values_only=True), start=1):
        if not any(c not in (None, "") for c in cells):
            continue
        if header is None:
            header = [str(c).strip() if c is not None else "" for c in cells]
            continue
        rows.append((number, list(cells) + [None] * (len(header) - len(cells))))
    return header or [], rows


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


def words(text: str) -> list[str]:
    """Words, with a {slot} counted as one word."""
    return re.findall(r"\{[^}]*\}|[A-Za-z0-9'’-]+", text)


def lint_text(text: str, lint: str | None, row: dict, placeholders: set[str]) -> list[str]:
    """Problems in one text. Rules every library shares, then the library's own."""
    problems = []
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
    books = {name: openpyxl.load_workbook(ROOT / path, read_only=True, data_only=True) for name, path in schema["books"].items()}

    # 1. Read every table: tabs, columns, IDs.
    tables: dict[str, list[tuple[str, dict]]] = {}  # table -> [(where, row by column name)]
    for name, t in schema["tables"].items():
        book_path = schema["books"][t["book"]]
        wb = books[t["book"]]
        if t["sheet"] not in wb.sheetnames:
            report.error(book_path, f'tab "{t["sheet"]}" is missing')
            continue
        header, rows = read_tab(wb[t["sheet"]])
        for col in t["columns"]:
            if col not in header:
                report.error(f'{book_path} [{t["sheet"]}]', f'column "{col}" is missing')
        for col in header:
            if col and col not in t["columns"]:
                report.error(f'{book_path} [{t["sheet"]}]', f'unexpected column "{col}" (add it to data/schema/tables.json)')
        keys = Counter(snake(c) for c in t["columns"] if c not in t.get("drop", []))
        for key, n in keys.items():
            if n > 1:
                report.error("data/schema/tables.json", f'{name}: two columns give the key "{key}"')
        tables[name] = []
        for number, cells in rows:
            row = {h: clean(c) for h, c in zip(header, cells) if h}
            tables[name].append((f'{book_path} [{t["sheet"]}] row {number}', row))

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
                report.error(f'{schema["books"][t["book"]]} [{t["sheet"]}]', f'{t["id"]} "{rid}" is used {n} times')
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

    # 4. Reading tabs repeat real rows, under the same name.
    for book, view in ((k, v) for k, v in schema["views"].items() if not k.startswith("_")):
        names = {row.get("ID"): row.get("Name") for target in view["of"] for _, row in tables.get(target, [])}
        wb = books[book]
        for title in wb.sheetnames:
            if not re.match(view["sheet_pattern"], title):
                continue
            header, rows = read_tab(wb[title])
            for number, cells in rows:
                row = dict(zip(header, cells))
                rid, rname = clean(row.get(view["id"])), clean(row.get(view["name"]))
                where = f'{schema["books"][book]} [{title}] row {number}'
                if rid not in names:
                    report.error(where, f'"{rid}" is not a row of {" or ".join(view["of"])}')
                elif names[rid] != rname:
                    report.error(where, f'"{rid}" is named "{rname}" here and "{names[rid]}" in its table')

    # 5. Tabs nobody listed: a new tab must be added to the schema, as data or as notes.
    known = {(t["book"], t["sheet"]) for t in schema["tables"].values()}
    for book, wb in books.items():
        for title in wb.sheetnames:
            view = schema["views"].get(book)
            if (book, title) in known or title in schema["notes_only"].get(book, []) or (view and re.match(view["sheet_pattern"], title)):
                continue
            report.error(schema["books"][book], f'tab "{title}" is not in data/schema/tables.json')

    # 6. Writing standard and library limits.
    for name, t in schema["tables"].items():
        all_texts = []
        for where, row in tables.get(name, []):
            for col in t.get("text", []):
                text = row.get(col)
                if not isinstance(text, str):
                    continue
                all_texts.append(text)
                for problem in lint_text(text, t.get("lint"), row, vocab["placeholders"]):
                    report.error(f'{where} "{col}"', problem)
        flag = report.error if t.get("lint") in ("thoughts", "journal") else report.warning
        for problem in rate_checks(name, all_texts, t.get("lint")):
            flag(f'{schema["books"][t["book"]]} [{t["sheet"]}]', problem)

    # 7. Write (or compare) data/game/.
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
        report.error(path, "out of date with the Sheets: run py tools/data/export.py")

    for line in report.warnings:
        print(f"warning: {line}")
    for line in report.errors:
        print(f"error: {line}")
    total = sum(len(r) for r in tables.values())
    print(f"{len(tables)} tables, {total} rows, {len(report.errors)} errors, {len(report.warnings)} warnings")
    return 1 if report.errors else 0


if __name__ == "__main__":
    sys.exit(run(write="--check" not in sys.argv[1:]))
