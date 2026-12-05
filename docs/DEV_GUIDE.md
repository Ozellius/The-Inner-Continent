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
| World sheet of one world, as raw grids | `cargo run --release --bin worldgen -- dump <settings> <folder>` |
| World sheet parity with the Atlas (20 gate worlds) | `cargo build --release --bin worldgen` then `node tools/parity/world.mjs` |
| Same, with pictures (Atlas, Rust, differences) | `node tools/parity/world.mjs --pictures [settings ...]`, written to `target/parity/` |
| Draw worlds side by side for review (any version) | `node tools/parity/look.mjs <name.png> <settings> [settings ...]` |
| Draw the global pass (100 m terrain) of a world, optionally a window in km | `node tools/parity/global.mjs <settings> [x0 y0 size]` (`--compare`: oriented by the old contour grain, then by the strike; `--before=<other worldgen.exe>`: another build's pass, then this one) |
| Draw a square of 20 m tiles, each built on its own (contours, rivers as lines) | `node tools/parity/tiles.mjs <settings> <x0 km> <y0 km> <count> [--grid] [--compare]` (`--grid`: tile edges in red; `--compare`: the 100 m pass of the same square on the left; `WORLDGEN_EXE=<other worldgen.exe>` draws another build, for before/after pictures; intermittent streams dashed; the cover drawn like the Atlas at 5 m per pixel up to 6 km, `--px=<n>` to choose the size, `--debug-cover` for plain cover colours, `--relief` for height tints) |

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

- **Build and test**, on Windows and Linux: core format, lint and tests (including the world sheet snapshots); type check; build; world sheet parity with the Atlas; the window smoke test (Linux on a virtual display).

## World generation (M1)

The world sheet (`core/src/worldgen/`) is a port of the Biome Atlas prototype's `genWorld` and `erode`. Settings use the Atlas notation, for example `S100_R3_T10_P900_C1_W1_Acollision_D0.85` (size in km, relief, temperature, rain, coast, seed, setting, diversity). The Atlas biomes come from `data/source/world/atlas_biomes.csv`.

- `js.rs` copies JavaScript behaviour the Atlas relies on: its random stream, `Math.round`, V8's `Math.hypot`, its heap. Math goes through `libm`, so Windows and Linux give the same bits.
- `tools/parity/world.mjs` runs the Atlas code (cut from `reference/prototypes/biomes.html`) in Node and compares it cell by cell with the Rust dump. Tolerances are at the top of the script. Today 19 of the 20 gate worlds are bit-exact; the 1000 km world differs by one last digit in 4 heights.
- Generator v2 (codes starting `G2_`, which add `Y`, the age diversity) is built in `world.rs` behind `if v2` branches and in `v2.rs` (geology, rain, erosion, lakes); its new random draws come from their own stream, so v1 never changes. The order and its reasons: `docs/design/worldgen_architecture.md`. The dump also writes `lake.u8` (1 fresh, 2 salt) and, for the detail maps, `grain.f32` (direction ridges run, radians), `grain_k.f32` (how clear), `age.f32` (0 young, 1 worn) and `ice.f32` (last cold age). `strike.f32` and `strike_k.f32` hold the tectonic strike (direction rock structures run, from the axis, belts, massifs and fold belt, with a little of the grain and randomness): terrain is oriented by it. `look.mjs --grain --strike` draws both as strokes.
- Global pass (M1 step 2a, `core/src/worldgen/global.rs`): the whole world at 100 m (n = 10 cells per km, up to 2000 cells a side), computed once from the world sheet. It upsamples the sheet (read at a slightly warped point so its 1 km valleys bend), adds mid-scale relief along the strike and the structured inner ground (`ground.rs`: hardness patches from 8 km to 250 m, beds, joints; hard ground stands up and wears less), erodes again (`v2::ErodeOpts`: the sheet uses `ErodeOpts::WORLD`), finds lakes (shallow edges included; under 0.3 km² they are left to the detail maps), fills small hollows, then routes water: receivers, drained area, discharge (rain minus 0.7 × evaporation) and channel width 1.6·√q m, classed by the design water table. `worldgen global <settings> <folder>` writes e, area, q, p, t (.f32), sea, lith, lake (.u8), down (.i32) and meta.json. Tests check that water runs downhill, lakes are flat, the pass is deterministic and widths follow the table. Tiles are cut from it and never decide rivers.
- Rivers as lines (`rivers.rs`): traced once from the global drainage (every cell draining 1 km² or more), cut into reaches between sources, junctions (one shared point) and outlets, smoothed, resampled every 20 m, and given their wander (meanders on open floors, a small wobble in V valleys, never more than 40% of the way to another stream). The water level never rises downstream. `rivers::crossings` must stay empty (set `RIVER_CROSS_BIG=1` to also check three 100 km worlds, about a minute in release).
- Tiles (`tile.rs`, M1 step 2b): a tile is 50 × 50 cells of 20 m; `tile::cell` computes one cell from its world position, the global pass and the river lines only, so a tile is just a window and never has seams. Height: the 100 m surface (cubic), plus gullies down the slope and ribs along the strike (stronger on steep, young, hard ground, calm near rivers), with channels cut at the water level less their depth and banks down to them; lakes flat at their one level (`Global::lake_level`) with ragged shores; sea below 0. Texture (user, 4 Dec): bumpy ground, no direction, no smoothing, by biome (texture columns of `atlas_biomes.csv`, carried as `World::cand_tex`, blended per 100 m cell into `Global::tex_none`, `tex_bal`, `tex_amp`). Large bumps (250 to 500 m) and small (80 to 150 m), their size drifting with a slow field and the rock; behaviour patches (0.3 to 1.5 km): none, balanced (70/30), slope-weighted (90/10 on constant slopes to 50/50 where the slope changes fast, measured as the curvature of the 100 m surface). The 100 m pass is validated and not changed for the detail map's looks. Water classes: stream (a line runs through the cell), river (channel 20 m or wider), lake, sea, seasonal (the bed of an intermittent stream, code 5). Intermittent streams: `Global::flow` is the discharge over the perennial threshold (`0.15`, `1` on limestone, `+ 1.6 dryK`, `dryK` 0 at 600 mm of rain, 1 at 300 mm), carried down the drainage as a running maximum so flow only grows downstream (user rule, test `flow_only_grows_downstream`; the prototype's bed losses are not used); below 1 a stream is intermittent (seasonal brook, or dry wash when 6 m or wider). Wander (`rivers::wander`): each half bend draws its own length and size; on open floors, along some stretches of streams that run all year, about every other bend is a round loop (sideways offset plus a pull along the course, sin 2φ, that narrows the neck); every displacement stays under 40% of the room to other streams, measured over the 3 × 3 tiles around. `worldgen tiles <settings> <folder> <x0> <y0> <count>` writes a square of tiles built one by one (e.f32, water.u8, rock.u8, rivers.json). About 0.7 s per 100 tiles once the global pass exists.
- Cover (`cover.rs`, M1 step 2c-1): each 20 m cell gets a ground type, a vegetation type and a density (0 to 1), from a port of the prototype's climate cover. Codes are the rows of `ground_types.csv` and `vegetation_types.csv` (data/source/world), in the prototype's order; the density stays inside the table's range. Inputs (`tile::site`): the temperature at the cell's real height (6.5 °C per km above `Global::t_at`, +3.5 °C on faces to the south), rain, slope and facing, rock, distance to streams and big rivers, lake and sea nearby, and `Global::relief` (land height range within about 3 km, for cold lowlands). Order: rock (steep faces, frost), marsh or bog (flat, wet, near standing water or a big river), beach, sand (under 150 mm), scree, soil; then forest above the tree line and not too dry (swamp forest, rainforest, krummholz near the tree line), else heath, reeds, tundra, scrub or steppe when dry, grass. Calibrated to the biome table (Proposed, TRANSMISSION 242): tree line -4.5 °C in cold lands to +1.3 °C in temperate mountains; frost-bare ground from -6 °C on slopes, -10 °C on flat ground, -16 °C on cold lowland plains. Also from the prototype: scattered trees outside forest (`Cover::trees`, the chance a 25 m square holds a tree: lone trees beyond forest edges, trees on warm steppe, gallery trees in the green bands along rivers of dry country), wet meadows along brooks that run all year, and the tree form (`F_BROADLEAF`, `F_CONIFER`, `F_TROPICAL`, prototype `kindFn`). Savanna (TRANSMISSION 243): hot lands get wooded patches and lone broadleaf trees, and their marsh needs more rain away from water but gathers along drainage lines, seasonal streams included (`Site::any_d`, `perm_d`: stream distances searched to 250 m over the 3 × 3 tiles around). `worldgen tiles` also writes ground.u8, veg.u8, vden.u8, trees.u8, form.u8; `tiles.mjs` draws them the Atlas way (`cover_draw.mjs`: the prototype's palette, forest tints by density with an edge line, tree symbols by form, shrubs, tussocks, marsh marks, scree dots, at 5 m per pixel). Test `cover_follows_its_rules`; the tile-seam test covers the cover too.
- Landforms (`landforms.rs`, M1 step 2c-2): dikes, hogbacks, tors, inselbergs, roches moutonnées and erratics, placed once per world by `landforms::place` (after `rivers::trace`) on hashed grids, one seed per kind (`sd + 800` to `sd + 900`), from the 100 m pass (rock, `Global::relief`, rain, strike, cold: temperature and `Global::ice`, the last cold age). `tile::cell` adds `landforms::at(...).add`; the cover gets bare rock (`lf_rock`) and boulder cells (ground `boulders`). Water first: the height is multiplied by `1 - gap`, the gap fully open within 15 m of any stream line or 100 m drainage line of 0.3 km² or more (`GAP_AREA`) and closing over at least 45 m, more for high walls (sides about 1 in 3); tests `landforms_block_no_water` (0 blocked) and `landforms_stand_and_repeat`. `worldgen landforms <settings>` lists them; `worldgen tiles` writes landforms.json (crests, tor stacks, boulders) and `NO_LANDFORMS=1` builds tiles without them, for before/after pictures. The drawer draws crests with teeth (both sides for a dike, the scarp side for a hogback), tor stacks and boulders.
- Valley styles (`valleys.rs`, M1 step 2c-3): `valleys::build` (called by `landforms::place`, kept in `Landforms::valleys`) gives every river point a style (`PLAIN`, `GORGE`, `TROUGH`, `BRAIDED`, `FLOODPLAIN`) with a strength `k`, floor widths and gorge rims, and places oxbow lakes, braid threads and alluvial fans (seeds `sd + 960` to `sd + 990`). `valleys::at` gives a cell a raise bound `lo` (gorge sides, fans, oxbow banks) and a cut bound `hi` (floors, walls); `tile::cell_full` applies them before cutting the channels, turns oxbow cells into water `OXBOW` (6, flat at its own level) and thread cells into streams, and tells the cover about gravel beds (ground `gravel`) and fans (ground `fan`). `rivers::trace` reads `valleys::braid_score` to switch the wander off on braided beds. `worldgen landforms` lists km per style, stretches over 1 km, oxbows, fans (with their raise) and threads; `NO_VALLEYS=1 worldgen tiles ...` builds tiles without them. Test: `valley_features_hold_water`. rivers.json also carries the braid threads and oxbow crescents, so the drawer draws them as lines.
- Cold features (`cold.rs`, M1 step 2c-4a): `cold::build` (called by `landforms::place`, kept in `Landforms::cold`) runs the ice flux down the 100 m drainage and keeps the tongues as smooth 100 m fields (ice surface, presence, flux, melt), plus snouts, cirques and basins (tarns, thaw lakes, drained basins with pingos), seeds `sd + 801` to `sd + 850`. `cold::at` gives a cell its cut and raise bounds, ice (1 ice or firn, 2 icefall), moraine, pond level, drained floor and polygon ground; `tile::cell_full` applies them before the channels, draws no stream under ice, and turns ponds into water `POND` (7). Ground codes `ice`, `icefall`, `moraine`, `polygons`. rivers.json breaks river lines under ice. `worldgen landforms` prints the cold counts, snouts, cirques and basins; `NO_COLD=1 worldgen tiles ...` builds tiles without them. Test: `cold_features_hold_water` (and the river continuity test skips ice cells).
- High mountains (`rugged.rs`, M1 step 2c-4a): `rugged::build` (called by `landforms::place`, kept in `Landforms::rugged`) makes the 100 m strength field (Atlas `alpK`: crystalline rock with large relief and high tops, or cold high ground but soft beds; less on old relief), the local floor and relief over ±1.2 km, and places horns (seeds `sd + 1300` to `sd + 1327`). `rugged::at` gives a cell its height (crest sharpening from the 100 m curvature, jagged towers, horns, couloirs along the fall line via `noise::steer`) and bare rock; the tile fades the couloirs out near ice, the water gaps of the landforms apply, and the rock feeds the cover and the firn. `worldgen landforms` lists the horns. `worldgen tiles` also writes `alp.u8` (high-mountain strength for the drawing). The drawer follows the final Atlas sheet: warm rock fill and brown hatching on high-mountain rock, near-black hatching on steep rock, cliff lines with teeth on the top edge of the steepest bare rock (runs of 60 m or more), grey rock contours, crevasse bows; its slope thresholds (`S50`, `S85`, `S95`, `CLIFF`) are fixed so tiles agree.
- Dry lands (`dry.rs`, M1 step 2c-4b): `dry::build` (called by `landforms::place`, kept in `Landforms::dry`) makes the 100 m duneK and sand-supply fields from the rain and rock shares averaged over ±1.5 km; crest spacing and heights per type are drawn once per world (seeds `sd + 1400` to `sd + 1470`). `dry::at` gives a cell its dune height: type weights from supply and a slow "winds" noise, oriented types turned with the wind by a local `turn` (like `noise::steer`, but keeps the wind's sign), barchans from a hashed candidate grid with spacing, the stream corridor thinning the supply. `dry::slip` reads slip faces on the dune shape alone. `worldgen tiles` writes `dune.u8` (height, m) and `slip.u8` (bit 0 slip face, bits 1 and up the type + 1); the drawer fills slip faces, draws crest lines and barchan outlines. Test `dunes_hold_water_and_tiles_agree`.
- Drawing scale (`cover_draw.mjs`, ready for the zoom levels of TS7): `--mpp=<m>` (5 by default, the Atlas scale) and `--symbols=screen|ground` (symbols keep their size on screen and thin out, or stay fixed to the ground).
- Oriented textures use `noise::steer` (fixed directions every 7.5°, blended): computing `x cos a + y sin a` with a turning `a` jumps far through the noise and turns it to grit.
- `core/tests/worldgen_snapshot.rs` hashes five v1 worlds and five v2 worlds (v2 frozen 4 Dec). A changed hash means the generator's output changed: fix it, or raise `GENERATOR_VERSION` by decision.
- **Data export and checks**, on Linux: the tests of the checks, then the export check.

## The path of a feature

Design entry → data rows and schema → core → client → tests → sandbox scenario → TRANSMISSION entry → a note here. A mechanic with no design entry is not coded.
