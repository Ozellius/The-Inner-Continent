# Build Roadmap

Dec 3, 2026 · @Obbert

## How the build runs

The game is built in ten milestones, M0 to M9. Each one ends in something you can launch and check in the sandbox, and the next starts only when it passes. The order follows the decided build order (base engine, menu, sandbox, tutorial, solo, multiplayer) and TS6 (world generation first, checked against the Atlas).

- **Same seed, same world.** A world code is the generator version plus all the world settings and the seed (GM3, decided 4 Dec). Any change to generation raises the version, so an old code always rebuilds the old world.
- **One core.** Solo runs the same Rust core as a local server (TS1, MS6). The client only draws and sends intents.
- **Data, not code.** Every value, list and text comes from the Sheets, exported to data files with schema checks (MD1). No mechanic is coded without its design entry.
- **IDs everywhere.** Every text, item, species and rule row keeps its ID from the Sheets, so the copy button (NA11) and the sandbox's debug layer can always name it.
- **Don't break things.** A test is never removed to make a build pass. Every milestone ends with the automated tests green on Windows and Linux, its sandbox scenarios replayed, and a short entry in TRANSMISSION and the DEV\_GUIDE.
- **The tutorial grows with the game.** A tutorial session needs its mechanics, so each milestone adds the sessions it makes possible (TU1, built on the sandbox engine). The tutorial is complete in M8.

&#91;embedded content: build roadmap · 10 milestones, 4 running tracks\]

Each arrow is a gate checked in the sandbox. The bars on the right show the tracks that run alongside the milestones they span.

## M0 Setup

M0 gives an empty game window on Windows and Linux, built by CI from a public GitHub repository, with the Sheets exported and checked as game data.

- **Repository.** One repository with five parts: `core` (Rust: simulation, world generation, server), `client` (TypeScript with PixiJS for the map and screens, three.js for the 3D overlays), `shell` (Electron), `data` (the exported data files and their schemas) and `docs`.
- **CI.** Every push builds and tests on Windows and Linux. A failed check blocks the merge.
- **Data export.** A script turns the Sheets into JSON and CSV files and checks them: unique IDs, every reference pointing at a real row (items, species, skills, triggers, text IDs), and the writing-standard lint on every text library. An error names the file and the line (MD1).
- **Workflow.** You work in VS Code with Claude Code, and from your phone through Claude Code on the repository. The DEV\_GUIDE is rewritten for the build: layout, commands, conventions, and the path a feature takes (design entry, data, core, client, test, sandbox scenario).

**Gate:** the CI builds open a window on both systems, and the export passes on the current Sheets.

**Done 3 Dec** (TRANSMISSION 227). Since then the Sheets live in the repository as CSV files (TRANSMISSION 228).

## M1 World generation

M1 moves the Atlas generator into the Rust core and proves it makes the same worlds as the prototype before anything is built on it.

