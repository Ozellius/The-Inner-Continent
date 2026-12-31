# The Inner Continent

The Inner Continent, a map-centred exploration game: one explorer on foot, a procedural ~100 km pristine continent drawn as a hiking topo map, one in-game year until the helicopter. PC first (Windows and Linux), solo offline, multiplayer later (player-hosted server), open source and moddable.

Claude writes all the code. The user directs, reviews and tests. The user reads Python, reads C and C++, and has basic knowledge of other languages, so explain Rust and TypeScript changes in plain terms.

## Where the truth lives

| What | Where | Rule |
|---|---|---|
| Design decisions | `docs/design/design_reference.md` | Source of truth. Claude records decisions here directly (user's specs as decided, Claude's proposals marked "Proposed"). |
| Build plan | `docs/design/build_roadmap.md` | Milestones M0 to M9 and their gates. |
| Game texts and data | `data/source/**/*.csv` (text, items, fauna_flora, crystals_fossils), described by `data/schema/` | Source of truth, one CSV per table; `fields.csv` in each folder explains the columns. `py tools/data/export.py` checks them and writes `data/game/`. |
| Decision log | `docs/TRANSMISSION.md` | Every decision gets a dated, numbered entry. |
| Developer guide | `docs/DEV_GUIDE.md` | Layout, commands, data export and checks, CI. |
| Prototype guide | `docs/DEV_GUIDE_prototype.md` | How the Biome Atlas prototype works (for the M1 port). |
| Prototypes | `reference/prototypes/` | Read-only references. Never edit them. |
| Landmark reference | `docs/landmarks/` (LANDMARKS.md, landmarks.json, Atlas renders, regression sheets) | A reference for the 42 landmarks, no longer the golden one (user, 12 Dec, TRANSMISSION 327: the generator is getting better than the Atlas). The user's judgement and real-world maps lead; the Atlas renders are a baseline to stay above, not a look to copy. |

The repository is the only source of truth (TRANSMISSION 228). The claude.ai Docs and Sheets (Design Reference, Build Roadmap, Text Library, Item Database) are archived as of 3 Dec: never read them for current values.

## Session start (token-cheap)

1. Read this file (automatic).
2. `docs/TRANSMISSION.md` is ~450 KB. Never read it whole. Read the last ~40 lines, then `grep` it for the codes of the topic at hand (e.g. `GM6`, `TS6a`, `HK3`, `NA11`).
3. Same for the design reference (~810 KB): `grep` for the code, then read only that section.
4. Check `git status` and the current milestone below.

## Current state

