# Developer guide

How the game is built, run and checked. The design lives in the Design Reference; this guide covers the code. The Biome Atlas prototype has its own guide, `DEV_GUIDE_prototype.md`, used for porting it in M1.

## Layout

| Folder | What | Language |
|---|---|---|
| `core/` | Simulation, world generation, server. Solo runs it as a local server. | Rust (crate `game-core`) |
| `client/` | Draws the map and screens, sends the player's intents to the core. Never decides. | TypeScript, PixiJS (three.js for 3D overlays, later) |
| `shell/` | The desktop window around the client. | TypeScript, Electron |
| `data/source/` | The game's texts and data, one CSV per table. Source of truth. | CSV |
| `data/schema/` | What the sources must hold: `tables.json` (files, columns, IDs, references) and `vocab.json` (skills, placeholders, registers). | JSON |
| `data/game/` | Game data written by the export: one JSON file per table. Generated: never edit by hand. | JSON |
| `tools/data/` | The export and its checks. | Python |
| `tools/text_lint/` | The scripts that wrote the text libraries (kept for reference). | Python |
| `reference/` | Prototypes and their regression scripts. Read-only. | |

## Tools

Git, Rust (rustup), Node.js LTS, Python 3, and on Windows the Build Tools for Visual Studio (C++). See `SETUP.md`.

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
| Check the data sources and write `data/game/` | `py tools/data/export.py` |
| Check only, write nothing | `py tools/data/export.py --check` |
| Tests of the data checks | `py -m unittest discover -s tools/data` |

## Data export

The game's texts and data are CSV files in `data/source/`, one per table (TRANSMISSION 228: the repository is the source of truth). Each folder has a `fields.csv` that explains its columns. Edit a CSV, run `py tools/data/export.py`, and commit the CSV and `data/game/` together. CI fails if `data/game/` does not match the sources.

CSV rules: UTF-8, a header row, comma separated, quotes around cells that hold commas, quotes or line breaks. TRUE and FALSE become booleans and plain numbers become numbers, except in columns listed as `as_text`.

What is checked, and an error names the file, the line and the column:

- Every source file listed in `tables.json` is there with all its columns, and no file or column is unlisted. A new column or table goes into `tables.json` first.
- Every row has an ID that matches the table's pattern, and no ID repeats.
- References name real rows (a thought's trigger, a Look species line's species, a lookalike, a biome number) or known words (skills, registers, placeholders, item types and tiers).
- IDs quoted inside any cell (`EN-065`, `LT-07-2`, `GM-073`...) name real rows.
- The writing standard (`.claude/rules/writing.md`) and each library's limits from `data/source/text/fields.csv`: placeholders, "Then" never opening a sentence, word limits, self-orders and one-word sentences (thoughts, Look), sentence and fragment lengths (journal), and the rarity of "then", "than", "as if".

The rarity has a number only for thoughts (1 line in 30) and the journal ("than" 1 in 40, "more than" 1 in 100); there it is an error. Elsewhere the standard says "very rare" with no number, so the count against 1 in 30 is a warning that never fails the build.

Computed columns: an item's "Item weight (g)" is its weight per unit times its package size, worked out by the export (it was a formula in the old Sheet).

JSON keys are the column names in snake_case without the part in brackets (`Priority (3 wins)` → `priority`, `Body mass (kg)` → `body_mass`): the unit stays in the column name. Empty cells are left out. Columns marked "design only" are not exported.

## Continuous integration

`.github/workflows/ci.yml` runs on every push and pull request:

- **Build and test**, on Windows and Linux: core format, lint and tests; type check; build; the window smoke test (Linux on a virtual display).
- **Data export and checks**, on Linux: the tests of the checks, then the export check.

## The path of a feature

Design entry → data rows and schema → core → client → tests → sandbox scenario → TRANSMISSION entry → a note here. A mechanic with no design entry is not coded.
