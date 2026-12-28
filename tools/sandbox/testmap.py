"""Cuts the sandbox's fixed test map (GM6a, GM6d) out of its world, once.

    py tools/sandbox/testmap.py --bake=target/bakes/<code> --index=target/index/<code>.json

Writes data/sandbox/testmap/: the 20 m cells of the square (as `worldgen tiles-batch`), index.json
(the places of the land index in the square, numbered again from 0, `world_id` their number in the
world) and, only when it is missing, state.json (the start: place, day, hour, weather). hash.txt
is the fingerprint the core's test holds; it changes only when the map is cut again on purpose.
The square is kept in the repository, so the test map stays the same whatever the generator
becomes. Needs the release worldgen (WORLDGEN_EXE).
"""
import json
import os
import shutil
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OPT = dict((a[2:].split("=", 1) + ["1"])[:2] for a in sys.argv[1:] if a.startswith("--"))
EXE = os.environ.get("WORLDGEN_EXE", str(ROOT / "target/release" / ("worldgen.exe" if sys.platform == "win32" else "worldgen")))
OUT = ROOT / "data/sandbox/testmap"
CODE = "G8_S100_R3_T8_P1800_C1_W1_Acollision_D0.6_Y0.5"  # Falls (user, 23 Dec, TRANSMISSION 510)
X0, Y0, KM = 72, 76, 10
START = {"x": 77.19, "y": 84.71, "day": 196, "hour": 8, "weather": "clear"}


def write(path, text):
    path.write_text(text, encoding="utf-8", newline="\n")


def main():
    bake = Path(OPT.get("bake", ROOT / "target/bakes" / CODE)).resolve()
    index = json.loads(Path(OPT.get("index", ROOT / "target/index" / f"{CODE}.json")).read_text(encoding="utf-8"))
    OUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as t:
        cells = Path(t) / "cells"
        write(Path(t) / "list.txt", f"{cells.as_posix()} {X0} {Y0} {KM}\n")
        subprocess.run([EXE, "tiles-batch", CODE, str(Path(t) / "list.txt")], check=True, cwd=ROOT, env={**os.environ, "BAKE": str(bake)}, stdout=subprocess.DEVNULL)
        for f in sorted(cells.iterdir()):
            shutil.copyfile(f, OUT / f.name)

    inside = [p for p in index["places"] if X0 <= p["x"] < X0 + KM and Y0 <= p["y"] < Y0 + KM]
    number = {p["id"]: i for i, p in enumerate(inside)}
    places = []
    for p in inside:
        q = {**p, "id": number[p["id"]], "world_id": p["id"]}
        if "links" in p:
            q["links"] = [number[k] for k in p["links"] if k in number]
        places.append(q)
    head = {"code": CODE, "stamp": index["stamp"], "counts": dict(sorted(Counter(p["kind"] for p in places).items())), "records": []}
    lines = ",\n".join(json.dumps(p, ensure_ascii=False) for p in places)
    write(OUT / "index.json", json.dumps(head, ensure_ascii=False)[:-1] + ', "places": [\n' + lines + "\n]}\n")
    if not (OUT / "state.json").exists():
        write(OUT / "state.json", json.dumps({"code": CODE, "x0": X0, "y0": Y0, "km": KM, "world_km": 100, **START}, indent=1) + "\n")
    out = subprocess.run([EXE, "testmap", "hash", str(OUT)], check=True, cwd=ROOT, capture_output=True, text=True).stdout.strip()
    write(OUT / "hash.txt", out + "\n")
    print(f"{len(places)} places, {sum(f.stat().st_size for f in OUT.iterdir()) / 1e6:.1f} MB, hash {out}")


if __name__ == "__main__":
    main()