- **Done:** M0 (TRANSMISSION 227); M1 steps 1 (world sheet), 2a to 2c (100 m pass, 20 m tiles, landforms, cover; 408 to 411) and 2d (every place fixed at world creation, the land index; 412 to 458). An early part of M2: the menu and the sandbox (414), tile storage, the paper map and its viewer, the Map library and Map generation tabs, worlds up to 1,000 km (462 to 467).
- **Generator versions:** G2 (v2), G3 (through rivers), G4, G5 (seasonal winds), G6 (tectonic provinces, 468, 469), G7 (foothill belt, soft plateaus and wet ravines, big hogbacks, grouped dikes; 472, 473), **G8** (evaporation in every dry or wet rule, rain seasons, ice-age, river and landslide landforms; 481 to 489) is the current one. Older codes rebuild unchanged.
- **Pull requests:** 32 to 35 (M1 2d, G6, G7, G8; 490) and 41 (M1 gate, final G8 terrain; 579) and 42 (rest of M2; 582) are merged.
- **Now:** G8 is approved (488); the 18 test worlds are remade with it and with the marsh fix on limestone (491, 495, 502). Interface look: Zone detector, approved and built into the title screen, Settings, the sandbox (496 to 499) and the game screen's boxes over the test map (530). **M1 gate:** the 20 seeds match (229) and a 100 km world pans smoothly (490); the user's review of the 18 sample worlds is under way (first list answered and accepted, 566 to 571); G8 freezes with snapshot hashes once the user says it is finished, and any later terrain change is G9. The pace is settled (573: R = 4, 9 km/h with the rig, hard ground slows less than it tires). The live map is drawn in about 20 s instead of 80 (574). A 100 km world is baked in 1 min 40 s to 3 min instead of 6 to 8 minutes, byte for byte the same (575; `core/same_output.txt`). Lakes freeze as a whole, glacier rubble lies in bands, and ravines no longer shave the mountains beside them; the 18 worlds and the test map are made again with it (576, 577). **M2:** its gate passes (580, 581): the boxes of the interface are moved by hand, every button shows its key and the keys can be changed (plain letters for the game, Shift and a letter for the sandbox's tools), four interface fonts, Settings in pages (five now). The places the boxes already had stay the default (582): M2 is done. **M3:** plan accepted (583), six parts; on `m3-explorer`. Part 1, the explorer in the core, is built (584); part 2, land without edges and the big paper map (M), is built (585, 586); part 3, Look, Observe, Analyse and the right-click menu, is built (587 to 591: hidden places show by themselves from near, an Observe finds them farther, up to a limit for each kind); part 4, the voices, is built (592: thoughts, Exposed and Sheltered told, Log, page Texts in Settings; 593: no coloured keywords, thoughts at Often by default); part 5, notes, drawings, names, cairns, animal trails and handrails, is built (607), with cliffs that stop the walk exactly where they are drawn (608) and what the user saw when trying the game (609 to 612), thoughts about the land (613) and crystals and fossils found by an Observe or by contact (614, 615). Before part 6, on the user's word: cloud forest and treeline thicket mended and the 18 worlds made again (616), all the texts reread (617, the user reviews them), the whole project reviewed (618). Part 6, the first tutorial session and a full game day, begins once everything before it is fixed, and is built step by step with the user, one step of one session at a time (619).
- **Test map tab (511):** its four parts are built (512 to 527, 565): live date, hour, weather, sun shadows, night, snow, sight, the explorer's map on blank paper (three sharp levels), the compass with sun and wind arrows, the debug layer (Shift+D). The game's interface lies over it (529, 530: real values where they exist, the rest greyed or empty; Shift+X folds the sandbox column). Contours are drawn by the graphics card, behind trees and stones (536), the unknown is plain paper with a frayed edge, its colour and pattern chosen in Settings (531, 543), the interface shrinks to fit (533). Moving by clicking on the map (545, 546): the way and the walk are built (`core/src/walk.rs`, `core/src/game.rs`, drawn by `client/src/walk.ts`); obstacles too (rivers, snow, ice, night: 548, `core/src/ford.rs`), worn paths and magnetism (556, `core/src/paths.rs`); finding the way is the player's, no path search (553); getting lost is built (563, 564, `core/src/drift.rs`); scenarios (565, `core/src/scenario.rs`, `data/source/sandbox`): ten situations opened by a click and replayed in the sandbox and in CI. Any 10 km of a generated world opens live from the Map library (555). The contours carry their altitudes (561). From the user's M1 review (566 to 570): seasons with hard edges and plants drawn live by the graphics card (the core draws a map once, without a date), sunlit slopes with depth shading off by default, four fixed zooms (0.5, 1, 2, 4 m a pixel), the Legend, the reasons why a stretch is hard, fewer and truer summits, climbs on walls that cannot be walked round. The big paper map carries its altitudes on the contours (558, `core/src/numbers`).
- **For later (user):** in-game images from the chosen base style (471). Maps keep their look.
- Decided (TRANSMISSION 221 to 228): title The Inner Continent; licence MIT; public repository `Ozellius/The-Inner-Continent`; CI on GitHub Actions; the repository is the single source of truth.
- Division of work (user, 3 Dec): the user directs the game and its writing; Claude runs the technical side on its own initiative (installs, CI, GitHub, data and docs upkeep) and brings design and creative choices to the user.
- Update this section at the end of every milestone.

## Standing rules (from the user, all binding)

- **Pristine world.** No human elements on the land: no roads, villages, fields, buildings. Lore places (abandoned camps, labs, wrecks) are the only exception.
- **PC first.**
- **Don't break things.** Prefer additive changes behind conditions. Never remove or weaken a test to make a build pass.
- **Produce nothing until asked.** No new feature, file or asset unless the user asked for it. Propose first, in one or two lines.
- **Register every decision** in the design doc and in `docs/TRANSMISSION.md`.
- **Proposals vs decisions.** The user's specs are written as decided. Claude's own proposals are written as proposals (suggestion cards in the Claude Doc, or marked "Proposed" in repo docs) until the user accepts.
- **English only** in the game and in the code. No French terms or conventions.
- **Terms are defined by their game effect.** Every effect uses existing mechanics and existing items. Never invent an item, action, skill or stat that is not in the data.
  - Skills (16): Hiking, Mountaineering, Observation, Foraging, First aid, Caving, Climbing, Tracking and hunting, Camping, Water, Fishing, Crafting and repair, Weather, Resilience, Cooking, Canyoning. (Fieldcraft and Navigation are old names; there is no Survival or Stealth.)
  - Attributes: Strength, Constitution, Agility, Perception, Composure.
- **Diversity is the key.** Lengths, complexity, kinds of caves, canyons and the rest. Any terrain can hold exceptional structures.
- **Writing standard** for every game text: see `.claude/rules/writing.md` (loads when you touch text data).

## Architecture (option A, decided)

- `core/`: Rust. Simulation, world generation, server. Solo runs the same core as a local server.
- `client/`: TypeScript, PixiJS for the map and screens, three.js for 3D overlays. The client only draws and sends intents.
- `shell/`: Electron.
- `data/`: sources (`data/source/`, CSV), schemas (`data/schema/`) and the generated game data (`data/game/`, JSON). Every value, list and text comes from data, never hard-coded.
- `mods/`: Lua scripts, sandboxed (level 4, M9).
- Tiles are baked into images at several zooms (TS7).
- Build order: base engine, menu, sandbox, tutorial, solo, multiplayer (TS6). Milestones M0 to M9 in the roadmap.

## Determinism

- A world code = generator version + world settings + seed (GM3, TRANSMISSION 230), e.g. `G2_S100_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5` (v2 adds Y, age diversity). Same code, same world, forever.
- Any change to generation output raises the generator version. Old codes must keep rebuilding old worlds.
- Use explicit, separate random streams per subsystem. Never insert a draw into an existing stream (see `.claude/rules/worldgen.md`).
- The sandbox loads the same fixed content at every launch, checked by a world-state hash.

## Feature workflow

For each feature: design entry exists → data rows and schema → core → client → tests → sandbox scenario → TRANSMISSION entry → DEV_GUIDE note. A mechanic with no design entry is not coded: ask.

## Testing (must stay green)

- Unit tests in the core; fixed-seed snapshot tests for generation (a diff is either fixed or accepted with a version bump); data checks (unique IDs, valid references, text lint); sandbox scenarios replayed headless.
- Run the relevant tests before saying a task is done. Report what was run and the result.
- Prototype regression scripts are in `reference/scripts/` (Node + Playwright) for parity work.

## Git

- Work on a branch per task. Small commits with clear messages. Merge to `main` through a pull request (`gh pr create`, `gh pr merge` once CI is green); `main` is protected.
- Commit when a step passes its tests. Claude may push its branches to GitHub (user, TRANSMISSION 223). Never force-push, never push to `main` directly.
- Line endings are LF everywhere (`.gitattributes`).

## Working with the user

- Be concise: what changed, what is known to be imperfect, what comes next.
- Debug currency: world codes, sheet codes and text IDs. Reproduce from what the user quotes.
- The user may work from a phone (Remote Control or Claude Code on the web): keep replies short and readable on a small screen.
- Use subagents or `grep` for wide searches, and keep large files out of the context.

## Commands

Full list in `docs/DEV_GUIDE.md`. On Windows call Python as `py` (Inkscape's `python` comes first in this PC's PATH).

- Core: `cargo test`, `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`
- Client and shell: `npm run typecheck`, `npm run build`, `npm start` (window), `npm run smoke` (window smoke test)
- Data: `py tools/data/export.py` (check the sources and write `data/game/`), `--check` (check only), `py -m unittest discover -s tools/data`
- Scenarios: `worldgen testmap scenarios data/sandbox/testmap`
- Worlds: `worldgen bake`, `index`, `paper` (after `cargo build --release`); sandbox data: `py tools/sandbox/build.py`
