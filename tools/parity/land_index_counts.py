"""Counts of the land index over the test worlds (M1 2d slice 1).

    py tools/parity/land_index_counts.py <worlds.txt> [--bakes=target/bakes] [--index=target/index] [--write]

For each `code|label` line whose world is baked (`worldgen bake <code> <bakes>/<code>`), runs
`worldgen index` (unless its index is already there and newer than the program) and prints a
table of counts by kind. `--write` keeps the table as tools/parity/land_index_counts.tsv, which
the test `sites_counts_hold` (core/tests/land_index.rs, run with --ignored where the bakes are)
compares with.
"""
import json
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OPT = dict((a[2:].split("=", 1) + ["1"])[:2] for a in sys.argv[1:] if a.startswith("--"))
ARGS = [a for a in sys.argv[1:] if not a.startswith("--")]
EXE = Path(os.environ.get("WORLDGEN_EXE", ROOT / "target/release" / ("worldgen.exe" if sys.platform == "win32" else "worldgen")))
COLS = ["summit", "summit notable", "summit major", "col", "ridge", "ridge both ends", "crag", "way", "way long",
        "way face route", "wall budget", "fall", "rapid", "rapid II", "rapid III", "portage", "lake", "lake tarn",
        "island", "lore", "remains", "empty region"]


def main():
    bakes, idx = Path(OPT.get("bakes", ROOT / "target/bakes")), Path(OPT.get("index", ROOT / "target/index"))
    idx.mkdir(parents=True, exist_ok=True)
    rows = []
    for ln in Path(ARGS[0]).read_text(encoding="utf-8").splitlines():
        if "|" not in ln:
            continue
        code, label = (s.strip() for s in ln.split("|", 1))
        if not (bakes / code / "meta.json").exists():
            print(f"{label}: not baked yet", file=sys.stderr)
            continue
        out = idx / f"{code}.json"
        if not out.exists() or out.stat().st_mtime < EXE.stat().st_mtime:
            subprocess.run([str(EXE), "index", code, str(bakes / code), str(out)], check=True, cwd=ROOT,
                           stderr=subprocess.DEVNULL)
        ix = json.loads(out.read_text(encoding="utf-8"))
        rows.append((label, code, ix["counts"]))
    print("world\t" + "\t".join(COLS))
    for label, _, c in rows:
        print(label + "\t" + "\t".join(str(c.get(k, 0)) for k in COLS))
    if "write" in OPT:
        lines = ["# land index counts per test world (tools/parity/land_index_counts.py --write)",
                 "code\t" + "\t".join(COLS)]
        lines += [code + "\t" + "\t".join(str(c.get(k, 0)) for k in COLS) for _, code, c in rows]
        (ROOT / "tools/parity/land_index_counts.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