1. **World sheet:** ranges, coast, climate, rain, rivers, biome weights.
2. **Tile terrain:** relief, rock, rivers and lakes, landforms, vegetation and forest stands, then the placement of sites, geothermal fields and lore places. Progress (4 Dec): 2a the 100 m global pass and 2b the 20 m tiles with rivers as lines (relief, rock, rivers, lakes, sea; invariant tests in CI) are built (TRANSMISSION 235 to 237). 2c in five parts: 2c-1 ground and vegetation cover built (TRANSMISSION 242, 243: Atlas drawing, scattered trees, savanna); 2c-2 landforms that break the slope built (TRANSMISSION 244); 2c-3 valley styles built (TRANSMISSION 245); 2c-4 biome blocks split by climate (4a cold built, TRANSMISSION 248; then 4b dry lands, 4c karst, 4d lava, 4e coasts, 4f savanna, 4g tropical, 4h wetlands, 4i mid-mountains: folded limestone and worn crystalline; TRANSMISSION 264), 2c-5 forest stands and seasonal colour. Then 2d sites, geothermal fields and lore places. Step 2c was merged on 17 Dec (pull request 23).

   **Step 2d in six slices** (accepted by the user, 17 Dec, TRANSMISSION 411; rules PL1 to PL13 in the Design Reference):

   | Slice | Content | Ready when |
   | --- | --- | --- |
   | 0 Speed | Worlds built on all cores, the 20 m bake repaired, finished terrain kept on disk | The output is the same to the last bit, and the new times are in the DEV_GUIDE |
   | 1 Land index | Summits, cols, ridge network (RJ1 to RJ4), climbing walls (ways and crags), falls, rapids (KC10), lakes, the world's records | Counts for the 17 test worlds, contact sheets reviewed |
   | 2 Underground and canyons | Underground rivers, cave entrances and links, canyons, natural shelters (WS2, WS3) | Every sunk river has its spring, every canyon has cliffs for banks |
   | 3 Geothermal | The five classes (GT1), crust, warm streams, geysers, fault springs | Before and after pictures reviewed |
   | 4 Traces | Teams chosen by terrain, routes, single remains, hints checked on the map (LP7), landing spot (PL10) and "The trail" (LP10) | Each hint fits one place only |
   | 5 Life and oddities | Animal trails (AT1), beaver dams (GC7), fossil and crystal spots, special places, names (PN) | Counts and contact sheets reviewed |

   Slice 0 done 18 Dec (TRANSMISSION 412): a world in 44 s instead of 104, read back from disk in about 4 s, a full 20 m bake in 519 s instead of 1,025, same output.
   Slice 1 done 18 Dec (TRANSMISSION 413): the land index, counted over the 17 test worlds (`tools/parity/land_index_counts.tsv`, held by an ignored test) and reviewed on contact sheets. The clickable world map of the routine is replaced by an early part of M2 (user): the game menu and a sandbox with a world picker and the index's layers, built next, before slice 2.
   Slices 2 to 5 done 20 Dec (TRANSMISSION 415 to 458): underground and canyons, geothermal, traces, and life and oddities (animal trails, beaver dams, fossil and crystal spots, special places, limestone pavements); place names are not generated, only the player names places (PN0). Counts over the 21 sandbox worlds in `tools/parity/land_index_counts.tsv`, held by the ignored land_index test. Step 2d is complete; the M1 gate (a 100 km world that bakes and pans smoothly, the review of sample worlds) is what remains of M1.

   Routine for each slice: rules in a data table, counts over the 17 test worlds before any picture, tests that hold those counts, contact sheets of 16 numbered places with a scale bar and the reason for each, and a clickable world map with layers. One review round and one log entry per slice; CI at the end of a slice.
3. **Parity checks.** Each step is compared with the JavaScript prototype on fixed seeds: heights, masks and placements within a set tolerance, and the same picture. For tile terrain (decided 4 Dec, TRANSMISSION 234): tiles follow the design's continuous terrain (a 100 m global pass computed once, 20 m tiles cut from it, rivers traced once), not the prototype's sheet-by-sheet engine, whose independent sheets caused the seam and lost-river problems. Parity is then side-by-side pictures with the prototype at the same sheet code, matching statistics (relief, river density, cover shares), and invariant tests in CI (no seams, rivers downhill, lakes flat, same code same tiles). The prototype's landform recipes are the reference for each layer.
4. **World codes (GM3)** and **tile baking (TS7):** the world is baked into image tiles at several zooms, shown by the map viewer from the TS8 test.
5. **Generator v2.** Only after parity, behind a version bump: the relief directivity is broken by variation, random or following the regional tectonics and slope (user note, 3 Dec), plus anything the port turns up. Old codes keep rebuilding v1 worlds.

**Gate:** 20 fixed seeds match the Atlas, a 100 km world bakes and pans smoothly, and you review a set of sample worlds.

**Review at the end of step 2c, before step 4:** every item of `docs/design/M1_REVIEW_LIST.md` is fixed, dropped, or moved to a later milestone with a reason (user, TRANSMISSION 246, 247 and 251).

## M2 Game menu and sandbox

M2 is the first key development (GM6a): a working menu, and a sandbox that is identical at every launch and shows what the game is doing underneath.

**Game menu.**

- Entries: New game and Continue (placeholders until M7), Settings, Tutorial (empty until sessions exist), Quit, and the Sandbox behind a discreet button at the bottom right (GM6).
- Accessibility from the start, as decided: interface colour and fonts in Settings (IBM Plex Mono and EB Garamond by default), key letters on every panel.
- With it (user, 28 Dec, TRANSMISSION 580): the whole menu works with the keyboard alone, the keys can be changed, the boxes of the interface are moved by hand. No separate text size: the interface size does it.

**Sandbox.**

