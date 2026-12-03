# Developer guide

How the game is built, run and checked. The design lives in the Design Reference; this guide covers the code. The Biome Atlas prototype has its own guide, `DEV_GUIDE_prototype.md`, used for porting it in M1.

## Layout

| Folder | What | Language |
|---|---|---|
| `core/` | Simulation, world generation, server. Solo runs it as a local server. | Rust (crate `game-core`) |
| `client/` | Draws the map and screens, sends the player's intents to the core. Never decides. | TypeScript, PixiJS (three.js for 3D overlays, later) |
| `shell/` | The desktop window around the client. | TypeScript, Electron |
| `data/source/` | Snapshots of the Sheets (`.xlsx`), as exported by the user. Input only. | |
| `data/schema/` | What the Sheets must hold: `tables.json` (tabs, columns, IDs, references) and `vocab.json` (skills, placeholders, registers). | JSON |
| `data/game/` | Game data written by the export: one JSON file per table. Generated: never edit by hand. | JSON |
| `tools/data/` | The export and its checks. | Python |
| `tools/text_lint/` | The scripts that wrote the text libraries (kept for reference). | Python |
| `reference/` | Prototypes and their regression scripts. Read-only. | |

## Tools

Git, Rust (rustup), Node.js LTS, Python 3 with `openpyxl`, and on Windows the Build Tools for Visual Studio (C++). See `SETUP.md`.

On Windows, call Python as `py`: another program may put its own `python` first in the PATH. On Linux, `python3`.

## Commands

All from the repository root.

| What | Command |
|---|---|
| Core: build and test | `cargo test` |
| Core: format and lint | `cargo fmt --all` then `cargo clippy --all-targets -- -D warnings` |
| Install the client and shell packages | `npm ci` (or `npm install` after changing a package) |
| Type check | `npm run typecheck` |
| Build client and shell | `npm run build` |
| Open the game window | `npm start` |
| Window smoke test | `npm run smoke` (exit 0 once the client has drawn its stage) |
| Export the Sheets to `data/game/` and check them | `py tools/data/export.py` |
| Check only, write nothing | `py tools/data/export.py --check` |
| Tests of the data checks | `py -m unittest discover -s tools/data` |

## Data export

1. The user exports a Sheet to its snapshot in `data/source/` (names in `CLAUDE.md`).
2. `py tools/data/export.py` reads every snapshot, checks it and writes `data/game/`.
3. Commit the snapshot and `data/game/` together. CI fails if `data/game/` does not match the snapshots.

What is checked, and an error names the file, the tab, the Sheet row and the column:

- Every tab listed in `tables.json` is there with all its columns, and no tab or column is unlisted. A new column or tab in a Sheet goes into `tables.json` first.
- Every row has an ID that matches the table's pattern, and no ID repeats.
- References name real rows (a thought's trigger, a Look species line's species, a lookalike, a biome number) or known words (skills, registers, placeholders).
- IDs quoted inside any cell (`EN-065`, `LT-07-2`...) name real rows.
- The per-biome reading tabs of the fauna and flora Sheet repeat real rows under the same names. They are not exported.
- The writing standard (`.claude/rules/writing.md`) and each library's limits from the Text Library "Fields" tab: placeholders, "Then" never opening a sentence, word limits, self-orders and one-word sentences (thoughts, Look), sentence and fragment lengths (journal), and the rarity of "then", "than", "as if".

The rarity has a number only for thoughts (1 line in 30) and the journal ("than" 1 in 40, "more than" 1 in 100); there it is an error. Elsewhere the standard says "very rare" with no number, so the count against 1 in 30 is a warning that never fails the build.

JSON keys are the column names in snake_case without the part in brackets (`Priority (3 wins)` → `priority`, `Body mass (kg)` → `body_mass`): the unit stays in the Sheet's column name. Empty cells are left out. Columns marked "design only" are not exported.

## Continuous integration

`.github/workflows/ci.yml` runs on every push and pull request:

- **Build and test**, on Windows and Linux: core format, lint and tests; type check; build; the window smoke test (Linux on a virtual display).
- **Data export and checks**, on Linux: the tests of the checks, then the export check.

## The path of a feature

Design entry → data rows and schema → core → client → tests → sandbox scenario → TRANSMISSION entry → a note here. A mechanic with no design entry is not coded.
