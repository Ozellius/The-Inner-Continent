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
2. `docs/TRANSMISSION.md` is ~280 KB. Never read it whole. Read the last ~40 lines, then `grep` it for the codes of the topic at hand (e.g. `GM6`, `TS6a`, `HK3`, `NA11`).
3. Same for the design reference (~630 KB): `grep` for the code, then read only that section.
4. Check `git status` and the current milestone below.

## Current state

- Phase: **M0 done** (TRANSMISSION 227): core, client, shell, CI (Windows, Linux, data), data export and checks, DEV_GUIDE. `main` is protected: changes go through a pull request with the three CI checks green. M1 step 1 done (TRANSMISSION 229): the world sheet is ported to Rust and matches the Atlas on 20 gate worlds (CI checks it). Generator v2 (tailored relief, geology, rain, erosion, lakes, glaciers) frozen and merged (TRANSMISSION 233). Generator G3 (user, 7 Dec, TRANSMISSION 295): rivers leave the map at land edges and some worlds get through rivers from beyond; G2 codes rebuild unchanged. M1 step 2a (100 m global pass, structured ground, tectonic strike) and 2b (20 m tiles, rivers as lines, seam and river tests) built (TRANSMISSION 235 to 237). M1 step 2c (landforms and vegetation) built, reviewed and checked on the 17 test worlds, merged (TRANSMISSION 408 to 411). Now: M1 step 2d, the places fixed at world creation, in six slices (roadmap, M1 step 2; rules PL1 to PL13 in the design reference). Slice 0 (speed) done (TRANSMISSION 412); slice 1 (land index) done (TRANSMISSION 413). Early part of M2 built (TRANSMISSION 414): the game menu and a sandbox showing the test worlds, their index layers and 20 m maps on demand. Slices 2 to 5 done (TRANSMISSION 458), so step 2d is complete (PR 32, branch `m2d-sites`). Then on branch `m2-menu-sandbox` (TRANSMISSION 462 to 466): tile storage (on demand, lossless WebP via libwebp), the 20 m cells made in memory, the big paper map with simplified symbols, the sandbox's two tabs (Map library; Map generation: Random, Custom, From code), winds in several seasons (G5 field F), and any world size up to 1,000 km limited only by memory and disk. Then the paper map viewer (TRANSMISSION 467) and, on branch `g6-provinces`, generator G6: one to six tectonic provinces per world with real-size structures, listed in the Custom tab (TRANSMISSION 468, 469). Next: the user picks between the M1 gate (smooth panning of a whole baked world, review of sample worlds) and the rest of M2.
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
- Sandbox: from M2.