- **Fixed content** (built 23 Dec, TRANSMISSION 512: 10 × 10 km of the world Falls, its own tab). A fixed map from one fixed world code, with a fixed start place, start time, weather script and detail maps (one per site type, added as each type arrives). Two launches give the same world, checked by a hash of the world state.
- **Live panel (GM6).** Features, stats, weather, time, season and light, spawning an encounter, and saving and loading test states. Built for the Test map tab with what works today (TRANSMISSION 511, 513, 514): date, hour, weather, the explorer's place, saved states, and with them seasonal snow, lake ice, sun shadows and night (brought forward from M5). Features, stats and encounters join it with their milestones.
- **Debug layer.** On hover, the variables behind what is shown, the data row it comes from and its IDs. Always visible: the seed, the generator version and the frame time. The text ID copy button (NA11) works everywhere. None of this appears in the normal game.
- **Scenarios.** A saved sandbox state with a name can be replayed by the automated tests with no window, so each feature gets a scenario that guards it from then on. Built 26 Dec (TRANSMISSION 565) as rows of data: five scenarios, replayed in the sandbox and in CI.

**Gate:** two sandbox launches hash the same, the debug layer names every object it shows, and one scenario runs in CI. All three pass since 28 Dec (TRANSMISSION 581). Done on 29 Dec (TRANSMISSION 582).

Early part built 18 Dec (TRANSMISSION 414): the menu with its entries as placeholders (New game, Continue, Tutorial, Settings, Quit; keyboard by arrows and key letters) and the Sandbox button; a sandbox with a picker over the 17 test worlds, the world overview with one layer per kind of place, zoom and pan, a card per place, the records, and the 20 m map drawn on demand around a place. Still to come in M2: Settings, texts from the text data, the fixed 3 × 3 content, the hash, the live panel, the debug layer and scenarios.

## M3 The big map

M3 makes the map walkable: you can cross the sandbox for a day, see it unfold and read what you see.

- **Display:** baked tiles, pan and zoom, the map grid, symbols, the player's cross and its fading trace, the bottom-right panel block.
- **Moving:** routes, time estimates, terrain costs, the day clock, light and night speed (NL7).
- **Knowing the land:** both fogs of war, the explored-map database, drift and landmarks (HK2), paths that form with use, and cairns, including snow cairns and the fog handrail.
- **Reading the land:** Look, Observe and Analyse with their clarity tiers, fed by the Look and Look species libraries.
- **Voices:** the passing-thought engine with its triggers, and the log.
- **Tutorial:** session 1. Session 3 moves to M4, with foraging (user, 29 Dec, TRANSMISSION 583).
- **Weather drawn:** rain, fog and snowfall on the map, still set by hand until M5 (user, TRANSMISSION 583).
- **Order (user, TRANSMISSION 583):** the explorer in the core; land without edges and the discovered map; Look, Observe, Analyse and the menus; voices and the Log; cairns, notes, names and trails; the tutorial and the day walked. The tutorial begins once everything before it is fixed, and is built with the user, one step of one session at a time (user, 31 Dec, TRANSMISSION 619).

**Gate:** a game day walked in the sandbox, with every text shown carrying its ID.

## M4 Body, gear and camp

M4 makes the character a body that eats, tires, gets cold and makes camp, so the sandbox becomes a survival week.

- **Body:** the game stats (GS1 to GS7): Energy in kcal, water, warmth, Exertion, Exhaustion, wetness, Mind and Stress, with injuries, illness and first aid.
- **Gear:** the Item DB in play, with the Bags, Wear, Hands and Rig screens, wear and repair.
- **Camp:** making camp with its cost (CS16 to CS18), the camp map and constructs (CS9a), fire, water and the filter, cooking, sleep.
- **Food from the land:** foraging and lookalikes, hunting, snares, fishing.
- **Days:** the wait screen and its icons (FW), the journal generator (JG), and the dusk and morning rituals (MR).
- **Tutorial:** sessions 2, 3 (moved from M3, TRANSMISSION 583), 6, 7 and 9.

**Gate:** a week survived in the sandbox, with every number readable in the debug layer.

## M5 The living world

M5 makes the world move without the player: weather, seasons, water and animals change, and the land starts telling its stories.

- **Sky and seasons:** weather and the forecast, seasons, sun and moon, plant phases and seasonal colours. Snow cover, lake ice, sun, moon, shadows and night already work on the test map (M2, TRANSMISSION 513); here they join the living world, with moving weather and water levels.
- **Water:** tides and the tide clock, river levels and crossings, floods.
- **Animals:** patches and herds with their day plans, signs and tracks, hidden biters.
- **Change:** world events, the land's acceptance, and the offline rules.
- **Stories:** encounters (EC, both libraries), lore places and lost-team chains with their hints (LP), single remains.
- **The outside:** balloon drops, crates and news tickets (BD, NA6), exploration computers and distributors.
- **Tutorial:** sessions 4, 8 and 10.

**Gate:** a full in-game year run headless from a scenario without errors, then a season played in the sandbox.

## M6 Sites, one at a time

M6 adds the detail maps one site type at a time, each finished before the next: its generator, detail map, mode and controls, render, Analyse results, catalog entry, sandbox map and tutorial session.

1. **Caves:** rigging, depots, squeezes and sumps (tutorial 12, and the cave of session 5).
2. **Climbing and ridges:** rock faces, Ridge mode and the traverse, with the binoculars. The hold types get their effects here (user note, 3 Dec) (tutorials 11 and 14).
3. **Glaciers and mountaineering:** rope teams, probing, crevasse rescue (tutorial 15).
4. **Canyons:** committed descents, the Escaper, kayak and canoe (tutorial 13).
5. **Geothermal places:** pools, geysers, gas hollows.
6. **Fossil digs and crystals.**
7. **Diving.**

The order is a proposal: caves first because their design is the most complete, and the rest in the order their tutorials need them. Session 5, limits and turning back, is finished once caves and climbing exist.

**Gate per site:** its sandbox map plays end to end, and its catalog entry and score come out right.

## M7 Character, story and the year

M7 turns a test body into a person with a past and a year to live, from landing to the helicopter or death.

- **Creation:** situations, attributes, traits, the blind questions including "Who did you leave behind?", the review screen and the passport.
- **Growth:** skills and their steps, Mind and the low-Mind rules, accidents.
- **Story:** personal arcs (NA3), the land's questions (NA4), personal tickets.
- **The Book:** journal, encyclopedia, collections, catalog, Questions, found pages, passports, camp tracks.
- **Points and trade:** EP, drop orders, the mercantile screens.
- **The year's end:** the helicopter choice, end pages, death and the capsule page, remains left for the next explorer.
- **New game and Continue** in the menu become real.

**Gate:** one character played from landing to the helicopter in a short test year, and one played to death.

## M8 Solo complete, M9 Multiplayer

M8 is the first full game: everything solo, finished and packaged. M9 opens the same game to other players.

**M8 Solo complete.**

- Saving: autosaves, player saves, the permadeath option.
- The art generator and the music engine from their validated prototypes, in place of the test drawings.
- All Settings, the tutorial complete (15 sessions), the text ID setting switched off for release (NA11a).
- Mods at levels 1 to 3 (data, drop-in files, recipes and parts) with the mod panel.
- A performance pass, and installers for Windows and Linux.

**M9 Multiplayer.**

- Host and play, and the dedicated server with no window (MS1); keys instead of accounts (MS4); invite codes (MS2); joining a world (MS3).
- Traces first: other players' cairns, notes, ropes, depots and death sites (MS8). Live meetings come after (MS9).
- Mod scripts at level 4, in Lua, sandboxed with no file or network access (MD4).

**Gates:** M8, a full solo year played on both systems from the installers; M9, two players on one hosted world, then a dedicated server running a week.

## Running tracks

Five pieces of work run alongside the milestones, not after them.

- **Tests.** Four kinds, all in CI: unit tests in the core; fixed-seed snapshots of generation (any change shows as a diff, and is either fixed or accepted with a version bump); the data checks of M0; and sandbox scenarios replayed with no window. Render methods get reference images that a change must match.
- **Biome personality and breaking the pattern (TS6a).** It starts in M5, once a world has weather, animals and stories, and runs through M6. Each biome gets a personality (its own events, rarities and moods), geological exceptions, and rules that break the pattern now and then, so worlds do not read as the same rules repeated. It gets its own design pass with you before it is coded.
- **Art and sound.** The test drawings of M3 to M7 are replaced by the art generator and music engine in M8. The renders validated in RENDER\_INDEX are ported as each feature arrives, so the look is right from the start.
- **Mods.** Everything is data from M0, so level 1 works early. Levels 2 and 3 are opened in M8, level 4 in M9.
- **Docs.** Each milestone updates the DEV\_GUIDE and TRANSMISSION, and the code stays heavily commented (MD5).

## Your checks and what comes first

You approve each gate in the sandbox; nothing moves to the next milestone without it. M0 starts as soon as these are settled.

**Decisions needed before M0:**

- [x] The open-source licence: **MIT** (3 Dec).
- [x] The repository: **Ozellius/The-Inner-Continent**, public (3 Dec).
- [x] CI on GitHub Actions (3 Dec).

**Decisions that can wait:**

- [ ] The site order in M6.
- [ ] The proposed accessibility additions in M2: keyboard-only menu, text size, key rebinding.

**First:** M0, then step 1 of M1 (the world sheet), checked against the Atlas before anything else is written.
