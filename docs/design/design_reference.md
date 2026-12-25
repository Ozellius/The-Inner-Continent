# The Inner Continent — Design Reference

Nov 8, 2026 · @Obbert

**How this doc is organised (reorganised 21 Nov; render methods indexed 27 Nov in claude/render/RENDER\_INDEX.md: every validated map, image, gear, interface and sound method with its source file and entry functions, for code production).** Part I vision, lore and technology · Part II the world (terrain, water, climate, seasons, events, special places) · Part III time, moving and surviving (movement, climbing, camp, food, character, injuries, death) · Part IV sites and detail maps (caves, canyons, ridges, glaciers, hand-over) · Part V encounters, knowledge and other players · Part VI look and interface · Part VII planning (to-do list) · Appendix: the Atlas and prototype build log.

# Part I · Vision, lore and technology

## Vision and pillars

A lonely, map-driven exploration game played in short sessions, where a living world moves on without the player and every journey leaves a story.

- **Exploration for its own sake**: a geologically coherent world worth discovering, from ridges to flooded caves.
- **Storytelling**: the journal, the map and the traces left in the world tell what happened.
- **Survival as pressure**: needs, weather, exhaustion and death give weight to every choice.
- **Themes (adult)**: nature, loneliness, death, monstrous hallucination.
- **Inspiration**: Fallout 1 and 2 world-map travel (cross on a map, fading trail lines, sites as maps inside the map).
- **Play rhythm**: 2 to 3 sessions of 15 to 20 minutes a day; rest happens offline.

## Lore base (19 Nov)

**The user's lore (decided).**

1. A contemporary world; technology a little behind ours in some fields, ahead in others.
2. One day, huge worldwide tectonic and climatic activity brings disasters: tsunamis, tornadoes, earthquakes.
3. Satellites see major volcanic activity in the Pacific. Within a few months a whole continent rises out of the ocean.
4. A first group of international scientists lands on the new continent and disappears.
5. Rescue teams are sent, but the continent suddenly covers itself in cloud, storms and mist; the teams disappear and satellites can no longer image it. Some countries try by boat: they fail, or never hear from their teams again.
6. After years when the continent can be neither seen nor approached, the cloud cover lifts and reveals a fully formed continent, with vegetation and complex landscapes.
7. Countries, broken by the cataclysm, choose not to send scientific delegations but to look for resources.
8. Reconnaissance drones and probe satellites are disabled when they operate over the continent.
9. The first petrochemical companies land and try to settle, but everything goes wrong for those who try: strange deaths, cataclysms, equipment failures, mental illness. It is not a punishment: the land has its rules and enforces them; trying to exploit it or take things away sets off entropy (see answer 21).
10. After years, no industrial venture and no building has succeeded.
11. The only people the land seems to accept are lone scientists, poets, photographers or explorers with no commercial intent.
12. Countries decide to send lone explorers by helicopter missions that come and go once a year. How the outside world's aim changed (user, 21 Nov): first it tried to exploit the continent, failed, then turned to science, but without making it a main goal; in the end the continent became a place for a minority of people. Resources were the past motive, not the present one: the senders now expect nothing (answer 28).

**What the lore settles in the game (L1–L10 all accepted, user 19 Nov, with the changes below).**

- **L1 Pristine world, kept.** No town, road or building: none ever lasted. The only human traces are rare remains of the lost early teams and failed landings (the first scientists, rescue and boat teams, petrochemical camps), always being taken back by the land: overgrown, broken, half buried.
- **L2 Lore places** are those remains, each a small detail map: a scientists' last camp, a crashed rescue helicopter, a drowned boat on a shore, a ruined drilling site. Rare, with notes, logs and photos that tell the story piece by piece (journal).
- **L3 Salvaging** encounters take place there: gear from the lost teams, often damaged; taking it is allowed, it is not commercial.
- **L4 Mercantile** encounters are the supply link, not traders on the continent: the balloon supply drops paid with Exploration Points (they replaced the copter delivery, L8), plus a rare meeting with another lone explorer (a scientist, a poet, a photographer) who swaps a few items or knowledge. Question: are other explorers allowed, or should the player never meet anyone? Decided (user): another explorer is another player, in multiplayer. Mercantile encounters also include automated distributors and exploration computers.
- **L5 The land's acceptance.** A hidden value per character: behaviour that looks commercial or industrial (heavy harvesting beyond need, cutting many trees, hoarding resources, building) lowers it; contemplation, study, notes and photos raise it or keep it. Low acceptance brings more hostile and internal encounters, equipment failures and bad weather.
- **L6 Internal encounters** (voices, nostalgia, rig malfunction) are the land reaching into the mind and the machines; this is where the parked hallucinations belong (rendering and knowledge only).
- **L7 No eye in the sky.** Drones and satellites fail over the continent: no GPS, no outside map; the map exists only as the player explores it. The encyclopedia stays encrypted, which is why nothing is passed on after a death.
- **L8 The yearly helicopter.** It drops the explorer and comes back a year later. A game is one or several such years; a new character after a death arrives with the next flight. The copter deliveries during the year are separate, short supply drops. Decided (user): supply drops are unmanned balloon drops, subject to chance (they can drift, land off target or be lost); they replace the copter delivery. In solo mode, the yearly helicopter is the survival target: reaching it ends the game if the player wants, and it comes every 3 real-time months.
- **L9 Young land.** The continent is new, yet fully grown: fresh volcanic and tectonic ground, and species found nowhere else, which suits the invented names (descriptive name plus Latin-like name).
- **L10 Technology.** Contemporary gear with a few steps ahead (light, efficient solar panels and batteries, light ropes and fabrics) and a few behind (no reliable drones, weak satellite links), which matches the light, power and GPS rules already set. Decided (user): the self-driving mechanical rig is also a little ahead of today's technology.

**Lore questions and answers (user, 20 Nov, decided).**

1. Name of the continent: still being thought about.
2. Size: about China plus India.
3. A brand-new continent, but a geological and tectonic anomaly.
4. Why it is so green so fast: exceptional growth that could come from concentrated nutrients, rich volcanic soil, an untouched area protected from harm, quantum influences, a climatic anomaly, a mystical reason, the touch of a god, the continent's own free will. All of these can be believed and all can be false: the absence of a clear answer is the key to the mood.
5. Is the land a will, a natural process, or neither: ambiguous.
6. The game starts 10 years after the cataclysm.
7. The rest of the world: damaged, rebuilding, but working.
8. The continent behaves independently of the rest of the world. Human exchanges happen (people come and go), but no materials, no gear, nothing inanimate can be transferred.
9. News from outside: an idea to explore. It could be news that feels out of touch with what the player is living: superficial, money-driven, absurd.
10. The first scientists, rescue teams and boat crews: traces of them; sometimes survivors, or at least the impression that some are alive, never certain. Remains of labs, materials, camps, altars and crafted temples can be found.
11. Failed industrial sites exist, and are very rare, like all lore places.
12. Survivors of the industrial era: possible, but never certain (a mad explorer who believes he is one, or hallucinations).
13. Who sends explorers: any kind of non-commercial structure, not necessarily virtuous.
14. Who explorers are: all kinds of people, including banished prisoners, zealots, lost boat crews, grieving people, anyone looking for personal answers.
15. Backgrounds: the land treats them all the same.
16. At the yearly helicopter (game mechanic): the explorer can go back or stay; a game data overview is shown in either case.
17. Voices and internal encounters: ambiguous.
18. Places where the land feels strongest: possible, but it is not necessarily the land; they may be over-symbolised by people. No long-term real goal, but no harm if the player believes there is one.
19. Animals and plants: simply animals and plants.
20. No final answer. The game is about introspection, contrast, letting things go, making space through real-life events, thinking about our ability to think, finding truth and purpose, enjoying time, balance.

**Answer 8, direction set (user, 20 Nov):** out only. Nothing inanimate can leave the continent (samples, minerals, gear, finds); only people and knowledge go home. Things can still come in: starting gear, the rig, balloon drops, and the early teams' equipment whose remains are found.

**Lore questions and answers, second set (user, 21 Nov, decided).**

21. Taking something out: no real punishment. The land only has its rules and enforces them. Taking something away means objects stop working, accidents happen, people fall ill: not a punishment, just entropy set off.
22. Photos and recordings leaving: not relevant.
23. Writing counts as knowledge, but in the end this is not relevant.
24. Other people: mostly traces; rarely people, and you never know whether they were real or imagined.
25. Staying at the helicopter is only a new game+ mechanic, with no lore consequence (the player's action is lore in itself).
26. Altars and crafted temples: a bit of everything, different beliefs, built out of despair or by choice; some that look like altars may be natural. They must be fairly rare, and real ones are only human-made (built after the emergence).
27. Lore places dangerous because of people: no, the land would not allow it. No harm between humans.
28. What the senders expect: nothing. Minimum contact with the outside, and only outward. News in the drops is very short and simplified.
29. Tension between senders and the land: none; only the player decides what to do. This keeps exploration for its own sake, with contemplation of nature still at the core.
30. The outside world can change over a long game, but the news must reflect the player's disconnection and loneliness, and the dissonance between society and nature.
31. Going home is not part of the gameplay. Each new game is a new character.
32. Oddities: anything goes, unsettling and wondrous are both good, and humour of course.
33. The game never lies.
34. Two players see the same thing at the same place; experience makes each one's view different.
35. No time drift.
36. Reference mood: mostly wilderness books and films, a bit of Death Stranding and a bit of Stalker for the mystical mood. It is a nature game first and a mystical one second; the mystical must not be central.
37. Music is a whole subject in itself, and will mostly depend on what can be generated.
38. Themes: loss, grief, life direction, connection to others, the ability to enjoy nature, humility before the world around you, faith. But the goal is mainly recreational: enjoying cartography, landscape, exploration and technical progress. All these can lead the player to introspection.
39. Stopping play: camp rest and exhaustion encourage or force about a third of the time away (2 h every 4 h, 1 h every 2 h, 20 min every 40 min, etc.).
40. Rewards exist only to make things readable; the real point of playing is beautiful and useless things.

**No guns and no explosives (user, decided 25 Nov).** There are no weapons or tools based on explosives or gunpowder on the continent. Every military team that landed vanished, and neither their weapons nor their ammunition were ever found. The logistics teams who run the yearly flights and the balloon drops became superstitious and forbid this kind of gear, so as not to bring bad luck on an operation. In game: no firearm, explosive or gunpowder item exists, none can be found, ordered by drop or crafted; hunting stays with bow, spear, snare, line and traps (item database); lore places may hint at the vanished military teams but never hold their weapons.

## Architecture and security

The simulation owns all truth; the client only sends intentions and shows what the player knows. This holds in single-player too, so multiplayer later means moving the simulation to a server, not rewriting the game.

- **Stack (decided 28 Nov, TS1-TS8: Rust core, TypeScript and WebGL2 client in Electron)**: core simulation in Rust, compiled to WebAssembly (client) and native (server); TypeScript client with WebGL rendering (PixiJS or similar); desktop packaging with Electron (Tauri and Godot were tried and set aside).
- **Two databases**: *world truth* (terrain, weather, objects, remains) and *player knowledge* (what was seen, when, notes, drawings). The map renders from knowledge only.
- **Nothing leaks**: the client never receives unseen terrain, unsurveyed cave walls, concealed leads or remains. Movement optimization and forecasts use only player knowledge or blurred likelihoods.
- **Determinism**: seeded PRNG everywhere; local seeds derived from world seed + coordinates; generator version stored in saves.
- **Saves**: seed + generator version + global pass + player changes; each save written atomically; save lists as decided in Saving (25 Nov: autosaves and player saves). Permadeath is a world option, on by default (Saving, 25 Nov).
- **Data registries**: terrain, rock types, items, shelters, recipes, skills, knowledge, traits, backgrounds as JSON with stable explicit IDs and schema validation at load. Adding entries never breaks saves.
- **One rules engine**: every modifier combines in one place, and every result can be explained (the hover breakdown).
- **Clock safety**: the game keeps its own last-seen real time and refuses backward jumps; a server owns time once there is one.
- **Hallucinations** (when designed) act on rendering and player knowledge only, never on world truth.

**Tech stack (user, decided 28 Nov: option A, with the map test first; reopened the same day to try Godot; closed 28 Nov after the Electron test: option A with Electron as the shell, Tauri and Godot set aside).** Needs taken from decided rules: Windows and Linux (PC first), open source, moddable with sandboxed scripts (MD4, MD8), solo fully offline, host-and-play and a dedicated server with no window (MS1), the server owns the truth (MS6), a seeded world (same seed, same world), a topo map with 2D and 3D overlays, a slow game heavy on screens and text (Book, Bags, Stats, journal). The prototypes and every validated render method are JavaScript (RENDER\_INDEX). Versions checked 28 Nov.

- **TS1 Common to every option.** One simulation core, separate from drawing. Solo runs the same core as a local server inside the game, so solo, host-and-play and dedicated server share one code path. World generation is ported once from the JS prototypes and checked against their outputs with fixed seeds (same seed, same picture). Game data (Item DB, Text Library, Fauna and Flora DB, triggers) ships as CSV and JSON exported from the Sheets, which modders edit the same way. Mod scripts run in a sandbox with no file or network access and with time and memory limits.
- **TS2 Option A: Rust core, web client in a desktop shell.** Core in Rust (simulation, generation, server; the dedicated server is this core alone). Client in TypeScript with WebGL: PixiJS for the 2D map and screens, three.js for the 3D overlays. Packaged with Tauri 2 (now 2.12), or with Electron if Linux web drawing proves too slow in Tauri's system web view. Scripts: Lua, sandboxed in the core. For: the JS render methods and the interface mockup carry over almost as they are; screens and text are easy in HTML and CSS; a small server; a light install. Against: two languages; Tauri uses the system web view, which draws WebGL more slowly on some Linux setups (the Electron fallback costs a bigger install).
- **TS3 Option B: Godot 4 with a Rust core.** Godot (MIT licence; 4.6 stable, 4.8 in beta) for drawing, interface, sound, export to Windows and Linux and a built-in headless server mode; the core in Rust through its extension system (godot-rust), or in C#. Scripts: Lua through an extension, because Godot's own scripts are not sandboxed. For: a full editor, mature 2D and 3D, sound and export handled. Against: every render method and the interface must be rewritten in Godot's own drawing; a second rule system (Godot scenes) beside the core.
- **TS4 Option C: all Rust with Bevy.** Bevy (MIT or Apache; 0.20 released Oct 2026) for everything: one language, the headless server comes naturally. For: one language end to end, fast. Against: Bevy is still before 1.0 and breaks its API every few months; its interface tools are the weakest of the three, and this game is mostly screens; every render method must be rewritten.
- **TS5 Recommendation.** Option A. It keeps the validated render work, suits a slow game of maps, screens and text, and gives the smallest dedicated server. Option B is the fallback if a full editor matters more than reusing the prototypes. Decided (user, 28 Nov): option A. Claude writes all the code (interface, text, mechanics), so the cost of building screens by hand is not the user's; GitHub will host the source and the docs. Single-language builds (all Rust, C++, all TypeScript) were looked at and set aside: screens and text are the bulk of the game, the validated prototypes are JavaScript, and the core must not break (Rust).
- **TS6 First code step after the choice.** Port world generation to the core and pass the fixed-seed checks against the Atlas; then the build order as decided (base engine, menu, sandbox, tutorial, solo, multiplayer).
- **TS6a Biome personality and breaking the pattern (user, noted 3 Dec).** Real development must plan a section on each biome's personality, geological exceptions, and "breaking the pattern", so that worlds do not read as the same rules repeated.
- **TS7 How the map is shown with option A (answers the user's worry, 28 Nov).** The map is never drawn live as SVG or as one huge picture. The core bakes it, at world generation and as areas get detailed, into small square image tiles at several zoom levels, the way web map sites work (a 100 km world at 5 m per pixel is about 8,000 tiles of 256 px, roughly 250 MB, kept in the world folder on disk). The client shows only the tiles in view (a few dozen), as GPU textures in WebGL, so panning and zooming stay smooth whatever the world size. Only what changes is drawn live on top: the player, the tide line, weather, fog of the unknown, markers, the grid. The 3D overlay is a terrain mesh built from the height data in chunks, finer near the view and coarser far away (three.js). Tiles are re-baked only where the world changes (a flood, a dam, the season's colour, by area and in the background).
  - **Tile storage (user, 21 Dec, TRANSMISSION 462).** Tiles are drawn at 1 m per pixel on demand, shown at once, and cached in the world folder as lossless WebP (libwebp) for the whole game, with no size limit; whole worlds are not drawn in advance (3.7 GB a 100 km mountain world). The big paper map shows the whole world at 20 m detail, drawn directly at that scale (5000 px a side for 100 km); its symbols are simplified like a 1:100,000 hiking map (user, 21 Dec, TRANSMISSION 464). Proposed (TRANSMISSION 465): contours every 50 m with an index line every 250 m (10 m and 50 m on the fine low ground); no single trees, shrubs, tussocks, termite mounds or stones; scree, gravel, moraine, marsh and swamp marks thinned to a third to a half; cliffs as a light rock tint with a third of their edge lines, lighter; seasonal lake and wet flat lines every 80 m; falls as one short stroke.
- **TS8 Check before building on it.** A small map test is the first deliverable after the choice: a full-size world baked into tiles, then pan, zoom and the 3D overlay measured on a mid-range PC, on Windows and Linux, in Tauri and in Electron. Target: smooth (about 60 frames a second) panning and zoom, tiles appearing in under a tenth of a second. If Tauri fails on Linux, Electron is used; if both fail, option B is reopened before any other code is written.

&#91;embedded content: architecture · truth stays in the simulation\]

The client sends intentions and receives only the player's knowledge; world truth never leaves the simulation.

### Performance and optimisation (decided, numbers to tune)

The prototypes so far are single-page JavaScript drawing pixel by pixel on the processor. They validate the algorithms and rules and give baseline timings (a terrain sheet about 0.75 s, a camp zone about 1.2 s with drawing, a cave under 0.5 s). The engine is where performance is built.

**Decisions.** Phones are supported at launch, with quality presets. Rendering uses **WebGL2**, behind a thin drawing layer so a move to WebGPU stays possible later.

**Procedural or stored: generate, cache, drop, store only changes.**

| Kind | Examples | Handling |
| --- | --- | --- |
| Rebuilt from the seed, never saved | relief, rock, water, biomes, plant placement, cave layouts, 0.5 m camp detail, textures, special-place locations, event timing | rebuilt on demand, kept while near, then dropped |
| Stored as changes only | camps, cut wood, used paths, cairns, picked resources, deadwood stocks, event records (ID, magnitude, time; the shape is rebuilt), remains | small binary records, compressed |
| Player knowledge | what was seen and when, notes, photos, journal | the largest dataset, compressed |
| Derived, disposable | rendered tiles, wind-shelter maps, flow fields, distance maps | kept while used, rebuilt when needed |

**Archiving.** The world is cut into 1 km tiles with several detail levels: the current tile and its 8 neighbours at full detail, a coarser ring around them, nothing beyond. Seen areas are one bit per cell per tile (about 1 KB compressed at 4 m cells), so a fully explored world is about 10–20 MB and a normal save a few MB. "Last seen" states are stored only where they differ from the generated state. Saves use a compact binary format compressed with zstd, in IndexedDB in the browser or a file on desktop. Detail zones are dropped when left.

**Processor or graphics card.**

- Processor, in background threads: simulation, terrain and water generation, pathfinding, rules, line of sight.
- Graphics card, in shaders: everything per pixel (hillshade, colours, textures, contour lines, water), weather, light and shadows, the fog-of-war mask, particles. Each tile's data is uploaded once as compact textures (16-bit height, 8-bit ground type).

**Client and server (once there is a server).** The server is the authority: world time, weather truth, events, other players, remains, validation of moves, visibility. The client draws, handles input, interface and sound, predicts its own movement, and assembles observation text from received knowledge.

**Open: public and secret seeds.** Letting the client generate natural terrain from a public seed would save almost all traffic, while a secret seed kept on the server would hold hidden content (cave interiors, special places, found objects, event details). To be decided after measuring the initial loading time and bandwidth of both approaches. Meanwhile, hidden content is kept separable in the data so either choice stays open.

**Platform, distribution and multiplayer (user, 23 Nov).**

- **Platforms:** Windows and Linux.
- **Distribution:** open source, downloadable from GitHub (or similar), moddable and modifiable at will.
- **Solo** works fully offline.
- **Multiplayer** is built into the game: one player's computer runs the server and others join with an IP and a code (the Unturned or Project Zomboid model, a listen server).
- **Code the user can review:** Python; C and C++ read and understood; basic understanding of others.
- **Core identity:** moving on a hiking-style topographic map. It stays a map. The global map can be pre-generated for faster play and loading, even if that means a long wait at the start. Weather, shadows, smoke and other effects can be dynamic 2D or 3D layers over the map, following what the prototypes already do.

**Hosting and build order (user, 23 Nov).** The host opens a port on their router: no central server on the developer's side, so the game stays available to everyone. Coding order: base engine, menu, sandbox, tutorial, solo, then multiplayer.

**Modding (user, decided 24 Nov).** Every tweakable, configurable and customisable element, and every generator, is moddable where possible: data, pictures, music and the rest. The final README has a modding section that is clearly explained for beginners up to advanced users. The middle ground between easy drop-in files (low diversity) and full generators (hard to mod) is to be found. The code is heavily commented and documented.

**Modding: the middle ground, decided 24 Nov.** Five levels, each one easy on its own, so a beginner starts at level 1 and nothing forces anyone to go further.

- **MD1 Level 1, numbers and lists (data files).** Every rule value and every list lives in readable text files (one file per subject: items, species, biomes, skills, traits, situations, reflex timings, music palettes, look colours and motifs, game stats). A mod copies a file, changes values or adds rows. Stable ids, a schema check at load and a clear error message with the file and the line.
- **MD2 Level 2, drop-in files (overrides).** Any final picture or sound can be replaced by putting a file with the same id in the mod's folder (SVG or PNG for pictures, OGG or WAV for sounds and tracks). Good for one species, one item, one place theme. Low diversity by nature, so it is the exception, not the rule.
- **MD3 Level 3, recipes and part kits (the middle ground).** The generators do not draw from code alone: they assemble *parts* following *recipes*. A tree is a recipe (trunk kind, crown kind, leaf shape, flower, fruit, seasons) built from kits of small SVG parts with anchor points; an animal is a body plan plus a kit (heads, ears, horns, tails, markings); an item is a base shape plus its paint zone; a music palette is a recipe (mode, tempo, instruments, motif rules) using instrument patches or short samples. A modder adds a part (a new crown shape, a new horn), a recipe (a new body plan, a new biome palette) or new parameter ranges, and the generator mixes them with everything else: diversity stays high, and no programming is needed, only small SVG files and text.
- **MD4 Level 4, scripts.** Small scripts for new behaviour (a new event card, a new reflex check, a new generator step), in a sandboxed scripting language chosen with the tech stack; they can only use the game's published functions (no file or network access).
- **MD5 Level 5, the source.** The game is open source: anyone can fork and change anything; the code is heavily commented and documented (decided).
- **MD6 Mod packaging.** One folder per mod: a manifest (name, version, game version, author, dependencies, load order) and the folders data, art, parts, audio, recipes, scripts. Mods load in order; conflicts are listed in the mod panel. The world code (GM3) includes the list of mods, so the same code rebuilds the same world.
- **MD7 Tools.** An in-game mod panel (enable, disable, order, errors); in the sandbox (GM6), a preview that renders contact sheets of what a mod's parts and recipes produce (the art generator's review sheets) and plays a mod's music palette; an export of the base game's data and parts as a starting template; hot reload in the sandbox.
- **MD8 Multiplayer.** The host's mod list is shown when joining. Data, parts, pictures and sounds can be sent by the host; scripts are never run without the player's explicit consent. Mods that change rules are marked on the server list.
- **MD9 The README modding guide.** Beginner (change a number, add a colour), intermediate (replace a picture, add a species with existing parts), advanced (new parts and recipes, a music palette), expert (scripts, building from source); each step with a worked example and a ready-made sample mod.

**Network.** Ongoing traffic is tiny (about one message every 1–5 s per player, under 1 KB/s). Risks and answers: joining (never send what can be generated); returning after time offline (send only knowledge changes since the last version, compressed); crowds (each player receives only what they can see); weather (send the pattern's settings and time, never frames).

**Phone and PC presets.** The simulation and rules are identical everywhere; only rendering and memory change.

| Setting | Phone | PC |
| --- | --- | --- |
| Pixel density | up to 1.5× | 2× |
| Ground detail and particles | reduced | full |
| Shadows | recomputed when the sun or scene changes | dynamic |
| Animation | 30 fps, only where something moves | 60 fps |
| Tile memory | about 200 MB | about 1 GB |
| Generation threads | 1–2 | 4–8 |

The preset is chosen by a short benchmark at first launch, can be changed by hand, and steps down on its own if frames get too slow. Hover becomes a long press on touch screens.

**Global rules.**

- Draw only when something changes; animated things (weather, fire, water) live on their own layer.
- Simulate from event to event, not frame by frame: needs, recovery and nature time are computed by formula between moments that matter, so an absent character costs almost nothing.
- Generate lazily, tile by tile with a margin; detail zones only when entered.
- Spatial indexes and distance maps instead of searches over every item.
- Compact data (16-bit heights, 8-bit types, one array per field).
- Deterministic maths: the simulation uses its own versions of functions like sine and exponential, so browser, desktop and server always get identical worlds and events.
- Budgets checked by automated tests: 16 ms per frame on PC and 33 ms on phone; a tile generated in under 200 ms on a phone, in the background; a detail zone in under 300 ms.

# Part II · The world

## World and scales

A finite, fully procedural world of 100 × 100 km, viewed in 2D from above, at a 1:25 000 hiking-map look.

| Layer | Size | Count / resolution | Role |
| --- | --- | --- | --- |
| Region | 10 km | 10 × 10 | Climate, weather systems, large identity |
| Tile | 1 km | 100 × 100 | Reveal unit, fog of war, render cache, save unit |
| Cell | 20 m | 50 × 50 per tile | Movement cost, encounters, features |
| Global pass | 100 m | 1000 × 1000 | Erosion, drainage, climate; computed once and stored |
| Detail site | 50 m chunks | 1 m cells, sparse | Caves, canyons, wells, cliffs, boulder chaos |

- Terrain is one continuous simulation; tiles are windows cut from it, so there are no seams.
- Local 20 m detail is generated on demand from the stored global pass (river entry/exit points, border elevations), deterministic and cached.
- Detail sites store only space you can move in; each cell holds clearance (height, width), passage shape, floor, water, level, and vertical links. Several levels can stack.
- Sites work like Fallout cities: a marker on the world map opens its own detail map (maps inside maps). Sites can link to each other (two entrances of one cave, in two valleys). Canyons and caves are never joined (PL5).

## Terrain generation

Every landform has a geological cause: generation starts from geology, simulates the land, and derives terrain types last. Nothing is placed for decoration.

**Oddities over averages** (user, 12 Dec, TRANSMISSION 335): balanced values must never cancel special setups. Some worlds hold extreme setups, special places and oddities (very wide rivers, dense island series, rare landforms). The only rule: no broken singularities, no unnatural looks.

Pipeline:

1. **Structure**: uplift zones, faults (rifts, escarpments, straight valleys), folds, granite intrusions, volcanic fields when present.
2. **Lithology**: layered rocks, folded and tilted; erosion exposes different layers, giving a real geological map.
3. **River erosion by rock hardness**: hard rocks stay as ridges and cliffs, soft rocks become valleys.
4. **Past glaciation** where altitude and climate allow: U-valleys, cirques, arêtes, horns, hanging valleys, moraines, tarns, polished rock, old glacial plateaus with erratics.
5. **Hydrology**: depression filling (lakes), flow accumulation (rivers), incision (canyons), karst (sinkholes, dry valleys, resurgences).
6. **Slope processes**: scree cones, boulder fields from crumbling faces, block fields on cold plateaus, couloirs along fractures and avalanche tracks.
7. **Climate**: one setting per world (latitude band, prevailing wind, continentality); local variation only from physics (altitude, slope aspect, rain shadow, water, cold pooling).
8. **Ground and cover**: soil from rock + climate; biome from temperature × precipitation, adjusted by soil, slope, drainage; smooth ecotones.
9. **Landform tagging**: plain, valley, ridge, cliff, canyon, plateau, col, cirque, couloir, gorge, doline, tor, moraine.
10. **Point features**: springs, caves, fords, passes, campsites, arches, waterfalls, erratics, hot springs, viewpoints.
11. **Cave networks** (see Detail sites).

| Rock | Typical landscape | Caves | Surface water |
| --- | --- | --- | --- |
| Granite / crystalline | domes, tors, granite chaos, big boulder fields | extremely rare | abundant |
| Limestone | plateaus, gorges, dolines, cliffs, dry valleys | common, large networks | scarce |
| Sandstone | arches, mesas, overhangs | shallow shelters | moderate |
| Shale / marl | rolling hills, badlands, landslides | none | moderate |
| Basalt / volcanic | plateaus, columns, lava tubes | lava tubes | variable, hot springs |
| Glacial deposits | moraines, lakes, erratics | none | lakes, marsh |

**Caves, for the later cave work (user note, 14 Dec, TRANSMISSION 381).** Caves exist mostly in limestone, but also in sandstone (rare), schist (rarer) and granite (rarest); their shape follows their rock. A cave can have fossil (dry) zones and active (water) zones, sometimes only one of the two, chosen from the place's geology and climate. A cave floods in three ways: a river flowing in at one of its entrances, its inner river rising, or the cave's area flooding on the map; the last is the only way a dry (fossil) cave floods.

- Each world gets its own geological and climate setting from the seed; not every biome fits in one world.
- Large forms come from the 100 m global pass; narrow ones (couloirs, gullies, boulder fields) from the 20 m local pass, guided by global data.
- **Cell layers** (not one enum): elevation, slope/aspect, rock, ground, cover, water, landform, flags. Each ID points to a registry entry with movement cost, risk, visibility, encounters, camp suitability, map symbol.
- **Linear features** (rivers, cliff edges, shorelines) also exist as vectors for clean rendering and seamless tile crossings.
- **Invariant tests**: rivers flow downhill, lakes are flat, no seams, every tile reachable, same seed gives identical output. Added (4 Dec, built in M1 step 2b): rivers never cross (water joins or stays apart), and every point of every river line lies on a water cell, across tile edges too.

### Terrain build, November revision

Relief is built valley-first, then shaped by simulated erosion, so water finds real valleys instead of running down smooth slopes. Validated on the Terrain Renders (archived Claude artifact) sheets.

1. **Design the big forms.** Main valleys, troughs and floodplains are laid down first as axes with a cross-profile (U for glaciers, flat floor for floodplains). Peaks, ridges and plateaus fill the space between them.
2. **Erode.** Implicit stream-power erosion plus hillslope diffusion, 8 to 14 passes. Valleys gather into tree-like networks and spurs remain between gullies. A river entering from off the map does not carve; only local rain does.
3. **Breach hollows.** A hollow deeper than a set depth gets an outlet cut through its rim, widened into a valley. Shallower hollows stay and become lakes.
4. **Hard rock layers.** Resistant strata outcrop along one slightly tilted elevation, so their cliff bands run continuously along slopes.
5. **Carve designed lakes.** Tarns and lakes are basins below their lowest rim point, with gentle banks; they always spill at that point.
6. **Thresholds from the map itself.** Rock, snow, tree line, glaciers and peaks use each map's own height and slope distribution, never fixed numbers.

- **Relief budget:** relief must fit the ground. A 1.7 km alpine sheet carries about 1,800 m, with walls near 45 to 55 degrees and cliffs only at rock bands.
- **Alpine diversity:** live ice caps on high plateaus, old ice-free plateaus with frost-shattered stones, horns between three cirques, hanging cirques with tarns above deep troughs.
- **Dry country:** closed hollows become playas or salt pans where washes end. Active dune fields carry no surface channels.

## Water

All water on a map is one routed system: every drop flows over the terrain to a real end, and nothing stops mid-slope. Channels, lakes, waterfalls and bars are all derived from that routing.

**Where water may end:** the map edge, the sea, a closed basin in dry country (salt pan, playa), a karst swallow hole, or a lake that always carries on through its outflow. Water that would end on a glacier or soak into a dune field is not drawn; it reappears downstream.

**Rivers from off the map:** big rivers enter at the map edge with their whole upstream drainage area, as on any real sheet.

**Flow only grows downstream (user, 4 Dec).** Along every stream and at every junction the flow never drops: no water is lost to the bed on the way, and a stream that runs all year never turns into a seasonal brook or dry wash further down. Only headwaters can be intermittent, until they gather enough water to run all year (more is needed in dry country and on limestone). Checked by a test on every generated world.

| Class | French term | Channel width | Drawn as |
| --- | --- | --- | --- |
| Seasonal brook | ruisseau temporaire | any, dry part of the year | thin dashed |
| Dry wash | oued, arroyo | 6 m and more, flows after storms | wider dashed |
| Brook | ruisseau | under 6 m | thin solid line |
| River | rivière | 6 to 35 m | solid line |
| Minor river | fleuve mineur | 35 to 120 m | double line, water fill |
| Major river | grand fleuve | over 120 m | double line, water fill |
| Estuary | estuaire | widens towards the sea | funnel of sea water with mudflats and salt marsh |

Width comes from discharge (width grows with the square root of drainage area times runoff). Runoff depends on climate, so the same area makes a brook in the desert and a river in the jungle.

- **Lakes:** a lake is a filled hollow; streams stop at its shore and its outflow leaves from the spill point. Karst plateaus have no surface lakes.
- **Natural shapes:** wandering mixes a drifting main bend length (about 11 channel widths), a short secondary wave and irregular wobble. Each bank limits the swing towards it, so streams stay straight in V valleys and meander on open floodplains. Junctions share the exact same point.
- **Side channels:** big rivers split around islands and rejoin, never on a bank where a tributary comes in.
- **Old meanders:** rare. Earlier positions of a bend stay inside it as scars curving the same way, sometimes holding a pond. Up to two whole loops lie cut off in the floodplain, silting into one to three ponds.
- **Point bars:** crescent sand or gravel deposits on the inside of strong bends, thickest at the apex.

| Waterfall type | Forms where | Below it |
| --- | --- | --- |
| Free fall | water drops off a hard ledge | plunge pool |
| Tiered | several ledges, layered rock, or very tall walls | plunge pool |
| Cascade | steep run over broken rock | no pool |
| Dry fall | seasonal stream over a ledge | rock pool that fills after rain and dries out |

A fall is measured only over near-vertical steps (steeper than about 58 degrees); a merely steep slope is a torrent. Heights are labelled. Hanging valleys over glacial troughs give the tallest falls, 600 to 800 m, as in Norway.

**No falls from nowhere (user noted, 15 Dec, TRANSMISSION 398; Proposed).** A fall sits on a stream line (within 30 m) with at least 120 m of stream above it; a fall with a seasonal stretch within 300 m above it, or a seasonal lip, is a dry fall.

**Built (M1 2c, waterfalls, 7 Dec, TRANSMISSION 285; built for review).** Falls come from two sources. (1) **Falls over cliffs already there** (canyon rims, mesa caps, sea cliffs): the Atlas method (~642) on the streams routed at 20 m: a run of steps steeper than 1.6 (58 degrees), carried on over steps steeper than 1.2, a gentle step between two such steps starting a new tier, from 12 m of drop; typed as the Atlas does (dry fall on a seasonal stream, tiered with several tiers or over 250 m, free fall where a step passes 2.6, cascade otherwise; a tall run not near-vertical overall is drawn but not labelled). The 100 m trunks are left out: their profile holds no ledge. (2) **Knickpoints (user, 7 Dec: knickpoints and hanging lips).** The 20 m valley floors are graded, so ledges are built: on a stream running all year, a stretch steeper than 0.45 over hard rock (crystalline, limestone, volcanic; about 4 in 10 such stretches, and about 1 in 8 on soft rock past 50 m of drop), or steeper than 0.15 where a stream comes from outside a trough of the last cold age down its wall (a hanging valley, always), from 25 m of drop and 0.03 km² of catchment, gathers its drop into ledges. Proposed: one stretch spans at most 120 m, ledges keep at least 400 m apart along a stream; layered rock (limestone, soft beds, volcanic flows) gives up to 3 tiers, crystalline 1 (2 past 160 m); a gentle bench (3%) between tiers. The bed is only lowered: below the lip the stream runs in a short gorge worn back by the fall, floor about 20 m wide, walls of about 70 degrees drawn as cliffs. **Drawing (Atlas):** bars across the stream at the lip (two for a free fall, one per tier), a plunge pool below a fall that does not end in water (a dashed rock pool below a dry fall), the height in metres beside it (blue, brown for a dry fall); a label gives way to a taller fall's label close by. The height label shows only on hover (user, 7 Dec); cascades stay as rare as the Atlas detection makes them for now (user, 7 Dec). Falls are kept at least 150 m apart, the built ledges first.

**Stream heads in wet country (user, 7 Dec: too many streams in wet temperate country, flow over number; Proposed, TRANSMISSION 285).** The rain factor of the 20 m stream heads (Atlas: rain / 1500 mm, up to 1.5) stops growing at 0.55 (about 800 mm): more rain no longer starts more streams (forest and deep soil take it in), the streams carry it and are wider. About half as many stream lines in wet country; dry country unchanged. **Seasonal headwaters (user, 7 Dec: water is found to drink and crossed on the move, so too many streams break both; short branches become intermittent).** A stream runs all year only from 0.3 km² of catchment (Proposed value), on top of the water it needs; the short headwater branches above are seasonal brooks even in wet country (drawn as seasonal streams), which keeps the rule that flow only grows downstream. Ledges (knickpoints) are built on streams running all year only. Drawing: seasonal brooks keep their thin dashes everywhere (user, 7 Dec: a stronger drawing in wet country was tried and reverted).

**Floods change the map:** agreed. Seasonal floods can cut through a meander neck (a new oxbow), make a channel jump to a new course (the old one becomes a scar), and move bars and side channels. The engine already keeps the terrain, the routed water and every bend's geometry, so a flood is a local rebuild of the water layer. Frequency, warning signs and danger to the player: decided in RC5 (20 Nov).

## Sand

Dunes are a sand height field shaped by one wind and the local sand supply, so their type follows from geology instead of being placed by hand.

| Sand supply and wind | Dune form | Typical height | Migration |
| --- | --- | --- | --- |
| Thick sand, one wind | Transverse ridges across the wind | 15 to 25 m | a few metres a year |
| Less sand, one wind | Linked crescents (barchanoid ridges) | 8 to 15 m | 5 to 10 m a year |
| Thin sand on gravel, one wind | Lone barchans, horns downwind | 3 to 10 m | 20 to 30 m a year |
| Two winds | Linear ridges along the mean wind | long, 20 to 50 m | slow; needs its own desert |
| Winds from many sides | Star dunes | up to 100 m and more | almost none; needs its own desert |
| Sand with vegetation (coast, old inland drift sand) | Parabolic, nose downwind, arms trailing upwind | 5 to 15 m | slow, stops once overgrown |

Every dune has a gentle windward slope and a steep slip face (about 32 degrees, the angle where loose sand stops). Contours are drawn through dunes like any other ground.

**Dune climate, wind strength and fixed dunes (user, 20 Dec: option B plus a wind variable, fixed dunes kept in today's dry belt; values Proposed).** The dune fields read rain and rock only, so the dry lee of the ranges on cold and temperate worlds carried 50 to 107 m dunes at −4 to 8 °C, in hill country, and sharp dunes stood under grass where the rain was between the sand limit (about 150 mm) and the dune limit (260 mm). Now:
- **Warmth and broad ground** scale the sand fields and the dune heights: full warmth from about 15 °C, half at 8 °C, none at 0 °C; full on ground with under 150 m of height range within 3 km, none over 450 m. A rare cold field stays as an oddity (a slow noise picks about one place in 25, at half strength). Dunes stay within the old dry belt (rain under 260 mm).
- **Wind strength:** a slow regional field (about 25 km), stronger over open flat ground, weaker in a basin lying below its surroundings (within about 5 km).
- **Mobility** = wind strength × dryness (rain against a desert limit of about 10 mm per °C + 70 mm; plants hold the sand where the year is wet for its warmth) × frost (colder holds more). Active dunes (high mobility) are bare sand with slip faces, and lone barchans walk only there and only in warm country (a cool desert's thin sand lies as sheets, not as crescents on a plain). Half-active dunes are bare on their upper parts with plants in the hollows. Fixed dunes (low mobility) are held by the country's own plants all over, stand about a third lower, and have no slip face. A dune held by plants keeps the country's ground even in very dry country.
- **Sand ground in cold deserts:** the rain under which open ground is sand falls with the desert limit below 8 °C (to 30% at −4 °C and colder), so a cold desert is stony ground, tundra or steppe more than sand.
Not built: parabolic shapes for fixed dunes in one wind (they keep the shape of their type, lower).

**Moving dunes:** the dune field is computed for any year, so the world can be advanced in time. Small dunes outrun big ones and change shape as they go. Consequences for play: paths and tracks over dunes are wiped, the player's dune map goes stale (dated by survey year), and things left in the sand (remains, caches, old camps) get buried or uncovered. A sandstorm can move a season's worth of sand at once.

**Where wide beaches belong:** a low, gently sloping shore with plenty of sand (a river delta or old glacial deposits) and strong onshore wind. That gives the full sequence: shoreface bars, a wide beach, the wrack line, a foredune held by marram grass, wandering parabolic dunes with wet slacks, old grey dunes, then pines, and often a lagoon behind the barrier open through one inlet. Rocky, steep or sand-starved coasts get cliffs, coves and narrow pocket beaches instead.

**Sandy plains:** sheets of wind-blown sand left by cold ages. They are nearly flat, rain sinks in so streams are few, soil is poor (heath, pine), and old inland dunes lie stabilised under forest. Patches where vegetation was lost turn back into moving drift sand. Rain-fed pools sit on hard layers and have no outflow.

**How sand plays:** loose sand is slow and tiring to cross, especially uphill on a windward slope or down a slip face. Tracks show clearly until the next wind, which helps hunting and makes the player easy to follow. Sandy ground drains fast: dry footing, poor grazing, easy digging for shelter or a cache, little standing water.

## Life on sand and shore (early zone notes; the species are now in the Fauna and Flora DB, biomes 7, 14, 15)

Proposal: life gathers where water is, and changes with tide, season and time of day. Each zone gives the player something and costs something. All of it is open for discussion.

| Zone | What lives there | What the player can get | Risk or cost | Season and time |
| --- | --- | --- | --- | --- |
| Desert dry washes | Acacia-type shrubs, grasses after rain, lizards, beetles, small rodents, foxes | Firewood, shade, shallow water dug from the wash bed after rain | Flash floods in the wash itself | Green for weeks after a storm; animals active at dawn and dusk |
| Desert open sand and gravel | Nebkha shrubs, crusts of algae and lichen, gazelle-type grazers far apart | Little; tracks to follow | Heat, glare, strong drift in featureless dunes, a stale dune map | Night travel is cooler; crust breaks under feet and stays scarred |
| Playa and salt pan | Almost nothing; brine shrimp after rare floods; birds then | Salt; a short burst of birds and eggs after a flood | No drinkable water, mirages, soft mud after rain | Wet only after rare storms |
| Wide beach and wrack line | Sand hoppers, crabs, shorebirds, washed-up fish and seaweed | Driftwood (fuel, shelter), seaweed, shellfish at low tide, bird eggs in season | Tides cut off routes; storm surges | Low tide twice a day; nesting in spring |
| Foredune and grey dunes | Marram grass, rabbits, ground-nesting birds, snakes, orchids in slacks | Rabbits, nesting birds, shelter from the wind behind the foredune | Loose sand, slow walking | Spring flowers in slacks; slacks dry out in summer |
| Dune slacks and pools | Reeds, toads, dragonflies, wading birds | The only fresh water near the coast | Brackish in dry years | Full in winter and spring, low in late summer |
| Lagoon and mudflat | Cockles, worms, eels, flatfish, large flocks of waders | Shellfish, fish, birds | Soft mud, the tide in the inlet | Rich all year; huge flocks in autumn and winter |
| Sand heath and pools | Heather, pine, birch at pools, lizards, nightjars, insects | Berries, resin and pine wood, fresh water in pools | Poor grazing (no wildfires: lightning starts none, decided) | Heather flowers late summer; pools shrink in summer |

These can feed the existing systems: forage markers, hunting zones with stocks and seasons, and shelter. Tide times would need a tide clock tied to the world clock.

**Tide clock (decided 27 Nov).** Builds on the world clock (R = 4), the moon (NL4: 29.5 game days, the UI shows phase, rise and set and the tides), shore gathering at low tide (FD1, IX3, FO 20), the shore zones of the species DB, the Atlas estuary rule (tide floods low ground in the funnel), the storm table (onshore storm at high tide), river crossings (RC) and swimming. Prefix TD. Every term with its game effect.

- **TD1 Rhythm.** Two high and two low waters a game day: one tide cycle is 12 h 25 min of game time (about 3 h 6 min real), so each low water comes about 50 game minutes later than the day before, in step with the moonrise (NL4). Computed from the clock (a sum of two waves), nothing simulated.
- **TD2 Range.** Spring tides near new and full moon (range ×1.4), neap tides at the quarters (×0.6). Base range by coast kind: open rocky coast and sand beach about 3 m, estuary 4 to 6 m (the funnel amplifies), lagoon and reef flat 0.5 to 1 m, enclosed bays 0.3 m. Each coast stretch takes its value from the seed and it changes smoothly along the shore; the tide arrives a little later along the coast (about 1 game hour per 60 km), so neighbouring shores agree.
- **TD3 On the map.** The intertidal band = the shore cells between the low and the high water line, from the shore slope (a gentle beach gives a wide band, a cliff foot almost none). The water line moves on the map as the tide turns; uncovered cells take their ground (rock with pools, sand, mud, reef flat) and are walkable; covered cells are water. The band is drawn with a light stipple so the player sees where the sea will come back.
- **TD4 What it opens.** Shore gathering only on uncovered cells (FD1, IX3); islets, causeways and points reachable on foot at low water; estuary channels shallower to wade at low water (RC rules); paddling timed with the ebb or flood (current up to ±1 km/h in estuaries, KC3).
- **TD5 The risk.** The flood tide comes back fastest on flat mud and sand (up to walking pace on wide flats). A place cut off by the tide: wait for the ebb, wade or swim with the decided water rules (soaked gear, cold-water clock, swept QTE in channels). Camps and caches are refused on intertidal cells; a crate or item left there drifts (BD rules).
- **TD6 Knowing the times.** The moon panel shows the next high and low water and the word spring or neap once the character has watched one full cycle on that coast (an Observe at the shore during a turn of the tide); Analyse at the shore (Water skill) gives the local range in metres. Weather 30: a reading of storm surge.
- **TD7 Storm surge.** A strong onshore wind with low pressure raises high water by up to 1 m (M2 to M4 events): salt marsh and estuary flats flood further, driftwood and kelp heaps after (IX4).
- **TD8 Ice and tides.** On coasts with sea ice, the tide cracks the ice along the shore (tide cracks): crossing from shore to sea ice is a thin-ice risk (SE5, WA 40).
- **TD9 Cost.** Per shore cell: low and high water heights stored once at world creation; the live water line is one comparison per visible cell. Offline the clock runs on as decided.

## River mouths

Where a river enters a lake or the sea, the land corner between the bank and the shore is rounded. The rounding radius is the channel width × a ground factor, times 1.5 for a major river. The ground factor is set per sheet:

| Ground | Factor |
| --- | --- |
| Estuary, sandy coast, jungle mud | 1.8 |
| Alluvial valley, sand plain, temperate | 1.5–1.6 |
| Tundra, karst, desert | 1.0–1.2 |
| Alpine, sea cliffs, canyon rock | 0.7–0.9 |

The result: an estuary is well rounded, a wide river entering a lake is slightly rounded, a brook entering a rock-bound lake is barely touched. The rounding is a morphological closing of the water, done only within reach of the shore, so it never changes the river upstream. Wide rivers are drawn as one ribbon whose width changes smoothly along the course, so there are no steps where the width class changes or where a tributary joins.

## Landforms that break the slope

Hard rock that erosion left standing, or that ice shaped, interrupts smooth slopes. Each type belongs to a biome and a geology:

| Landform | Shape | Where | Gameplay |
| --- | --- | --- | --- |
| Dike | Narrow bump, 30 to 100 m high, with a broken line of hard rock on its crest, in groups (TRANSMISSION 472), cut by every stream that crosses it (water gaps) | Swarms near volcanoes, rifts and on old crystalline rock; bars of limestone near limestone mountains | Barrier with passes at the gaps; shelter on its lee side |
| Hogback | Tilted hard bed: long dip slope on one side, scarp on the other | Folded hills (alluvial sheet) | Easy climb one way, cliff the other; good lookout |
| Tor | Cluster of flat-topped rock stacks | Granite uplands | Landmark, wind shelter, cache spot |
| Inselberg | Bare rock dome rising alone from a plain | Desert, barrens | Landmark seen from far away; rock pools after rain |
| Roche moutonnée | Knob smoothed up-ice, plucked and steep down-ice | Ice-scoured tundra | Shows the old ice direction; lee shelter |
| Erratic | Lone boulder left by ice | Tundra, sand plain | Navigation landmark |

**Shape.** Landforms must blend in. They rise out of the slope on a broad swell with a narrower crest. They are sinuous and of varying width and height, broken into segments that fade in and out. Bare rock shows only in patches on the highest parts.

**Water first (rule).** Landforms are added after erosion has cut the valleys and before water routing. Every stream already flowing there keeps its course: a wall is cut where streams cross it (water gaps). If a landform would still create a new pond, it is breached along the stream's path, the way the stream would have cut it. A build check counts any stream still blocked, and it must be 0. Bare rock is mapped, and forest avoids it.

**Built (M1 step 2c-2, 4 Dec).** Ported from the prototype with its shapes and sizes: dikes (walls 20 to 30 m wide, 10 to 20 m high, 1.9 to 3.4 km long, along the strike), hogbacks (40 to 70 m, 25 to 55 m high, on limestone and soft folded hills), tors (3 to 6 stacks 10 to 18 m high on crystalline uplands, with boulders around), inselbergs (domes 130 to 200 m across the base, 70 to 130 m high, on low crystalline plains under 1000 mm of rain), roches moutonnées (knobs 8 to 14 m high, gentle up-ice, steep down-ice along the old ice flow) and erratics, both where it is cold or the last cold age left ice. Placement is decided once per world on hashed grids. Proposed (TRANSMISSION 244): frequencies about one dike per 100 km², one hogback per 200 km² of suitable ground, one tor per 9 km² of suitable granite, one inselberg per 70 km² of suitable plain, roches up to one per 5 km² and erratics about one per km² of cold ground. Water first, as built: since the streams are traced once on the 100 m terrain and never move, a landform's height fades to nothing along every stream line, every 100 m drainage line of 0.3 km² or more, and over lakes and the sea. A gap opens like a small valley, its sides about 1 in 3. The build check is a test that finds no landform height on any stream or drainage line (0 blocked). The dikes were replaced on 22 Dec (TRANSMISSION 472, 473): see "Mountain edges and foreland" in the world generation rules.

**Desert fixes (E11, user 14 Dec, TRANSMISSION 389, Proposed values).** Mesa tops adapt to the climate: bare rock with sand patches in desert, more soil and plants where it is wetter, never full sand. About half the tables over 40 m high get a stepped border: a cliff of 0.4 of the height, a bench 40 to 120 m wide, a second cliff of 0.25 of the height, then the talus, which is gentler than before. A lake in warm country (4 °C or more) under 280 mm of rain is a salt pan a little under its old level; a stream that ran through it still crosses it. The badland edge against dune fields is frayed into lobes at 1.5 km and 300 m. Dikes never cross canyon, badland, tower karst or dome country.

**Dunes follow the relief (F6, user 14 Dec, TRANSMISSION 392, Proposed values).** The dune pattern stays as it is on flat ground. Read along the wind on the 100 m ground and the lone tables and buttes: before a wall, an echo dune stands off it by about the wall's height plus 60 m, a third of the wall high (up to 30 m), with a bare corridor at the wall's foot, and the dunes upwind grow; windward slopes of about 6 to 17 degrees carry a smooth sand ramp; lee slopes just below a crest carry falling sand; hollows fill with sand up to half their depth (up to 15 m); the low ground just behind a high obstacle stays bare (its sand shadow); no dune stands on a table's talus or top. Mesa talus steepens again after 250 m, and no table or butte stands on a hillside steeper than about 11 degrees (TRANSMISSION 391).

**Seasonal lakes (user, 14 Dec, TRANSMISSION 390).** Ported from the Atlas: shallow closed hollows on dry plains, full after rain and often dry, their shore on a contour, no channel across them. Drawn as hatched zones in the OSM style.

**Dry or wet is judged with evaporation (generator G8, plan accepted by the user 22 Dec, TRANSMISSION 481; values Proposed, 482).** Every rule that asks how dry or wet a place is reads its effective rain: the rain × 650 / evaporation, never less than the rain itself, with evaporation 300 + 35 mm per °C (at least 300). From 10 °C up nothing changes, so the limits approved for desert, savanna and jungle hold; at 0 °C and below the same rain counts 2.2 times. It decides lakes and salt pans, streams that run all year, marshes and bogs, canyons, badlands, mesas, dune fields and the forest limit. The plain rain stays for what already allows for the temperature: river flow, the snow line, the sand limit and the tree species. The effect is strong in cold worlds with little rain (0 °C and 400 mm: forest 37 to 51 % of the sampled ground), slight in moister ones (under 1 % of the ground). A cold desert stays one under about 150 mm.

**The seasons of the rain (generator G8, plan accepted by the user 22 Dec, TRANSMISSION 483; values Proposed; carries out SE3).** Every place has a share of its year's rain that falls in the warm half of the year, from the warmth of its land at sea level, the sea (how near, and whether the wind blows from it, up to about 70 km) and the mountainsides facing the wind. **Dry summer** (under 38 %, from 6 °C): warm coasts under the sea wind. **Dry winter** (over 64 %): hot lands but the wettest, and cold inland. **Snowy winter** (under 42 %, under 3 °C): cold coasts and mountains facing the wind. **Even**: the rest. Seasons set on the world's winds take priority. What they change: under dry summers small streams (up to about 1 m wide) stop in summer, damp ground away from rivers dries out, forests stand more open, and steppe turns partly to scrub and open woodland, most near the forest's limit; snowy winters lower the snow line and dry winters raise it (not on tropical mountains), today and in the last cold age; savanna needs a dry season. In cold, fairly dry land, rare pockets stay dry and keep badlands and salt pans (oddities, user). The sandbox shows a place's season with its reason on hover, and a season layer that can be switched on.

**Marks of the past (generator G8, plan accepted by the user 22 Dec, TRANSMISSION 485; values Proposed, 487).**
- **Old ice plains:** where the last cold age's ice lay on flat ground, about a third of it carries swarms of **drumlins** (long smooth hills, all pointing the way the ice moved), **eskers** (winding gravel ridges) and **kettle lakes** (round ponds left by buried ice). No lake sits on top of a drumlin.
- **River terraces:** along about a third of the rivers from 12 m wide, the river has sunk 10 to 25 m into its old floor (rarely 45 m) and left flat, drier steps beside it, up to about 1 km from the bank. Side streams come down to it.
- **Raised beaches:** old shore steps up to about 2 km inland, on some coasts.
- **Bogs:** in cool, wet land the peat grows into a low dome of 3 to 6 m; in frozen land it carries palsas, mounds of 1 to 6 m with a frozen core.
- **Past landslides and avalanche tracks:** placed as written with the live events (TRANSMISSION 480). About one landslide per 150 km² of steep land, at least 3 km apart, never on limestone or cliffs, so no cave or climbing wall is buried. Three in four are grown over, one in five carries young trees, one in twenty is still bare. One in ten holds back a lake, from about 1 ha (seen on the 20 m map; user, 22 Dec) to a rare large one, and the river is back in its bed before the end of the lobe.

**Hogbacks follow the tectonics (E12, user 14 Dec, TRANSMISSION 388; values Proposed).** Hogbacks were in too many biomes. They now stand only in the belt a rising crystalline massif tilted and folded: about 2 to 20 km off its front, thinning out, on soft rock or limestone whose beds are not flat, running along the front. A world with no real massif has none. They are larger, so they read at map scale (60 to 110 m wide, 40 to 90 m high, 2.5 to 5 km long), and come in series of one or two parallel ridges 450 to 750 m apart, each set off along the strike. A few small ponds can stand in the troughs behind them. Since G7 (TRANSMISSION 472, 473) these small ridges are the outer rows of the big hogbacks of the foothill belt.

**Progressive edges.** Terrain interfaces are gradual. Forest density falls towards the edge, the outer belt is open woodland, and a few lone trees stand beyond it.

## Wind

Wind is a field over the map, recomputed for each regime. Each sheet lists its regimes: a prevailing wind, a storm, and the thermal winds of day and night. Each regime mixes four kinds of flow:

- **Regional**: one direction and force for the whole region (westerly gale, trade wind, foehn, onshore wind).
- **Valley**: thermal flow up the slopes and valleys by day, and cold air draining downhill and pooling in valley bottoms at night (glacier wind, down-canyon flow).
- **Sea and land breeze**: from the sea onto the land in the afternoon and the reverse at night, fading inland.
- **Chaotic**: no steady direction; eddies, dust devils, still humid air.

Regimes depend on season, time of day, weather and biome. Some winds are constant for months and only occasionally disturbed (trade wind); others are chaotic most of the time (jungle, summer calm).

**Relief changes the wind:**

- Valleys channel a regional wind along their axis.
- Crests and ridges are exposed, with more speed and gusts.
- Anything that rises upwind above a 7° line gives shelter: a cliff, a gorge wall, rocks, a dune, a forest edge. Forest counts with the height of its trees (user, 24 Dec, TRANSMISSION 541; about 15 m for every forest before).
- A thermal wind flows along the ground, so only bumps above the general slope shelter from it.

**Camp sites.** The best camps are ground that is:

- flat (slope under 10%);
- dry and not on tidal flats, bog, ice or drift sand;
- sheltered from the current wind;
- out of the valley bottom on cold nights;
- near fresh water when there is any.

The map can show the best camps for each regime. In play, wind should feed cold exposure, fire, sound and scent, sand drift and sandstorms, and boat travel. Camp quality comes from the shelter value at the chosen spot.

## Biome test sheets

Biomes in the game are continuous, computed from temperature × precipitation and adjusted by soil, slope and drainage. The test sheets are fixed examples that every generation rule must pass: water checks, build checks, the landform water rule, and wind. There are 21 of them.

| # | Sheet | What it tests |
| --- | --- | --- |
| 1–13 | Temperate, desert, jungle, barrens, alluvial, sea ridge, tundra, karst caves, canyon, alpine, estuary, sandy coast, sand plain | Original set |
| 14 | Savanna | Seasonal sand river with a sand bed, gallery forest, thorn trees, termite mounds, granite kopjes and an inselberg, waterholes (no camping beside them) |
| 15 | Steppe and loess plateau | Dry ravines cut into soft loess, a wooded floodplain, a salt lake in a closed hollow, kurgans as landmarks |
| 16 | Taiga and muskeg | Unbroken conifer forest, bogs with stunted spruce, chains of lakes, an old burn regrowing in birch |
| 17 | Mediterranean limestone coast | Garrigue, maquis, pines, olive terraces, a dry torrent, coves with beaches between headlands |
| 18 | Volcanic field | Cone with radial gullies, a crater lake, cinder cones, young bare lava following the valleys, older flows under scrub |
| 19 | Fjord and raincoast | Drowned glacial trough grading into its valley, hanging valleys with waterfalls, temperate rainforest below bare rock |
| 20 | River delta | Distributaries building lobes into the sea, levee woods, reed marsh, old channel ponds, mudflats, sand spits |
| 21 | Mangrove coast | Tidal creeks branching through mangrove, salt flats that flood at spring tides, coastal forest, mudflats, a fringing reef |

Each new sheet has its own wind regimes: trade wind and storm gust front, buran, mistral and sirocco, fjord outflow, monsoon storm, and others. Each also excludes its unsafe camp ground: waterholes, bog, young lava, the crater, tidal mud, mangrove and salt flats.

**Added in V10 (sheets 22–25):**

| # | Sheet | What it tests |
| --- | --- | --- |
| 22 | Geothermal basin | River across a caldera floor, sinter crusts, hot pools, geysers, fumaroles, mud pots; no camping on the crust |
| 23 | Permafrost lowland | Ice-wedge polygons, thaw lakes aligned with the wind, drained basins with pingos |
| 24 | High cold desert | Closed basin at 4 300 m, salar and lagoon, volcanic rim, yardangs, spring-fed bofedal |
| 25 | Cloud forest | Steep tropical slopes, mossy forest in the fog belt, páramo above, landslide scars |

**Decided:** no atolls. Ocean islands are too isolated to reach by canoe or kayak. **Liked:** shelter is not enough on its own: a camp also wants trees around it, but not inside dense forest.

### Mountain styles (V21, from reference maps)

Four mountain sheets were added to give the model more variety: structured chaos, brutal ridges and large valleys. They were tuned against IGN topo screenshots, and all names on them are invented.

| Sheet | Reference | What makes it different |
| --- | --- | --- |
| 26 · Limestone massif | Obiou / Dévoluy | A tilted slab. The west face is stacked cliff bands, with beds cropping out only on the face. The dip-slope plateau is bare and grey with lapiaz strokes, wandering dry combes, dolines and chourum shafts (swallow-hole sinks). Springs sit at the foot of the face, with larch woods on the marls below. 1 px = 5 m. |
| 27 · Granite cirques and lake | Néouvielle / Cap de Long | Knife-edge granite ridges in black hatching. A long lake fills the glacial trough, cirque tarns sit at the heads of the side troughs, and the floors are ice-polished slabs with boulders and pines. 1 px = 5 m. |
| 28 · Jagged massif | Galibier | A chaotic crystalline core of five uneven arêtes plus ridged noise, rising out of smooth schist pastures. Scree aprons ring the core, with a small north glacier and a bench lake. 1 px = 4 m. |
| 29 · Granite sierra | Corsica / Filosorma | Large V valleys run down to a big river coming from upstream. Forest and maquis cover the slopes, and granite outcrops form bands and towers along every convex spur and crest. 1 px = 6 m. |

**New drawing rule: rock hatching.** Steep rock is drawn the survey way: short strokes down the fall line, denser and longer where the rock is steeper, with a few cross-ticks. Each sheet sets the ink colour (brown on limestone and schist, near-black on granite). Older sheets keep their cliff lines and could adopt hatching later.

**Lessons from the references.** Rock is mapped by structure, not just by altitude: cliff bands follow the beds, outcrops follow convex spurs. Big valleys need deep, wide floors, or drainage turns into parallel gullies. A uniformly tilted surface makes hillshade banding, so keep dip slopes gentle. Lakes are carved after erosion, because erosion fills hollows.

All four sheets pass the build checks (0 problems) and are registered for winds, geology personas, snowlines and events.

**Rule: the world is pristine (decided).** Reference maps are only examples of relief. Nothing made by people is drawn: no fields, crops, orchards, terraces, hedges, roads, villages or reservoirs. Where a reference shows farmland, the sheet uses the natural cover that ground would carry (dry grassland, scrub, open woodland). Applied in V23.1: sheet 17 now has wild olive and carob woodland instead of olive terraces, sheet 31 has open grassland instead of fields and hedges, and sheet 32 has dry grassland, oak and juniper scrub and bare gravel instead of lavender fields, with a natural lake instead of a reservoir. Human traces in the world can only come later and on purpose, through special places.

**Exceptional structures (to keep in mind, not applied yet).** Any terrain can carry rare structures: isolated rocks, natural passages and arches, cracks and fissures, and the like. They belong with special places and landforms when that pass comes.

**Biome Atlas (proposal).** The 35 sheets are grouped into 26 biomes. Each biome has a climate box (mean temperature, yearly rain) and a patch width (minimum, usual). The page Biome Atlas (archived Claude artifact) shows them on three views of the same model: a climate plane (2D), a connection disk (graph) and a transect line (1D), plus a size budget. Four kinds of biome: climate biomes, relief biomes (need height above warmer lowlands), coast biomes (need the sea), terrain biomes (set by rock or rivers, inside any fitting climate). Neighbour rules: gradual (climate boxes touch), by altitude (a relief biome above a warmer lowland, 6.5 °C per km), along a coast, and terrain-inside. Main finding: in a world of 100 km or less, latitude changes the climate by under 1 °C, so nearly all variety must come from relief, rain shadow and coast. The big zonal biomes (taiga, steppe, desert, savanna, jungle) can only appear as cut-down pieces.

**Decided: biome mix is compressed ×4.** For how biomes mix, 1 game km counts as 4 real km: latitude, distance from the sea and patch sizes are scaled. Walking distances stay real. Targets: a 100 km zone holds coast, plain, mountains, gorges, forest, hills and a bit more (the model gives about 11 biomes); a 1000 km zone holds almost all of them (about 21 of 26). The Biome Atlas now counts “expected in one world” from several walks across the world (more walks, latitudes and wetter or drier regions as the world grows) plus the terrain biomes its size leaves room for. Base temperature and rain are set with sliders, so the page works on a phone.

**Overview map (prototype).** The Biome Atlas generates a whole world at the chosen settings, 1 pixel per game km (2.5 km per pixel at 1000 km). Steps: relief from mountain ranges with a length, a width and a crest that rises and falls (more ranges as the world grows), plus hills; a ragged coast in the west; temperature from latitude (north colder) and height; rain from a west wind, wetter on rising ground, dry in the lee of crests, a little drier inland, with regional wet and dry areas in large worlds; rivers from water flowing downhill after hollows are filled. Each pixel gets a weight for every biome its climate, height and coast distance allow, and the colour blends the leading ones (modes: Blend, Dominant, Relief). This is the seed of the world-scale generator that will decide which terrain sheet goes where.

**Relief directivity (user, noted 3 Dec).** The Atlas generation gives the relief a strong single direction. In the real generator it must be broken a little by added variation, either randomised or following the regional map's tectonics and slope direction. Applied (generator v2, 4 Dec, TRANSMISSION 233): the world sheet's ranges bend and break into segments, and the sheet now carries a **structural grain** per km cell: the direction structures run there and how clear it is, read from the bent ranges, belts and massifs (so it curves with them). Detail maps orient crests and strike ridges along the grain where it is clear, and follow drainage and slope where it is weak (plains, round massifs); the relief age (sharp or worn) and the ice of the last cold age (U-shaped troughs, cirques) are carried alongside for them. Proposed for the detail maps: within a sheet, the grain still wanders a few degrees and ridges break into en-echelon segments, so no sheet shows one straight direction. Changed (user, 4 Dec): rock directionality is set by the tectonics, plus a little of the slope direction and a little randomness. The sheet now carries a **strike** per km cell, summed from the structures' own directions (the main axis and its segments, the belts along their bends, the massifs' trends, the fold belt, and a weak old basement fabric on the plains), with 30% of the contour grain and a slow random turn of about ±10°. The 100 m terrain and the detail maps orient ridges, beds and rock patches by the strike; the contour grain stays as data. **Structured inner ground (user, 4 Dec).** Below the rock provinces, hardness varies at every scale so valleys stop forming evenly spaced parallel combs: patches from 8 km down to 250 m scattered over the whole surface (harder or softer than around them: streams bend around hard ones and gather in soft ones), beds along the strike (parallel valleys that divide and join), and joints (rare straight weak lines, one set across the strike). Hard ground stands a little higher and wears less; on plains the effect fades out, since there it would only make closed basins. Lakes under 0.3 km² are left to the detail maps. **20 m ground texture (user, 4 Dec).** The detail map's ground is bumpy, with no direction and no smoothing. Its bumps come in large and small sizes (large always leads: 70/30), their size drifting across the land and with the rock (soft ground fine, crystalline coarse). Each biome mixes three behaviours, laid out in patches of 0.3 to 1.5 km: **none** (smooth patches, at least 10% everywhere, so the noise never covers kilometres unbroken), **balanced** (70% large, 30% small everywhere) and **slope-weighted** (large bumps where the slope is constant, more small bumps on slope transitions: 90/10 to 50/50). The shares and the bump height (peak to trough on steep, young, hard ground) per biome are in the biome table (`atlas_biomes.csv`, texture columns, validated by the user). The 100 m terrain is not changed for the detail map's looks. **Detail map cover (M1 step 2c-1, 4 Dec).** Every 20 m cell has a ground type, a vegetation type and a density, from the prototype's climate cover (temperature at the real height, rain, slope and facing, water near, rock), with north faces moister. Proposed (TRANSMISSION 242): thresholds calibrated to the biome table so each biome looks like its name: tree line at -4.5 °C mean year in cold lands, rising to +1.3 °C in temperate mountains (taiga keeps its forest down to about -6 °C); frost-bare ground from -6 °C on slopes, -10 °C on flat ground and -16 °C on cold lowland plains (tundra lives to -12 °C). On the continent these thresholds are temperatures at the real height, as in prototype v34; the November rule "thresholds from the map itself" was for single-sheet renders. **Savanna (user, 4 Dec; details decided by Claude at the user's request).** Savanna has scattered trees: wooded patches and lone broadleaf trees on the open grass. Less marsh in hot lands: away from water the heat dries the ground (marsh needs about 300 mm more rain), and marsh gathers along the drainage lines, seasonal streams included. The cover also carries the prototype's lone trees beyond forest edges, trees on warm steppe, wet meadows along brooks that run all year and green bands with gallery trees along rivers of dry country. Still to come: tree variety and seasonal colour (2c-5), rock look by province (with the landforms, 2c-2), and the biome recipes the Atlas uses where one biome fills a sheet (savanna sand rivers, kopjes and waterholes, thaw lakes and ice-wedge polygons, dunes: 2c-4).

**Decided: scale is 1:1** (replaces the ×4 biome compression): 100 game km = 100 real km for biomes too.

**World relief: tectonics, then erosion.** Relief is no longer straight ranges. The world gets one or two structural trends. Massifs are either linear (long, ridged along their trend) or ovoid (domes), and about 80 % of them gather in belts (an orogen along the main trend, sometimes a second across it) that also lift the ground around them into foothills and high valleys. Where massifs of two trends cross, the knot rises higher. A few singular structures stand alone: a volcano, an inselberg, a fault scarp. Then large-scale erosion runs several passes: hollows filled, water routed downhill, rivers cut in proportion to water and slope (stream power), slopes relaxed. This separates massifs with valleys and breaks ridges into spurs.

**World generation rules (from review).**

- **Tectonic provinces (G6, user 21 Dec, TRANSMISSION 468; counts and sizes Proposed).** A world holds one to six provinces, each with its own setting and trend, side by side along geological boundaries (suture, fault, basin edge), only plausible neighbours (a collision belt beside a shield or its foreland basin, a subduction coast beside a stable interior, a rift cutting a shield). Up to 100 km one, or two about one time in four; about 2 to 4 at 400 km, 4 to 6 at 1,000 km. Structures keep real sizes (belts about 40 to 150 km wide, massifs 10 to 60 km long, rifts 30 to 60 km wide, foreland basins about 100 km), so a small world shows part of a structure and a big one several regions. R gives the highest province. In the Custom tab the provinces are listed like the winds, as many as the size allows, each setting picked or random. G2 to G5 keep one setting. Code field A (G6): `auto`, or provinces joined by `+`, each a setting or `random`, the main one first (`Acollision+random+rift`). Provinces blend their relief over a few km at their borders (1.2% of the side, 1 to 5 km); rock and basins follow each cell's own province, unblended (user accepted the seams, 21 Dec; TRANSMISSION 469).
- **Mountain edges and foreland (G7, user 22 Dec, TRANSMISSION 472; detailed values Proposed).** Mountains do not stop at once. A foothill belt 5 to 15 km wide, uneven, lies along most fronts (about one in four stays abrupt). On limestone: cliffed hills and short tilted summits over flat ground; on crystalline rock: rocky knobs and a few lone peaks. In folded areas, hogbacks 5 to 15 km long and 150 to 400 m high run parallel to the front, cut by the rivers, with smaller rows outside. Along about half of the fronts a raised plateau of soft sediment, 100 to 250 m above the valleys, is cut by branching ravines: narrow and sharp in jungle, rounded and forested in temperate country, shallow in the cold. Dikes and limestone bars are narrow bumps, 30 to 100 m high and 150 to 400 m wide, with a broken rock line on the crest; they stand in groups. Sandy mountains keep rock knobs and ribs above the sand. A salt pan carries no small washes: they end at its edge. As built (TRANSMISSION 473, values Proposed): the plateau keeps a flat top, standing 120 to 320 m above the old ground near the mountains and about half that at its outer edge; its own streams cut it into long tongues 1 to 2.5 km apart, and short side ravines feather their sides every 200 to 500 m. Hogback rows stand 1.6 to 3.2 km apart, steep side to the mountains, each with a broken bar of rock 20 to 45 m high on its crest. The belt stays off high basins and plateaus inside a range, off lakes, rivers and the shore. Blind valleys lie on gentle ground only (the course rising 45 m at most over the 600 m above the hole).
- **Plates set the scene.** Each world has one setting (G2 to G5; in G6 each province has one). *Stable*: an old shield with low domes, plateaus and scarps, no volcanoes. *Collision*: a mountain belt; the plate pushed under it sinks into a foreland basin beside it. *Subduction*: the ocean plate dives under the coast, a coastal range rises and a line of volcanoes stands inland behind it. *Rift*: the ground pulls apart, a trench valley sinks between raised shoulders, with volcanoes on its floor. Volcanoes appear only where the setting allows (plus a rare hotspot), never scattered.
- **Biomes are grouped.** Karst, gorges and granite follow a few large rock provinces (crystalline, limestone, soft sediments), like the geology of a department or a country. High cores of mountain belts are crystalline. Geothermal ground only sits inside volcanic ground.
- **Exposure.** South faces are warmer and north faces colder, up to about 2.5 °C.
- **A world does not have to use every biome it could.** A Character setting runs from uniform (one biome over 100 km is normal) through a few landscapes (2 or 3 over 1000 km) to a mosaic. Uniform sharpens the biome choice, favours the base biome, softens local relief and regional rain differences, and uses fewer rock provinces.
- **Reference scales.** A 100 km world is about a French department, 400 km about a large region, 1000 km about a country like France, which reads as a mosaic of 10 to 20 natural regions.

**Volcanism and coasts (from review).**

- **Volcanoes are rare and probabilistic.** The chance that a world has any volcanism depends on the plates and grows with area: per 100 km of land about 3 % on a stable shield, 10 % in a collision belt, 60 % over a rift, 75 % over a subduction. Big worlds may hold up to four volcanic provinces.
- **Each province has a style.** Lone stratovolcano (Fuji-type, 1.6 to 3.2 km high, with a few parasitic cones). Volcanic field (Massif Central type): a raised ovoid plateau, one or two old eroded giants, 12 to 40 cinder cones, often half of them aligned on a fissure. Arc: a line of stratovolcanoes 30 to 60 km apart. High volcanic plateau (Altiplano type, large worlds only). Basalt traps: a flat raised plateau, long extinct. Shield volcano: broad and low, usually active. Caldera: a collapsed ring with cones around it. Styles depend on the plate setting.
- **Every edifice has its own height and size, and volcanoes pile up**: overlapping cones and plateaus add their heights.
- **Age decides the biome.** Each volcano is active, dormant or extinct. Fresh lava and ash (the volcanic biome) only cover young volcanoes; old ones are covered by the climate's own biome (forest, steppe, snow) on volcanic rock. Volcanoes themselves do not depend on the biome. Hot springs sit only on active or dormant ground.
- **Coasts are fractal.** The shore is a warped 2D field with noise at four scales whose amplitude grows with wavelength, giving gulfs, peninsulas, capes, bays and islands; bigger worlds get bigger gulfs. Land rises gently inland so rivers reach the sea. A rift valley can be flooded by the sea.
- **Estuaries.** Where a big river reaches the sea over low ground, the sea runs up its valley in a funnel whose width grows with the water the river carries, so wet (jungle) worlds get immense estuaries.
- **Fixed bug:** river flow was multiplied at each step instead of added, which made wet worlds overflow.

**Detail sheet from world parameters (first version).** A mixed pixel is not a list of biomes but a place between climates, so a km is built from independent layers, each with its own cause: landform (rock, uplift, rivers, erosion), cover (temperature at the real height, rain, slope facing, water), rock look (rock province), water (river network), special features. Biome names become labels read off the result, not presets. Implemented as a tile generator: tap the overview map and the sheet (5.2 × 2.8 km, 5 m per pixel) is built from the world's ground height (smooth between 1 km samples), local relief, rock type, temperature, rain, sea, rivers entering and volcanoes at their real size. Landform blocks: crystalline crests along the structural grain, limestone plateau with beds, steps and dolines, soft rounded hills, volcanic edifices, gorges where a big river crosses high limestone or soft rock. Cover is continuous: snow and ice, bare rock, tundra, forest, grass, dry grass and scrub (north faces, stream banks and moist hollows keep trees), sand, marsh, beach. The side panel lists inputs, blocks used and cover shares. Default overview character is now Mosaic; Landlocked bug fixed. Next: port more sheet recipes as blocks (cirques and glaciers, braided floors, rias, lagoons, dissected plateaus, dunes), match the edges between neighbouring sheets, and speed (about 2 to 3 s per sheet now).

**Landform blocks (detail sheet, V2).** Each block has a strength from 0 to 1 set by the inputs, and several can act on one sheet.

| Block | Triggered by |
| --- | --- |
| Crystalline crests, limestone plateau with beds and dolines, soft hills | rock type |
| Mesas and buttes | dry climate, flat-lying limestone or soft rock, relief |
| Badlands | soft rock, dry climate, relief |
| Tower karst | limestone, hot, very wet |
| Cirques and tarns (open to the north) | peaks colder than about 2 °C, relief |
| Valley style, one per sheet: gorge, glacial trough, braided gravel floor, meanders with floodplain and oxbows, plain valley floor | main river size, relief, temperature, rain, river gradient |
| Alluvial fans | steep side streams reaching a flat floor |
| Tors, inselberg | crystalline rock, low relief (inselberg: also dry) |
| Dike, hogback | chance; hogback on limestone or soft rock with moderate relief, only in the folded belt along a crystalline massif's front (E12, 14 Dec) |
| Ice-polished knobs and erratic boulders | cold, glaciated relief |
| Lava flows | active or dormant vents, following the slope |
| Dunes | very dry, sandy ground |
| Thaw lakes | permafrost on flat ground |
| Sand barrier and lagoon / sea cliffs / beach | low soft coast / hard or high coast / otherwise |
| Salt pans | very dry: hollows fill and dry out instead of holding lakes |


**Built (M1 step 2c-3, 4 Dec).** On the continent the valley style is not one per sheet: every river point gets its own, from the river's width and gradient, the relief around it, the ice of the last cold age, cold, rain and rock, held over about a kilometre so it changes slowly along the river, and fading in over 800 m where the river upstream does not carry it. **Gorge:** where a river of 3 m or more falls steadily through high relief, on limestone, volcanic or soft rock more than crystalline, in stretches along the river; walls nearly sheer (about 4 in 1) down to a floor 6 to 20 m wide, the ground beside raised to the rim (which rounds over towards the brink), and only where the rims stand 15 m or more above the water; side streams cut notches into the walls. **Glacial trough:** the main valleys (rivers of 5 to 10 m and more) of strongly glaciated mountains; a flat floor as wide as the ground lies within 30 m of the water, U-shaped walls. **Braided gravel floor:** big rivers on a steady gradient in open valleys, fed by cold, old ice or a dry climate; a bed of river gravel as wide as the ground lies within 4 m of the water, the river does not meander there (design: the drawn wander is switched off on a braided bed), side channels are lenses that leave and rejoin it inside the bed, with a smaller lens nested inside on about half of them. **Floodplain:** rivers of 6 to 12 m and more that run all year on a gentle gradient in open valleys; a flat floor as wide as the ground lies within 6 m of the water, with oxbow lakes: crescents of still water beside the river, clear of it and of other streams, lakes and the sea, held by a low bank. **Alluvial fans:** where a stream comes down a feeder steeper than 12% onto ground at least four times flatter after a drop of 40 m or more; a cone from an apex 160 m up the gully, slope 5 to 16% (0.4 of the feeder's), radius 80 to 600 m from the drop and the catchment, opening ±80° downstream, raising the ground only where it lies lower, the feeder crossing at the fan's surface; never on a braided bed or in water. Water first: the river lines do not move; floors and walls only cut the ground down, gorge sides and fans raise it, gorge sides only up to their rim and fading on side streams, and channels are cut after (tests: oxbows hold flat water, braid threads are water along their line, fans never rise above their apex). Accepted by the user (TRANSMISSION 246): all thresholds and sizes above.

**Trough depth limit (user review, 14 Dec, TRANSMISSION 385; values Proposed).** A glacial trough deepens the valley the ground already has; it does not dig a new one into a mountainside. It lowers the ground by at most 30 m where the valley is open and 150 m between high sides. Deeper cuts left walls and flooded floors along a mountain foot.

**Built (M1 step 2c-4a, cold features, 4 Dec).** 2c-4 is split by climate: 4a cold, 4b dry lands, 4c karst, 4d lava, 4e coasts, 4f savanna. **Glaciers:** the snow line is the prototype's (about -4.5 °C mean, far colder on cold lowland plains, colder in dry lands, warmer on shaded slopes, a broad regional swing, hollows hold more snow). Snow fields and firn lie wherever the snow outlasts the summer and the slope is not too steep. The ice flux runs once per world down the 100 m drainage: cells above the snow line add ice, cells below melt it, faster where more ice passes. Where enough ice flows, a tongue fills the valley with one smooth surface, flat across, that laps up the walls and thins to nothing at its edge. Icefalls where a big tongue crosses a steep step. No stream is drawn under the ice; water appears at the snout. **Moraines:** rubble ridges along the edge of the melting tongue (6 to 24 m) and a terminal arc around the snout (8 to 32 m); streams cut through them. **Cirques:** under cold peaks with relief, a bowl open to the north, its floor never below its northern lip, only under a headwall of 150 m or more; a tarn in its floor when no ice fills it. **Permafrost lowland:** on flat, cold, low-relief ground, thaw lakes aligned on one axis per world (60 to 260 m long), about a third drained (marshy floor), many of those with a pingo (10 to 35 m mound); ice-wedge polygon ground in patches and on drained floors. Every tarn and thaw lake is clear of streams and holds its water behind a bank at least half a metre high. Thresholds and sizes Proposed (TRANSMISSION 248).

**Glaciers rebuilt on the Atlas method (M1 step 2c-4a, 5 Dec).** User rules: a glacier's lower end is wider than its upper part where the relief opens, narrower and rounded where it stays confined (glaciers do not widen everywhere); a glacier starts only where its conditions hold and ends a little below them, the distance weighted by its ice mass, so none runs too far; lakes at some snouts are welcome; no dense forest beside a glacier (it does not happen in reality); streams carve in proportion to their flow and smoothly, with no deep trenches; moraine relief is smoothed so it does not read in chunks. Built: troughs as deep as the old ice, river-like convex tongues, snouts lobed only where open, calving fronts in lakes, a bare forefield and a thinned forest belt near the ice. Thresholds Proposed (TRANSMISSION 249).

**High mountains (M1 step 2c-4a, 5 Dec).** Ported from the Atlas's glacier-and-horn build (`alpK`, biomes.html ~3213–3223) onto the validated 100 m pass, which keeps its heights: on crystalline rock with large relief and high summits, or on any cold high ground but soft beds, crests and spurs sharpen with height, a jagged texture breaks them into towers and notches, prominent summits become horns with three or four arêtes, and couloirs groove the steep walls (Atlas avalanche gullies), stopping short of the ice. Worn relief is sharpened less; nothing changes near water. Bare rock comes from steep faces, knife-edge crests and arêtes, and rock walls stand bare out of the firn. Sizes Proposed (TRANSMISSION 250). Horns raised to 12 to 24 % of the local relief, on summits highest within 400 m, at least 1.1 km apart (E4 review, 14 Dec; Proposed). Horn shapes vary: pyramids of 3 or 4 faces, round and oval cones, lopsided pyramids, ragged (noised) pyramids or cones; a horn raises the ground to its flanks only, discreetly, never more than its height (user, 14 Dec; shares Proposed).

**Dissected mountains (E10, user 14 Dec, TRANSMISSION 386; values Proposed).** Sharp crystalline mountains are not only a jungle thing: wherever crystalline mountains are neither glacial nor worn down, and on old eroded volcanic ground, the slopes are packed knife-edge spurs and V ravines with no flat ground (user maps: Thailand and Bolivian hills). Ravines run down the slope about 450 m apart, smaller ones about 170 m apart between them; they start and stop along their rows, and where the slope turns one row hands over to the next, so ravines join like branches. Depth follows the slope, up to 150 m; some regions of about 6 km stay less cut. They are cut before the 20 m erosion, so streams gather in them. Not on glacial ground, ice, old troughs or worn massifs. That packed spacing is for rainforest (accepted by the user, 14 Dec); elsewhere the ravines are about twice as far apart (about 900 m, side ones about 340 m) and curve in bigger arcs, at the same depth (user, TRANSMISSION 387).

**Map style, settled (user, 5 Dec).** The map went through an OpenStreetMap stage (pastel colours, cliffs as a line with triangles pointing down). The established style is a mix: OSM-like colouring (already the case) with IGN-style geography, cliffs drawn as lines and steep rock as crossed hatching. The detail map follows the final Atlas detail sheet (biomes.html 3983, 4084–4086): high-mountain rock gets a warm fill and brown hatching down the fall line at middle slopes; every steep rock face gets near-black hatching with a few cross-ticks; cliffs are a dark line on the top edge of the steepest faces with short teeth down the fall line, only on bare rock (never on moraines, fans, forest or the ice margin); contours are grey on rock and stop on near-vertical faces; crevasses are short blue bows across the flow, denser where the ice steepens. The slope thresholds are fixed values measured on mountain windows (Proposed, TRANSMISSION 250), because tiles must agree at their edges. Cliffs (user, 5 Dec, TRANSMISSION 261): faces are drawn as rock seen from above, IGN-like (the edges of a noise stretched down the fall line), with no tint, a top line, and scree dots below; faces start at 45° on high-mountain rock and 50° on other rock, so mountain faces span several 20 m cells; rock size grows with the face's width down the slope and edge density with its drop from top to bottom (narrow low faces: few small rocks; wide high faces: many big rocks). Rock-to-other-ground borders are blended with noise; rock hatching varies in length, with fewer strokes on scree; gentle rock gets faint stone clusters and scree gets dotted lines down the fall line. The glacier fix of the same entry: the detail pass neither cuts trunk channels nor erodes under ice.

**Cliff rule by slope (user, 13 Dec, TRANSMISSION 353; to apply in end-review item E1).** Slope measured from 0° (flat floor) to 90° (vertical wall), on one cell or as the mean over several cells. Over 68°: a cliff. From 45° to 68°: solid or semi-solid ground (rock faces and the like; alpine grass counts as semi-solid), not necessarily a cliff. From 10° to 45°: any ground that is not water. Under 10°: any ground, water included.
**Dunes (M1 step 2c-4b, 5 Dec).** Ported from the Atlas dune block (biomes.html ~3495, `duneField2` ~340; landmark reference "Dunes") in `core/src/worldgen/dry.rs`: in dry country on loose rock (`duneK = smooth(260, 110, rain) × (soft + 0.4 limestone + 0.2 crystalline)` above 0.15), six types follow the sand supply and the number of winds as in the Atlas: linear ridges along the wind, transverse crests across it, megadunes (draa) with small dunes on them, star dunes, domes without slip faces, and lone barchans with horns downwind. Dunes lie on gentle ground (barchans on any rock and steeper ground) and the 20 m texture calms under them; dune sand is sand ground. Drawn as the Atlas does: slip faces in darker sand, a crest line on their edge, barchan bodies outlined. User rules (5 Dec): **streams go around dunes and never carve through them**, so the sand thins out along every stream line over a corridor that widens with the dunes' height (about 4 times their height plus 80 m) and no barchan stands in a stream's way (a later trial that drowned the dunes near washes was judged worse by the user and dropped, TRANSMISSION 254); drainage lines with no stream are left, and dunes dam them. **Cliff marks exist only on rock**: no cliff line or tooth on sand, soil or a buried crest (the Atlas rocky-desert render draws cliff teeth on dune and pan edges; that is not ported). Proposed by Claude: the Atlas draws one wind and one type per sheet, so here the supply, the number of winds and the type are smooth fields (rain and rock averaged over about 3 km, winds a slow noise), the wind blows from the west (the world's rain wind) turning by up to about 25° by region, types blend where they meet, crest spacing is fixed per world, and the slip-face slope is set per type (0.1 to 0.24, within the Atlas's 0.1 to 0.28).

**Dunes leave steep ground (C2 review, 12 Dec; Proposed, TRANSMISSION 336).** Dunes are laid from the 100 m slope, so a scarp carried only by the 20 m ground had linear dunes running up and over it. On the 20 m bare ground the sand now thins out from a slope of about 8° (0.14) and is gone by 14° (0.25), read as the steepest slope around each cell, so a dune stops at a scarp's foot and starts again past its lip.

**Gallery forest follows the banks (C3 review, 12 Dec; Proposed, TRANSMISSION 337).** The savanna's gallery belt no longer widens and breaks by noise alone. It spreads over banks within about 1 to 4 m of the water (up to about 250 m more, as far as the ground stays that low), widens on the inside of bends (point bars) and narrows on the outside (cut banks) and on high banks. Grass glades break it only where the bank stands high.

**Stream forest and jungle-edge ravines (E13; approved by the user 15 Dec, values Proposed, TRANSMISSION 406).** A forest belt along a stream is never a tube of one width: its edge is broken at every scale down to about 30 m, its reach swells and shrinks along the stream, and it opens by degrees from closed forest at the water to scattered trees. Where raised soft rock meets the jungle's margin (from about 1,220 to 1,330 mm of rain), short ravines about 30 to 60 m deep bite into the edge, with soft rims and damp forest inside; the top between them stays whole. Limestone, mountains, domes and the drier open savanna have none.

**Dried lakes (16 Dec; values Proposed, TRANSMISSION 408).** In warm desert a lake dries to a salt pan as a whole or not at all, from its mean rain (under 280 mm) and warmth. Its shore sways by up to about 200 m in open flat country and not at all among canyons, and dunes thin out over about 150 m towards it.

**Alluvial fans read on the map (C5 review, 12 Dec; Proposed, TRANSMISSION 338).** A fan's gravel holds open woodland: forest on a fan has about half its density. The fan is drawn with a tan gravel stipple of coarse and fine dots (12 px grid, about half the cells), where the old sparse dots did not read.

**Hard-to-soft fronts in dry country (A10, user, approved 15 Dec, TRANSMISSION 405; values Proposed).** Where hard rock stands clearly above soft beds (rain under about 650 mm, no frost or glacier), the range ends on a short break in slope (about 300 m) over a calmer piedmont, whose width varies from about 0.5 to 2 km. Crystalline and volcanic fronts are cut into branching ravines and spurs; limestone never is: its water sinks and its ledges follow the beds. Badlands mostly start below the piedmont, with a frayed edge and tongues that climb to the range in places. Some fronts run nearly straight, others are deeply notched, a few stay blunt.

**Badland kinds and pinnacle valleys (user, validated 15 Dec, TRANSMISSION 402-403; shares and sizes Proposed).** Replaces the kinds and shares listed in the older entries below. One kind per region of about 5 km, weighed by relief and rain: *dense* and *open* gullied ground broken into spurs of 100 to 400 m; *knobs* (packed irregular knolls, a little longer along the grain); *scarp* (one scalloped plateau edge 45 to 110 m high over a nearly flat basin with a few clay cones); *coulees* (a whole flat upland cut by a few branching valleys, mostly on gentle relief with some grass). Most badlands are pockets in plain steppe ground; about a third of the regions stay broad. *Pinnacle valleys*: erosion opens a short valley from a permanent stream or river into steep soft ground, dry or forested, with earth spires on its sides and head and plants on its floor.

**No tilted-bed badlands for now (user, 12 Dec, TRANSMISSION 340).** The striped badlands (dipping hard beds standing as parallel ridges) looked strange and are switched off: their regions become classic eroding badlands, dense or open gullies. The user will gather satellite and topo views of real badlands to choose a new model for badland diversity.

**Pines and shrubs in badland gullies (user, 12 Dec, TRANSMISSION 341 and 342; values Proposed).** Where the climate allows (over 250 mm of rain, mean temperature -2 to 24 °C), some badland gully bottoms (cut more than 4 m, lying below their surroundings or gentler than 17°) keep soil instead of bare clay, in scattered patches. The gully water only lifts what the climate around allows a little (user): where the land around holds no forest, thin scrub with scattered pines; a closed stand of pines only where the climate is close to forest. Dry badlands stay bare.

**Backswamps (C6, user 12 Dec, TRANSMISSION 343; values Proposed).** A big river's floodplain is wetted by its floods, not by the rain: on river alluvium within about 500 m of a river 10 m wide or more, the wetland climate limit drops to 250 to 450 mm of rain, so floodplain marsh, swamp woods and ponds form in drier country too.

**Mesas and buttes stay rare (E14, user, 15 Dec, TRANSMISSION 398; Proposed).** A 15 km regional noise decides where remnants may stand, so some regions keep mesa country and most have none (Desert G2: about 144 buttes and 27 mesas, from 790 and 85).

**Mesas and buttes (M1 step 2c-4b, 5 Dec).** Ported from the Atlas mesa block (biomes.html ~3195, `strata`; landmark reference "Mesas and buttes") in `dry.rs`: on soft beds and limestone in dry country with some relief (`mesaK = (soft + limestone) × smooth(600, 300, rain) × smooth(80, 250, relief m)`, from 0.08), flat-lying beds every relief / 4 (25 to 90 m) make stepped tables, and hills cut by the levels stand as buttes; crystalline and volcanic rock keep their ground. Each bed has a flat cap, a cliff at its edge and a talus slope below; caps break at different places on each level (one strength noise per bed, as the Atlas), and levels wobble a little. Proposed by Claude: the Atlas adds steps that roughly double its relief, which the validated 100 m pass does not allow, so the height goes through a stair instead (it keeps the relief, and since it only reorders heights it makes no new hollow and no stream is dammed); the mesa strength fades over about 250 m at a rock contact. A cap's cliff is bare rock and is drawn as a cliff line along the cap's top height even where the 20 m slope stays under the cliff threshold (a 30 m cliff spans one 20 m cell); the core marks those cells (`cliff.u8`) and gives the top height (`cap.f32`). This is also the way to draw the limestone cliff bands of W21. **Where (user, 11 Dec; values Proposed):** flat plates belong to warm, worn-down country. None under a yearly mean of 5 °C (full from 10 °C), none within 4 km of a crystalline massif (full from 12 km) except in hot country (from 9 to 13 °C), where they reach its foot. Elsewhere limestone is folded and soft beds are tilted. **Tables, buttes and tepuis (review E3, 13 Dec, TRANSMISSION 370-371; Proposed, from the user's maps):** bed caps step only on ground above its surroundings (the 100 m ground against its mean 600 m around) and about half the beds are too weak to stand, so slopes no longer carry long even steps. Lone tables (400 m to 1.3 km) and buttes (80 to 250 m) stand on high ground in mesa country, a jittered 2.5 km grid: drawn out along their own axis, tables cut by rounded bays, up to three buttes standing off each; a flat top 0.7 to 1.7 bed spacings over the highest ground under it, tilted, with swells of about 10 m (user), a rim cliff and a talus skirt; clear of drainage from beyond, so no stream is dammed. A dry table top is bare rock with boulder and sand patches, no dunes, no plants (user). Tepuis, the jungle mesas: rare, in hot wet country on high ground, 0.9 to 2.3 km in radius, 180 to 500 m high, a sheer wall of half the height over a steep forested talus, a rough top with bare sandstone; streams rising on them fall over the rim. Low tables and buttes (under 100 m) are about half the time breached by a collapsed rim, a rubble ramp of about 17 to 45 degrees from the foot to the top (user, 14 Dec; share and width Proposed). No tower or cone karst on a tepui's top or wall (user, 14 Dec). **Mesas and buttes must stay rare** (user, 14 Dec, TRANSMISSION 381): a special landscape, not a common one.

**Water and erosion at 20 m: the detail pass (M1 step 2, 5 Dec). Proposed by Claude and accepted by the user after validation (TRANSMISSION 258), asked for by the user (notches and stream carving keep coming back; find a durable solution before going on).** Diagnosis: the 100 m river network fixes every stream from 1 km² as a line, with its water level read on the 100 m surface; the 20 m relief (texture, rugged mountains, mesa steps, dunes, landforms) is added on top with no erosion, and each stream is forced through it by a bank clamp. That makes V notches in bumps, U troughs in sand (W29), notched mesa steps (W33), smooth walls with no gullies, and streams that ignore the 20 m relief; every new structure has needed its own corridor, gap or fade beside the streams. Principle: each scale decides the water it can resolve, and water is always traced on the surface it runs on, after erosion has shaped that surface (the Atlas tile order). The pass, at 20 m:
**Rivers and lakes are one water (user, 6 Dec, TRANSMISSION 276).** Rivers take the lakes' fill and border colours (fill #A9D0E0, border #4F8FC0), and the map draws water in a strict order: land, lakes and sea with their shore line, river borders (never inside a lake), river fills, seasonal streams (dashed). A river line runs into the lake it feeds, so its fill covers the shore line at the mouth and the two waters merge. A stream too narrow for a fill (under about 1.6 px across) is drawn in the border colour, like the shore line.

**Detail pass, water fixes and smooth drawing (user, 6 Dec, TRANSMISSION 262; validated after pictures).** (1) Water passes through lakes and ponds as at 100 m (every lake spills), so a lake's outflow carries its whole basin; the sea, the trunks and the sheet edge end a routed course (a trunk carries its own flow, so no duplicate stream runs beside it). (2) Courses from the 100 m pass draining 3 km² or more (the Atlas valley rule) guide the routed streams: on the routing surface only, a 2.5 m groove along the course, and the course snapped to the lowest cell beside the line and made lower than its surroundings, always descending; the guide lets go where the 20 m ground rises more than 10 m over the course (a spur is not cut, the river takes the real valley). (3) The cover reads its stream banks, green bands and oases from the water finally drawn (trunks and routed streams), so vegetation follows the rivers on the map. (4) Drawing: nothing is drawn from a cell's square: heights through a cubic B-spline (no shading facets), every border (ground cover, ice, water) from a Catmull-Rom interpolation of the cells, lightly frayed by noise; water with smooth shores and a thin darker shore line (OSM); rivers as smooth lines at their true width (wide rivers too), seasonal streams dashed by true length; one cliff ink everywhere, the high mountains'. The world data does not export water shapes yet (planned with tile baking, step 4); real height steps in the data (snowfield edges, W25) remain.

**Oxbow lakes join the lakes they touch (review B5, 12 Dec; values Proposed).** On the detail pass an oxbow lake that touches a pond or a small lake, or comes within 40 m of it, merges with it: the group becomes one lake at the higher water level, and the oxbow is no longer drawn as a separate crescent over it. A lone oxbow keeps its crescent.

**Thaw lakes have three looks (review B3, 12 Dec; values Proposed).** On the continent the look is chosen by region, not per sheet: **ragged** where at least five of nine points within 1.5 km are crystalline rock (shores scoured along the grain, arms running with the long axis, low rock islands in lakes over 100 m across); otherwise **oriented** on about a third of the ground (long ovals, 1.25 times longer, width 0.3 to 0.5 of the length, all within a few degrees of one axis, smooth shores); and **lobed** on the rest (near-round, 3 to 6 scalloped lobes plus a rough edge, any orientation). Lobed lakes may run into a lobed neighbour (half of the close pairs): the cluster becomes one water at the lowest level of its members and shares their state (lake or drained basin; no pingo on a merged basin).

**River bends and oxbow lakes (review C1 and C9, 12 Dec; values Proposed).** A river now wanders as one line along its whole course, across the junctions where smaller streams join it; before, it was cut at every junction and its bends faded out at both ends of each piece, so a big river with many tributaries ran nearly straight. The junctions move with the river and the side streams' last stretch follows. Two streams share the gap between them by width (80% of it in all; a big river takes most of it, a small stream beside it little; two of a size 40% each, as before). Where two streams would cross, the smaller one wanders less, by halves, and at the third time runs its plain course; the bigger one gives way only after that. Bends on open floors swing a little wider (up to 0.3 of the bend length, at most 200 m). Measured sinuosity of rivers 30 to 60 m wide: 1.17 to 1.26 (Flat temperate 2), 1.22 to 1.37 (Flat temperate). Oxbow lakes vary more: radius 0.14 to 0.5 of the bend length (up to 280 m), arc from a third of a ring to a near-closed one, and drawn 0.6 to 0.8 times the width of the river that left them (at least 14 m). Old banks (meander scrolls) were tried and left out for now: drawn from the network line they fell off the drawn river.

**Oxbow lakes as lakes (review C1/C6, 12 Dec; user model, values Proposed).** The user took the oxbows of the big temperate river, where they merge with the plain's ponds into wide, lobed lakes, as the model for every river. Each oxbow keeps its crescent but now also has two to six bays: round bulges, on either side of the crescent, from the channel's width up to about three times it, each kept only where it has room (clear of streams, other water and higher ground). Every oxbow is drawn as lake water with a lake shore, not as a line, whether or not it touches a pond. A crescent with an inner bay can hold an island. An attempt with sine-generated horseshoe loops was dropped: the user wanted the big river's look.

**Braided rivers (review C10, 12 Dec; values Proposed).** Along each braided stretch (gaps under 300 m do not break it), two to six threads, one per 80 m of bed, weave across the whole gravel bed: each keeps to its own lane and wanders out of it over 1.5 to 3 bed widths, crossing its neighbours and the main channel, where they meet and part again. They follow the bed's own line (the course averaged over 500 m each way), not the main channel's kinks, stay within three quarters of the floor width on each side, and leave the main channel and rejoin it at both ends of the stretch (over 300 m, or a sixth of a short stretch). Threads are 0.35 times the river's width (4 to 25 m) times 0.45 to 1; one in four runs only part of the year. On the bed the main channel is drawn up to half as wide (its water is shared) and swings less (its bends are cut by the braiding, as before, and its small drift too). Replaces the lenses beside the main channel. The several-kilometre braided belts of the biggest rivers need rivers this world does not grow (see C11). A braided bed narrows to a point where it starts or ends along a river (over its first and last 30 points of line, about 600 m), instead of ending in a round cap (user, 12 Dec).

**Large rivers and river islands (review C11, user 12 Dec: "a bit of both"; values Proposed).** On G3 worlds a river from beyond the map rarely enters wide: a quarter of through rivers in the wettest country (fewer as rain falls, none in dry country) enter 150 to 600 m wide, mostly near 150 to 250 m. Islands: on floodplain and plain stretches of rivers 40 m wide or more, a lens-shaped island splits the river in two arms, by chance (a quarter of places at 40 m, three quarters from 300 m). An island is 6 to 12 river widths long (0.4 to 3.5 km), up to 25 to 60 % of the river's width across, and set a little off-centre; each arm is half to two thirds of the river's width. Islands stand 1 m over the water and carry the plants of the land beside them (forest, rainforest, swamp forest): no sand bar or meadow strip. No island where the river bends tightly (bends read over 300 m) or turns more than about 35 degrees along the island, nor where the river falls more than 3 m a km. Islands run along a river's whole course, past side streams under half its width (a side stream ends at the island's shore). Spacing (user, 12 Dec: more random, some rivers with very few, series allowed): each river has its own island richness (0.15 to 1.55 times the chance); a third of islands have another close behind (a series), the others a gap of half to several island lengths, now and then very long. The arms have banks as the river does, and sand bars on some of them.

**Map edges and dome country (user, 12 Dec; Proposed).** On the 100 m pass (G3 only), little water gathers near a land edge, so a strip about half a kilometre wide stayed uneroded and the relief ended along a straight line at the edge. Within about 1 km of a land edge (a ragged width, 0.7 to 1.3 km) the ground is brought down to the slope of the ground further in carried on outward, fading inward; only lowered, and not where the sea lies behind. The rainforest domes and their 5 m contours showed their country as a round patch: the domes' strength and the 5 m contour limit (relief under 112 to 208 m instead of 160 m) now get a ragged edge from noise at 1.2 km and 300 m.

**Gorges, three kinds, carved only (user, 6 Dec, TRANSMISSION 263; validated after pictures).** This replaces the gorge walls of 2c-3 above (no ground is raised beside a cut gorge: it built a ridge in the massif). Each river's gorge stretches are one of three kinds: **slots** with a floor of 6 to 20 m (a third of rivers), **medium gorges** of 30 to 80 m, and **wide gorges** with a walkable floor of 100 to 250 m beyond the channel on each side, widening and narrowing along the river. Medium and wide gorges are cut into the ground as it stands. A slot keeps a rim restored up to its brink, never above the ground further out. Profile (the Atlas form, not a U, which belongs to glacial troughs): a flat floor at the water level of the nearest river point (never below the river, so the river never runs on a ridge and no stream forms beside it), a talus foot at about 35° on gorges with a floor, then a near-vertical cliff to the brink, cut at full strength. Where a gorge fades, its cliff leans back and its floor narrows; the cut never weakens into a rounded wall. The wall line is irregular: spurs and bays of 100 to 200 m and a ragged edge of a few tens of metres. On the 20 m tiles, slopes steeper than about 51° (1.25 in 1) are bare rock, so gorge walls draw as cliffs. Limit: the walls are as high as the 100 m valley is deep at the gorge, lower than the Atlas's 180 to 450 m where the valley is shallow. Decided by Claude (user's delegation, 6 Dec): no gorge cuts below the 100 m river level. A stretch falls only about 15 m over its length, so lowering it alone gains little, and more would change the river below, which is the validated 100 m pass. **Proposed:** place gorge stretches where the 100 m valley is already deeply cut, and let them run longer, so walls reach Atlas heights. A stretch needs its rims at least 8 m over the water on the 100 m pass (user, 12 Dec; was 15 m, which left only a few km of gorge per world; now about twice as much).

**Gorges in G8 (user, 23 Dec, TRANSMISSION 507, 508: the even cliff bands along rivers are unnatural, to be smoother; values Proposed).** A gorge is as deep as its river can cut (about 100 m for a stream 7 m wide, 300 m for 20 m; in a few places a world up to 2.5 times that) and deepens little by little from its head. Every river that runs well below its ground, in a gorge or not, has one kind of deep valley: a floor that widens and narrows (4 to 64 m on each side), a wooded foot, here and there a cliff part way up, a slope again and a rounded brink. The cliffs are longer and higher in the rare deep gorges. The three kinds of gorge above (slot, medium, wide) and their near-vertical walls stay in G7 and older worlds only. Canyon country keeps its own canyons.

**Dry country: salt pans, canyon networks, rivers lowered into canyon country (user, 6 Dec, TRANSMISSION 264; validated by the user, TRANSMISSION 267).** **Salt pans:** a hollow that the detail pass fills flat in country under 280 mm of rain becomes a salt pan when it covers 1 ha or more, is at least 0.5 m deep, lies outside dune fields (Atlas panM: no salt between dunes) and has no all-year river beside it (design: pans form where washes end); drawn as a flat pale grey-white floor. **Canyon networks** (Atlas ~3427, landmark reference "Canyon network"; the user allowed canyons to cut below the 100 m surface): a detail-pass step after the surface features and before hollows and streams, on raised dry plateaus (Atlas canyK: rain under 520 mm, limestone or soft beds, 800 to 1400 m) that are also hilly (local relief from about 120 m) and outside dune fields (user: no canyons on flat ground by the sea among dunes). Main canyons start where a stream drains 0.4 km² (the Atlas's 0.12 cut nearly every gully of the eroded 20 m ground); side canyons from 0.12 km² where they join a main canyon within 1 km, so the network branches as on the Atlas sheet. Depth relief/2 + 80 m (80 to 260 m) times the strength, deeper downstream with the log of the catchment; half-width 40 m and more, floor a third as wide; laid along a warped copy of the stream paths (150 m over 600 m) so canyons wind; walls stepped on beds of about 32 m. No cut goes below a river or lake within 300 m (easing off by 600 m), so a river never stands on a causeway over a canyon, and a canyon reaching water is filled up to it. **Rivers lowered into canyon country** (Proposed by Claude, accepted by the user): after tracing, a river in canyon country may sink by up to the canyon depth, never below its graded profile (the slope a river of its width keeps up from its base level: about 1% at 6 m, 0.3% at 20 m, 0.1% from 60 m); a pass downstream keeps every river descending (at least 1 m per km where lowered; rivers at their own level are left as traced), a side stream lowered less hangs above the main river at the junction, lakes keep their level. Main rivers in canyon country then run in a canyon cut down to their water. Only river levels change; the 100 m heights stay. On the dry test world W3 no main river crosses canyon country, so the effect there is small. **Gorges sink too** (TRANSMISSION 265): where the valley style is a gorge of strength k, its river sinks toward the Atlas gorge depth, (0.6 + 0.4 k) × clamp(0.6 × relief, 180, 450) m, but only as far as the river falls within 3 km below it, so it is back at its own level within that run; the valley styles are then read again on the lowered rivers. Gorge walls on T20 W1: 100 to 430 m. **Canyon rework 2** (user, 13 Dec, from OpenTopoMap canyon views; TRANSMISSION 348; values Proposed): how densely a plateau is cut varies by region (patches of about 4 km): from a web of canyons (from about 0.35 km², side canyons from 0.03 km²) to a few lone canyons (from about 1.9 km², side canyons from 0.9 km²). Side canyons are also eaten back into the plateau by headward sapping: from a canyon at least 30 m deep, every 250 to 700 m of its length (closer where the plateau is cut densely), a short canyon 150 to 700 m long leaves it square to its course, winding a little and shallower toward a rounded head, and stops before another canyon or water; it is cut by the same stepped walls. Some dry plateaus (patches of about 5 km) are cut by wide flat-floored wadis between cliff-rimmed mesas: the floor widens by 30 to 120 m each side, more downstream. Canyons in the wetter margin (from 450 mm) get fewer hard beds, a narrower floor and steeper soft slopes, and no cap-rock rim. A wet canyon country as a regional style (forested canyons on raised plateaus in any climate) was tried and dropped: it turned ordinary mountain valleys into canyon rims; wet gorges are left to the river gorges. A sand supply blocks canyons only on gentle ground: on a plateau with more than about 200 to 300 m of local relief no dune lies, so its canyons stand (TRANSMISSION 349). Canyon floors are smoothed over about 80 m, so a wide floor along a sloping stream descends evenly.

**Salt pans in cold country, and rivers above their floors (user, 11 Dec; values Proposed).** Salt pans form only where the year averages at least 4 °C. In colder dry country a hollow holds a lake where it is at least 6 m deep, and the rest is tundra. A valley floor is never cut below its own river. A main river fills low ground within 200 m of its banks with sediment, and valley floors lean towards a steep river, so side streams join it instead of running beside it.

**Badlands under a rim (user asked for the dry-country landmarks, 6 Dec, TRANSMISSION 268; accepted for now, TRANSMISSION 270).** A detail-pass step after the canyons, ported from the Atlas build (~3292; landmark reference "Badlands under a rim"; the Atlas sheet uses 20 m cells like the detail pass). Where: soft rock, rain under 700 mm (full from 350), local relief from 40 m (full from 200), not in dune fields, giving way to strong canyon country (`dry::badland_k` over 0.12, frayed edge). The Atlas draws one kind per sheet; here each region of about 5 km (borders warped so they meander) draws one kind: dense (34%), open (28%), tilted (20%) or scarp (18%), its rim level (a local height quantile of 0.42 to 0.72) and colour set. The upland above a wandering rim is flattened (a hard cap); tilted beds stand as parallel ridges 225 to 475 m apart; a scarp drops the ground below the rim by 60 to 220 m; gullies are routed three times over roughened ground and cut below the rim by the log of their catchment; wash floors keep a little roughness. No cut goes below the nearest water, so gullies drain and do not become ponds. Map: bare clay where the cut slopes are steep, in the Atlas colour sets (pink, red, grey, cream, ochre; red or ochre in hot country and on scarps and tilted beds), coloured beds along the levels (along the dipping beds on tilted ground), rills as fine lines in the hollows. Bare clay covers the slope rock; a mesa cliff stays rock. No salt pan forms in badlands. Not yet: darker, solid washes on badlands (Atlas v36), hoodoos under pink rims, turf and pines on badland flats where rain allows (gentle ground keeps the normal cover).

**Rocky desert: rock ridges, sand tails, ring structures (user: continue the landmarks, 6 Dec, TRANSMISSION 269; accepted for now, TRANSMISSION 270).** Two landform kinds ported from the Atlas (~3487; landmark reference "Rocky desert" and "Eroded ring structure"), added on the eroded ground like the other landforms and opened at every stream (water gaps). Where: the Atlas fires on 45% of its sheets under about 250 mm of rain (full under 120 mm), weaker on soft rock; here on 45% of the regions of 5 km, by the same rule. Each such region draws 2 to 5 rock ridges along the tectonic grain (±14°): 2 to 5 km long, 20 to 65 m high, 30 to 70 m wide, gently bent and wobbling, broken into segments, tapering at the ends; bare grey rock with crest ticks on both sides. Sand gathers behind each ridge: off the rock, the first ridge met upwind within 1.3 km leaves up to 6 m of sand, less the farther it is, drawn as sand from 1 m. **Ring structures** (Proposed frequency): an old dome worn into two concentric ring ridges (radius 0.6 to 1.1 km, 35 m high, a little squashed, roughened, flat centre; user, TRANSMISSION 270: irregular, the radius wandering by about 12% and the height varying around each ring, breached by gaps, always at least one so the centre drains). Ridges vary in width and height along their length and have rough crests (user, TRANSMISSION 270). The Atlas puts one on half of its rocky-desert sheets, which would give dozens per world; here a quarter of the regions try one, on the flattest open ground within 2 km of the region centre (relief under 300 m, no mesa country), so the rings stay rare: 2 on the dry test world W3. Only on ground that suits them (user review, 11 Dec; Proposed): a ridge keeps its longest stretch at least 350 m from the sea and lakes, on gentle ground (slope under 0.2), off mesas and canyons and clear of the landforms already placed, and is dropped if under 800 m are left; a ring needs land all round, 1.8 km from its centre.

**Karst: tower karst, dolines, swallow holes, dry limestone hollows (user: go 2c-4c, 6 Dec, TRANSMISSION 271; built; accepted for now, user 6 Dec, TRANSMISSION 272).** Ported from the Atlas (`karst.rs`). **Tower karst** (~3201, landmark reference): limestone under hot heavy rain (towK = limestone share × smooth(16, 21 °C) × smooth(1100, 1700 mm) above 0.08): towers every 310 m, jittered up to ±125 m, 80 to 160 m in radius, (70 to 190 m) × towK high, steep-sided (profile (1 − d/r)^0.55) over flat floors, on limestone cells only, opened at every stream. The Atlas adds them before erosion and lets them resist it; here they stand on the eroded ground (Proposed: same result, erosion cannot wear them). **Dolines** (~3507): on limestone outside tower karst (towK under 0.3), about 3.4 per km² of full limestone (a seeded grid of 150 m, one in thirteen kept), 20 to 50 m in radius, 8 m deep, on gentle ground (slope under 0.25), not where a stream already drains 1 km², not within 400 m of a river; drawn as a small ellipse outline (#8C7B63). A doline is a sink: the hollows step leaves it open and the routed streams end in it; one that would swallow more than 0.12 km² is filled back so real streams carry on (Atlas ~3758). **Swallow holes:** a doline where a routed stream ends, drawn as a blue funnel with a dark dot (Atlas ~4088). **Dry limestone hollows** (Atlas karstFill, design v46): a hollow that is mostly limestone holds no pond and is filled dry, unless it covers 700 cells (28 ha) or more, which may keep a lake like a flooded polje. On W1 (T20 P900): 7,303 dolines, 172 swallow holes, 14 km² of weak tower karst; on its hot twin T28 P1800, 1,640 km² of tower karst.

**Resurgences (user, 15 Dec, TRANSMISSION 399; rules Proposed).** On limestone in wet, not cold country (600 mm of rain or more, warmer than 2 °C at sea level), a permanent stream 2.2 m wide or more can come out of a hillside where its slope eases sharply: the ground rises 40 m or more within 200 m, the whole course above is limestone and joined by no side stream, and the spring sits at least 150 m above the stream's mouth. The course above runs dry and the stream starts at the spring (blue ring with a short spout). Dolines on the upland above (higher than the spring, within 2 km of the dried course) make one about twice as likely; they are not required, since caves placed later under the karst pavement can feed a resurgence (user). One per stream, none within 1 km upstream of another. Useful for later caving: a resurgence is a cave mouth candidate.

**Karst, second pass: blind valleys and dry valleys, karst pavement, dolines in the hollows, dry limestone hollows (user: go further, 6 Dec, TRANSMISSION 272; accepted for now, TRANSMISSION 273).** Ported from the Atlas hand-made sheets 8 (cave zone, ~1013) and 26 (limestone massif, ~1135), which the procedural Atlas lacks. **Blind valleys** (`karst::blind_valleys`, a detail-pass step after the dolines): a stream draining 0.25 to 2.5 km² that comes off other rock onto a limestone mass (share 0.6 or more, outside tower karst, 300 m or more from any river, the limestone holding the next 600 m of its course) sinks 60 m in, at a swallow hole; one contact in 0.6 is kept, holes 600 m apart at least. Its floor is dug 8 to 14 m below the old valley floor at the hole, falls to the hole from upstream (6 m/km, the Atlas slope) over up to 1 km, and rises gently beyond it (2 m/km) until it meets the old valley, which carries on as a **dry valley** below; a narrow flat floor between straight walls whose width wavers (70 to 140 m; Proposed: the Atlas bowl profile is replaced, no U outside glaciers). The hole is a sink for the hollows and streams steps and is drawn as a larger blue funnel alone (Atlas cave zone). **Karst pavement** (lapiaz, Atlas limestone massif): a new ground type, `lapiaz` (row 23 of ground_types.csv), on limestone above the tree line (as on the Atlas massif; not in dry lowlands, where it would replace the grassland), on ground gentler than a face (slope under 0.45), out of the drainage lines (the combe floors keep their turf), in patches (about half the ground), never under glacial or river deposits; bare, drawn as the rock fill with short joints along the tectonic strike (Atlas: a 25 m grid, 55% kept, #8E8577). Its game effect is the design's broken rock (HK3 Hiking 70 to 80): crossable at any level, far slower and with more passive injury risk before that step (user, TRANSMISSION 273); mobility weight 0.3 at the step (Proposed). **Dolines in the hollows** (Atlas limestone massif): a candidate spot not 2 m below the ground 100 m around is kept one time in five, with four times the candidates, so the density stays near the Atlas's but dolines gather in hollows and combe floors. **Dry limestone hollows** (Atlas KDRY): cells of a limestone hollow filled dry are marked, and the cover puts no marsh on them. Ground codes for salt pans and badland clay now follow their rows in ground_types.csv (10 and 9; they were off the table). On W1 (T20 P900): 7,281 dolines, 303 swallow holes in dolines, 38 blind valleys, pavement on the high limestone massif (window 47 53).

**Dolines by size and climate (E6 review, 14 Dec, TRANSMISSION 380; accepted by the user, values Proposed).** A doline is a bowl with steep sides and a flattish floor (profile exp(-(d/r)^4)), as deep as a third of its radius, 8 m at least, 45 m at most. Most are 25 to 60 m in radius; one in twenty is a great sink of 90 to 160 m that may swallow its neighbours into one hollow. Climate (100 m grid rain and warmth) scales them: hot wet karst (800 to 2,000 mm, 10 to 22 °C ramps) is up to 1.5 times wider, with one great sink in five and up to 2.5 times as many dolines; dry (under 250 to 500 mm) or cold (under 4 to -2 °C) karst is 0.7 times as wide and 0.6 times as dense.

**Volcanoes: edifices, ravines, lava flows, lahars, ash (user: go further, 6 Dec, TRANSMISSION 274; built for review).** Ported from the Atlas volcano block (~3147 to 3190, lava ~3481, lahars ~3922, ash ~3928; landmark references 17 to 19 and 32) in `volcano.rs`. The world map's edifices (strato, cone, shield, caldera; domes excluded) become vents at their real size; calderas get one or two young cones on the floor or rim; about 13% of small cones become maars and 13% of young ones lava domes; 45% of cones are breached; 35% of dormant or old stratovolcanoes have a collapsed flank (amphitheatre near the top, 50 to 100 hummocks at the foot). **Bodies** (Atlas profiles: cone with a crater at 0.3 of its radius, strato `h × (1 − u)^1.7` with a small summit crater, shield, maar bowl with a tuff rim, lava dome, caldera with its rim at 0.38 and a flat floor at 0.42 of the height) replace the world map's 1 km stamp in the 100 m pass, and the ground under a body is volcanic rock. Large edifices (stratovolcanoes, shields) are added before the 100 m erosion, as in the Atlas, with their ravines averaged over each 100 m cell, so the erosion joins ravines and rivers into one network (user review 6 Dec, TRANSMISSION 275: with them added after it, rivers ran side by side, crossed ravine ribs and dammed valleys). Proposed: cones, maars, lava domes and calderas are added after the 100 m erosion, which runs on the world map's 1 km valleys and cut young cones and maars away; their ravines go into the 100 m surface with them; a cone in a valley dams it. **Fine parts** in the 20 m tiles, before the detail erosion: radial ravines (two sets of ray-aligned grooves, the second taking over down the flanks; depth = kind factor × (5 + 45 × age) m × wetness × min(1, h/700)), hummocks, dome ridges. Proposed: where vents overlap, one roughness for the sum and the deepest ravine (not the sum, which made false ponds). The tiles swap the 100 m sampling of the ravines for the exact ones, except within about 150 m of a traced river, which keeps the trough it was traced down (Proposed). Proposed: summit craters are filled for the detail erosion and dug out after it, so the hollows step gives them a lake or a dry bowl. **Lava flows:** young vents (active or dormant, not maars or domes) send 2 to 3 flows down the steepest descent of the 100 m surface, with a wobble, spreading from 30 to 150 m wide in lobes; the flows are about 3.5 m thick and laid on the eroded ground. **Fresh lava** (ground `lava`, Atlas fill #C9C1BA with rough dots): on the flows and within about 0.4 of the radius of an active vent (0.22 of a dormant one), as in the Atlas; on a large young stratovolcano this bares its whole summit cone. Its edge is ragged, not a circle (user, 6 Dec, TRANSMISSION 276): lobes of half the cap's radius (±40%), a wobble of a few hundred metres, and a speckled fringe from 0.8 to 1.25 of the radius where lava patches and the ground around them mix. **Lahars** (Atlas ~3922): below active and dormant strato, caldera and shield vents (0.3 to 2.2 radii), valleys draining 0.3 km² or more get a grey floor of ash and boulders (ground `ash`), wider with the catchment, a detail-pass step after the streams (bake byte pan.u8 = 3). **Ash flats** (~3928): flat ground (slope under 0.1) between 0.55 and 1.7 radii of an active strato, caldera or shield, in patches (ground `ash`). Both grounds are bare. **Streams on volcanic ground** (user, 6 Dec, TRANSMISSION 277): scoria, ash and jointed lava soak water up like limestone, so brooks on volcano flanks run only part of the year unless the climate is very wet (the all-year discharge threshold is the limestone one). Geothermal fields come with the sites in step 2d. On `G2_S100_R3_T20_P900_C1_W3_Arift_D0.6_Y0.5` (rift field): 20 vents, 25 lava flows; on `G2_S107_R3_T20_P900_C1_W1_Asubduction_D0.6_Y0.5`: two stratovolcanoes (one of 3.1 km with a collapsed flank, summit crater lake and small glaciers) and a cone, 4 flows. Small cones only where a cone can stand and be seen (user review, 11 Dec; Proposed): a cone the world map put on a steep slope (over 0.35) or sunk in a valley (over 250 m below the ground 1.2 km around) moves to the best place within about 4 km, its whole foot off the sea, lakes and other small vents (a big volcano's flank is allowed: parasitic cones), at worst 1.4 times those limits; left out if none suits. On the rift test world, 7 of 16 small vents move, none is left out. **Stratovolcano tops and ravines (user review on the Montagne Pelée map, 19 Dec, TRANSMISSION 428; values Proposed).** Big cones keep a cone's top: under each large vent the 100 m pass now lays the cone on a plane fitted to the land around its foot instead of on the world map's worn-down hump (which had left a pit up to 1 km deep and a flat mound with a round summit crater ring), and the erosion wears the upper cone far less (10 % of the usual smoothing on young cones, 20 % dormant, 45 % old), so its ravines do the work. The summit crater is small and ragged, never a perfect circle. Ravine depth grows with rain: kind factor × (5 + 45 × age + 40 × rain) m, rain counting from 1,200 to 3,200 mm, so a young volcano in a very wet climate is cut by deep radial ravines (Pelée). **Summit horseshoe** (user, 19 Dec): about a quarter of young stratovolcanoes have a hollow open on one side instead of the summit crater (Pelée's Caldeira, St Helens), with a lava dome on its floor against the back wall; the floor falls towards the opening and a breach valley carries on down the flank, so it drains. Three wall styles, drawn per volcano (user): soft 30 %, medium 40 %, hard 30 % (deeper, a ring of rock walls round the back and sides with a ragged lip and a few couloir breaks; Proposed: the 100 m pass softens such a wall, so the 20 m pass gathers it back into a step and draws it as rock). Cliff-steep walls on fresh lava are drawn as rock.

**Coasts: cliffs, beaches, sand barriers and lagoons, estuaries, deltas (M1 step 2c-4e, 6 Dec, TRANSMISSION 278; built for review).** Ported from the Atlas coast stage (~3513 to ~3536; landmark references "Coast", "Sea cliffs and rocky shore", "Sand barrier and lagoon", "Estuary", "Delta") in `coast.rs`, a detail-pass step after the surface features and before the hollows (Atlas stage 7, before the water of stage 8). **Style** from the mean height and the hard-rock share (crystalline, limestone, volcanic) of the land within 400 m of the sea: sand barrier and lagoon under 18 m and less than half hard (on about 70% of such coasts), sea cliffs above 25 m or mostly hard, beaches otherwise. Proposed: the Atlas sets one style per sheet; here it is read around each point (the coastal land within about 1.5 km, on the 100 m grid), so it changes along the coast and every window agrees; the 70% is a broad noise along the coast. **Sea cliffs:** the land within 150 m of the sea rises to `clamp(0.8 × coast height, 20, 90)` m, reached 50 m from the shore, noisy along it; the face by the water is bare rock drawn as a cliff line (the mesa cap's cliff mark; bake byte pan.u8 = 6). Proposed: the raise fades from 150 to 300 m inland (the Atlas stops at once) and opens into a V notch about 100 m wide at every stream draining 0.05 km² or more and at every river, so streams reach the sea through the cliff, never ending on its top. **Sand barrier and lagoon:** a sand bar 175 to 325 m off the shore, swinging in and out by up to 250 m over about a kilometre, broken in places; the water behind it is a lagoon at most 2 m deep. Proposed: the bar follows the distance to the shore smoothed over about 150 m (so it runs in a smooth line, not along every bend of the 20 m shore); it is 30 to 70 m wide and 2 to 3.5 m high where full, and tapers in width and height into its gaps and towards river mouths, open within about 200 m of a mouth (user, 6 Dec: progressive sand banks, not blunt pieces); beach sand (pan.u8 = 5). **Shore:** on beach and lagoon coasts a beach band 35 to 85 m wide along the water, on land under 4.5 m (Atlas beachM, wider on a lagoon coast; Proposed: also on ground steeper than the old 12% limit); no dry land lies below sea level beside the sea (the 20 m shore is ragged over the 100 m surface, which left hollows below 0 at the water's edge). **Dolines** (2c-4c) keep off ground less than 15 m above the sea, where the water table is at the surface (user, 6 Dec). **River mouths:** every traced river of 20 km² or more reaching the sea gets a delta, with chance `0.35 + 0.4 × soft rock` (volcanic counts half, the land within 2 km) and never on a cliff coast, otherwise an estuary. **Estuary:** over the last `1.1 + 0.04 √A` km of the river (A in km²) the tide floods a funnel from 30 m to `0.23 + 0.0125 √A` km wide (half-widths), only on ground up to 3 m above the river far upstream and 15 m at the mouth, so it follows the valley floor. **Delta:** a fan of new land from an apex set back `0.45 R` up the river (`R = 0.35 + 0.02 √A` km), pointing out to sea, ±1.3 rad wide, to a radius of `1.5 R`, lobed at its front, rising from 0.5 m at its front to 3.5 m at the apex; 3 to 5 distributaries fan out from the apex to the sea, and the river carries on from its old mouth to the new front at its own width; the new land is marsh where the climate is wet enough (pan.u8 = 4), never beach. Proposed: on the sea the fan takes that slope (the Atlas lays it flat at sea level there), its shore is ragged at 100 m, and the channels wander about twice as much as the Atlas's. **Shore climate (fix):** the 100 m pass gave sea cells no climate (rain and temperature 0), which the 20 m reading mixed into the shore and which made land built on the sea read as desert; sea cells within 3 km of land now take the climate of the nearest land. Fjords and mangrove coasts come next (second part of 2c-4e). **Fjords (part 2, 7 Dec, TRANSMISSION 283; built for review, Proposed).** A river reaching the sea in a trough of the last cold age, among mountains (ground above 600 m within 3 km; ice spreading over low country leaves a low broken coast instead), is drowned along its trough for up to 3 + 0.5 √(catchment km²) km, 14 km at most, from 3 km² of catchment: a sill at the mouth, a basin 80 to 220 m deep inside, shoaling at the head where the river comes in; about 120 m + 12 m √A wide each side at the mouth, narrowing inland; walls of about 55 degrees above the water. Where today's glacier still fills the trough, the fjord ends at the ice front. **Mangrove coasts (part 2, 7 Dec, TRANSMISSION 284; built for review, Proposed; data rows `mud` and `mangrove` approved by the user).** On low coasts (not sea cliffs) where the year is warm (from 19 to 22 °C) and wet (from 700 to 1000 mm): tidal mudflats on the sea side, 100 to 220 m wide, bare ground `mud` (tidal mud); behind them mangrove forest, vegetation `mangrove`, over all the low ground the spring tides reach (user, 7 Dec: kilometres wide where the land allows; TD2 ranges: high spring water about 2.1 m above the sea, up to 3.5 m within 2 km of a river), filled from the sea up to 15 km inland, and at least a belt 0.4 to 0.7 km deep on land under 4 m (Proposed); salt flats in places on the land just above the spring tides, within 350 m of the mangrove (under 2200 mm of rain; salt-pan byte). Tidal creeks drain the mud and mangrove: water routed over the zone with a little noise, a creek from 0.008 km², wider from 0.04 km². A fringing reef (dashed line) about 0.47 km offshore where the year is 22 °C or warmer, more than 1.5 km from river mouths. Drawn as a pale green with mangrove arch symbols, mud with sparse dots.

**Savanna (M1 step 2c-4f, 7 Dec, TRANSMISSION 289; built for review).** Ported from the Atlas test sheet "savanna" (~1729; landmark reference "Savanna: kopjes, inselberg, sand river, waterholes") in `savanna.rs`, the cover and the drawing. **Where (Proposed):** hot lands (the region's year from 18 to 22 °C and up) with a dry season and from 450 to 650 mm of rain, fading out from 1200 to 1600 mm where forest closes. **Sand rivers:** the long dry season dries the smaller rivers: a stream needs up to 60 more units of flow (km² × m of runoff) to run all year in the driest savanna, less towards 1300 mm (Proposed), in both the 100 m and the 20 m passes, so rivers up to about 12 m wide that rise in the savanna are seasonal (a river coming from wetter country keeps running all year: flow only grows downstream). A seasonal stream from 1 m wide (about 15 km² of catchment at 550 mm) is a sand river: a bed of loose sand reaching a channel's width, at least 20 m, beyond each bank (Atlas sandBed). **Gallery forest** (Atlas galleryM): forest, density 0.75, along sand rivers and rivers, from the bed's edge out to 30 to 110 m on sloping banks; flat banks flood in the wet season, so there the belt widens up to about 350 m; the outer edge is ragged at two scales, and breaches (grass glades a few hundred metres long) cut through it, some down to the bed (user, 7 Dec; values Proposed). **Waterholes:** hollows 120 to 200 m beside a sand river, ellipses 25 to 45 m long, at most one in each 1.6 km square (at the river point nearest a point drawn in that square, so sheets agree), never on other water; a ring of trampled bare ground about 35 m wide around each (no plants; drawn as the Atlas's #E3D7BE). **Thorn trees:** the scattered trees of the open savanna are flat-topped (a wide, low crown, Atlas acacia colours), and wooded savanna patches are drawn pale (#DFE2B2). **Termite mounds:** brown dots on the open savanna, about 1 in 8 of 65 m squares (drawing). **Kopjes and inselbergs** are the tors and inselbergs of the landforms (2c-2). **Marsh (change, Proposed):** the 4 Dec rule that gathers marsh along hot lands' drainage lines (seasonal ones included) now holds only from 900 mm (wet hollows, dambos, of the wetter savanna); in drier savanna the drainage lines stay dry.

**Dry and wet savanna (user, 15 Dec; limits Proposed, TRANSMISSION 407).** The savanna has two kinds, changing from 850 to 1,150 mm of rain along a wandering border. The **dry** one (African) keeps the sand rivers, waterholes, thorn trees and termite mounds described above. The **wet** one (lower Yungas) has streams without sand beds, forest along them, round-crowned trees, and glades of grass up to about 1 km wide that open the woods on gentle ground, with ragged edges where the trees thin out by degrees. Glades also open on high plateaus of hot regions, up to heights where the year averages 14 to 16.5 °C.

**Humid tropics, multi-convex hills (M1 2c-4g, built 7 Dec, Atlas port; values Proposed where noted).** Where it is hot (19 to 23 °C), wet (1400 to 2000 mm), low (300 to 700 m of relief over about 3 km) and not limestone (Atlas jgK; geology rule `MultiConvex`), deep weathering rounds the ground into small domes packed side by side: two staggered, warped lattices, spacing 260 to 400 m (fixed for the world, Atlas: per sheet), height 0.22 × relief, 14 to 70 m, over the ground smoothed over about 250 m. Creeks breach every hollow between the domes; creek floors within a few metres of the creek (by catchment) are laid flat, and from 3.2 ha of catchment their lowest part (within about a third of the floor height) is swampy: marsh under tropical swamp forest, drawn over the closed canopy with light short blue dashes in aligned rows (Atlas JSW: 20 m dashes, one every 30 m, rows 18 m apart, every other row shifted by half; user, 7 Dec: the swamp forest must show on the map, aligned like the Atlas and discreet so the trees stay green). In this country the generic marsh is off: swamp only on those floors (Atlas: no wetland block). Domes fade out within 160 m of rivers, lakes and the sea and 40 m of streams. Rivers do not meander in this country (user, 7 Dec: meanders do not fit a country of domes): no loops, a lower irregular winding between the domes (`rivers.rs`, Proposed amplitude). The map draws 5 m contours (index 20 m) in a warmer brown where relief is under 160 m. Next in 2c-4g: drowned valleys, big rivers with islands.

**Wetlands (M1 2c-4h, built 7 Dec, Atlas port; landmark reference "Wetlands"; values Proposed where noted).** Drawn only, as in the Atlas: the ground and the rivers stay as they are; ponds are open water on the ground as it lies. Wet ground is flat (the Atlas smoothed slope under 0.035), low over its surroundings, in a hollow or near water (sea under 12 m of height, rivers within about 350 m, lakes), in a wet climate (400 to 800 mm, or 300 to 550 mm under 4 °C), not frozen hard, never on dry limestone hollows, ice, salt pans, beaches, mangrove, badlands, dunes, lahar floors or the rainforest's swampy creek floors. One kind holds in each place and sets the pattern of ponds, seasonal flats, marsh and tree islands (Atlas pattern scales and thresholds): lagoon marsh where more than 30% of the wet ground lies within 1.2 km of the sea (open water grows toward the shore), else peat mire under 4 °C (small pools stretched across the slope, strips of stunted trees), else swamp with tree islands above 15 °C and 1100 mm (islands drawn out along the slow flow), else long lakes between ridges under 750 mm beside a river of 30 m or more (on about 60% of such country, Proposed), else floodplain marsh (round ponds, wet flats, wooded levees along big rivers; ponds stay off the big river). The Atlas decides the kind and its measures once per sheet; the world has no sheets, so each measure is read in a window of about 2.4 km around the place (user accepted, 7 Dec), and the pattern turns with the regional slope in steps of 22.5°, blended, so tiles join without seams. Drawing (Atlas): marsh tint (bog paler, by the sea greener) with rows of short blue dashes (16 m, rows 22 m apart, one every 35 m, staggered); seasonal flats pale with blue hatching every 16 m and a dashed shore; tree islands green with dark tree dots. Ground: seasonal flats are clay flats with thin grass, marsh is marsh or bog (peat mire) without forest, tree islands are swamp forest. **Part 2 (built 10 Dec).** Lagoon marsh only on low, soft coasts (the coast step's beach and lagoon styles) and on ground under 8 m, never by sea cliffs (user, 7 Dec: care with height; lagoons beside sea cliffs looked wrong); the sea counts as near water for wet ground only there. Tidal creeks (Atlas): on lagoon marsh and the coastal swamp, routed on the ground roughened by a few metres, from a head draining 1.2 ha down to the sea (or the big river, or dry ground), smoothed, in slow bends, 3.5 m wide at the head to 45 m toward the sea; drawn as stream lines, left out where they cross ponds, lakes or the sea. Coastal swamp with hill islands (Atlas pripri): over 19 °C and 1500 mm, relief under 120 m, by a soft coast with a long strip of low ground (Proposed: counted as ground under 8 m within 1.2 km of the sea, where the Atlas counts flat wet ground, which the rainforest's domes leave little of): the ground under a level between the region's median and 65% land heights, capped at 8 m (Proposed), is one swamp of reeds and drowned forest crossed by tidal creeks; the domes above it stand as forested islands. It replaces the domes' creek swamps there. On the current worlds it is rare: the low coastal strip is mostly tidal mud and mangrove and the domes rise just behind it. **No straight edges** (Q1 review, 13 Dec, TRANSMISSION 350, Proposed): the wet ground's relief limit reads the 100 m relief at a warped place (about 700 m off) with a limit that wavers by about 20 m, the low-ground test compares with height quantiles over discs (not squares) and wavers by about 1.5 m, and the wet-ground count is taken over a round window; square windows had made marshes end in ruler-straight lines.

**Seasonal lakes (B6, built 15 Dec, TRANSMISSION 401).** User: coherent rather than an Atlas copy; drawn as in OSM, lake-blue hatching with no border; crooked, noisy outlines; small or large, always shallow; no separate flooded zone, which could be mistaken for swamp. Proposed values: they form on dry plains (130 to 700 mm of rain, low relief), on nearly level ground where no stream runs, about 100 m to 2 km long and most of them small, often with a second basin off one end. They gather in some regions of about 8 km and are absent from rolling ground. The floor is levelled just under the lowest ground round the shore (clay with thin grass when dry); streams end in them and none crosses one.

**Mid-mountains (M1 2c-4i, built 10 Dec, reworked the same day after the user's review; landmark reference "Rock mountains": folded limestone and worn crystalline; values Proposed where noted).** *Folded limestone* (second rework, user's Chartreuse and Bauges maps, 10 Dec). The folds lie beside the hard crystalline massifs, in strips parallel to their fronts (user). All values below Proposed. The massifs are the high rugged crystalline ground (local tops over 1.4 km, relief over 500 m); a world without one uses its highest ground. On limestone, full to about 18 km from a front and half as strong past 30 km, one strip every 3.2 to 4.4 km (one spacing per world); the valley floors lie on the local low ground. Not in dry mesa country, tower karst or the coldest summits. Each strip is a plateau or a ridge on a hard bed 90 to 250 m thick, with a soft marl valley on each side: up to about 2.5 km wide, tapering to a point where it ends, standing 0.3 to 1 km over the valleys (more near the massif, crests under about 3 km). It is tilted, mostly high towards the massif: a cliff over scree on that side, a long back slope on the other (user: a ridge or plateau with a steep cliff and scree side); or bent into a hanging trough or a vault. Built in the 100 m pass before its erosion and the river tracing, so the rivers follow the valleys between the strips; rivers draining 5 km² or more before the folding cross them in gaps 0.5 to 1 km wide. The bed resists erosion (× 0.35), the marl wears fast (× 1.35). At 20 m the bed's edge goes through a cliff profile (talus, cliff, cap), its rim notched by couloirs; a second thinner bed makes a low cliff lower on the slope in places; the plateau breaks in low steps and dells. Cliffs fade out towards other rocks. No cirques on folded limestone. *Third rework (user, 10 Dec: proposals accepted; plateaus were closed by cliff all round; values Proposed).* A great valley about 2 to 5 km wide separates the massif from the first strip, floored at the level of the rivers there; its limestone counts as marl (as the Grésivaudan). From the fourth strip outwards the ridges are closer (× 0.72), lower (× 0.65) and mostly vaults, with long lakes in some of their valleys (as the Bourget). A plateau can be reached on foot (user): the cliff holds mostly on the high side; elsewhere the rim has collapsed into a soft slope biting 250 to 650 m into the plateau, stream heads notch it, and rounded cols lower some strips by about half. Hanging troughs carry a shallow central valley; plateaus show bare karst pavement in patches below the tree line too. Strips narrow to a point. Hollows in the folds are drained by narrow valleys cut up to 300 m deep and 10 km long, except the long lakes. The 20 m cliff profile only raises ground, so a cliff dies out without a trench. No blind valleys in folded limestone. *Fourth rework (user, 10 Dec; flat highlands and round hills kept: diversity; values Proposed).* Old and new rivers (user): an old river (8 km² or more) cuts its way through the folds in a smooth V, falling evenly; a new, smaller one follows the folds: its hollow is filled with a floor sloping to the outlet, or, one in three where it is 0.3 km² or more, left to hold a lake. No shelf under or behind the cliff's rim: the second low cliff is gone and only the cliff's place in the bed wavers. *Worn crystalline* (Atlas midK): on crystalline ground of medium relief and tops 900 to 3100 m that was not cold, the 20 m bumps are flattened on the upper part of the relief (rounded summits and shoulders), alpine sharpening is mostly off (already in 2c-4a), and bare rock needs a steeper face (up to 1.64 times the usual limit). *Tarns* were built here, then dropped (user, 11 Dec): lakes lie in the glacial valleys instead. *Glacial valleys* (user's Écrins maps, 10 and 11 Dec; values Proposed): only in crystalline massifs, the ice of the last cold age digs the 100 m ground. It gathers where that age was well below freezing, with more or less of it from place to place, so valleys differ in length and end at all altitudes; it crosses low ridges, so valleys run aslant into each other. Each has a U floor 100 to 400 m wide, deep by its ice (up to 1 km), and walls near 40° that meet in sharp ridges; two heads in three have a shelf behind a steep lip, and side valleys hang up to 300 m over the trunk. *Glacial lakes*: three valleys in five may hold one behind a rock bar, on the shelf or the floor, 0.5 to 1.3 km long, where no ice is left; meltwater lakes lie under glaciers (three tongues in four). Outside crystalline rock a cirque bowl under a cold peak opens where the ground falls most, with ramps on one side, and holds no tarn. *Diversity* (user, 11 Dec): glacial valleys mix with other shapes. Some parts keep their old shape, barely deepened; some carry irregular spurs; some have rounded summits; some have a horn where crests meet (Proposed: 100 to 200 m over the crest). Valleys stand 0.8 to 1.9 km apart; on broad cold ground (ice cap country) they are outlet lobes with plateaus and low domes of ice between them. Glacial walls have few gullies, lake shores have capes and bays, and high crystalline crests hold no ponds. No two cirque or valley walls are alike (user, 11 Dec; values Proposed): cliffs in one place and long ramps in another (slope × 0.4 to 1.5), steeper on the shaded side, some in steps with ledges. *Glacier junctions* (user, 11 Dec; values Proposed): a glacier that would stop just above another in its valley runs on into it (by up to 2.5 km), a big one pours over the lip of a hanging valley as an unbroken icefall, and a wide tongue thins over a longer stretch. *Moraines*: wide low rubble ridges where the ground beside the ice is gentle, a rubble strip on steep walls, never drawn as cliffs. *Small streams* (all worlds): the slopes creep twice a round of erosion, so brooks run in soft V's. *Mountain rock* (user, 10 Dec): in high relief, bare rock needs 15% more slope and the faces just under it are scree; drawn cliff faces on high-mountain rock start at 49° (was 45°, W31). *Where rock stands* (review E2, user 13 Dec with six mountain maps; values Proposed): rock follows convex ground. Each 20 m cell is compared with the ground about 60 m around it: on crests, spurs, plateau rims and the lips of valley sides, rock and drawn faces start on slopes up to 30 % gentler; in gullies and at slope feet they need up to 30 % steeper. The waver of the rock limit is stretched down the fall line (about 50 m across, 200 m along), so steep faces break into ribs between couloirs of scree. Rock beds (stratification) were tried and dropped as too heavy (user).

**Through rivers and map edges (generator G3, user 7 Dec; values Proposed).** The continent goes on past the map. Water that reaches a land edge leaves the map (world sheet and 100 m pass; in G2 it ran along the edge), and the edge is no longer a rim: erosion left the border cells uneroded, so big rivers ran parallel to the borders a few km inside and lakes stood behind them; now each edge cell goes no higher than the ground inside it continued outward (user, 7 Dec: the hydrology avoided the borders). Streams from beyond enter along the land edges: in slots of 2 to 5 km, 70% of them where the ground falls from the edge into the map, 1 to 20 m wide (most small), scaled by the edge's runoff, so fewer and smaller in dry country and almost none in deserts (from about 30 mm of runoff, full from 250 mm; user, 7 Dec: coherent with climate). Through rivers may cross any climate (a river from far away crosses deserts). On some worlds a river from beyond enters at a land edge, 20 to 50 m wide, and widens as it gathers this world's water on its way to the sea or out by another edge (not the edge it came in by). Not forced: none on half the worlds, else one (60%) or two, at least a quarter of the world apart; the entry is on a course that leaves the edge and is among the longest tenth. It is chosen on the world sheet before its erosion and fed into it, so it carves its own valley and shows on the world map; the 100 m pass takes it from there (its erosion and discharge). Own seeds `sd + 1680` on. G2 codes rebuild their worlds unchanged. Big rivers (from about 40 m) get low, soft banks: the bank reaches up to 260 m beyond the channel and rises gently, and on low, gentle banks outside cold country sand banks and bars lie along some reaches (up to about 35 m wide). No oxbow lakes among rainforest domes. Review maps draw big rivers wider (world map and 100 m map).

**Sea sides and the map border (user, 18 Dec; notation Proposed).** Like the wind, the sea can come from any side, as long as the world is not an island: a world has 0, 1, 2 or 3 sea sides, never 4 (today the sea is always on the west, C1). A sea may reach inland at most a quarter of the map side from its edge (25 km on a 100 km map; user: "half of the side"). The 1 km tiles along every map edge cannot be entered: they exist for coherence and display, and no place of the index is found in them or starts, ends or runs through them (built 18 Dec in the land index, rule `border` in `data/game/sites/land_index.json`). Built 18 Dec as generator G4 (values Proposed): the coast field takes the sea sides as letters, `C0` (none), `CW`, `CNW`, `CNES` and so on (C1 still means a west sea; G2 and G3 codes rebuild unchanged). One sea side, drawn from the seed, is the main one: the sheet's structures are drawn in a frame turned so it lies west, so a subduction world's coastal range and a rift's gulf follow it, and the strike, volcanoes and trend are turned back to the map; wind and rain are worked on the map, so they keep their own directions. Each sea side has its own shore: 6 to 18% of the side from the edge before its bays, eased so it stays between about 4% and 22%, plus smaller bays of up to 3%; the nearest shore wins where two seas meet. A rift's gulf and an estuary also stop at a quarter of the side. The default west wind now enters over land with 85% of a full load where the west edge is land, as the rain fronts do. Rivers from beyond the map enter only on land edges, as before.
**Tectonics off the middle, cordilleras and twin highs (user, 18 Dec; built in G4, values Proposed).** The user found every world's main range in the middle of the map and asked for off-centre layouts, ranges cut by the border, and now and then several high summits far apart ("Cordillera style"), never systematic. Measured before: over 200 seeds every main axis passed through the middle half of the map (a subduction axis always 28% of the side from the coast). In G4: a coastal range stands 15 to 45% of the side from the coast; any other axis runs anywhere across the map, up to just past an edge; side belts and lone massifs can lie partly off the map; the biggest massif stays on the map (another place along its belt, else pulled in), so the world still reaches its height. One world in seven gets a cordillera (3 to 5 massifs of full height strung along the main belt, the first massif lowered below them); one in five gets twin highs (a second massif of full height at least 40% of the side from the first, on a belt or, off the belts, raised to make up for their uplift). Over 60 test seeds: 12 cordilleras, 6 twins, 42 with one main top; most cordillera and twin worlds show 2 to 4 tops above 80% of the highest, 10 km apart or more. G2 and G3 unchanged.

**Landscape units (user, 13 Dec, TRANSMISSION 345; values Proposed).** The user asked for a rethink of how terrain is distributed, after tower karst stood on a 1,200 m limestone ridge and a straight border split two forests (Savanna G2 32 72). Cause: every landform decided alone, from its own thresholds on the same few smooth fields, so landforms appeared where their setting did not fit and their borders were climate lines. **Units** (`units.rs`, end of the 100 m pass): the land is cut into regions that follow the drainage, each stretch of stream (a new one at every stream head from 6 km², at every junction, and every 3.5 km) with all the slopes that drain straight into it, both banks together, so borders run along divides and valley floors. Each region gets one terrain style from the mean of what its cells offer: the climate at the cell's real height (the world sheet's climate is at its coarse ground), the rock shares, relief, and the height above the regional base level (a river draining 80 km², or the sea). Styles: plain, eroded mountain (mean relief over 450 m), tower karst (limestone under hot, heavy rain within about 250 m of the base level), karst upland (other limestone), rainforest domes, canyon country, badlands, cold plain; glacial (ground the glaciers carved, or till) and volcanic ground are kept per cell, not per region. Each region's thresholds waver a little (its own draw), so marginal regions go either way and rare units turn up. **Landforms ask their unit**: tower karst only in a tower-karst plain and rainforest domes only in dome country; canyons and badlands anywhere except where their unit contradicts them (tower plains, domes, glacial, cold plains; badlands also not on karst or volcanic ground), so features that already fitted keep their place. The unit is read over a disc of about 400 m, so a landform thins out at its unit's border (towers drop one by one into scattered outliers) instead of stopping on a line. **Vegetation borders**: rainforest against other forest is a margin (warmth over 20 °C, rain over 1,500 mm) tipped by the ground (rainforest follows the streams out into drier country, thins out first on steep slopes) and by patches of about 1 km and 250 m, so the two interfinger over a band a few km wide; its density varies from 0.72 to 0.98 (deeper in, flatter ground) instead of one flat tint. The savanna limit (thorn trees, sand beds, gallery forest) wanders in patches of about 1.2 km and 300 m. **Review tools**: `tools/parity/units_map.py` draws a world's units over its relief; `tools/parity/review_set.py` draws a catalogue of windows, each with title, scale bar, the units and vegetation present and a locator map, plus random windows. The user allowed every stored 100 m pass and detail map to change (all codes); the world sheet stays. **Cone karst** (Proposed): a karst upland under hot, heavy rain (warmth at the ground's real height from 17 to 21 °C, rain from 1,300 to 1,900 mm) weathers into packed rounded cones on a common rock base (cockpit or peak-cluster karst), 70 to 130 m in radius, 40 to 100 m high, every 220 m, where a low plain near base level grows towers instead; streams keep their gaps through them. Closed star-shaped hollows between the cones are not built yet (they need their own sinks). **Tropical karst hills** (TRANSMISSION 347, Proposed, from the user's French Guiana maps): towers and cones are not discs. Each hill is stretched along its own direction (up to about 2.2 : 1), its outline has two to four lobes, and about a third carry a smaller second lobe (a spur, or two hills grown together). Patches of about 1.2 km decide where hills crowd into massifs (bigger, closer) and where they open out over the plain. A tower has a wall on part of its outline only (from most of the ring to a short face, tower by tower), a steep forested flank on the rest. Under rainforest (from 18 to 22 °C and 1,300 to 1,800 mm) limestone sheds no scree and scree cones are rare (the stones are grown over). Badlands need ground above freezing (from −2 to 3 °C at the real height): frozen tundra never gets them.

**Landforms that must fit their place (user, 16-17 Dec, TRANSMISSION 409; values Proposed).** *Dolines* need height over big water: limestone alone is not enough. They start about 30 m above the nearest sea or river at least 10 m wide, up to 10 km away, and are full from about 65 m, the needed height growing by 3 m for each km; a braided river's plain has none. *Desert streams:* in real desert (under about 220 mm of rain) a stream loses water as it goes and only a big river crosses it all year; elsewhere the rule of 4 December holds (a stream never dries up further down). *Crescent dunes* stand only on slopes up to 5 % and where it is dry enough for loose sand, never on grassland. *Mesa tops* match the country around them: bare rock, sand only in sand desert, and less bare rock the wetter it is (user). *Stepped soft beds* around the dune fields of wide soft-rock deserts are back (user); other regions keep the newer shapes. *Scree cones* and the grooves above them need a real cliff above, so smooth slopes are no longer cut into even rows of ravines (user).

**Geology model (user, 6 Dec, TRANSMISSION 279: a general geological understanding when generating terrain; built for review).** One geological reading of the world, built once at the end of the 100 m pass (`geology.rs`), that every landform block reads, so landforms follow the rock and what lies on it instead of each deciding alone from a few samples. **Bedrock:** the share of each rock around each point over about 300 m, so landforms fade across a contact instead of stepping at the 100 m cells; the bedding follows the structural grain. Proposed: where soft basin beds meet a harder rock within about 800 m, the harder rock holds the high ground and the soft beds fill the low ground, each keeping about its share of the ground around, so the contact runs along the foot of the high ground (the world sheet draws its rock provinces with straight borders, and that sheet is frozen). **Deposits** on the bedrock: a volcanic apron of ash, tuff and lahar debris out to about twice each vent's radius (thick around young vents, thinner around dormant ones, mostly worn away around extinct ones); glacial till where the ice of the last cold age lay on gentle ground; alluvium on valley floors within a few metres of a river draining 2 km² or more; a coastal plain on low ground near the sea. **Base level:** the height above the water the ground drains to (sea, lake, or such a river). **Rules** (Proposed, one table): badlands only on bare soft beds, not under a volcanic apron or till, and no ponds among them (the clay sheds water, the washes drain); mesas on flat-lying soft beds or limestone, not under an apron or till; canyons on limestone and soft beds (crystalline a third), not under an apron; dolines on limestone with the water table at least 12 m down (full from 30 m), not under an apron, rarer under till; tower karst on limestone, not under an apron. **Transitions** (Proposed): badlands come in gradually as the ground dries and the soft beds take over (gullies, cap and bare clay full from three times the threshold strength), the bare clay breaking into patches at its edge; tilted badland beds run along the structural grain, parallel to the ranges, as beds turned up at a mountain front. Rain is read smoothly for badlands and canyons. A test checks the rules on a volcanic rift and a subduction coast. Fix found on the way: two diagonal flows could cross in a 2 × 2 block of the 100 m drainage when a cell had no other way down; the other flow now drains to the shared lower cell. **Second part (user, 6 Dec, TRANSMISSION 280; accepted, TRANSMISSION 282).** Rivers through badlands (user: the water should be led by the relief, not cut through it): the tilted beds die out within about 60 to 250 m of the water, and the ground there is held under an open valley (a floor about 30 m each side of the channel, then walls of about 1 in 3), so the river seems to have found its way along low ground. Proposed: the clay colour fades into the ground around over about 80 m (the clay pales towards its edge and the ground beside takes a tint of it, frayed by noise so the edge interfingers). Biome transitions blend (user): the dryness limit between grass, steppe, scrub and forest wavers with wide lobes (about 1.6 km) and small patches (about 90 m), so the covers interfinger near the limit; on the map, open covers meet in a short noisy colour gradient (about 40 m). Deposits in the 20 m cover (Proposed): bare grey ash in patches on a volcanic apron, near young vents and on older aprons only in dry or cold country; boulder ground strewn with erratic blocks on gentle glacial till. Talus (Proposed): a slope gentler than a wall with a wall within 40 to 60 m above it is scree. Soft-bed kinds (Proposed): a slow field (about 7 km) gives clay and shale (grey and cream badlands), marl (pink and cream, leaning to cool wetter basins) or red beds of sandstone and siltstone (red and ochre, leaning to warm dry country), so one badland country keeps one family of colours; the Atlas region values choose the shade within it. **Third part (user, 7 Dec, TRANSMISSION 281; accepted, TRANSMISSION 282).** Badland colours follow the climate (user: the example should be coherent clay): red beds only in hot arid country (under about 450 mm), grey and cream clay where wetter, marl in cool basins. **Canyons reworked on how canyons form** (user: canyons were topographically aggressive and sat beside a glacier; Proposed rules): a canyon is cut by its river after the land rose, the cut climbing upstream as a step (knickpoint). Followed once on the whole world's drainage at 100 m (`dry::canyon_cut`): full depth (relief/2 + 80 m, 80 to 260 m, × strength) where a river leaves canyon country or meets the sea or a lake, the step fading upstream over 6 km × √(catchment km²) (0.3 to 40 km), so main rivers are cut in far upstream; the depth is how far the step has climbed times the local depth, so a faint stretch at the edge of canyon country does not limit the canyons above it. In the detail pass, main canyons start from 1 km² (about 1 to 2 km apart, as on real canyon plateaus) and side canyons from 0.25 km² within 700 m of a main one; each branch carries the depth up over 3 km × √(catchment) and ends at a head wall where it falls under 12 m, so the plateau between stays whole. Walls rise from a flat floor (about 10 m each side, wider downstream) through beds of 15 to 40 m, the same at a given height across the sheet: hard beds stand as cliffs (about 80°), soft ones weather back to slopes (about 33°), more hard beds in limestone, basalt and granite than in soft basin beds; the top bed is rim rock, drawn as a cliff. No canyons in frost country (fading from 5 °C to -1 °C mean) or on glacial till: frost shatters walls into talus and ice scoured the plateaus. **Biomes in context** (user: cells decided their biome apart from their context, over-representing microclimates; find a middle ground with the Atlas): the regional climate sets the cover; slope aspect and patch noise only tip it near the climatic limit and fade to 40 % far from it; wide lobes (about 1.6 km) still move the limit, and the map blends open covers over about 40 m. The 90 m patch noise of the second part is removed. Accepted by the user (TRANSMISSION 282). **Green banks in dry or cold country** (user, 7 Dec): where it is dry or cold, only streams from about 3 m wide keep green banks and meadow strips; in mild, moist country every brook still does.

1. Trunks: 100 m reaches at least 6 m wide (the Atlas's river class, brooks below), and every reach downstream of one, stay as traced; their valleys are resolved at 100 m. They are cut in before erosion with the Atlas trunk carving (the ground blends down to the water over about 1.6 valley widths, walls of slope 0.28 beyond), and are fixed outlets.
2. Solid relief: the 100 m surface, the 20 m texture, rugged mountains, mesa beds.
3. Erosion: the Atlas `evolve` (10 rounds of implicit stream power, K 0.012 × rock erodibility, soft 1.6, limestone 0.35, volcanic 0.5, crystalline 0.22, exponent 0.5; hillslope diffusion D 0.07, lowered by 60% on mesa caps so caps last and buttes stand alone, W32). Outlets: sea, lakes, trunks, the sheet's edge.
4. Surface features, after erosion as in the Atlas: landforms, valley styles, cold features and ice, dunes.
5. Hollows: a priority flood on the final surface. Shallow or small hollows are filled flat; deeper ones of 8 cells or more hold a pond in wet country; dry country fills them all (salt pans later).
6. Streams under the trunk size are routed on the final surface: Atlas heads (discharge = area × runoff ≥ 0.07, runoff = rain / 1500 between 0.08 and 1.5), seasonal below a permanence discharge, Atlas pruning of short and parallel brooks, lines smoothed but held on low ground (never more than 1.5 m above their cell). Their cells are cut only by the channel's depth, with no banks, because the line already runs in the lowest ground. They go around dunes and down gullies by construction, so new structures need no stream corridor.
It runs once on the whole world (about 2 minutes and 0.5 GB for a 100 km world on 12 threads), so there are no seams and every network is still traced once on the whole world; tiles become windows of it. For reviews the same pass runs on a window with a 3 km margin (a preview: it can differ near big catchments). It changes the 20 m output everywhere (allowed before the M1 freeze, shown as before and after pictures); it is validated first on the mesa windows of `G2_S100_R3_T25_P200_C1_W3_Acollision_D0.6_Y0.5`, the older terrains are then reprocessed with it (cover, dunes and landform gaps move from the 100 m lines to the routed streams, and the corridors and gaps it makes useless are removed). Validation build (5 Dec, `detail.rs`, tiles with `DETAIL=1`), changes found while building it, all proposed: mesa beds cut the eroded ground instead of being eroded (cap cliffs then wrap around gully heads as in the Atlas mesa render, and the stair still makes no hollow); erosion keeps the 100 m heights (the change's mean over about 150 m is taken back, so only gullies and spurs remain, and erosion becomes local enough to run in parallel blocks); each drop of the routing is weighed by a fixed random factor of the cell and direction (Rho8), because plain 8-direction flow cut straight 45° grooves; erosion is 20 rounds, K 0.02, D 0.12 (the Atlas's 10, 0.012, 0.07 left the even 100 m slopes nearly untouched); routed streams take the Atlas wander and never move onto other water; no channel runs on dunes and a network ending in sand is dropped (Atlas `noChan: dunes`).
Rules added: a river entering from the world map keeps its course, traced down the world's ground and cut into the sheet with a lateral wander, so local crests cannot dam it. Glaciers need cold and snow: the ice limit drops to about −12 °C in dry climates, so a dry cold plain is tundra. Forest is denser. Known limit: 2 to 7 s per sheet.

**Detail sheet V3 (from review).** Rivers entering a sheet now come from the world's drainage (every world cell outside the sheet that drains into it), so medium and large rivers appear. On gentle ground a real river meanders freely (serpentine course with drifting wavelength and amplitude); its channel is cut so the water keeps to it. Where a river reaches the sea: estuary (tidal funnel) or delta (land lobe, distributary channels, marsh), more often a delta on soft rock and never on cliff coasts. Small lakes and ponds on flat wet ground; hollows are filled first so ponds do not merge into false lakes. Marsh is more common near lakes, rivers, deltas and the sea. Steppe reads: two tones, grass tussock marks denser where it is less dry, bush patches. Oxbows and delta channels are drawn over the river as water. **Landform priority:** strong landforms keep a minimum relief of their own (crystalline 110 m, limestone 70 m, volcanic 55 m, soft 25 m) and hard rock is softened much less by erosion, so a gentle world does not smooth everything. Sheets now build in 1 to 2 s (cover masks cached on the grid).

**Steppe and grassland (V4, from Patagonian, Mongolian and Kazakh reference maps).** Tablelands: low flat-topped plateaus (lava sheets or hard beds) with ragged, lobed scarps over a dry plain. Seasonal lakes (lagunas): shallow closed hollows on dry flats, drawn as a pale bed with blue hatching and a dashed shore. Intermittent streams (dashed) are far more common in dry country. Wet meadows: green ribbons with marsh marks along streams. Scrub patches on steeper slopes and scarp feet; two ground tones and grass tussock marks. **Canyon network:** on a raised dry plateau of flat-lying beds (base above about 1 km), every stream cuts a narrow canyon with stepped walls, deeper downstream; canyon floors are made to drain so no false lakes form. **Rule (contours):** contours draw above every ground fill and stop only for water and real cliffs; a steppe tone drawn after the contours was hiding them.

**Rule (water follows the ground).** Anything drawn as water must sit in the ground, never on top of it. A river's drawn bends (smoothing plus natural wander) may not rise more than 1.5 m above its own bed; a bend that would climb a bank is pulled back toward the channel. Seasonal lakes are built into the terrain before the streams are traced: a shallow hollow is dug, its floor is levelled at the spill height so the shore is a contour line, and no channel is drawn across it. They avoid dunes, streams, canyons and salt pans. Check: on a sample of world sheets, the worst climb along a drawn river fell from up to 97 m to under 8 m (the remaining outliers are measurement noise in very narrow gorge channels).

**Braided rivers (by repeated routing).** The gravel bed is levelled first. The river is then routed several times between the same entry and exit (least-cost path on the bed, uphill heavily penalised), each time over a differently roughened bed standing for random gravel bars. The straightest route is cut in as the main channel (a shallow trench, always falling) so the river follows it. The other routes are kept only where they leave the main channel or an earlier thread, and they rejoin it; short cross links are dropped. Every route is simplified and rounded so it curves instead of following the grid. Edge cases fixed: the main channel starts where the river enters the sheet; the sheet edge stays closed around that entry so water cannot slip along the edge; any pit left on the floor is filled back. **Medium rivers:** a river's course may swing sideways only as far as the world's ground stays within 8 m of it, the swing changes gently, and a course that would cross itself is toned down. The drawn wander is switched off on a braided bed. The atlas shows two random braided zones (with seeds) to review the rule.

**Rule (water drawing order).** Streams are drawn by class, then width: dry streams, washes, brooks, rivers. A smaller stream is never drawn over a larger one. On a braided bed the order is: side streams, then braid threads, then the main river on top. **Joins on a braided bed:** every thread end is linked to the main channel or to a thread drawn before it. Every other stream, whatever its size, is followed as one continuous line and ends where it first meets a thread or the main channel, or at the nearest one once it reaches the middle of the bed. A stream born on the bed itself is drawn only from where it leaves the bed.

**Alluvial and debris fans (rule).** A fan forms only where a stream, followed up its own channel, comes down a steep feeder (at least 20% over its last 100 m, at least 40 m of drop above the mouth) and opens onto much flatter, broad ground. Never on ice, never on a braided bed, never in the river itself. Size follows the drop and the catchment (radius 80 to 600 m). Fan slope follows the feeder (5 to 16%, steeper for debris cones). The apex sits up in the gully at the height of the fan's top, so the fan continues the gully floor and never dams it. Nothing is laid behind the apex. The fan is a cone surface that spreads only over connected ground lower than itself, so it fills its valley, stops against walls, stretches downslope and is trimmed by the river at its toe. The feeder crosses the fan in a shallow channel. **High mountains.** Crystalline rock with high relief gets crests at two scales that sharpen with height, two to four pyramidal horns with three or four aretes, and summits kept sharp after erosion. Limestone with high relief gets long folds (anticline ridges and perched synclines, 3 to 5 km across), thick beds dipping across the grain gathered into cliff bands and ledges (terracing that moves height and never adds it), and, on about 60% of sheets, great blocks with sheer walls. **Falls:** a tall drop that is not near-vertical is drawn as cascades without a height label.

**Rule (one water body).** Every water feature (streams, wide rivers, braids, lakes, oxbow lakes, delta channels and the sea) is drawn in two shared passes: all banks and shores, then all water. Anything that touches merges. Oxbow lakes are placed only where they are clear of the river, streams, lakes and the sea. **Rivers from the world map:** the sheet is given the point where the world's main river leaves it. The entering river's course is traced over the world ground toward that point, over a slight rise along the sheet edges, so it crosses the sheet instead of sliding along the edge and out. When no exit is known, the course may not leave within about 1.25 km of its own entry. Cause of the dry carved valleys: the river slid out along the edge, leaving its cut course empty.

**Rocky desert landmarks.** In dry country (about 45% of sheets below 250 mm): 2 to 5 long, narrow ridges of tilted hard beds (2 to 5 km, 20 to 65 m high), broken in segments; on half of those sheets an eroded ring structure, an old dome worn into concentric ridges (1 to 2 km across). Sand tails gather downwind of the rock, up to about 1.3 km. **Streams** are not drawn across dunes or sand tails. **Braid side channels** must stay on the gravel floor, at most 2.5 m above the main channel beside them. **Delta:** a fan of new land from an apex set back inland, pointing straight out to sea (away from the coast), lobed at its front, crossing any barrier or lagoon there; distributaries fan from the apex.

**High mountains · glaciation (v25).** Two-pass ice model from the high-mountain references (Écrins, Mont Blanc, Patagonia, Alaska): (1) a colder *past* ice flux, routed downhill with accumulation above a snow line set by temperature and precipitation, carves U-shaped troughs with flat floors and steep walls; (2) the *present* flux fills those troughs with valley glaciers whose surface sits above the bedrock, with a firn drape in accumulation basins. Confluences leave dashed medial moraines (on ice only); tongues get lateral moraine dots and debris stipple. Ice patches under 140 cells are dropped, holes under 70 filled. Still to do: snouts with proglacial lakes and outwash, icefields with nunataks, hanging valleys.

**Glaciers · variety and readability (v26).** Snow line now varies: shaded north faces hold ice \~170 m lower, sunny faces higher, plus a broad regional swing, so glaciers range from hanging and cirque glaciers to long valley tongues. Tongues melt in proportion to their width (short small glaciers, long big ones). Ice surface = weighted mean of centreline levels (no terraces) and is shaded from a smoothed copy, so a glacier reads as one body. Ice thickens with distance to its edge on gentle ground above the snow line → domes and ice caps with nunataks. Medial moraines only where two real glaciers join, placed by their share of the ice, shown on the melting tongue only. Snouts: terminal moraine arc, \~45% with a meltwater lake, gravel outwash below. Icefalls keep their ice on steep steps. New viewer sample: *Ice cap, outlet glaciers and nunataks*.

**Moraines as relief (v27).** Decision: no moraine lines on the ice (medial moraines read as noise at map scale). Moraines are rubble ridges built into the terrain just outside the ice along the lower glacier (lateral) and around the tongue end (terminal), 8–32 m high depending on glacier size, drawn with dense rubble stipple; the meltwater stream breaks through the terminal ridge unless it dams a lake. Also: rock steps under a glacier are now covered by ice (no ice slices), and marsh symbols and erratic boulders are kept off the ice.

**Glacier edges and pushed moraines (user, 11 Dec; values Proposed).** The border of the ice is smooth: it follows the land, not every small bump, and only crags more than about 45 m high stand out. **Drawn edge (user, 13 Dec, after an Alpine glacier topo map; values Proposed):** no line round the ice; its border is finely frayed at about 15 to 80 m, so rock and ice fingers interlock, and the contours run on across it, blue on the ice and grey or brown on the rock. Beside the ice the forest gives way in a ragged edge of young trees, scrub and grass (the pioneer stand). On the outside of a big turn the ice pushes the land up into a big ridge, with an older, lower one behind it that has grown over. No stream cuts this ridge: water runs along the ice or round the ridge, and what the ice holds behind it seeps through and comes out at its foot. Moraine rubble (the dots) is absent beside the upper glacier, above the snow line; light at the sides where the ice follows the slope; heavy where it pushes the land and around the tongue's end. **Snow line (user, 11 Dec; values Proposed):** set by the yearly rain and snow: -14 °C yearly mean at 200 mm, -9.5 at 600, -4.5 at 1500, -1 at 3000. Dry cold land is bare tundra; very wet mountains carry glaciers in milder climates.

**Valley sides, river banks and rock plants (user, 11 Dec; values Proposed).** Valley walls follow the line of the valley, not every bend of the river, and have spurs and bays. Only a valley between high sides keeps a glacier's U; elsewhere an old valley is an open, worn V. The green strip along a river in dry country is ragged and thins out away from the water. Ledges and scree hold tundra, grass, scrub and trees in patches where the climate allows, more on gentle, moist, shaded ground.

**Rims, floors and river courses (user, 11 Dec; values Proposed).** A valley an old river has cut through a ridge wanders, and its floor (80 to 200 m each side), sides and rims change along it. Some stretches of the limestone cliffs are worn back to slopes. A river in canyon country runs on a narrow floor that opens into flats here and there. Valley floors rise unevenly to the foot of the sides. A river turns smoothly where another joins it; its bends vary in length and size, with winding and straighter stretches.

**Scree cones (user, 11 Dec; values Proposed).** Irregular cones of fallen stones, at random against the foot of cliffs, 100 to 400 m long. Above each, a groove cut in the face opens into a niche at the rim: the source of the stones. More of them on limestone and crystalline rock and in frost country, fewer on soft rock. A cone lies only on ground lower than itself, never on water or ice, and never on a slope too steep to hold it. Its ground is scree, with patches of plants where it has come to rest.

**Scree cones, second pass (E9, 14 Dec, TRANSMISSION 383; values Proposed).** Cones open as fans down the fall line, not round heaps: the sides close within about 45 to 75 degrees of the fall line, raggedly. The foot is steeper near the wall and thins out at the toe. Each cliff foot tries a full, a 0.7 and a half size cone (radius up to 600 m), so the biggest walls, whose foot is steep, get one too; up to 30 % of a cone's rim may hang over lower ground. No cone stands over the ground beside it by more than a 30° bank, so its edges never draw as cliff (TRANSMISSION 385).

**Where regions meet (user, 11 Dec; values Proposed).** The map stays a printed map: each kind of ground, wetland or clay is a flat colour in unblended patches, and two kinds never fade into each other at a border (user). A border is never a straight line: the choice between two kinds is made through a noise at several scales, and colours are read at a point scattered by up to about 50 m, so the kinds interfinger in patches and islands. Badland colour sets, wetland kinds and sand tails follow this. Dune crests turn with the wind continuously, in a bent frame (crests within about 20° of the west wind, spacing within about 10%), never in steps.

**Review group A, the rest (11 Dec; values Proposed).** A linear dune's crest also wanders over a few hundred metres, so neither the ridge nor its steep side runs straight (A9). A seasonal savanna stream from 0.6 m wide gets a sand bed, and waterholes beside it (A5, A6). Streams in country under 2 °C, and streams entering a glacial trough, wear ledges and waterfalls even when they run only part of the year: snowmelt floods cut their beds (A7). Crystalline rock holds gorges somewhat more often (factor 0.75, was 0.5; A3). **Coastal swamp with hill islands (A4, 12 Dec):** the swamp's level is measured from the 100 m ground, but on the 20 m tiles the rainforest's domes stand on it, so the level lay under almost every cell. The level now also rises with the local ground, smoothed over a few hundred metres: the swamp fills the hollows between the domes and their tops stand as forested islands, as on the Atlas render. On the coast the mangrove replaces the swamp (user, 12 Dec: mangrove markings win over swamp markings, less messy): the swamp's low ground within 250 to 450 m of the mangrove (a wavering reach, Proposed) becomes mangrove, so the mangrove forms one belt with the swamp behind it. No relief change was needed (the user had agreed to lower hot coasts by stronger erosion; the coasts were already low). **Gentle shelf (user, 12 Dec):** on sand, lagoon and mangrove coasts the sea floor goes down no faster than 20 m in the first kilometre from the land, so the last 20 m of the drop to the sea spread over a kilometre at least; beyond, the limit steepens and gives way to the 100 m sea floor by about 1.5 km (Proposed). Cliff coasts keep their drop.

**Rain fronts (user idea, 11 Dec; modality Proposed).** Rain can come from several directions, each with its share of the year's rain and its season. A world sets its rain fronts with the optional code field F: a compass point (16 points: N, NNE, NE … NNW, the side the rain comes from), its share, and an optional season letter (w winter, p spring, s summer, a autumn, none for all year), fronts joined by +. Examples: `FW70+S30w` (70% from the west, 30% from the south, the south front mostly in winter), `FWSW60+S25w+NW15s`. Shares are relative and normalised. Codes without F keep the single west wind, so every existing world rebuilds unchanged. On the world sheet each front's air is followed across the map from its own side, as the west wind is, rising over ranges and raining out, dry behind them; each front is spread over ±15° (shares ¼, ½, ¼), because a front's track wanders; the fronts' rain is added by share. Air that comes in over the sea carries a full load of moisture, over land 85%. Several fronts soften rain shadows: on the Temperate world, 30% from the south turns most of the dry country behind the main range into steppe (land under 300 mm: from 20% to 2%). Built 11 Dec (world sheet, `world.rs` and `v2.rs`). For later: the player picks the fronts in both the basic and the advanced world configuration (user, 11 Dec; GM8); the season letters feed the weather and the seasons' rain (M5); dunes, sand tails and wind-shaped ground take their wind from the fronts (today from the west); a Generic world could draw its fronts from the seed.

**Several winds, note for later (user, 20 Dec).** When a world has more than one wind direction: at most 4 winds; each added wind cannot be stronger than the one before it, unless its season is narrower, compared by strength × share of the year (a short, strong seasonal wind may outdo a weaker all-year one). Applies to the rain fronts (F), the dune winds and the live weather when they are built.

**Rain model G5 (user, 20 Dec; values Proposed).** A review of the rain found four faults: air refilled to a full sea-level load over land at any height, so a high plateau got wetter inland (up to 2.4× normal at 4 km); the rain grew with height without limit (×(1 + 0.5 per km)), so windward slopes had no wettest band and summits were as wet as the band; the air always went over a peak, never round it or through a gap; and one layer of air, so low hills dried the air almost like a high range. Generator G5 changes the air the wind (and each rain front) carries, nothing else (G1 to G4 codes rebuild byte for byte):
- Two layers: a moist low layer (65% of the water) and an upper one that only ground above about 1.8 km lifts. Each holds at most what air at its height can hold (low layer: −35% per km; upper: −38% per km above its floor), and over land or sea it refills only up to that height's load, so a plateau stays dry however far the air has come.
- The low layer travels 75% full, so it rains only once lifted about 0.8 km (the cloud base). Rain on a windward slope comes from the water the lift strips out (at most +2× normal), which puts the wettest band part way up: about 2 to 2.5 km in temperate worlds, about 1.5 km in hot and in cold ones (heights scale with the world's sea-level mean temperature, peak at 10 °C). Above it summits are drier (a 5 km summit about half the band). The rain no longer grows with height by itself.
- The air slips partly round peaks and through gaps: it is lifted by half the ground and half a low reading of it across its way (the 30th rank within about 6 km on each side). Behind a lone 2.5 km peak the air keeps about twice the rain it keeps behind a long range of the same height.
- Lee country: 40 km behind 0.5 km hills rain is back to 98%; behind a 2.5 km range it is 33%. The settling of the air behind a crest, the drying inland and the fronts are as in v2.
Cheap enough for the live weather to run (two numbers per column of air, a few milliseconds per wind direction). Built 20 Dec (`v2::Rain5`, `world.rs`); tests in `v2.rs`. Test worlds: G5 copies of Temperate 0, Desert G2, Cold G2 and a high-relief world (R5).

**G5 air mixes sideways (user, 20 Dec: "line too hard"; values Proposed).** The lines of air ran side by side without mixing, so a rain shadow ended in a straight edge running some 60 km downwind, and the steppe and forest edges behind it followed that line. Now the lines bend slowly (up to 8 km either side, over about 30 km), and after each step the water and the height the air rides at spread to the neighbouring lines (about 8 km of spread after 60 km of travel). A shadow edge now frays and wanders downwind: in the test, a 2.5 km range's shadow edge wanders 6 km and changes over 10 km, against 1 km and 6.5 km before. Only G5 worlds change; their rivers and cliffs move a little with the rain.

**Glaciers at the sea and on open ground (user, 20 Dec; option A; values Proposed).** A glacier that reaches the sea ends at the shore in a calving front: its ice stays thick to the water and carries no rubble cover within 0.8 km of the sea (a calving glacier moves fast and stays clean). A river whose mouth lies within 1.5 km of today's ice gets no delta or estuary. Where tongues meet in one lobe, the rubble cover passes from one to the other instead of stopping on the straight line halfway between them. The rubble the ice leaves as it thins lies on valley walls only, not in wide strips on flat ground beside a tongue. On open ground the ice edge also swings broadly (up to 40% of the tongue's reach, in bays of 300 m to 1.5 km), so a lobe spread over a plain and the moraine banks beside it are not drawn straight. These change the 20 m map of every version (the 100 m pass is unchanged).

**Old moraine arcs (user, 11 Dec; values Proposed).** Below a glacier, up to 7 km down the valley the ice of the last cold age filled, lie up to three arcs it left when it was longer. They are low ridges across the valley, older and lower further down, worn into pieces and grown over like the land around them (no rubble dots). Each stream runs out through a gap, and wet ground or a small pond can lie behind one.

**Badland kinds (v29).** Four kinds per sheet: *dense* (fine gullies everywhere), *open* (fewer gullies, wider flat-floored valleys, a wandering rim level leaves grassy sod tables standing), *tilted* (dipping hard beds stand as parallel ridges, gullies between, colour bands follow the beds with varied widths), *scarp* (a tall hard wall over a smooth apron with sparse shallow rills, cliff marks kept). Pink/hoodoo palette now only for some dense sheets in cool wetter climates; red and ochre for hot, tilted and scarp; grey/cream bands made stronger. Gully routing adds a broad second noise scale and the carving is softened, so washes no longer run grid-straight. Oxbows only along streams that run all year (none along intermittent streams or dry washes).

**IGN-style mountains, wetland finish (v31).** From IGN 1:25 000 sheets (Écrins, Vanoise, Mont Blanc, Meije): crevasses drawn as short curved blue strokes across the flow where ice steepens, at its edges and on tongues (flat firn left clean); high-mountain rock gets a warm fill and dark-brown hachures down the fall line, denser on steeper rock. Wetlands: tidal creeks on lagoon marsh now break where they enter ponds or the sea; inland marsh creeks were tried and dropped (too busy, the stream network already links pools); levees: a strip of riparian trees along both banks of the main river, with the backswamp marsh behind it (floodplain, swamp, long-lake kinds).

**Icefalls and swallow holes (v32).** Glacier continuity: where a glacier's flow line crosses a steep rock step (slope > 1.1) and finds gentler ice again below, the ice is kept across the step as an icefall/serac zone (a danger zone): small broken ice blocks, with rock strokes showing through on the steepest part; ice no longer cut off by steep slope there. Karst: a stream that ends in a doline now gets a blue swallow-hole funnel (‘perte’), with a report line saying it runs underground towards caves and springs — checked that all mid-sheet stream ends sit on dolines. Next: medium-altitude terrain (plateaus, valleys, rounded mountains between forest hills and high mountains), waiting for references; possibly a new terrain type.

**Mid-mountains, second piece; glacier surroundings (v34).** *Worn crystalline mid-mountains* (Taillefer, Ariège): on crystalline sheets with tops about 1500–3000 m and not cold, alpine sharpening is mostly switched off; summits are rounded into domes and shoulders; rock and cliff marks need an absolute steep slope, not just the steepest share of the sheet; small tarns are scoured into high hollows (more on shaded slopes), only where tops were cold enough for past glaciers. Treeline in temperate climates now at a mean year of about +1 °C (was −0.5), with a pale alpine-pasture belt above it, scree/tundra only near −3.5 °C or near ice (boreal sheets keep the old thresholds, blended by base temperature). Near ice: no trees or turf within \~400 m of snow fields and upper glaciers or wherever it is cold enough for glacier ice; tongues that flow below the snow line keep grass and forest close to their sides and snout. Moraine size now grows with the glacier's ice and with the drop from its source (none at the top, thin then wide downstream), wider and higher on the outside of bends, smaller on the inside.

**Alpine pasture (F1 review, 15 Dec; values Proposed).** In mountain lands (warmth at sea level over 2 °C), a belt of grass about 3 °C deep (some 450 m) above the tree line, its upper edge ragged; tundra and bare ground only above it. Its turf holds on slopes up to about 45° (alpine grass is semi-solid ground, user's cliff rule), so scree comes only on steeper ground and in couloir patches. Dwarf shrubs in patches in its lowest 1.2 °C, just above the trees.

**Height belts and old ice (user, 17 Dec: geo-climatic coherence, TRANSMISSION 410; values Proposed).** Forest, pasture, snow and the valleys of the old ice follow one shared rule (`climate.rs`), in yearly mean temperatures, so they always agree. From the valley up: forest, about 450 m of pasture, thin tundra and rock, then snow. **Tree line:** it depends on how warm the land is at sea level: +1.3 °C on the mountains of temperate and warm lands, down to -4.5 °C in cold lands, whose short summers are warm (taiga); the change runs from 0 to 4.4 °C at sea level, and cold lowlands keep their forest. **Snow line:** set by the yearly rain and snow, as before (11 Dec); shade, hollows that gather snow and the regional swing can lower it by about 500 m at most (was about 750 m). **Beside a glacier (user):** the ice shows how cold the ground above it is, so forest ends about 200 m below the glacier's top, then pasture, then bare rock, with a ragged edge, within about 5 km. **Old ice:** the last cold age was 8 °C colder (snow lines about 1,200 m lower), and it carved every massif of hard rock it covered, even where no ice remains today (user). This replaces the 11 Dec rule (305) that only crystalline massifs have glacial valleys. Limestone and volcanic massifs now have troughs too; soft rock and the folded limestone strips keep their own shapes; ice-polished knobs, ice caps and worn crests stay on crystalline rock.

**Cirques cut by water (user, 16-17 Dec, TRANSMISSION 409; values Proposed).** A cirque is a landmark of the mountains, cut by water, and stands below the glaciers, never above them. It is the closed head of a valley on limestone or volcanic rock: a horseshoe of tiered cliffs about 1 to 1.7 km across, scree at their foot. Its floor is a small valley (user: not flat), falling to the mouth along a winding line, with side gullies. Cirques lie at least 6 km apart, so a mountain world has only a few. The earlier cirques under cold peaks are removed; the hollows at the head of glacial troughs stay.

**Lake size and treeline (v35).** On sheets with relief over 300 m, just before the stream network is built, any hollow whose lake would exceed about 650 cells (\~0.25 km²) is drained down: its outlet cuts a notch through the rim until the lake shrinks to about 60% of that (up to four passes). Lowland lakes are unchanged. Treeline edge in temperate climates is now sharper (about 0.2 °C band instead of 0.6) with a slightly wavy line, so scattered trees no longer spread far into the pasture.

**Badland streams and plants (v36).** The badland stream network was continuous but drawn as thin pale dashes that vanished among beds and gullies; on badland sheets streams now start from smaller catchments inside the bare clay and seasonal streams/washes are drawn darker and nearly solid. Wash floors keep slight roughness and gully routing uses broader noise so courses wind more (parallel gullies down an even slope remain, as in reality). Plants by climate (from \~220 mm rain, none in true desert): turf on wash floors and flat tops between gullies, scattered pines/junipers on gentler slopes.

**Sheet codes and rainforest (v37).** Every detail sheet now shows a *sheet code* (world size, relief, base, temperature, rain, coast, world seed, overview options, tapped point, e.g. `S100_R3_B0_T10_P900_C1_W1_Aauto_D0.85_X30.50_Y69.50`) with Copy/Load; loading rebuilds the identical sheet (checked pixel-for-pixel). Viewer samples are identified by kind + seed in their caption. Rainforest (French Guiana / Amazon references): on hot (>\~21 °C), wet (>\~1700 mm), low-relief non-limestone sheets, *multi-convex* relief — two jittered, warped lattices of small rounded domes (\~250–450 m) replace the small-scale ground, every hollow is breached by its creek, creek floors are flattened by height-above-creek into swampy flats drawn as rows of blue dashes over the forest (swamp forest/pinotière); the generic wetland layer is skipped there; 5 m contours and darker contour colour, lighter canopy dots so the domes read. Big tropical rivers get long forested islands: the channel swells around each, islands are swamp forest, placed only on straight reaches. Fix: wide rivers no longer draw a big ‘mouth’ flare (circle artefact) into small lakes on their own course; mouth flares into lakes are capped. Viewer samples: *Rainforest multi-convex hills*, *Big rainforest river with islands*. Not yet: drowned dendritic valleys (igapó), anastomosing multi-channel rivers, coastal swamp with hill islands.

**Rainforest, second pass (v38).** Fix: on low sheets a hollow that a big river runs through is drained through its rim (river keeps one channel instead of turning into a lake shape mid-sheet). *Drowned valleys*: on multi-convex sheets along a big river (sometimes), creek floors whose channel lies below a set level are flooded up their branches (flood depth grows with channel depth, capped), connected to the river or sheet edge — a dendritic net of black-water arms between forested spurs, drawn in the shared water passes. *Many-channel rivers*: very wide rivers get up to 14 overlapping islands, several abreast; the channel swell around islands now stays inside the banks. *Coastal swamp with hill islands* (pripri): hot, wet, low coastal sheets turn all ground below a level into one swamp with ponds and tidal creeks, old hills standing out as forested islands. Viewer samples: *Many-channel rainforest river*, *Drowned rainforest valleys*, *Coastal swamp with hill islands*.

**Big rivers as one water body; water colours (v39).** Decision (user's idea): big rainforest rivers are no longer stitched from channel polygons. The river is one water field (distance to its centre line vs half-width, swelling around islands) drawn by the same contour engine as lakes; islands are land shapes (lens fields, blunt upstream, tapering tail, overlapping freely) cut out by the same engine and drawn on top of all water, including tributary mouth flares. Drowned-valley water is blurred and given slight noise so bays are rounded. Water colour by setting, cartographic: milky turquoise for glacial water, teal-green for rainforest, deeper blue for boreal, clear blue in dry country, standard blue elsewhere (applied at drawing time to water fills, shores and stream lines).

**Big rivers, braided-style (v40).** Decision (user's suggestion): big rainforest rivers are built like the braided rivers. One main channel per stem: centre line straightened over about one width, width smoothed over several widths and kept steady downstream; drawn as a water field that replaces the stream ribbon. Side channels are arches that leave one bank and return to it (only on fairly straight reaches); the land between arch and main channel is the island. Very wide rivers also get narrow mid-stream lens islands (forest fill, drawn above the water). No gravel/sand floor along big rainforest rivers (forest to the bank), no tributary mouth flares into them, random drowned valleys only along moderate rivers.

**Flat floodplain under big rivers (v41).** The big-river geometry (main channel, arches, mid islands) is now built before the drawing, and the ground is lowered to it: water and islands sit about 1 m above river level, then the land rises gently (\~7%) and blends back into the hills within \~350 m. Contours now run along the banks instead of through channels and islands.

**Sinkholes and cliff-foot slots (v42).** Dolines are re-checked just before the stream network: any that now receives more than \~0.12 km² of drainage (after gorges and terraces changed the ground) is filled back, so rivers and medium streams continue on the surface; only small seasonal brooks still sink. The slot along the cliff (gorge seed 57787) came from the hollow-draining rule cutting a 500 m long, 120 m deep trench: an outlet path longer than \~15 cells averaging over 30 m deep is now refused (the hollow becomes a lake or is filled instead). The mountain lake-size cap now cuts at most \~70 m and opens its outlet as a V with \~40° walls (a short gorge through the rim). Gorge depth now scales with each stream's own flow, not the sheet's biggest river.

**Gorge rules (v43, from user feedback).** Cliffs ran the same way because folded-limestone cliff bands were stacked on gorge sheets: a sheet is now either folded ranges or a gorge cut into a plateau, never both. Gorge depth is at least \~180 m (more on high plateaus), so it is clearly deeper than the valleys around. Side valleys within \~2–4 gorge half-widths hang well above the gorge floor and reach it through a step at the rim. Separate river systems get separate labels; where their gorges would meet, carving fades so a rock ridge stays between them. Gorge depth factor is spread to the deepest within \~130 m so a confluence never dams the main gorge. Gorge floors are filled to spill height again after the river course is fixed (no lakes in gorges). Rim notches: an outlet cut deeper than 12 m whose water drains less than \~0.25 km² is put back (only real streams notch cliffs). New *passages*: on sheets with relief, up to \~7 dry gullies (‘pas’) break steep cliff bands, a narrow V (sides \~49°, floor \~37°) with no stream, the way through the rocks.

**Fold caps and ledges (v44).** Folded limestone: the cap rock now follows the fold only weakly (top = bed top − 0.6 × fold rise), so behind each cliff band lies a broad, gently dipping plateau that stays above the ground at the cliff foot; cliffs read as facing down to lower ground rather than towards a flat. Tried and dropped: lowering the marl combes (made closed basins and big flats). Ledges: the strata used on sheets (limestone beds, mesa beds, gorge walls) now vary along their length — each bed thickens, thins and fades out, and its level wanders a few metres — so ledges and their contours no longer run on as long straight bands. Badland colour bands are broken into lenses of varying width (flat beds and tilted beds).

*The version-by-version build notes of these sheets are in the Appendix (Atlas sheets).*

**Render page.** Only the latest batch of sheets is generated on load and shown first; earlier sheets stay folded until tapped, or all at once with Render all.

## Terrain personality

For diversity, each region gives every terrain type its own colour and texture, coherent with its geology and biome. Colours are therefore not standard across the world.

| Terrain | Examples of personality |
| --- | --- |
| Rock | grey granite with coarse dots, banded limestone with pale and dark grey beds, foliated dark schist (fine hatching), yellow sandstone, red sandstone with striped beds, white limestone, black basalt, mineral beds of red, ochre and green |
| Forest | borderless patches by tree type: beech, oak, chestnut, birch, larch, spruce, pine, hemlock and cedar; tropical canopy of different tones, flowering trees |
| Ground | golden sand and gravel, red ground, pale gypsum, painted mineral bands on the slopes of high deserts |
| Grass | follows the season |

**Granite and schist (E5 review, 14 Dec; Proposed).** Crystalline rock splits into granite and schist or gneiss regions of about 5 to 15 km, schist more often in deformed belts (clear fabric), with ragged, unblended borders. Schist cliffs are drawn in dark slate ink as thin foliation bands along the strike; granite keeps its rounded blocks. On schist the high-mountain crests break into stepped ribs along the strike, and gentle schist slopes stay smooth (E5b, 14 Dec; Proposed). Rock borders are ragged by up to about 150 m.

**Rules:**

- **Geology first.** A region's rock personality comes from its geology, so it is coherent with landforms (granite gives tors, limestone gives karst). Two regions can meet along a geological contact, a natural line with no border drawn.
- **Textures never hurt readability.** They are light dot patterns of various densities, fine hatching, beds that follow the contours where the rock is cut (slopes and walls, not flat tops), and borderless patches. Contours, paths and labels always stay readable.
- **Seasons change vegetation.** Spring brings fresh green and meadows in flower. Summer is the base. In autumn beech turns copper, oak tan, larch and birch gold, and grass tawny. In winter deciduous trees are bare and grass is pale. Evergreens barely change.
- **Local legend.** The legend opens with a "This region" section listing the local colours. When the player has seen several personalities, their entries are joined: regions you have seen add their entries, and the general legend follows.

**Tropical seasons (decided).** In tropical climates the year reads as wet and dry seasons, not autumn colours. Rainforest, mangrove and cloud forest barely change; only flowering trees bloom in the dry season. Savanna grass turns to straw in the dry season.

**Progressive interfaces.** Edges between terrain types fray: lobes, outliers and bays, never a straight or geometric line (for example the edge of the badlands).

## Snow cover and water level

Both follow season and weather, and both change what the map shows and how the ground can be travelled.

- **Snowline** per season and climate. It comes down in winter and climbs back in spring and summer. It sits lower on north-facing slopes and never holds on cliffs. Lakes above it freeze. Each region has its own snowline; the steppe, taiga and permafrost go fully white in winter, deserts and the tropics never do.
- **Water level**, in four states:
  - **Drought**: streams narrow, seasonal brooks dry, lake shores emerge as bare ground.
  - **Normal**.
  - **High water**: rivers widen and low banks go under.
  - **Flood**: the floodplain is under water and fords are impassable. Floods can permanently change the map (as decided).
- **How the flood is computed**: ground counts as flooded when its height above the nearest river is below the flood depth, measured outward from the channels on flat ground only. Mountain basins never flood this way.
- **Map and knowledge**: snow and water level are part of the weather truth. The player's map shows them as last seen, dated in the journal.

**Snow mechanics (user, 19 Dec; for later, not built yet):**

- **Occurrence**: decided by temperature, wind and pressure, and where the air comes from (land or sea), among other factors.
- **Where snow lies**: decided by slope and wind. With no wind, snow lies on flat to moderately sloped ground. With strong wind, it also lies on steep slopes and on cliffs facing the wind. Wind strengths in between give intermediate coverage. This replaces "never holds on cliffs" above for windward cliffs in strong wind.
- **How long it lasts**: decided by wind, temperature, sun exposure and slope, plus avalanches.

**Rules added (V13):**

- **Flood water hides what is under it.** Flooded ground is drawn opaque on top of everything: contours, river banks, trees, paths and objects disappear until the water drops. River floods come only from rivers; lagoons, inlets and the sea are not flood sources (a storm surge would be a separate event). The flood edge follows the ground, never a straight line, and no false shoreline is drawn where a flood meets the sea.
- **Snow on low country** (dunes, plains, heath) does not follow small bumps: a thin cover lies in broad, wind-scoured patches, over the sand and dunes too, with contours kept readable on top.
- **Shore materials never cover a stream.** Beach, mud and sand keep a channel's width away from every stream, and delta channels run across the mudflat into the open sea.

Prototype in the terrain renders (V12): Region, Season and Water controls under each sheet. The local legend lists the snowline, the water state and the season.

## Generation tests

Every generated map is tested before it is drawn, and simple defects are repaired automatically. All 11 test sheets pass both suites.

&#91;embedded content: generation pipeline · 2 test suites, 2 repairs\]

The water tests can repair geometry; the build checks repair labels and report the rest, which is then fixed in the generator itself.

| Suite | Check | Fails when | Repair |
| --- | --- | --- | --- |
| Water | Interrupted streams | a line ends anywhere but a junction, lake, sea, closed basin, swallow hole or the map edge | removed with everything upstream |
| Water | Lakes without outflow | a lake that receives water has no outflow channel | outflow is forced and protected from cleanup |
| Water | Crossings | two streams cross away from a junction | bends toned down, then redrawn |
| Water | Parallel streams | a brook runs alongside another for most of its length | small first-order brook removed |
| Build | Trees in water | a tree symbol stands in a river, lake or the sea | generator fix |
| Build | Contours in lakes | a contour runs inside a lake | generator fix |
| Build | Labels | two labels overlap, or one leaves the sheet | waterfall label dropped, label pulled inside |
| Build | Broken paths | a drawing has missing coordinates | generator fix |
| Build | Uphill streams | water rises along a channel | generator fix |
| Build | Pools in water | a plunge pool lands in a lake or the sea | pool not drawn |
| Build | Sand bars | a point bar lies on another channel or pond | bar not placed |

The first run of the build checks found real defects on four sheets: lakes on a karst plateau, contours in a canyon pond, trees on the edge of the major river, a plunge pool in the sea.

## Weather and weather reading

Weather is simulated as moving systems shaped by terrain; anyone who knows real meteorology can read it from honest observations, and the Weather skill adds precision.

- **Simulation**: one prevailing wind per world; fronts and storm cells cross the map on a coarse grid and time step; terrain modulates them (rain on windward slopes, fog trapped in valleys, wind channelled in canyons, cold pooling). Deterministic from seed + game time.
- **Regional profiles** from biome and terrain (e.g. high mountain: sudden storms, snow above 2000 m; valley: morning fog; arid basin: dust storms, flash floods). Calm areas stay calm.
- **Effects**: movement cost, visibility, risk (floods, avalanches, lightning on ridges), camp choice, snow and sand tracks wiped.
- **Raw observations for everyone**: a realistic sky strip showing cloud types; felt wind, temperature trend, dampness, visibility; landscape signs (valley fog, halos, red sky, animals); distant storms and rain curtains plotted on the map with bearing and time.
- **Instruments (rare)**: barometer (pressure + trend), hygrometer (humidity), thermometer. Readings feed a weather log graph in the journal.
- **Personal weather map**: observations plotted on the player's map (wind arrows, cloud bearings, storms, pressure at camps).
- **Weather skill**: from plain notes at low skill to forecasts with confidence and flood warnings for known canyons and caves. Fixed per observation; never the exact future weather.

**Persistent patterns.** Weather also comes in spells that last days to weeks of game time, with seasonal odds set by the biome:

- **Full rainy days**: a slow front gives steady rain from dawn to night. The ground soaks, fords rise the next day, and tracks disappear.
- **Wet spells**: several fronts in a row. Rivers flood and change the map (as decided), and caves become dangerous.
- **Dry spells and droughts**: seasonal brooks and washes dry up, waterholes shrink to mud and springs weaken. Fire risk and dust rise, and animals gather at the last water.
- **Heatwaves and cold snaps**: stress on water and body heat, frost hollows, ice on the lakes.
- **Winter inversions**: valley fog that can sit for days while the heights are in sun.

**Weather on the map (decided).** Clouds and their shadows, rain cells, fog and sunlight are animated live over the map, from the same weather truth the game uses. Live weather shows wherever the character can see the sky, even over unexplored ground, because a storm or a rain curtain is visible from far away. Fog shows only its top surface.

**Fog and the sight range (decided, replaces the earlier opacity rule).** Clouds, rain and night stay see-through: the map remains readable under them. **Fog is opaque**: nothing under it shows on the map, neither contours nor paths nor objects, except within the character's **sight range**. That range is a circle around the character inside which they see the terrain, the contours and every element, including into the fog.

The sight range comes from the conditions at the character's position (user, 23 Dec, TRANSMISSION 516; replaces the single range):

| Condition | Big shapes | Map detail | Every symbol |
| --- | --- | --- | --- |
| Day | 20 km | 3.2 km | 480 m |
| Dusk | 10 km | 1.8 km | 270 m |
| Full moon, clear | 5 km | 1 km | 150 m |
| Half moon, or starlight on snow | 2 km | 500 m | 75 m |
| Starlight | 1 km | 250 m | 40 m |
| Dark: no moon, clouds or forest | 80 m | 80 m | 12 m |
| Rain, at most | 2.5 km | 1.5 km | 220 m |
| Snowfall, at most | 1.2 km | 600 m | 90 m |
| Storm, at most | 900 m | 450 m | 70 m |
| Fog, at most | 150 m | 150 m | 40 m |

- **Big shapes:** peaks, glaciers, lakes, forest and rock masses, drawn faint, without contours or names. **Map detail:** contours, streams, textures, special objects. **Every symbol:** single trees, stones, pools, names.
- **The shortest limit wins:** the light, the weather, the trees (about 50 m in dense forest, 130 m in open forest) and the relief, which hides what lies behind it. The distances slide with the light, without steps.
- The detail map keeps its own ranges (NL5).

**Inside fog** the character sees only their small circle. The surrounding mountains cannot be observed: the world beyond the range is veiled. **Above fog** they see the fog as a sea of white with peaks rising out of it. **A low sun in the eyes** (under about 9°) blinds a sector towards the sun. The fog hides known topography too: it is opaque (user, 23 Dec, TRANSMISSION 514).

**Rendering (decided).** The weather is animated and rendered continuously: clouds drift, rain falls, lightning flickers, and fog forms and burns off. Still images are only for review captures.

## Seasons, night and light (16 Nov, decided)

Two systems built on what is already decided: the world clock at R = 4 (1 real day = 4 game days, 1 game year about 3 real months), the seasonal snowline, river flow and vegetation colours, the sight-range tables and the lamp ranges. Everything is computed from the world seed and the game time, so the client can work it out without traffic; only the snowpack and lake ice keep a small state. Decided by the user (16 Nov), with changes written in each item. Rejected: NL10 (time underground): the player always carries a watch, a permanent object with no weight and no battery, so the hour is always known, underground too.

**SE1 · Calendar.** A year of 4 seasons of about 91 game days each; at R = 4 a season lasts about 23 real days and a year about 3 real months. The game tracks a continuous year phase (0 to 1), not steps: colours, snow and water change a little every real day, never all at once. The calendar shows the season and how far into it the world is (early, mid, late). Decided.

**SE2 · Local season.** Spring does not arrive everywhere on the same day. Each cell's season is the world phase delayed by its height and aspect: about 4 days later per 120 m higher (Hopkins' rule), about a week later on north-facing slopes, earlier on sunny south slopes and near the sea. So spring climbs the mountain over weeks: green valley floor, flowering mid-slopes, snow above. Autumn comes down the same way. Decided.

**SE3 · Temperature and weather through the year.** Each biome gets a yearly curve: mean temperature plus a seasonal swing, warmest about a month after midsummer. The swing is small near the sea and in the tropics, large inland (continental). Rain follows the biome's regime: dry summers (Mediterranean), a wet season (monsoon, savanna), snow-heavy winters (mountains, taiga). The weather spells already decided draw their odds from this curve, and the daily night-day gap from the climate already used for caves. Decided.

**SE4 · Snowpack.** Snow depth is kept per coarse cell (a few hundred metres): snowfall adds to it when it is below 0 °C, and it melts a few millimetres of water per degree above 0 per day, faster on sunny slopes, slower in forest and on north faces. Wind moves it to lee slopes (the avalanche loading already decided). Depth sets walking speed (soft deep snow very slow without snowshoes or skis), hides small streams and boulders, and its melt feeds the spring flood. Decided, kept simple (the user found wind piling complex to show and manage): no drift simulation; each slope gets a fixed lee factor from the prevailing wind, computed once per sheet, and the map shows only the snow depth as a tint. **Mountain shadows (user, 24 Dec, TRANSMISSION 539):** ground the relief keeps from the direct sun melts more slowly. Proposed (Claude): up to 40 % slower with no sun at all (`melt_cast`); the shade of the slope itself and of the mountains around do not add up, the stronger counts; a sunny slope melts faster only while the sun reaches it.

**SE5 · Ice on lakes and rivers.** Ice grows with the cold accumulated since freeze-up (thickness about 2.7 × √(sum of daily degrees below 0) cm), thinner where water flows, under snow, near inflows and springs. From about 10 cm a person can walk on it: frozen lakes and slow rivers become winter routes. Early and late in winter the ice is thin and can break (soaked, cold, possibly deadly); the player reads it by analysis (colour, sound, cracks), better with skill. Break-up in spring brings floating ice and high water. Decided.

**SE6 · What the season drives.** One season value feeds the systems that already exist: snowline and snow cover, river flow (snowmelt flood in spring, low water in late summer, the rainy season in the tropics), seasonal brooks and lakes, vegetation colours, avalanche types, cave draught direction, canyon water levels, rock conditions (wet, frozen, hot), path decay, day length (below). New: lake and river ice, insects (taiga, marsh and mangrove summers). Decided, without fires for now (no fire season); fauna and flora plug in when they are designed.

**Seasonal colour change (user, 19 Nov, decided).** The seasonal gradient must be less linear and noisier, for a natural feel (trees do not all turn on the same day; slopes, heights and single stands vary). Colour change targets first the tree entities, then the zones. If a zone cannot be drawn with a gradient, it gets no colour change at all.

**Forest stands and seasonal colour together (user, 29 Nov, decided; tried in the vegetation colours render).** Inside a forest, patches of colour are species stands: each stand has its own mix of species (beech, maple, birch, aspen, oak, rowan, larch, spruce, fir), drawn from the biome's flora. Each tree takes its colour from its species' calendar in the DB (bud, leaf, autumn turn, fall), shifted later with height (SE2) and on north slopes, plus a small per-tree offset, so trees in one stand do not all turn on the same day. Zones under the trees follow their stand's mix, so a beech stand turns orange while a spruce stand next to it stays dark green and a larch stand goes gold then bare. Meadows follow a grass calendar (spring green, summer, dry gold, brown, snow). The map uses the Atlas legend style, with the colours multiplied over the relief shading.

**Stands in the generator (M1 2c-5, built 11 Dec; values Proposed).** Twenty-five stands, each a mix of trees of the fauna and flora tables (`data/source/world/forest_stands.csv`), with the warmth and rain it needs and its site: ordinary ground, wet ground (alders along brooks, bog pine), mountains of hot lands (cloud forest), savanna rivers, the tree line (crawling pine), mangrove, volcanic rock. One slow noise per stand decides which of the suitable stands holds each place, in patches from about 0.2 to 1.5 km, larger in some parts of the country. The main species sets the tree symbol. Colours follow each tree's calendar (`tree_calendar.csv`: the nine trees of the vegetation colours render, and Proposed values for the others): 4 days later in spring and earlier in autumn per 120 m (0.8 °C), 7 days on north slopes, up to 8 days by place and 6 by tree. The ground under the trees takes 36% of its stand's colour change, so summer keeps the usual drawing tone. Grass changes where the year averages under 15 °C; tundra, heath and scrub change with their shrubs (below); other zones do not. Snow is not drawn yet (SE4). In the tropics (22 °C or more at sea level, so no cold season) a stand whose main species sheds its leaves grows only if it is one of hot lands (its warmth range reaches above 20 °C): a mountain there never takes autumn colours (A8).

**Shrub seasons (user, 11 Dec; values Proposed).** Tundra, heath and scrub have stands too: 22 mixes (`data/source/world/shrub_stands.csv`) of 40 plants of the fauna and flora tables, chosen by warmth, rain and site like the forest stands. Each plant has its calendar (`shrub_calendar.csv`), from its Season look where it has one: creeping birch and bluestain berry turn russet, ground willow yellow, flowers and berries show for a few weeks. The map shows it in patches: the ground blends towards the colour of its shrubs as they turn, and shrub symbols take their own plant's colour. The grass calendar (`ground_calendar.csv`) and the day shifts (`season_rules.csv`) are data as well.

**SE7 · Living seasons.** Forage follows the local season: shoots and greens in spring, berries in summer and autumn, nuts and mushrooms in autumn, roots and bark all year. Animals: births in spring, migrations and the rut in autumn, hibernation in winter, more tracks readable in snow. Fishing follows spawning runs. These plug into the forage markers and hunting zones already designed, and will be detailed with fauna and flora. Decided.

**SE8 · Seasons as long play.** A season lasts about three real weeks, long enough to plan for: long summer days for big trips and high routes, autumn to stock food and wood, winter routes on ice and snow but short days and cold, spring floods closing fords. The offline rules keep running through the season (snow can arrive at a camp while the player is away). The first spawn of a character avoids the worst of the season (fairness filter already decided). Decided, in the user's frame: exploration goes on in every season; survival is a mechanic, not the goal of the game.

**NL1 · Sun and day length.** The sun's height comes from the season and the world's latitude. Day length = 12 h ± a swing: about ±1 h in the tropics, ±3.5 h at mid-latitudes (8.5 h in winter to 15.5 h in summer), ±6 h in the far north, with midnight sun and polar night beyond. Dawn and dusk last 30 to 60 game minutes (longer far north). Relief matters: the sun rises later and sets earlier in deep valleys and on north faces, using the shadows already traced toward the sun. Decided.

**NL2 · Question: the same hour every day.** At exactly R = 4, one real day holds exactly 4 game days, so a player who always plays at 20:00 real always lands at the same game hour (here 08:00) and may never see night, or never see day. Proposal: the sun's day lasts 6 h 15 min real instead of 6 h (each game hour about 15.6 real minutes; actions and needs stay on R = 4). The same real hour then lands about 4 game hours earlier each day, and in about 6 real days a regular player sees dawn, day, dusk and night. Keep exactly R = 4 and accept the lock, or add this drift? Decided: add the drift. Render to check the whole section: Sun and Season (archived Claude artifact).

**NL3 · Light level.** One value from 0 (black) to 1 (full day) at the character's position: sun height, then the moon (NL4), × cloud cover (overcast about ×0.4), × canopy (dense forest about ×0.3), × relief shadow at dawn and dusk; fresh snow doubles night light. This one value sets the sight ranges, the map's look, movement at night and how well plants, tracks and rock can be read. Decided.

**NL4 · Moon.** A real lunar cycle of 29.5 game days, about a week real. Full moon on a clear night lights the land almost like late dusk; a half moon gives about half that; at new moon only starlight. The moon rises about 50 game minutes later each night, so moonlit hours shift through the night across the cycle. The calendar shows the phase so trips can be planned around it. Decided, and the UI gives the moon's information: phase, rise and set times, and the tides it drives where there is a coast.

**NL5 · Sight at night.** The existing table (big map 3.2 km, 1.8 km, 250 m; detail map 40, 24, 6 m for day, dusk, night) gets the night graded by light:

| Light | Big map | Detail map |
| --- | --- | --- |
| Day | 3.2 km | 40 m |
| Dusk | 1.8 km | 24 m |
| Full moon, clear | 1 km | 14 m |
| Half moon, or starlight on snow | 500 m | 9 m |
| Starlight | 250 m | 6 m |
| Overcast or forest, no moon | 80 m | 3 m |

**Lamps:** decided without eye adaptation (user). A lamp simply adds its own lit range around the character (headlamp 10 m), on top of the night sight range from the table. Revised 16 Nov (user): the lamp lights a bit more, with a gradient: bright to its range, then the surroundings fade slowly into the moonlight (headlamp: full to 10 m, faded out by about 28 m). Never a black screen: without a lamp on a moonless night the ground near the character stays faintly readable (a minimum light floor), so the player is never blocked from moving.

**NL6 · Light is a resource.** Same lights as underground (candle 2–3 m, torch 5 m, headlamp 10 m, strong lamp 20 m), with a duration: a headlamp battery about half a night, a candle 4 game hours, a crafted torch about 1 game hour, a lantern on fuel. Spares weigh and count in the bag. The campfire lights a pool around the camp and is seen from far away (already decided); other players' lamps and fires show at night from kilometres. Decided (torch about 1 h).

**Light sources and power (16 Nov, user; details for later).**

- **Equipped headlamp:** charged automatically by a solar panel on the backpack. One battery lasts about half a night.
- **Batteries:** can be stacked (spares in the bag) and are charged at camp from the power available there (*power column of the item database*). The backpack panel only charges the equipped lamp.
- **Other electric lights** (strong lamp, small lamp, projector, and so on) follow the same rules, each with its own capacity, power and charging time.
- **Lights without power:** glow sticks (consumable), dynamo lights (light in exchange for effort), fire torches (crafted and used up, about 1 game hour).
- **Extra lights and batteries:** ordered or found (*balloon drops and lore places; item database*, with gear and supply).

**NL7 · Moving at night.** Speed off path falls with light: about ×0.6 with a headlamp, ×0.4 under starlight without one, while a good path (level 3–4) keeps about ×0.85. Risk on rough ground (scree, boulders, cliff edges, river banks) rises about ×3, and walking off an unseen edge becomes possible. Drift (getting lost, see Skill progression > Hiking) grows in the dark and is cut by the Hiking skill, light, paths and cairns help (no star reading: the map is always north-up). Crossing a river at night is strongly discouraged. Decided.

**NL8 · The night as a world.** Nights are colder (the night-day gap of the climate), with cold air pooling in valleys (decided wind rule) and frost hollows. Some animals are active at dawn, dusk and night; predators come closer to an unlit camp. Some places change at night (beautiful by day, weird at night, decided). Sleep is best taken at night: rest at night recovers fully, rest by day a little less (to tune). Decided.

**NL9 · How the map shows it.** Dawn and dusk: a warm tint and long shadows. Night: the map darkens toward the night instrument style already proposed (glowing contours on graphite), while the part inside the sight range and lamp light is drawn normally; remembered ground fades as it already does. The season shows in the map's colours (already decided) and a small sun-and-moon dial gives the hour, the day length left and the moon phase. Decided. The night's contours stay discreet: barely there, the 100 m lines a little stronger; what the character sees fades out over a zone with an uneven edge, at night and in fog (user, 23 Dec, TRANSMISSION 514, 515). On the explorer's map, known ground hidden at that moment is a dark blue-grey, a little darker than the ground in view, never black (user, 24 Dec, TRANSMISSION 544).

**Map shadow style (user, 4 Dec, for the later dynamic shadow engine).** Shadows are only lightly smoothed (user, 23 Dec: too much smoothing made the relief unreadable), and their darkness never hides features: relief, contours, lines, symbols and texture stay readable inside them. Shadows are flat tones with no gradient (like cel shading) and no border line (user, 23 Dec, TRANSMISSION 514; the edge line of 4 Dec is dropped), a neutral grey on snow (user, 23 Dec, TRANSMISSION 515), to recall the relief shading of paper maps without copying it. The game's map has no relief shading: the sun is its only light, and the relief is told by the contours and the shadows (user, 23 Dec, TRANSMISSION 517). The big paper map keeps its shading, since it has no light source. Flat shadows are the default, and Settings offers cast shadows, drawn as the sun throws them; flat shadows leave out the small ones standing alone, cast by ground steps of a few metres (user, 23 Dec, TRANSMISSION 521). **Depth shading (user, 25 Dec, TRANSMISSION 559, 560):** hollows, gullies and the feet of slopes darker than open ground, by how much of the sky the relief around hides, whatever the sun; Off, Half-soft or Soft in Settings, Soft by default (user); summits and ridges are a little lighter, so that low plateaus and valley floors stay light (user; up to 9 % lighter, Proposed); whole under clouds, weaker in the sun and weakest in its shadows, and only where the explorer knows the relief (levels and limits Proposed).

## Animals on the map (16 Nov, decided)

Animals are never single entities on the map (scale, and the memory cost of behaviour). They live as zones (user's idea, points 1 to 7 decided).

1. **Herd patches.** The world holds patches, not animals: a herd, a pair, a pack, a colony. A patch is a few numbers: species, centre, size, shape seed, head count, state (resting, feeding, moving, fleeing, rut). A valley sheet holds a few dozen. Animals that do not live in groups (insects, small birds, fish) are a background density from the terrain instead: fish per stretch of water, ticks in tall grass in season.
2. **Movement every game hour.** Each patch follows a daily and seasonal plan from the species database (feeding meadows at dusk, back to forest by day, moving down in winter, hibernation). One game hour is 15 real minutes, so the load is a few dozen positions per sheet; patches are shared world state for all players, with low traffic.
3. **Frightening.** Noise, coming close, or scent carried on the wind (the wind fields) makes a patch flee at once, a few hundred metres away, and calm down over a few hours. Hunting lowers the head count, which recovers by season; overhunting empties a zone (already decided).
4. **On the map, only what the player knows.** No patch is shown until it is detected. Once seen, or once enough signs are found, it shows as a noised dot stipple in the map's style: a colour per animal family, density for abundance, blended edges, fading as the information ages. A polygon outline appears only when the zone is well known (Tracking skill), as for the hunting zone notes.
5. **From afar.** Inside the sight range, an Observe action gives the species, a rough count and the behaviour; its precision depends on light (night sight tiers), distance and skill. A patch out of sight keeps its last known place, which fades.
6. **By contact.** Inside a patch, encounter checks run by its density. An encounter creates individual animals for that moment only, in the close or detail view (see, track, hunt, or they flee); they vanish when it ends, so no behaviour is kept in memory. Tracks, droppings and calls are placed procedurally inside the patch where the player looks.
7. **Danger and camp.** Predators and dangerous animals use the same density for their risk, and the offline risk chain at camp reads it too (a predator patch passing near the camp at night).

**Interacting with nature and keeping the map light (decided 25 Nov).** Fills three gaps found on 25 Nov: what each target's right-click menu offers, how short-lived resources appear, and how the map avoids clutter. Every verb below uses an item or rule that exists.

- **IX1 Tools are taken, not equipped.** An action that needs a tool or a consumable takes it from the Bags (or the rig, when at the rig or camp) by itself; the menu line names the item it will use ("Pry off — knife", "Salt the hole — salt, 5 g"). Missing item: the line is shown and refused with the reason. A consumable loses what is used (a pinch of salt comes off CO-019). Nothing is equipped for a single action.
- **IX2 Hands: only what is held while moving.** The Hands screen has two hand slots for things whose holding changes play: trekking poles (both hands), ice axe (self-arrest needs it in hand, MM5, RX16), bow ready (RX5), spear, a held lamp, a paddle. Climbing moves that need free hands refuse while something is held. A right-click action puts held things down and picks them back up by itself. Salt, knife and the like never go to the hands.
- **IX3 Menus by target.** Plant marker: Look, Observe, Harvest (part and season from the database), Take a specimen, Photograph. Tree or deadwood: Collect wood (saw and hatchet GM-024 for big wood), Take tinder or bark, Tap sap (in season, pot). Ground: Dig (digging tool GM-023: roots, tubers, sand), Make camp, Leave a cache. Shore at low tide: Gather (shellfish, seaweed), Pry off (knife), Dig or Salt the hole (razor shells), Search pools. Water: Fill (bottle, filter), Fish (fishing kit), Set a fish trap, Cut an ice hole (FI 40), Cross (crossing rules), Bathe (geothermal). Animal patch or sign: Look, Observe, Follow the trail, Stalk, Hunt (bow or spear, RX5), Set a snare. Carcass or catch: Butcher (knife), Take a specimen. Camp: the camp actions already decided (cook, dry, hang food, sleep, study, journal, Check the body).
- **IX4 Short-lived markers.** Some forage and signs come from events and carry a lifetime from the database (a new column, Event and lifetime): kelp heaps and stranded jellies after storms or onshore wind (1–3 game days), mushrooms after rain in their season (3–5 days), ripe fruit (its weeks), a passing fish shoal (CP1, about an hour), a run of silver runners (weeks), a locust swarm (SP1, days). A marker past its lifetime fades even if the player is away (the knowledge ages), and Look says how old it is.
- **IX5 Map layers and a mark budget.** The legend gets switches per layer: fauna, forage, signs, the player's own marks and notes, routes. Far zoom: fauna and forage become soft area tints, no single marks. Close zoom: marks, at most about 30 on screen; past that the oldest and least sure fade first. New or changed marks pulse once. Life with only a background density (fish, insects, small birds, shore life) is never drawn; Look and Observe tell it.

**Fauna and flora database (decided 16 Nov; moved here from the old backlog, 23 Nov).** Species are invented, inspired by real ones (a better feel of discovery and no real-world risk, so no cross-checking against real data), named with a descriptive English name plus an invented Latin-like name. One pilot biome first (temperate mountain valley), kept in the Sheet Fauna and Flora DB (archived Claude artifact); the final database must work offline and stay easy to edit and consult. Real databases are only inspiration.

**Fauna and flora for every biome (decided 24 Nov; all 17 biomes done 25 Nov)****.** The world has no preset biomes (cover is read off climate and ground), so the database needs a fixed list of collection biomes, each a branch of the collections (E4).

- **FF1 Collection biomes (17).** 1 Temperate mountain valley (pilot, done). 2 Temperate lowland forest and rivers. 3 Boreal forest. 4 Tundra and permafrost. 5 Ice and high glacier (nunataks, very little life). 6 Steppe and grassland. 7 Hot desert (sand, rock, salt flats, canyons, badlands). 8 High cold desert (salar, lagoons, bofedal). 9 Mediterranean scrub. 10 Savanna and dry woodland. 11 Tropical rainforest. 12 Cloud forest and páramo. 13 Wetlands (marsh, bog, swamp forest, floodplain). 14 Cold and temperate coast (cliffs, rocky shore, estuary, dunes). 15 Tropical coast (mangrove, lagoon, reef flat). 16 Volcanic and geothermal ground. 17 Caves (karst and lava caves). How it works in play: each map cell gets the collection biome of its cover and climate; a species counts in the biome where it was met.
- **FF2 Size.** About 40–60 species per biome, more where life is rich (rainforest about 70), fewer where it is poor (ice about 15, caves about 25). A species living in several biomes is one row listing all of them, so the total is about 600–750 new rows, not 17 × 87.
- **FF3 Same groups as the pilot.** Fauna: mammals, birds, fish, reptiles and amphibians, invertebrates, plus shore life on coasts (shellfish, crabs, seaweed). Flora: trees, shrubs, herbs and grasses, fungi and lichens. Same columns and values as the pilot, so the encyclopedia slots (E1) are always filled.
- **FF4 Each biome must hold:** 2–4 edible or toxic lookalike pairs (FO, E3); 1–3 dangerous animals and one rare species (Foraging 90 or Tracking high); food for each season (SE7); specimens for the specimen collection (E5); at least one species tied to a mechanic of the place (a geyser-pool alga, a cave fish, a salt-crust fly).
- **FF5 Height bands.** Mountains in other climates reuse the height bands: a tropical volcano goes rainforest → cloud forest → páramo → ice; each species has its height range, as in the pilot.
- **FF6 Names.** As decided: a descriptive English name plus an invented Latin-like name; the real model kept only in "Inspired by (design only)". Names unique across the whole database.
- **FF7 Art.** Every body plan the new species need goes into the generator list (AD7): new kinds such as lizard, turtle, frog, insect, crab, shellfish, palm, cactus, grass tuft, mangrove; to be added to the Art Generator at build.
- **FF8 Production.** One biome per batch, in the same Sheet "Fauna and Flora DB" (a Biome column per row, one sheet per biome for reading) and in the offline CSVs and build script. Order: the biomes nearest the pilot first (2, 3, 4, 6, 13, 14), then the rest. Each batch shown to the user before the next.

**Blended biomes: where species live and where they count (decided 24 Nov).** Cells are often a mix of biomes (mosaic, edges between forest and steppe, a river through a desert). Blending decides where life is; the dominant biome only decides names.

- **FB1 Life follows the blend.** Each cell holds the shares of its biomes (as for music, MU11). Each biome's species appear with that biome's share: in a cell 60% lowland forest and 40% steppe, forest patches and forage markers come at 0.6 of their density, steppe ones at 0.4. A species still needs its own conditions (zone, height, water), so a fish never appears in a dry cell whatever the shares.
- **FB2 Edges are richer.** Where two biomes each hold at least 25%, total density gets +20%, and edge species live only there. In the Biomes column a species is marked core (whole biome) or edge ("2; 6 edge": lives where 2 meets 6). Each biome pair that often meets gets 1–2 edge species, added with the second biome's batch.
- **FB3 Collection credit.** A species met in a cell counts in every biome that lists it and holds at least 25% of the cell; if none reaches 25%, it counts in the listing biome with the largest share. Every species also lives in the pure part of its biomes, so every collection total stays reachable.
- **FB4 The dominant biome is for words and display.** The Look text ("lowland forest"), the biome label on the map, the biome colour look (AD5, time lived in a biome) and the music palette (MU11, with its hysteresis) use the dominant biome. Collections never do.
- **FB5 In the database.** The Biomes column lists numbers, with "edge" where needed. Height bands stay per species (FF5), so on a mountain the blend changes with height as well.

**Batch 1: biome 2, Temperate lowland forest and rivers (accepted, 24 Nov).** In the Sheet Fauna and Flora DB (archived Claude artifact), sheet "B2 Temperate lowland" (reading list) and new rows in Animals and Plants and fungi. 91 species: 45 new (24 animals, 21 plants and fungi) and 46 shared with the pilot valley (their Biomes cell becomes 1; 2, height minimum lowered to sea level, lowland zones added: meadow and hedges, floodplain forest, big river). Five new species also live in the pilot valley (ghost hawk, warty toad, grave yew, hip rose, glove bell). FF4 check: new lookalike pairs lace parsley / mouse hemlock, knit bone / glove bell, parasol cap / false parasol, ink stainer / meadow cap, moon puffball / pale shroud egg (plus the pilot pairs); danger: wood bison (2), with rooting boar and valley wolf; rare: wood bison, river pearl mussel (pearl specimen); food in every season: torch reed roots and shelf oyster in winter, frost sloe and hip rose after frost, chestnuts that keep; place mechanics: dam beaver floods paths and makes ponds over the years, the silver runner's autumn run up the falls, night eels crossing wet meadows. New zones: meadow and hedges, floodplain forest, big river. Biome 2 is larger than FF2's 40–60 because it is rich and shares much with the pilot; later biomes keep to FF2.

**Batch 2: biome 3, Boreal forest (accepted, 25 Nov).** Sheet "B3 Boreal forest" in Fauna and Flora DB (archived Claude artifact). 70 species: 26 new (14 animals, 12 plants, fungi and lichens) and 44 shared (pilot conifer species and lowland waters). Some new species also live in biomes 1 and 2, so biome 2 now holds 95. First edge species (FB2): speck grouse, "3; 2 edge". Several rows already list biomes 4 and 13 (moss deer, ravager, trumpet swan, ice cod, freeze newt, bog midge, amber cloudberry, marsh tea, blood moss, deer moss). New zones: bog, tundra. New flora group: Moss. Lookalike pairs: carrot milkcap / woolly milkcap, marsh tea / false marsh tea. Danger: bog elk (2), with bear, wolf and ravager. Rare: river tyrant, dark marten. Winter food: ice cod under the ice (ice fishing, FI 40), deer moss, black knot tea, sand pine bark, crow heather berries under snow. Uses and behaviours that need a mechanic are not decided here: they wait for the grounding check below.

**Batch 3: biome 4, Tundra and permafrost (accepted with TP1–TP3, user "Go", 25 Nov).** Sheet "B4 Tundra" in Fauna and Flora DB (archived Claude artifact). 48 species: 23 new (12 animals, 11 plants, fungi and lichens) and 25 already in the database (11 from the pilot's high ground: wolf, bear, frost hare, winter weasel, snow grouse, marmot eagle, raven, char, sailfin, bumblebee, berries and bitter lichen; 11 listed for tundra by batch 2: moss deer, ravager, trumpet swan, ice cod, freeze newt, bog midge, cloudberry, marsh tea, crow heather, blood moss, deer moss). Some new species also live in biomes 1, 2, 3, 5 and 13. Edge species: frost falcon, "4; 3 edge" (the treeline). Lookalike pairs: horn angelica / water death (deadly, stream banks), late webcap (deadly) / yolk funnel. Danger: wool ox (2), with bear, wolf, ravager and raider skua (1). Rare: frost falcon. Winter food: rock tripe and deer moss boiled, leather berry and crow heather under the snow, ice cod and char through the ice. Specimens: wool tuft, white owl feather and pellets.

**Batch 4: biome 6, Steppe and grassland (accepted with SP1–SP2, 25 Nov).** Sheet "B6 Steppe" in Fauna and Flora DB (archived Claude artifact). 39 species: 24 new (13 animals, 11 plants and fungi) and 15 already in the database (ember fox, valley wolf, field hare, marmot eagle, raven, green-neck duck, mewing buzzard, zigzag viper, grass tick, mend leaf, meadow cap, ink stainer, smoke juniper, hedge thorn, hip rose). Shared rows gain the zone steppe grass. Some new species also live in biomes 2, 7, 9, 10 and 14. Edge species: thorn shrike, "6; 2 edge" (where thorny hedges meet open grass). Lookalike pairs: steppe chive / star lily (deadly, no onion smell), plus meadow cap / ink stainer. Danger: dun horse (1), with valley wolf and zigzag viper. Rare: heavy bustard, steppe falcon, dun horse. Winter food: thorn buckthorn and hip rose berries on the branches, sweet root, covey partridges, antelope herds on their winter grounds. Specimens: bustard display feather, antelope horn, horse hair tuft, tortoise shell.

**Batch 5: biome 13, Wetlands (accepted with WP1–WP2, 25 Nov).** Sheet "B13 Wetlands" in Fauna and Flora DB (archived Claude artifact). 53 species: 25 new (14 animals, 11 plants and fungi) and 28 already in the database (19 from the lowland: otter, beaver, heron, kingfisher, duck, stork, pike, eel, frogs, newt, toad, snake, turtle, brook alder, bark willow, mouse hemlock, knit bone, torch reed, plus bog elk; 9 listed earlier: trumpet swan, tundra goose, bog midge, cloudberry, marsh tea, false marsh tea, blood moss, wool sedge, water death). New zone: reed bed. New animal group: Annelid (leech). Edge species: reed cat, "13; 2 edge". Lookalike pairs: spring cress / dead man's parsnip (deadly), honey cluster / sulphur tuft, plus marsh tea / false marsh tea and horn angelica’s water death. Danger: bog elk (2), bleed leech (1). Rare: boom bittern, reed cat. Winter food: thatch reed and torch reed rhizomes, bog cranberry under the snow, pond lily rhizome, mud carp under the ice, horn nuts. Specimens: drumming tail feather of the snipe, crane feathers.

**Batch 6: biome 14, Cold and temperate coast (accepted with CP1–CP3, 25 Nov).** Sheet "B14 Cold coast" in Fauna and Flora DB (archived Claude artifact). 46 species: 30 new (20 animals including 8 shore animals, 10 plants including 4 seaweeds) and 16 already in the database (ember fox, slip otter, raven, stilt heron, green-neck duck, snow sparrow, night eel, silver runner, smoke juniper, hip rose, meadow cap, ink stainer, dead man's parsnip; listed earlier: thorn buckthorn, thatch reed, gale myrtle). New zones: sea, sea cliff, rocky shore, sand beach, dunes, estuary, salt marsh. New groups: Echinoderm, Cnidarian, Seaweed (the shore life of FF3). No edge species: the coast meets other biomes along a line, and its own zones (dunes, salt marsh, estuary) carry the transition. Lookalike pairs: black lovage / dead man's parsnip (deadly, same coastal paths), meadow cap / ink stainer on dune grass. Danger: rock seal (1, bulls in the pupping season), mane jelly (1). Rare: blue lobster, puffing porpoise (a sighting). Winter food: rock cod close to shore in winter, shellfish and seaweeds all year at low tide, sea spinach, urchin roe in late winter, thorn buckthorn. Specimens: shells, moulted crab shell, urchin test, eider down, seal whisker.

**Batch 7: biome 9, Mediterranean scrub (accepted, 25 Nov).** Sheet "B9 Mediterranean" in Fauna and Flora DB (archived Claude artifact). 49 species: 27 new (13 animals, 14 plants and fungi) and 22 already in the database (edge deer, rooting boar, ember fox, raven, mewing buzzard, climbing lark, collar snake, burrow tortoise, grass tick, hedge thorn, hip rose, hook bramble, silver wormwood, sweet root, pale shroud, mouse hemlock, carrot and woolly milkcaps, spotted red cap; listed earlier: honey gorse, black lovage, root oyster). New zones: garrigue, oak woodland, pine woodland, dry riverbed. Lookalike pairs: crown laurel / rose laurel (deadly), anise fennel / mouse hemlock (smell), emperor cap / spotted red cap after rain has washed its spots. Danger: nose viper (2), rooting boar (2), curl-horn mouflon (1), yellow scorpion (1). Rare: tufted lynx. Winter food: locust bean pods (keep all year), holly oak acorns, fire berries, myrtle berries, umbrella pine nuts, olives cured in salt, warren rabbits, thorn asparagus in late winter.

**Batch 8: biome 7, Hot desert (accepted with DP1–DP3, 25 Nov).** Sheet "B7 Hot desert" in Fauna and Flora DB (archived Claude artifact). 40 species: 31 new (21 animals, 10 plants and fungi) and 9 already in the database (raven, circle vulture, burrow tortoise, swarm locust, yellow scorpion, silver wormwood, sweet root, glasswort, rose laurel). New zones: rock desert, gravel plain, salt flat, oasis, canyon, badlands (with dunes and dry riverbed). New animal group: Myriapod. Hidden biters (MP1): saw viper (Danger 3), horned sand viper, death scorpion and button spider (2), wind spider and giant centipede (1), with the yellow scorpion; the zigzag and nose vipers are now marked too. Lookalike pair: desert melon / bitter gourd (deadly; taste first). Danger: saw viper (3), runner ostrich near its nest (2), spear oryx, night hyena, grey monitor (1). Rare: dune cat, spear oryx. Food in the dry months: dried dates, desert melons that keep, sand truffles after winter rain, acacia gum, salt bush, spiny-tail lizards, gazelles. Specimens: ostrich egg shell and plume, the dry fist of Jericho.

**Batch 9: biome 8, High cold desert (accepted with HP1, 25 Nov).** Sheet "B8 High cold desert" in Fauna and Flora DB (archived Claude artifact). 36 species: 26 new (18 animals, 8 plants and fungi) and 10 already in the database (valley wolf, marmot eagle, bonebreaker vulture, raven, rock tripe, bitter lichen, kidney sorrel, thorn buckthorn, steppe chive, star lily); their height maximum is raised to 5,200 m. New zones: puna grass, bofedal, volcanic slope (with salt flat, lake, rock desert). A poor biome, so only one lookalike pair: steppe chive / star lily. Danger: shag yak and ghost leopard (2), valley wolf (2), plateau ass (1). Rare: ghost leopard, worm fungus, a giant spike in flower. Winter food: hay pikas all winter, dried plateau root, viscachas, vicunas, high loach; little plant food. Specimens: vicuna wool, yak hair, condor and flamingo feathers, the worm fungus.

**Batch 10: biome 10, Savanna and dry woodland (accepted with SV1–SV3, 25 Nov).** Sheet "B10 Savanna" in Fauna and Flora DB (archived Claude artifact). 45 species: 35 new (25 animals, 10 plants and fungi) and 10 already in the database (night hyena, runner ostrich, saw viper, giant centipede, swarm locust, circle vulture, water grouse, umbrella thorn, desert melon, bitter gourd). New zones: savanna grass, dry woodland, riverine forest, waterhole. The most dangerous biome so far: mane lion, tusk elephant, black buffalo, river crocodile, grey mamba, puff viper (3). Hidden biters (MP1): grey mamba (termite mounds, hollow logs, old burrows), puff viper (on paths), fat-tail scorpion (2), hair tarantula (1), with saw viper and giant centipede. Lookalike pairs: cooking yam / bitter yam (deadly), desert melon / bitter gourd; tick bean seeds look like beans (deadly). Rare: sprint cat. Dry-season food: baobab pulp and seeds, marula nuts, hook-thorn berries, cooking yam, dried butterfly-tree worms, guineafowl, impala, warthog.

**Batch 11: biome 11, Tropical rainforest (accepted with RF1–RF4, 25 Nov).** Sheet "B11 Rainforest" in Fauna and Flora DB (archived Claude artifact). 60 species: 53 new (37 animals, 16 plants and fungi) and 7 already in the database (tusk elephant, river crocodile, mound termite, sleep fly, giant centipede, cooking yam, bitter yam). New zones: rainforest, rainforest canopy, flooded forest, forest gap. Danger 3: rosette jaguar, helmet cassowary, water anaconda, lance viper, hood cobra, with tusk elephant and river crocodile; Danger 2: white-lip peccary herds, shock eel, river stingray, wandering spider. Hidden biters (MP1): lance viper (leaf litter, logs), wandering spider (logs, leaf folds), fire-sting ant (on the trunks people grab), river stingray (buried in sandy shallows), giant centipede. Lookalike pairs: sweet cassava / bitter cassava (deadly unless soaked for days and cooked), cooking yam / bitter yam; the dart frog is never food. Rare: crown harpy, red ape, dance bird, giant arapaima. Food all year: strangler figs, seed bananas, peach palm (boiled), cacao pulp, cassava, catfish, curassow, agouti, peccary, iguana; cannonball nuts in season. Item list: CO-035 Wild honey added (SV1).

**Batch 12: biome 12, Cloud forest and páramo (accepted with CF1–CF2, 25 Nov).** Sheet "B12 Cloud forest" in Fauna and Flora DB (archived Claude artifact). 40 species: 28 new (17 animals, 11 plants and lichens) and 12 already in the database (listed earlier: roar monkey, dart frog, tiger leech, tank bromeliad, ghost glow, strangler fig; shared now: sky condor, rosette jaguar, giant spike, stone cushion, yolk funnel, late webcap), with height maximum raised to 4,500 m. New zones: cloud forest, páramo, bamboo thicket. Lookalike pair: yolk funnel / late webcap (deadly); husk cherries are eaten only ripe, wild potato only cooked and never its green parts. Danger: rosette jaguar (3), mask bear and eyelash viper (2), wool tapir (1). Hidden biter (MP1): eyelash viper, coiled on branches and vines at hand height. Rare: plume quetzal, wool tapir, cloud olingo, cloud orchid. Food most months: cloud blueberries, husk cherries, wild potatoes, bamboo shoots, cloud oak acorns, crested guan, dwarf deer.

**Batch 13: biome 15, Tropical coast (accepted with TC1–TC2, 25 Nov).** Sheet "B15 Tropical coast" in Fauna and Flora DB (archived Claude artifact). 38 species: 34 new (24 animals, 10 plants and seaweeds) and 4 already in the database (river crocodile, fruit fox, branch iguana, green sheet). New zones: mangrove, lagoon, reef flat. Database total now 494 species (296 animals, 198 plants and fungi). Danger 3: salt crocodile, banded krait, reef stonefish, box jelly, cone shell, with river crocodile. Hidden biters (MP1): banded krait (shore crevices), reef stonefish (stepped on), cone shell (picked up alive). Lookalike pair: sea almond / death apple (deadly). Rare: sea cow. Food all year: coconuts (water and flesh), fish of the reef and lagoon, mud and coconut crabs, giant clam, sea cucumber (dried, keeps), sea grapes, sea purslane, screw-pine fruit; turtle and tern eggs in season.

**Batch 14: biome 16, Volcanic and geothermal ground (accepted with VP1, 25 Nov).** Sheet "B16 Volcanic" in Fauna and Flora DB (archived Claude artifact). 24 species: 20 new (9 animals, 11 plants, fungi, lichen and a heat mat) and 4 already in the database (raven, rooting boar, rock tripe, ember willowherb). New zones: lava field, ash slope, crater, geothermal field, hot spring. New flora group: Alga. A poor biome by design (young rock); its dangers are the ground itself (GT4), with the rooting boar (2). Lookalike pair: ash morel / brain cap (deadly, sickness days later, TP3). Rare: silver spike, heat-nest megapode, ash rabbit. Food: lava berries most of the year, pumice pine nuts, megapode eggs from warm soil, dried mat-fly larvae, ash morels in spring, lava fern fronds, ash rabbits. Hidden biters are now tagged hand, foot or water (HB2) in the database, 21 rows. Database total: 514 species (305 animals, 209 plants and fungi).

**Batch 15: biome 17, Caves (accepted with CV1–CV2, 25 Nov).** Sheet "B17 Caves" in Fauna and Flora DB (archived Claude artifact). 20 species: 16 new (12 animals, 4 plants and fungi) and 4 already in the database (cave oilbird, highland bear and night hyena denning in cave mouths, giant centipede). Caves are detail maps, so species are placed by cave zone: cave entrance, cave twilight, cave dark zone, cave stream and cave pool. A poor biome by design; the danger is the cave itself, and the bears and hyenas that den in its mouth. No lookalike pairs (almost nothing is food). Rare: cave olm, blind beetle, the glow-worm ceiling. Food: blind cave fish and cave crayfish in the water, swiftlet nests. Database total: 530 species (317 animals, 213 plants and fungi).

**Batch 16: biome 5, Ice and high glacier (accepted with IC1, 25 Nov).** Sheet "B5 Ice" in Fauna and Flora DB (archived Claude artifact). 24 species: 13 new (7 animals, 6 plants, lichen, moss and an alga) and 11 already in the database (snow grouse, yellowbill crow, snow fox, snow sparrow, rock seal, rock cod, mane jelly, summit spider, bitter lichen, ground willow, rock tripe). New zones: glacier, snowfield, nunatak (rock island in the ice), sea ice. The poorest biome by design: almost all life sits on nunataks and at the sea-ice edge. Main danger: the ice bear (3), also added to B4 Tundra and B14 Cold coast; the ivory gull is its sign (where the gull waits, a kill and the bear are near). Hidden biters: none (mane jelly stays a water check on the coast). No lookalike pairs. Rare: glacier buttercup, ice worm, ice penguin colony. Also: purple saxifrage (first flower when the snow leaves the rock) and glacier mice (moss balls living loose on the ice). Food: ice seal speared at a breathing hole (a long wait), rock cod from the ice edge, rock tripe and bitter lichen boiled, snow grouse. IX4 events: blood snow (pink patches on old snow, Jul–Aug, until the next snowfall), ice worms at dusk in summer (a few game hours), penguin colonies huddled on the sea ice through winter (months). Database total, rounded at the user's request (25 Nov): 540 species, 320 animals and 220 plants and fungi. Removed 4 weak animals (stonehead and shoal minnow, too small to matter; puffing porpoise, sighting only; ground snowfinch); added 3 plants to the poorest biomes (purple saxifrage and glacier mouse in ice, snakeskin liverwort in caves). All 17 collection biomes now have species (FF1).

**IC1: the ice bear follows trails (decided 25 Nov).** On sea ice and cold coasts, an ice bear patch can switch to a stalking state and follow the player's trail on the big map. Sign: fresh bear prints laid over your own prints when you look back along your trail (existing Signs and Track fields). It uses the existing Danger 3 encounter; no new item or mechanic beyond the stalking state of the patch.

- **Grounded in existing rules.** Bears and hyenas denning in cave mouths are encounters at the entrance (encounter tables). The oilbird's and swiftlet's clicks and the colony bats' dusk stream go to the cave soundscape (MU2); the dusk stream has an IX4 lifetime. Olms, cave shrimp and cave crayfish are signs of clean cave water (like the clearwater crayfish). Swiftlet nests count against harvest beyond need. Drip maidenhair tea: cough and cold (GC6). The glow-worm ceiling is a discovery that lifts the Mind (MA1).
- **CV1: sleeping bats.** From November to March, staying long under a hibernating bat cluster with a lamp or noise wakes them; each waking lowers acceptance a little (as harvest beyond need). Observe shows the cluster, and passing quickly avoids it.
- **CV2: guano dust.** Digging or crawling through old dry guano in the dark zone, under bat colonies, without the gas mask and a filter (GM-071, CO-034) can bring a lung illness a few weeks later (IN2, TP3 delay).

* **Grounded in existing rules.** Bathing macaques sit only in warm safe pools (GT1 class 1, a sign read by Look). The warm-spring cichlid lives only below about 42 °C, under the 45 °C crossing limit. Steam grass marks warm ground (GT6 warm-ground camp bonus). Megapode eggs count against harvest beyond need. Pumice pine resin: wounds (GC6).
* **VP1: heat mats read the pools.** Look on a hot pool shows its mat band (green warm, orange hot, yellow very hot, bare boiling), which gives its GT1 class even at low Observation, before Analyse gives the exact temperature.

- **Grounded in existing rules.** Green coconuts give water as food (FD2). Shore macaques raid food left in the open (VC4). Plunge boobies diving show a passing shoal (CP1). Salt crocodiles follow SV2; the box jelly follows CP3 at Danger 3 (a serious injury). Sand flies raise the Insects level at dusk (GC2). Turtle and tern eggs, and the giant clam, count against harvest beyond need (acceptance). Stilt mangroves are slow to cross (swamp vegetation). Removed while checking: sea almond "shade".
- **TC1: hidden poison in big reef fish.** Large arrow barracudas (and other big reef hunters) sometimes carry a poison that cooking does not remove: an illness that starts a few days after the meal (IN2, TP3 delay). Small reef fish are safe.
- **TC2: the death apple.** Its milky sap burns the skin (a minor burn, IN), and rain dripping through its leaves does too: Look names the tree, and resting or camping under it is refused with that reason.

* **Grounded in existing rules.** Fever bark tea: fever and illness (GC6). Beard lichen dried: wound dressing; cloud bamboo canes: field splints (GM-049); dead wool-monk leaves and beard lichen: tinder. The cave oilbird is also listed for caves (17). Rock cock leks and sword hummingbirds at flowering vines have IX4 lifetimes. Removed while checking: wax palm "candle" and tree fern "holds moisture" (no such items or rules).
* **CF1: fog water.** Wool monk rosettes hold dew and mossy branches can be wrung: Fill from them (to be filtered, GM-006), like the tank bromeliad (RF1).
* **CF2: the strongest fever plant.** A Plant remedy (CO-027) made from fever bark shortens fever illnesses (SV3, RF3, TP3) clearly more than other plants, about as antibiotics (CO-026) do for an infection; numbers to tune.

- **Grounded in existing rules.** Tiger leeches are land leeches (WP2: Itching, Check the body). The spectacle caiman follows SV2. The clay lick at dawn, a fruiting strangler fig, ghost glow on wet nights and raid-ant fronts have IX4 lifetimes. Kapok fluff is tinder, rattan is cord, forest ginger tea is for the stomach (GC6). The giant arapaima is speared when it rises to breathe; piranhas bite the hand that unhooks them.
- **RF1: water from plants.** Water vine: cutting a long piece gives clean water (Fill from the plant marker, about 0.3 L a cut). Tank bromeliad: Fill from its leaf cup, to be filtered (water filter GM-006).
- **RF2: raid ants.** A raid front crossing a camp: leave for a few game hours, or get Itching from bites and lose food left in the open; animals fleeing ahead of it are easier to see (Observe).
- **RF3: night bites at open camps.** Blood bats bite sleepers outside a closed tent (hammock, bivouac bag, tarp): Itching and a small chance of a fever a few days later (IN2, TP3), like SV3.
- **RF4: tropical water.** Wading in murky rivers and flooded forest adds encounter checks for the shock eel (Danger 2: a fall and a shock injury) and the water anaconda (Danger 3) to SV2's crocodile risk; Observe and wading slowly lower them.

* **Grounded in existing rules.** Dog baboons raid unguarded camp food (VC4, GC5). Circle vultures mark carcasses. Tusk elephants digging in dry riverbeds and old hollow baobabs holding rainwater are water signs (DP1). Gnu and zebra herds follow the rain (DP3). Winged termites, termite caps and butterfly-tree worms are IX4 events after the first rains, roasted or dried (Cooking). Red oat grass hides what lies in it (vegetation sight dimming).
* **SV1: the honey guide and wild honey.** Following a chattering honey guide (Observe, then Follow) leads to a wild bee nest in a hollow tree: honey and wax (new food: honey, very high energy, keeps for months). Opening the nest brings stings (Danger 1, a swarm more); smoke from a torch or a smouldering bundle calms them (the decided smoke rule). Leaving wax for the bird is a small ritual that raises acceptance.
* **SV2: crocodiles at crossings.** In rivers and waterholes of biomes 10, 11 and 15, river crocodile density adds to the crossing risk (RC3): signs for Observe are slide marks, sandbars with basking crocodiles and eyes shining in the lamp at night; being in the water there runs an encounter check at Danger 3. Crossing far from the herds' crossing points lowers it.
* **SV3: sleep fly bites.** In riverine woodland by day, sleep flies add painful bites (Itching, GC4) and a small chance of a fever illness that shows a few days later (IN2, TP3 delay).

- **Grounded in existing rules.** Firewood is scarce above the trees: paper tree bark (tinder), tola bush and stone cushion burn (firewood CO-030); spear grass is tinder and thatch. Sky condors circling mark a carcass (sign, IX4). Salt shrimp feed the salt flamingos (patch plans). The giant spike's flowering has an IX4 lifetime. Stone cushion resin: wounds (GC6).
- **HP1: the centuries-old cushion.** Each stone cushion is hundreds of years old: cutting a living one for fuel always counts as harvest beyond need (acceptance drops a little, the decided rule), while dead cushions and tola bush do not. The player learns it from the encyclopedia line.

* **Grounded in existing rules.** Desert melon gives water as food (FD2: every food has a water value). The night hyena raids caches and kills left in the open (VC4). Oasis palm fronds and fibre: shelter, mats and cord (crafting). Sand truffles, the water grouse's dawn flight and the fist of Jericho opening in rain have IX4 lifetimes.
* **DP1: signs of water.** The oasis palm, camel thorn, salt cedar (brackish), spring pupfish and the water grouse's dawn flight line are water signs: Observe shows that water is near and in which direction, and the Camping spot reading (Camping 70, spring or seep) finds it faster near them.
* **DP2: cactus spines.** Harvesting pad cactus without gloves (WE-008) gives Itching (GC4); burning the spines off before eating is part of its preparation.
* **DP3: herds follow the rain.** A patch-plan rule like TP2: spear oryx and sand gazelle patches move, over a few game days, toward ground where rain fell recently (the weather systems know where).

- **IX4 column added.** "Event and lifetime" now sits before Biomes in Animals and Plants and fungi, filled for 28 species so far (mushrooms after rain, kelp after storms, stranded jellies, the silver runner's run, the mackerel shoal, locust swarms, night eels on rainy nights, antelope calving, the steppe tulip carpet, circling vultures).
- **Grounded in existing rules.** Circling vultures mark a carcass, a sign seen from far (like the raven) with an IX4 marker. Olives are cured in salt (salt CO-019, salted food CO-013). Umbrella pine cones are opened by the camp fire's heat. Teas from the fixed list (GC6): rosemary and thyme for cough and cold, myrtle and crown laurel for stomach; mastic resin for wounds. The cicada's song goes to the soundscape (MU2). Removed while checking: "even the smoke of its wood" for rose laurel (no smoke poisoning rule).
- **MP1 Hidden biters (decided 25 Nov, widened by the user to other species).** Species marked as hidden biters in the database (Hunting / fishing cell: "hidden biter, MP1") hide under stones, logs, bark and wood piles: scorpions, some spiders and centipedes, some snakes. Moving stones, gathering wood or bark, digging or reaching into crevices in their zones can bring a bite or sting on the hand: scorpions, spiders and centipedes give pain as a minor injury of the hand (IN1, CP3), stopped by gloves worn (WE-008); a snake bite is its Danger value as an injury (venom), and gloves do not stop it. Observe before moving things lowers the chance (the creature is seen first). Existing members: yellow scorpion, zigzag viper, nose viper; later batches add their own.

**Where hidden biters strike (decided 25 Nov).** Makes MP1 exact for both map scales: "crevices", "stones" and "stepping on" are not objects on the map but the moments a check runs.

- **HB1 No objects, a chance.** No crevice, stone, stonefish or snake is placed on the map. A hidden biter is a chance in the cells of its zones, from the species' density there (like ticks and fish, background density), higher at its active hours.
- **HB2 Three triggers, written in each row.** Hand: moving stones, wood or bark, digging, reaching into holes or under rock, picking up a living shell. Foot: stepping in grass, leaf litter or on paths where it lies. Water: wading in shallows where it lies buried. The Hunting / fishing cell names the trigger ("hidden biter, MP1, hand").
- **HB3 Hand checks come from actions.** The right-click actions that do those things (Collect wood, Take tinder or bark, Dig, Leave a cache, Search pools, Gather at low tide, Pry off, Take a specimen, Make camp) run one check for the hand biters of that cell. "Shore crevices" means Search pools and Gather at low tide on rocky shore and reef flat. Gloves (WE-008) stop small biters, not snakes or cone shells.
- **HB4 Foot and water checks come from moving.** On the big map, each movement segment through a foot or water biter's zone runs one check, scaled by the time spent there, night and light (a lamp helps). Slow pace, Observe before crossing and keeping to known paths lower it; boots (WE-005, WE-006) stop small biters on foot, not snakes. Wading uses the same segment rule.
- **HB5 Detail maps.** Caves, canyons, geothermal spots, lore places and camps use the same action checks; a detail map may show a sign where a biter is likely (a shed skin, a burrow, a ladder track in sand), so a careful player can avoid it.

* **Grounded in existing rules.** Shore gathering at low tide (FD1; the tides themselves: TD1-TD9). Limpets are pried off with the knife (GM-002); razor shells are dug (digging tool GM-023) or brought up with a pinch of salt (CO-019). Grey-back gulls steal food left out on the shore (VC4 raid rule, GC5). Oar kelp lies in heaps on beaches after storms (weather). Dune grass holds the dunes (sand ground). Honey gorse is firewood and kindling. Mussels: cook them, never raw (Cooking raw risks). Removed while checking: bladder wrack "steams shellfish" (no steaming method) and sea lettuce "waste" (pristine world).
* **CP1: diving birds show a fish shoal.** Where plunge gannets and gulls dive together, a mackerel shoal is passing: line fishing from the shore there is better for about a game hour (a short bonus on that stretch's fish density). Seen with Observe.
* **CP2: red water.** In the warmest weeks some coasts have a bloom; mussels, razor shells and other filter feeders become deadly (toxicity 3) for a few weeks. Signs for Observe: reddish water, dead fish and birds on the beach.
* **CP3: stings.** The mane jelly stings when swimming or wading in summer, and when touched stranded: pain (a minor injury, IN) and Itching (GC4).

- **Grounded in existing rules.** Reed beds are the reeds vegetation (density, movement, 2.2 m canopy, sight dimming); bog and marsh ground keep their mobility weight 0.5. Gale myrtle is a second repellent plant for CO-027 (GC3 c). Spring cress raw from water where herds drink can give food poisoning (Cooking: raw risks). The bittern's boom, the laughing frog's chorus and the bell toad's calls go to the soundscape (MU2). Teas from the fixed list (GC6): bog trefoil for stomach, bog cranberry for cough and cold. Horn nut: the "spiny shells hurt bare feet" line was removed (no such mechanic).
- **WP1: the weather loach as a storm sign.** Observing a pond with weather loaches swimming restlessly at the surface tells a storm is a few hours away (the pressure drop of the weather systems, M0–M5). Read with the Weather skill, like other natural signs.
- **WP2: leeches.** Wading or swimming in warm still water (May–Sep) can leave leeches on the legs, unfelt. They give Itching (GC4) and are removed by the camp check, renamed "Check the body" (ticks and leeches).

* **Grounded in existing rules.** Antelope migration and the horse's home range are patch plans (Animals on the map). Marmot, suslik and tortoise sleep underground in season (Season events, patch state). The thorn shrike's larder of prey on thorns is a sign for Tracking and Observation. Teas from the fixed list (GC6): thorn buckthorn and sweet root for cough and cold, silver wormwood for stomach. Locusts are food roasted (Cooking methods).
* **SP1: swarm years.** TP1's boom years also apply to the swarm locust in steppe, desert and savanna: in a swarm year clouds strip the grass in their path for a few days, so grazing herds move away from it.
* **SP2: a third cause of Itching.** Walking through silk feather grass in seed (May–Jul) without gaiters (WE-007) gives Itching (GC4): its seeds work into socks and skin. Gaiters, already in the item list, prevent it.

- **Grounded in existing rules.** Creeping birch is firewood where there are no trees (CO-030) and tinder. Wool sedge marks waterlogged ground in the Look text (Observation reads terrain; marsh mobility weight 0.5). Tundra goose: taken by hand or snare during its flightless moult (hunting methods). Ground willow bark tea: pain (GC6). Horn angelica tea: stomach (GC6). Wool ox and raider skua: Danger values only; their behaviour (the ring and the charge, dives near nests) goes into the encounter tables (to-do Encounters).
- **TP1: lemming boom years.** "Populations grow and shrink" is decided, but not a cycle. Proposal: every 3–5 game years a tundra region has a boom year (cycle lemmings high; white owls nest, snow foxes and raider skuas many), then a crash year with few of all four. One value per region, shown only through what is seen.
- **TP2: herd shelter from the botfly.** A patch-plan rule (Animals on the map): on warm calm summer days, moss deer patches move to snow patches and windy ridges. It tells the player where to find them and why.
- **TP3: delayed poisoning.** The late webcap's sickness comes days after the meal, so the cause is hard to link. Proposal: a toxic species can carry a delay before its poisoning shows (an IN2 condition that starts later). Without TP3, its line loses "days later".

**Grounding check, batches 1–2 (decided 25 Nov).** Some species rows used effects that no mechanic or item supports (insect nets, crushed leaves, camp fences, vitamins). Rule: every use, effect or behaviour in the database points to an existing mechanic or item, or is listed here as a proposal.

- **GC1 Already decided, used as is.** Camp-fire smoke drives off insects, its plume follows the wind, and smoke blowing into the shelter costs rest (Smoke: both bad and useful). Food is hung from a living tree at least 30 m from the sleep spot, or cached; VC4: animals raid food unless hung or sealed. The drying rack (GM-052) and smoking frame (GM-053) hold food in the open. Ice fishing (FI 40). Medicinal plants feed First aid remedies (FA 40, CO-027 Plant remedy). Herd patches follow daily and seasonal plans.
- **GC2 Insects (named in SE6, never defined).** An Insects level per cell, a background density like ticks: high in bog, marsh, lake shore and mangrove zones of biomes 3, 4, 13 and 15, summer only, worst at dusk, none below about 8 °C or in wind above about 5 m/s (the wind arrow). Shown as a status icon with its reason on hover. Effect while high: Mind falls slowly while awake outside, and rest at camp is 25% lower. What lowers it, with what exists: a closed tent (GM-009, GM-010 get "insect mesh" in their use), sitting in the fire's smoke plume (camp only; the trade-off is that smoke in the shelter costs rest, so fire and shelter are placed by the wind), a windy camp spot, and shell jacket plus shell trousers plus gloves worn (half the cost on the move, but more heat in warm weather).
- **GC3** New items for insects: (b) and (c) decided (user, 25 Nov). (b) a Head net (WE-021, neck and face slot, 30 g, start or drop: halves the cost on the move); (c) a plant repellent: a First aid remedy made from marsh tea (CO-027 Plant remedy gets an insect use: Use from Bags, about 3 game hours, Insects cost halved).
- **GC4 Ticks and itching.** Decided (user, 25 Nov): checking for ticks is a camp action, named "Check the body" since WP2 (ticks and leeches) (Actions at camp, a few game minutes), done or skipped by the player. Mosquito bites (Insects level high, GC2) and ticks give an Itching status (affliction icon): while it lasts, rest is lower and the Mind falls slowly; it fades in about a game day, faster with a remedy (path leaf, plant remedy). A tick not removed by the camp check can give a tick illness (IN2 condition) days later, small chance. Values to tune.
- **GC5 Camp raiders use the VC4 rule.** Food in the open (drying rack, smoking frame, food left at camp outside bags and rig) loses a share each game hour while no one is at camp; hung or sealed food is safe. Camp jay: small amounts, by day. Ravager: also empties snares and fish traps and opens unsealed caches. No new mechanic.
- **GC6 Medicinal effects from a fixed list.** Only effects that exist in First aid and Injuries: wounds (dressing), pain (a weak painkiller), fever and illness recovery (IN2), stomach (food poisoning, diarrhoea), cough and cold, bruise and sprain (outside use), sleep and rest (better rest). Rows reworded: "prevents winter sickness (vitamin)" (hip rose, amber cloudberry, sand pine) becomes cough and cold; hedge thorn's "heart" use is removed; honey lime becomes sleep and rest.
- **GC7 Other rows fixed.** Frost sloe: "thorny hedges keep animals out of a camp" removed (no fence mechanic). Dam beaver: dams and ponds become generated features of small streams in biomes 2 and 3 (a dam is a crossing, a pond is water and marsh), with no change over the years; where dams form needs testing in world generation (user, 25 Nov). Bog midge: "nets" removed, it feeds the Insects level (GC2). Marsh tea: repellent use kept (GC3 c).
- **Beaver dams at world creation (slice 5, user, 20 Dec).** A dam system stands on a small stream that flows all year through temperate lowland forest or boreal forest: a catchment of 0.5 to 15 km² (kept as a channel 1.1 to 6 m wide, since the width follows the discharge), under 3 % of slope, forest nearby, one dam system every 2 to 5 km of such stream, some in chains, and at most one dam per 2 km of map width, 50 on a 100 km world (user); beyond the cap whole dam systems are dropped at random so the rest stay spread. The dam holds its pond to its crest: the ground upstream lower than the crest floods, and ground just above the water round it is marsh. A pond that would run round the dam to the stream below is not formed. Dams breaking with time, weather or hunting and ponds emptying belong to the live world, later (user, 20 Dec); until then the "no change over the years" of GC7 stands. Values (dam 0.8 to 2 m high and at most 80 m long, pond at most 400 m from its dam and 4 ha, at least 30 % forest within 100 m, a third of the systems in chains of up to 4 dams) Proposed. Rules in `data/game/sites/beavers.json`. Proposed for later: a few dams already broken at world creation, with an empty pond floor.

**Collectibles and geospots (moved here from the old backlog, 23 Nov).** Collectibles are natural only (the world is pristine): rocks, minerals, fossils, plants, seeds, bones, feathers, shells. The geospot register lists notable places seen or visited (summits, falls, caves, special places, climbing ways), with names, aliases and dates.

## Events and detail zones (early proposal; see Encounters, detail maps and reflex checks, 19 Nov)

The big map holds the world state. Each detail zone (cave, canyon, climbing zone, camp) keeps its own local state, shared by all players. Information flows both ways:

- **Down:** big-map events change the zone (water level from the catchment, snow load from the weather).
- **Up:** a local event with a lasting effect leaves a **reminder** on the big map: a small dated mark on the zone ("avalanche on the route", "cave flooded").

Natural events inside detail zones are **rare**. The one common case is an avalanche the player triggers in a climbing zone.

**Three cases.**

| Case | What happens |
| --- | --- |
| Event starts on the big map while the player is inside a zone | The zone reacts live: water rises in a cave, a canyon floods, and the player has to reach high ground or an exit. **Decided:** the player is warned only if the event can reach them, with a warning delay and a time limit that follow the physics (see Warning and time limit below). |
| Event starts inside the zone while the player is inside | Played out in the detail map (rockfall, triggered avalanche, collapse). Its lasting effect is saved to the zone and reminded on the big map. |
| Event happened while the player was out, then they come in | On entry, the zone applies every event since the last visit, each at its age in nature time. The player finds the aftermath, not the event. |

**Caves and canyons.**

- Flooding is seen on the big map: the river rises, and the cave entrance shows an animated flooded state.
- **Decided.** A flooded cave opens its detail map only to a player carrying diving gear; once the water is out, no gear is needed. A flooded canyon has no entrance at all until its water is back to normal.
- After the water drops: mud, moved debris, changed passages.
- Big-map landslides and debris flows are not placed over cave or canyon entrances.

**Warning and time limit (decided rule, numbers to tune).**

- **Reach test.** A big-map event matters to a zone only if its effect physically gets there: rain must fall in the catchment that drains into the cave or canyon. Rain in the next valley gives no warning and no danger.
- **No announcement.** The player inside is not told that an event happened. They only perceive its physical signs when those arrive: water rising and turning muddy, a change in the draught, the noise of the water upstream. In a canyon they may also see the sky darken.
- **Warning delay** = the time for the flood wave to travel from where the rain fell to the zone: distance ÷ wave speed. Starting value for the wave speed: about 10 km/h of game time on steep streams, slower on gentle ones. Example: rain 12 km upstream → about 70 game minutes → about 18 real minutes before the first signs.
- **Time limit** = from the first signs to a dangerous water level, set by the shape of the passage. Starting values: a canyon 15–45 game minutes (about 4–11 real minutes); a cave 1–3 game hours (about 15–45 real minutes), less near sumps and narrow passages.
- **Choice.** If the exit is farther than the time limit, the player must reach a refuge (high ground, a dry chamber, a ledge above the flood line) and wait for the water to drop. Waiting counts as idle time, with its usual exposure.

**Caves with several entrances (proposal, decided by S2).**

- Each entrance is its own big-map symbol with its own flood state. The diving-gear rule applies per entrance: a flooded resurgence needs diving gear, while a dry upper entrance into the same cave stays open with no gear.
- A lower entrance where the stream leaves the hill (a resurgence) floods first, with fast water or a sump. An upper entrance (a shaft or dry passage high on the hill) usually stays dry.
- Inside, the way out is the nearest entrance the caver can still reach without diving. A flood can cut a caver off from the upper entrance even when it stays dry; then they need a refuge.
- Through trips (in at the top, out at the bottom) depend on the water: in a flood the lower exit closes, and the caver must climb back out the way they came.

### Snow and avalanches (decided, November)

- Snow holds on mountain slopes up to about 60°. Steeper rock and cliffs are only dusted, in streaks.
- **Where avalanches start**: preferred spots and conditions. They need open, snow-loaded slopes of 30–45°; forest anchors the snow. Gullies and convex rolls are favoured.
  - **Winter**: dry slab avalanches on the lee slopes, loaded by the prevailing wind.
  - **Spring**: wet slides on slopes facing the afternoon sun. They are shorter and slower.
- **How they run**:
  - The flow keeps its momentum: no sharp bends (the heading turns a few degrees per step at most).
  - It stops straight away if it meets a counter-slope or a wall.
  - It stops when the line back to the crown is flatter than about 22° (the alpha angle; less for wet snow).
- **Cone shape**: the track always widens, faster as the ground flattens. Relief rising on one side squeezes that side only (cliffs, walls, gullies), so the cone can become asymmetric.
- **On the map**:
  - the crown;
  - the track, swept clean, with trees snapped;
  - the deposit: a wide lobe of hard blocks with a strongly arched front wall of packed snow and ice. It can bury a path or dam a stream.
- **Seasons**: deposits outlast the snow around them as late, dirty patches into spring. Everything melts once the cold is gone (summer, autumn).
- Avalanche tracks are no-camp ground, and camp placement avoids them.

**Avalanche display and terrain (decided).** Tracks and deposits are drawn under the contours, in soft tones that blend with the snow, so the ground shape stays readable. The deposit is drawn as an elliptical lobe ridged at its far end by nested arched fronts. It is also real relief: a few metres of packed debris that the wind model (shelter) and the camp rules take into account.

**Deposits and water (decided).** A deposit covers the streams it crosses: the water runs on underneath it, hidden. Once the deposit shrinks to a late snow patch, the stream shows again. Lakes and the sea keep their level: a deposit that reaches them is simply cut off at the shore. It adds no relief over water and never dams a lake.

### Natural events and the magnitude scale (decided November; not prototyped)

All events share one magnitude scale, **M0 to M5**, so a mudslide, an avalanche and a flood compare directly. Magnitude sets four things together: the footprint, how long the map stays changed, how dangerous it is to be caught in it, and how often it happens. Each event type covers part of the scale.

| M | Name | Footprint | Map change lasts | If caught | Typical frequency (per region) |
| --- | --- | --- | --- | --- | --- |
| M0 | Nuisance | a spot | minutes to hours | discomfort | many per day |
| M1 | Minor | < 100 m | hours to a day | slowed, bruised | a few per day |
| M2 | Moderate | 100–300 m | days | injured, gear scattered | weekly |
| M3 | Major | 300 m – 1 km | a season | badly injured, possible death | a few per season |
| M4 | Severe | 1–3 km | years, often permanent | likely death | about once a game year |
| M5 | Extreme | > 3 km | permanent | death | once in several game years |

(1 game year = about 3 real months at R = 4.)

**Rules shared by every event:**

- **Caused, never random.** Each event comes from the weather truth and the terrain: rain over the last 24 to 72 hours, soil saturation, snowpack, slope, geology, freeze and thaw. It is deterministic from the seed and the game time, so it is the same for every player.
- **Warnings scale with magnitude.** M2 and above give signs before they happen: cracks, muddy streams, falling pebbles, creaking ice, a stream that suddenly drops. The larger the event, the earlier the signs. A careful player can read them.
- **Aftermath on the map.** The map shows only what the player has seen. An event's aftermath appears when observed and is dated in the journal. The map still records the old state until then.
- **Hazard zones are no-camp ground**, and camp placement avoids them: active slide scars, gullies after rain, avalanche tracks, flood lines, ridges in thunder.

**Event catalogue:**

| Event | Range | Cause | On the map afterwards | For the player |
| --- | --- | --- | --- | --- |
| Landslide | M1–M4 | Saturated soft ground (clay, schist, ash, loess) on slopes over \~25°, after heavy or long rain or a thaw | Crown scarp, bare scar, hummocky lobe of debris; may dam a stream into a new lake | Path cut, valley blocked; a new lake can later burst (M4) |
| Debris flow / lahar | M2–M4 | Intense rain on a steep gully or volcanic ash | Gully scoured, a long tongue of mud and boulders, levees on each side | Very fast; never camp in a gully mouth when it rains |
| Rockfall | M0–M3 | Freeze-thaw (spring mornings), heavy rain, lightning | Fresh scree cone and blocks below cliffs | Danger under cliffs at thaw; climbing routes change |
| Mud field | M0–M2 | Heavy rain (a full rainy day, about 30 mm or more) on clay, loess, floodplain, badlands, ash | Wet brown ground, drying in 1–4 game days to cracked polygons | Slow going (about half speed with the rig), tracks stay visible, slippery slopes |
| Flash flood | M1–M3 | Storm upstream, even under a clear sky locally | Wash or canyon floor reshaped, debris lines, pools | Deadly in canyons and washes; listen for the roar |
| River flood | M2–M4 | Wet spell, snowmelt | As decided: floodplain under water; can move the river | Fords impassable, camps on low ground lost |
| Avalanche | M1–M4 | As decided | As decided | As decided |
| Windthrow | M1–M3 | Storm or squall over forest | Fallen trees across paths, open gaps in the forest | Paths blocked, new clearings, shelter lost |
| Thin ice and break-up | M1–M2 | Thaw, currents, spring | Open leads, ice floes on rivers | Crossing danger |
| Cornice and serac fall | M1–M3 | Sun and warmth on snow and glacier edges | Ice blocks below | Danger on crests and under ice cliffs |
| Sinkhole | M1–M2 | Karst after heavy rain | A new doline, sometimes a cave entrance | A new way underground |
| Storm surge | M2–M4 | Onshore storm at high tide | Dunes breached, a new inlet, wrack far inland | Coastal camps flooded |
| Sandstorm, blizzard, whiteout | M1–M3 | As in Weather | Dunes moved, snow drifts, buried tracks | Visibility near zero; shelter or stop |

**Thunderstorms.** Lightning strikes the highest and most exposed points: summits, ridges, lone trees, open plains, water, and tall human structures. There are **no fires for now (meaning no wildfire from lightning; campfires exist, user 20 Nov)**. A strike can trigger:

- **Natural events**: a tree split and falling across a path, a rockfall from a struck ridge, a boulder dislodged into a gully, a stampede of startled animals.
- **Location events at human sites**: a struck ruin, tower or old metal structure. Masonry falls, a long-dead system flickers on for a moment, or a buried entrance is opened. These are a hook for lore.
- **Danger to the player**, by exposure: being high or in the open, near water, under a lone tree, or holding metal raised. This includes the rig as belay with pitons on a climb. Counting the seconds between flash and thunder gives the distance; being crouched and low, or in a forest of even height, lowers the risk.

Storms run M0 to M3 by intensity and how long they last.

Open points:

- tuning of each event's thresholds (rain amounts, saturation, slope);
- which events can chain (a landslide damming a lake that later bursts; a storm causing windthrow and then a flood);
- how human sites react to strikes. (Since the lore: no human sites, only rare remains of the early teams.)

**How the aftermath is drawn (prototype V18).** Every aftermath is drawn in soft tones that blend with the map, and it follows the same rules as avalanches. The scar and track go under the contours. Debris goes over the streams it buries and is cut off at lakes and the sea. Debris lobes add a few metres of relief.

- **Landslide**: crown scarp with ticks, a bare scar, and a hummocky lobe. A lobe that crosses a stream dams it into a new lake. Landslides start on the steeper slopes of their own landscape: about 24° in mountains, the ravine walls on a loess plateau.
- **Debris flow, lahar or flash flood**: the gully is scoured to bare ground between thin levees, and a fan of mud and boulders spreads at the slope break.
- **Mud field**: the wet stage is a light brown wash with short dashes and puddles. The drying stage shows cracked polygons. Only flat, low, soft ground turns to mud.
- **Thunderstorm**: strike marks on the most exposed tops, a fresh rockfall below a struck ridge, a struck ruin, and a windthrow patch with the fallen trees all pointing downwind.
- **Fallen trees across a path or stream**: a short brown trunk laid across the line, with crown twigs at one end, on a thin paper-coloured halo. The path or water stays readable underneath, the mark reads at a glance, and it is no louder than a footbridge symbol. Across a stream it marks a log jam (the stream still flows). The local legend counts them.

All event magnitudes are computed from their footprint on the shared M0–M5 scale and labelled.

**What events become (decided).** Events leave two kinds of change. Their **mass is permanent**: debris lobes, fans and deposits are added to the terrain once and never removed, so they become relief. Their **surface marks fade** as nature recovers.

**Nature time (decided).** Recovery runs faster than world time, so a player sees a scar heal within a few weeks of real play. The same speed-up is the default for every event aftermath, present and future, unless an event says otherwise.

| Stage | Game time | Real time (R=4) |
| --- | --- | --- |
| Fresh | 0 | 0 |
| Early recovery | 2 game months | about 2 weeks |
| Mostly healed | 6 game months | about 1.5 months |
| Relief only | 2 game years | about 6 months |

| Event | Fresh | 2 months | 6 months | 2 years |
| --- | --- | --- | --- | --- |
| Landslide | bare scar, crown scarp, hummocky lobe; may dam a stream | grass and shrubs colonise the scar; lobe still bare in places | young wood on the scar; the lobe is part of the relief (only its hummocks show); the dam is cut through and the lake drains, or stays where the dam was high | only the crown scarp and the hollow remain |
| Debris flow, lahar | scoured gully between levees, fan of mud and boulders | gully greening, fan grassed, boulders | levees faint; fan merged into the alluvial fan; a few boulders | relief only |
| Avalanche | melts in the season; deposit leaves late snow | the track stays open: a permanent corridor without big trees where avalanches recur | same corridor | same corridor |
| Mud field | wet; gone after 1–4 game days (cracked, then nothing) |  |  |  |
| Windthrow, fallen trees | trunks across paths and streams | trunks stay until cleared (by any player) or carried off by a flood | trunks rotted; the gap is young forest | forest |
| Rockfall | fresh blocks | blocks become part of the scree | scree | scree |

**Past events placed at world creation (user, 22 Dec, TRANSMISSION 480).** Landslides are active landmarks: they happen during the game, by the rules above. The world may also start with some already in place, and with avalanche tracks. How, Proposed, for generator G8:

- **Past landslides** stand at a later stage of the table above, so the land has a history from the first day: most at "Relief only" (crown scarp, hollow, hummocky lobe), some "Mostly healed" (young wood on the scar), a rare one still bare. A few old lobes hold a lake behind them where the dam was high.
- **Avalanche tracks** are the permanent corridors without big trees, on the slopes where avalanches recur (open, snow-loaded, 30 to 45°), widening down to an old deposit fan. The snow itself stays an event of winter and spring.
- **Where:** the same slopes as the live events (soft rock, schist or ash over about 24°, wet or thawing country), so old scars show the player where the ground is still unsafe. Never over a cave or canyon entrance, nor beside a climbing zone, as for live events.
- **Live events later:** the same rules start new ones during play, and a past slide can move again.

**Map and knowledge.** The map keeps showing what the player last saw. A fresh scar seen once stays fresh on their map until they see it again; the journal dates it.

## Places fixed at world creation (M1 step 2d, 17 Dec)

Plan accepted by the user on 17 December (TRANSMISSION 411). Points marked Proposed are Claude's working choices, to be shown in review. The build order is in the Build Roadmap, M1 step 2.

- **PL1 One index of places.** Every place the world holds goes into one list made once with the world: its kind, position, footprint, ways in and out, grade, links to other places, a seed for its detail map, and the reason it is there. Hints (LP7a), names (PN1), collections and the catalog (CT1), special places and the detail maps of M6 all read this list.
- **PL2 Two kinds of place.** *Found*: the land already has it (a summit, a col, a ridge, a fall, a canyon) and a finder recognises it. *Placed*: the land explains it but does not show it (a cave, a hot spring, a lost team's camp). A placed place must pass the rules of its ground.
- **PL3 Underground rivers.** Water that goes underground comes out again at a spring that its ground can explain, and the cave is what joins them. A sinkhole is only one way in (user). Others, Proposed: a river that loses its water through its bed, rain soaking through a bare limestone plateau with no visible entrance, a stream that sinks where it meets limestone, meltwater under a glacier, and a lava tube. A spring can have no known entrance above it, and a river can run underground with no way in for a walker.
- **PL4 Cave detail.** The world holds a cave's entrances, depth, water and links; its passages are drawn when it is first opened (Proposed; this narrows "made at world creation" in Detail sites).
- **PL4a Cave numbers and networks (user, 18 Dec).** A 100 km world rich in limestone holds hundreds of caves; several can belong to one network. A network is either a *through* network, with top, side and bottom entrances (water goes in high and out at a spring), or a *blind* one, with several top or side entrances and no way out at the bottom. Sandstone shelters are as dense in rocky desert as caves in limestone. Lava tubes keep a normal density on volcanic ground (rare already, because volcanic ground is rare). No glacier caves.
- **PL4b How caves are placed (slice 2, 18 Dec; Proposed, values in `data/game/sites/land_index.json`, `cave`).** Every swallow hole of the land drains through its limestone body to a spring lower down: a resurgence the map shows, or where that limestone meets a river flowing all year, a lake or the sea. The spring is the one with the steepest fall counted over the distance plus 2 km, so the highest ground drains to the lowest springs (as in the Vercors and Gervanne traces of Scialet 46, sinks 3 to 14 km and 360 to 700 m above their springs; an example, not a cap), within 15 km, else the nearest lower spring. Dry entrances on limestone, 0.12 per km² of limestone standing 30 m or more above its base level, none closer than 150 m: shafts (dry dolines at least 60 m above their spring), windows at the foot of bare limestone cliffs, and holes and cracks in the rocky limestone ground. The mix is coherent and a bit random, never a set balance (user, 18 Dec): each kind's share follows how rich the world is in its ground (cliff feet, dry dolines, bare rock), with a random lean per world. Three in ten dry entrances 100 m or more above a spring join its system; dry entrances within 800 m on the same limestone join each other one time in three; a spring can be entered one time in three, and a network holding one plus a top or side entrance is a through network. Depth: a part of the way down to the spring, eased so that depths over about 1,000 m stay rare, by one law for shafts, windows and holes, so any of them can be small or large (user, 18 Dec); a network also keeps the whole fall of its water. Every cave and network has a spread on the map (its longest straight span), floors (levels, up to 6, more where the water falls far and the cave spreads wide; a network takes the most of its caves' plus one per three dry entrances), ways (branches) and a length as a survey gives it: every passage of every floor and branch, pitches included, never the distance on the map (user, 18 Dec). Survey length = depth + spread × winding × a factor per extra floor and per extra way; a network adds a quarter of the ways joining its entrances to its springs, on every floor. One cave in a hundred and two networks in a hundred are mazes, many passages packed under a small spread, up to 150 times a spread of at most 1 km (user: 1 km on the map, 150 km surveyed). Calibrated on the Scialet 46 topos: Jeunesse d'Automne about 200 m across for 1,374 m surveyed and 499 m deep, the Pullis about 550 m for 2,394 m and 682 m, the Cholet spring about 950 m for 4,331 m (examples, not caps). Rare caves in sandstone, schist and granite cliffs at a tenth, three hundredths and a hundredth of the limestone density. Sandstone shelters in desert country (dune, high cold, canyon and barrens biomes) at the limestone density. Lava tubes on volcanic ground of 2 to 15 % slope, as many skylights per km² as limestone entrances, about 1.5 km long with a skylight every 150 to 700 m. No entrance on ice or within 40 m of it. The length is a real-world size index, not a playable passage budget (user, 18 Dec): it keeps the order and spread of sizes between caves; when cave interiors are designed, a curve turns it into the passage length actually built (proposed: about 1 km stays about 1 km, a 176 km system becomes a multi-trip system of some 15 to 20 km, tuned then), with floors, ways and depth setting the structure. Interiors are built from the seed at first discovery or opening, as already decided, so the land index holds only a point or a line and a few numbers per place.
- **PL5 Canyons.** Any river or stream whose banks are cliffs can be a canyon, even a narrow couloir (user). A gorge is a larger structure: a gorge may hold a canyon, but a canyon does not need one. Canyons stay separate from caves: no canyon leads into a cave (user, confirms the rejection of C4).
- **PL5a How canyons are placed (slice 2, 19 Dec; Proposed, values in `data/game/sites/land_index.json`, `canyon`).** Every water line of the bake is walked; at each point both banks are searched for a cliff starting within 30 m of the channel's edge, and its wall is measured up the face. A canyon is a stretch where both walls rise at least 8 m; it runs on while one wall stands (a break in the other is an exit, CN2's escape gullies) and ends where both walls stop for more than 100 m or one for more than 250 m; kept from 150 m. A bed steeper than 0.7 over 100 m is a face, not a canyon, unless it is a fall of the bake. Water: wet when it flows all year, dry when it is a wash or in desert country, else seasonal. Drops: the bake's falls, and steep steps of the bed of 2 m or more, a long step split into pitches of at most 40 m. Grade as CN9, potholes where a wet or seasonal bed in limestone or crystalline rock has two drops or more, strong flow from 8 m wide. A gorge is a stretch with walls of 150 m or more on both sides within 300 m of the water, talus and a floor allowed, from 500 m, or, without cliffs (user, 23 Dec), a river sunk 45 m or more below the land it crosses between sides that rise 60 m or more within 300 m, at least 0.5 steep on average (values Proposed); canyons inside it are linked to it. No cave entrance opens in a canyon's floor or walls, and a spring there cannot be entered (PL5); a rock shelter may stand in a canyon wall. Close canyons merge (user, 19 Dec): a canyon whose foot is within 300 m of another's head down the water, on the same stream or across a junction, is one canyon with the open ground between them counted as an exit; short canyons stay. Gorges are landmarks for the land, its climate, plants and animals; only canyons are played (user, 19 Dec). Where a canyon and a gorge overlap they count as both, and a canyon whose walls reach the gorge height is in a gorge too, even when short (user).
- **PL5b Glaciers as places (user, 19 Dec: glaciers will be played, so they are counted; method Proposed).** An ice cap drains through many glaciers, so the ice is split by where it flows: each ice cell follows the steepest way down over the ice to its snout (the last ice before open ground); snouts within 200 m are one glacier's; slivers under 30 ha join the glacier they share the longest edge with, and a small glacier standing alone stays (from 2 ha). Each glacier is a place at its snout, with its area, length from the snout and highest point. On the test worlds: none to about 1,400 glaciers, the largest about 20 to 40 km² and the longest 14 to 16 km.
- **PL6 Warm springs without volcanoes.** They can rise on deep faults, far from any volcano, in the safe classes only (GT1 classes 1 and 2) (user).
- **PL6a Where geothermal spots go (slice 3, 19 Dec; user rules, method and values Proposed in `data/game/sites/land_index.json`, `geothermal`).** User: a spot can be on flat or sloping ground, as long as it does not destroy the land or overlap places above it; in a canyon it takes only the lowest floor, and a pinnacle zone inside a spot stays; spots follow the geology and the terrain. Around each active vent 2 to 6 spots and each dormant vent 1 to 3, more on bigger vents, out to 2.5 vent radii; the class follows the distance (GT1): fuming fields near the crater (acid fields three times in ten on active vents), then boiling fields, hot springs, warm springs; a dormant vent's classes are one lower, at most a fuming field. A caldera's floor holds a basin four times larger (boiling field when active, hot springs when dormant) on its lowest dry floor, by the lake that often fills it. An extinct vent keeps warm springs 15 % of the time. Deep faults (PL6): where a stream at least 3 m wide (a valley bottom) enters the front of a crystalline massif, a quarter of the time (three times more on rift worlds), hot springs a third of the time, else warm springs. Each spot takes the lowest allowed cell within 200 m (the nearest for fuming and acid fields, which stand on slopes too) and spreads over the lowest ground around it, never more than 3 to 12 m above it (40 m for fuming and acid fields): never on a cliff, ice, a lake or the sea, only on the bed in a canyon, never within 40 m of a cave entrance or a fall, spots 400 m apart. The heights never change; what the ground holds stays. Elements follow the rock (GT2): travertine terraces for warm and hot springs on limestone; sinter crust and up to four geysers in boiling fields on volcanic rock; mud pots off limestone; fumaroles from boiling fields up; gas in the hollows of fuming and acid fields. A stream through a spot runs warm downstream until it cools to 25 °C (12 °C a km, slower on bigger streams). **Drawing (19 Dec; look from the approved mock-up, method Proposed).** The 20 m map draws each field from the place index, not from the bake, so the bake and the heights stay as they are: the field's cells blurred into one ground with a ragged edge, trees and shrubs cleared; wet ground with orange mats round its rim for warm and hot springs, travertine with small rimstone arcs on limestone, white-grey sinter crust with a grey stipple on volcanic boiling fields, sulphur-yellow ground with a yellow stipple for fuming fields, rust for acid fields; contour lines show through. Each element stands on a cell chosen by the index (game truth, the same for every player): pools (blue, turquoise when hot), geysers (a ring of rays, 80 m apart at least), mud pots, fumaroles (a dot with a smoke curl), gas hollows (a dashed purple ring, in the field's hollows). The warm stream is drawn orange below the field, cooling to amber and fading into the stream's blue. **Occurrence and sizes (user, 19 Dec).** A world away from volcanoes has some deep-fault springs or none, never forced: one factor per world, none at all 35 % of the time (rift worlds always keep some), else 0.15 to 1 of the rate above. Sizes by the field's width: small about 50 m, regular about 200 m, big about 800 m, extra big 1.6 km or more. A spot is small or regular by class (warm springs mostly small, boiling fields mostly regular); a vent's spot is big 6 % of the time and a caldera's basin is big; a volcanic world has one extra big field only 30 % of the time (never systematic), on valley floors and flats: it is sought around its volcano where its disc holds the most flat ground near its level, ringed by relief like Yellowstone's basins (user), and stays big when no such flat exists. Big and extra big fields are scattered patches over a share of their disc (45 %, 30 %), not one blob. Contour lines show through geothermal ground (user). Proposed: ringed basins are chosen among the existing ground, not raised, so the heights and every other place stay as they are. Fields are not round (user): a big or extra big field stretches along the flat ground it lies on (up to 2.5 times longer than wide) with a lobed edge; an extra big field can be of any class from hot springs up, a whole valley of fumaroles included (Proposed: drawn with sulphur crust).
- **PL7 Natural oddities are found first.** The generator searches each world for its true outliers (the lone summit, the lake island, the tallest fall) before anything is planted (user). The list of uncanny places to plant is left for later (user).
- **PL8 Teams chosen by terrain.** A world draws only lost teams whose sites its land can hold: the dive team needs a flooded cave, the students a crater lake (user). The routes of two teams may cross (Proposed). A world whose land fits fewer than four teams gets fewer (user, 19 Dec): the 4 to 8 of LP2 is a range, not a floor. The dive team needs a cave with a sump; many wet caves have one, and the team is drawn only where a world holds more than two caves with a sump (user, 19 Dec).
- **PL9 Empty regions.** Two or three regions of 10 to 15 km per world are left almost without placed sites, on purpose (user). Their summits, rivers and other natural features stay.
- **PL10 Landing spot.** Open, gentle ground near water, with at least two different kinds of place within a day's walk (user). Chosen in slice 4 with the traces, since the team routes and "The trail" (LP10) depend on it (user, 19 Dec).
- **PL10b World size (user, 19 Dec; values Proposed).** The traces scale with the world: lost teams with the map side (4 to 8 on a 100 km side, at least 2, at most the 14 written stories), empty regions and lore places with the area, remains at most three per team site. A big, empty world is fine. Teams are never grouped near the player's landing: they spread over the whole map, each from its own landing spot (a player moves at about 9 km/h without the rig, so a year can cross a big world).
- **PL10a How the traces are placed (Proposed, slice 4).** Teams are drawn in a seeded order; a team that follows another comes after it. Each team's aim is picked among the spots farthest from the teams already placed, and its other sites keep 4 km from other teams; where no such spot exists the team is placed closer rather than dropped (user, 19 Dec: as unclustered as possible, kept anyway). The route is walked on a 200 m grid: 6 km/h (the rig speed), 400 m of climb an hour, steep ground and rivers wider than 30 m cost more. A wet cave holds a sump with a 0.6 chance. Logbook hints (user, 19 Dec, after the first hint review: hints were generic and aimed at points that could not be sighted from the previous site): a hint names only landmarks (big lakes, big rivers, falls, gorges, cliffs of 40 m or more, named without a rock colour (user, 19 Dec: the map shows no rock colour, so "red cliff" would confuse), big peaks (300 m of prominence or more and the highest summit within 4 km; user, 19 Dec: "big peak" only for a big peak) and lone hills (150 m of prominence or more, no higher summit within 6 km), cols, ridges, glaciers, dunes, hot springs, headlands, bays, craters, vents), each with how far it can be made out (3 km for a fall up to 25 km for a high summit). The hint aims at an area: the named landmarks lie within 1.2 km of the site, which the player searches. At least one named landmark must be in sight from the previous site or from the highest ground within 500 m of it (line of sight on the terrain, the earth's curve counted). A landmark in sight must be the only one of its kind in sight that way, or clearly the nearest to where the words point (twice as near); one out of sight is told apart within the stated walking time. Where no clear hint exists, the site first moves to another spot of the same kind within 5 km (LP7d); otherwise the page reads the walk from the team's route (LP7e, below). A forest camp stands where the map draws trees (checked on the map's own cover). No trace site (team site, remains, landing) lies within 100 m of a canyon, except a site that is the canyon itself or a cave in it; gorges keep their sites, since their floor can be walked (user, 19 Dec). Directions use the eight winds (north-east and the rest; user, 19 Dec: "north" for a site to the north-east misleads). "Above" and "over" before a named landmark mean higher in height, "below" and "under" lower (user question, 19 Dec; Proposed reading): the site must stand at least 30 m higher or lower than it. Each page's slots accept only the landmark kinds its sentence makes sense with (a pass lies between two heights, never between two cols; a page that goes down to a river never names a river on the way). Slot types keep each slot coherent (a river where the text runs along it, a height where it is climbed). Remains fill the world to 25 to 40 lore places per 100 km, never fewer than six, on ground of their collection biome (biomes 1 to 17 mapped from the map biomes). The landing spot is chosen with a team's first site 10 to 20 km away when the land allows, so "The trail" can start, and 5 km or more from the map edge. All values are in `data/game/sites/traces.json`.
- **PL11 Missing rock.** A fossil or crystal whose host rock is missing from a world is absent from it, and the collection says so (user; completes MF4).
- **PL12 No pace target.** The pace of play is not defined yet. The density of places is never tuned to a length of session or a distance per session (user).
- **PL13 Ground.** Only geothermal ground and beaver ponds change the terrain in this step. Every other place leaves the heights as they are. Extended (user, 20 Dec): special places make small local changes too (a sinkhole, a summer snow patch, a rock span, a short second outlet, a pillar, a crack), drawn from the index like geothermal ground.

**Land index (slice 1, 18 Dec; rules by the user, reviewed 18 Dec; values Proposed where marked).** The places the land already holds (PL2, found places), found by `core/src/sites` on the finished 20 m land of a bake. The values are in `data/game/sites/land_index.json`. Target (user): hundreds of each kind on a 100 km world, not thousands.

- **LI1 Found where the map shows it.** Finders read the baked 20 m heights and water, and the ground as the map draws it, so a summit, wall or rapid of the index is the one on the map. The index is the same for every player of a world code; each place carries its biome, a seed for its detail map and a sentence saying why it is there.
- **LI2 Summits (user).** Only the tops of sizeable massifs: at least 100 m above the col joining them to higher ground (prominence); less is ignored. Anti-clustering: within 300 m of a higher summit only the higher is kept, unless the ground between them drops a big valley (200 m, Proposed). Tower karst (the karst biome, or where the generator's tower or cone karst is strong) and low-relief desert keep only the highest within 1 km; towers and cones of tower karst keep only the highest within 10 km, whatever the plant cover (user, 18 and 23 Dec: they only grow in jungle climates, and lists of biomes let some escape; a top of 250 m of prominence or more is a real mountain and keeps the usual spacing, Proposed). Tiers (Proposed): minor, notable from 250 m, major from 500 m. A top on a dune is a dune crest, not a summit. Isolation is kept for lone summits (PL7).
- **LI3 Cols (user).** A high passage between two higher places that joins two lower places, found on the land, not from the summits: the ground falls at least 100 m on both sides (within 2 km) and rises at least 50 m to the lower high place (Proposed). Within 100 m only the lowest col is kept (1 km in tower karst, Proposed). A col is linked to the summits on its two sides when they are places.
- **LI4 Ridges (RJ1 to RJ4; user rules on access).** Divides between the catchments of streams draining 0.05 km² or more. A crest starts where the ground falls at least 55 m within 100 m on both sides (more where the biome's factor makes ridges rare, RJ1) and runs on along the divide while it keeps 60 % of that. End branches rising less than 20 m over their junction are dropped (RJ4), and a ridge is kept from 300 m end to end along its crest. A ridge needs a summit on its crest, and one end on walkable ground (dry, no cliff, slope under 0.7) joined to at least 1 km² of it (Proposed); a patch ringed by cliffs counts only where a climbing way leads to it. A ridge reached from one end only stops at its highest summit. Its nodes (RJ2): ends A and B, junctions, notches (lows of 20 m and more), and the summits and cols within 60 m. Revised (user, 18 Dec): summits from 65 m of prominence (definitive; was 100); a ridge reached from both ends needs no summit, and its highest point becomes a summit when it has none; a ridge reached from one end still needs a summit and stops at it. Crest drop 47 m within 100 m (was 55; Proposed). Temperate 0: 298 summits (was 163), 72 ridges (was 20). Drawn clean (22 Dec, Proposed): a ridge is one line from A to B, the shortest way along its crest, plus the side branches that leave it by 150 m or more and rise 20 m; before, the stored crest was a net of short pieces three times the ridge's length. In tower and cone karst a ridge needs a summit of the index: a tower's own crest is not a ridge.
- **LI5 Cliffs and climbing walls (user, building on CW, B6, B9, B10, CL3).** Cliff cells (bare rock or scree steeper than about 50°, a little less in high mountains, or a cap's cliff) block the walker and hold the plants and animals of cliffs; they are not places. The places are climbing ways on walls of bare rock or caps (never scree or ice). A way runs from walkable ground at a wall's foot straight up the face (across ledges up to 40 m) to walkable ground above it; it is at least 6 m high (less is a boulder) and dry. Its foot or its top must be on ground that can be reached (1 km² of walkable ground, or a patch another way leads to; one side is enough). Lines facing alike with alike heights form a wall; a good wall is 70 % steep with an easy foot, a lesser wall 40 % steep with a walkable foot (Proposed). Budget: one way per 1.5 km of good and lesser wall (the decided 400 to 600 m, made three times fewer), at most 1000 per 100 km of map side plus 1000 for every 1000 m of the highest ground above the first 1000 m (user: 2000 m on 100 km gives 2000, 4000 m on 50 km gives 3500); the cap is a limit, not a target. The best walls come first (rock weight by country: limestone and granite more, soft sandstone less; steep share; square root of the height), then the lesser walls with ways up to 100 m only, so poorer walls give more small Classics (user). Heights (user): over 500 m rare (5 % of the budget, Proposed), over 1000 m very rare (1 %), over 1500 m none. Mostly lonely ways (rare spots); a crag sector of 2 to 6 ways side by side, each foot at most 40 m from the next and no two ways sharing a line or a top, is at most a quarter of the places (Proposed), never in high mountains (user). Every ridge gets a face route onto its crest (Ridge mode), from reachable ground, preferably under 500 m.
- **LI6 Falls (user).** Falls of the 20 m pass from 20 m high, on water that flows all year; dry falls are not places.
- **LI7 Rapids and portages (KC2, KC10; user).** The water grade of a stretch comes from the fall of the water over 100 m and the width (slope times the square root of width over 10 m): I from 0.004, II from 0.01, III from 0.025, IV+ from 0.05. Boats need 4 m of width and water flowing all year; water steeper than 15 % is a torrent of cascades, not graded. Runs closer than 150 m are one (Proposed). Grades II and III are rapids, entries of the collection, from 300 m long (user). A stretch of IV+ is a portage, of any length (user): one place where the boat must be carried (KC4); it is not in the rapids collection, since no one may run it (KC6).
- **LI8 Lakes and islands.** Still water from 1 ha is a lake, a tarn or an oxbow; smaller is a pond, described in Look (the tarn counts are kept for now, user). An island is land wholly ringed by one lake, at least 40 m wide and 0.16 ha (user).
- **LI9 The world's records.** Measured on the index: highest, most prominent and most isolated summit; tallest fall; tallest climbing way and tallest crag; longest ridge; largest lake; biggest lake island; longest portage; lowest point at least 1 km from the sea and the map edge (a basin, not a beach or a river leaving the map). The deepest cave and the oldest tree come with slices 2 and 5.

## Special places (early proposal; see Detail maps and the lore answers on strong places)

Rare places that break the pattern of their surroundings. They reward the explorer with lore and collectibles, and they mark the player: beautiful places lift them, weird places unsettle them.

**Coherent exceptions.** Every special place could exist for real, but is very rare. The generator places it only where the world can explain it, and the explanation is kept (geology, water, history), even when the player never learns it.

**Doubt is real.** Weird places always have a natural or human explanation and an uncanny reading, and the game never settles which is true. Clues point both ways. Observation text follows the character: a surveyor reads geology, a pilgrim reads myth, and a low Mind leans toward the uncanny. Even the effects of weird places have possible physical causes (gas, infrasound, magnetic rock, echoes), so doubt stays.

**Three families.**

| Family | Examples | What explains it |
| --- | --- | --- |
| Natural rarities | a summit alone in a flat plain (inselberg); a doline far from any limestone; an island in a lake; a frost hollow that keeps snow in summer; a natural arch; a waterfall that falls into a hole | a buried granite dome; a gypsum or salt lens; a moraine ridge; cold-air pooling; erosion along a joint |
| Superlatives (one per world) | highest summit; deepest cave; lowest point; biggest lake island; oldest tree; tallest waterfall | measured by the generator, named on discovery |
| Uncanny places | a vertical pipe cave ending in a room-like chamber; rock fingers standing in a desert; an eye-shaped hill crowned by a dolmen-like ring; a freight ship stranded far from the sea; a perfectly circular clearing | a solution pipe and a collapse chamber; wind-cut hoodoos; an eroded volcanic plug with fallen columns; an ancient shoreline or a flood; a fairy ring or an old charcoal hearth |

**Natural rarities kept for slice 5 (user, 20 Dec).** All six of the table above (inselberg; doline far from limestone; island in a lake; frost hollow keeping summer snow; natural arch; waterfall into a hole) and five more proposed by Claude and accepted: a natural bridge (a stream through a rock span), an erratic boulder (a big block carried by old ice onto other rock), a lake with two outlets, a lone rock pillar or sea stack, and an open fissure. With them the superlatives: the land index records (LI9), the deepest cave and the oldest tree. Decided (user, 20 Dec): two oldest trees, a slow treeline survivor (cold, dry, steep) and a giant of the deepest old forest. Counts per 100 km world (Claude's proposal, accepted; none where nothing explains a place): inselberg up to 3, doline far from limestone 0 to 2, island in a lake 1 to 3, frost hollow 0 to 3, natural arch 0 to 4, waterfall into a hole 0 to 2, natural bridge 0 to 2, erratic 0 to 3, lake with two outlets 0 to 1, pillar or sea stack 1 to 4, open fissure 0 to 3. Homes of the uniques (accepted): the Listening Stone in a natural arch, the Chaotic geode in an open fissure, the Sleeper in the cave at the foot of a waterfall into a hole; where a world has none of these, the rarest special place it has.

**How many.** Rarity tiers per 100 km world (numbers to tune): notable, about 30; rare, about 10; unique, one each (the superlatives and a few uncanny centrepieces). They are fixed by the world seed, the same for every player.

**How they are found.**

- **Part of the big-map relief:** prominent places (a lone summit, rock fingers, a stranded hull) can be seen from afar. They are only identified as special when observed closely or visited.
- **Scanning:** a scan action reports anomalies within range, with uncertainty (a direction and a rough distance; a stronger signal when closer). Scanning is part of the instrument display.
- **Encounters:** told by people met, read in notes and old maps, or hinted in observation text ("Like the stone ring at the eye-shaped hill").

**Rewards** go to a Places collection in the journal:

- **Lore stories:** fragments that connect across several places into longer narratives.
- **Photos to collect:** a photo action at the place. Some have best conditions (the lone summit at sunrise, the arch in fog), which give a better photo.
- **Music:** camp and ambient tracks unlocked by the place.
- **Gear looks:** patterns and colours drawn from the place (lichen camo from the rock fingers, rust from the ship).
- **Gear types:** rare, found objects (an old ice axe in the ship's hold, a previous explorer's rope in the pipe cave).

**Effects while there, or after camping there** (numbers to tune):

| Kind | Effect | Possible physical cause |
| --- | --- | --- |
| Beautiful (buff) | morale and Mind recover faster; better rest in camp | awe, quiet, view |
| Weird (debuff) | Mind drains; uneasy sleep; more chance of hallucinations | gas in a closed chamber, infrasound from wind in rock, magnetic rock (the compass drifts), strange echoes |

A place can be both: beautiful by day, weird at night. Effects fade within a few game days after leaving.

**Names.** As for all places: a generated name on discovery, plus an alias the player can give, shown under it.

Open points: the full catalogue per biome; whether rewards are once per player or renew; (settled 20 Nov: each thing pays once, EP2) how strong buffs and debuffs are; what the scan instrument looks like.

# Part III · Time, moving and surviving

## Time system

**Absolute world time (decided, November).** There is one clock for everyone, always running at **R = 4**: 1 real hour = 4 game hours, and 1 real day = 4 game days. Nothing speeds it up or lets a character run ahead: there is no lead and no catch-up. Every player lives in the same present, which keeps multiplayer simple and fair. This replaces the earlier lead system.

**Pause (user, decided 25 Nov).** In a solo game the player chooses the pause method when creating the world (a world option, kept for that world): **Real pause**: the world clock stops while the game is paused. **Slowed time** (default): while paused, game time runs at half of real time (1 real hour = 0.5 game hour instead of 4), so the world still moves, slowly. **No pause**: the clock always runs at R = 4. In multiplayer there is no pause: the shared clock always runs at R = 4. The sentences below that say the clock never stops apply to multiplayer and to solo worlds with No pause. Slowed time confirmed by the user as written. Disconnecting is not a pause: closing the game always follows the normal offline rules (the clock runs at R = 4, needs drain, the offline risk chain applies); if the player disconnects while paused, the pause is cancelled first.

**Saving (user, decided 25 Nov).** Two save lists: **Autosaves** and **Player saves**. The player can save at any time, and a save is offered before disconnecting. Autosaves are written on making camp and on leaving a detail map (cave, canyon, glacier, ridge, encounter or lore place); both triggers can be changed in Settings. Extends GM2 (manual, automatic on separate slots, offered on exit). Permadeath is a game and world option, shown at world creation and checked by default: with it on, saves are only for crashes and for continuing, and a dead character cannot be brought back by loading an older save; with it off, an older save can be loaded after a death.

**Natural rhythm.** The body sets the rhythm, not the clock. A game day is about 16 waking hours and 8 of sleep, so a good session is 2 real hours of play (8 game hours awake) followed by 1 hour away (4 game hours of sleep), twice per game day. Sleep debt enforces it.

| Real time | Game time | What happens |
| --- | --- | --- |
| 2 h play | 8 h | first waking stretch |
| 1 h rest | 4 h | first sleep, offline |
| 2 h play | 8 h | second waking stretch |
| 1 h rest | 4 h | second sleep, offline |
| 6 h | 1 game day |  |

- **World clock**: always moves at rate R, connected or not. Weather, seasons, rivers, animals and decay follow it.
- **Every action costs its game time at R**: one game hour of walking lasts 15 real minutes. Nothing pauses the world except the solo pause option (Pause, 25 Nov). The map, notes, inventory and journal are used while time runs, so it pays to read the map somewhere safe.
- **Idle means exposed**: standing still, away from the keyboard or offline, the character lives through everything the world brings in that time (weather, cold, night, animals, floods). Their only protection is where they stopped and the camp they made.
- **Offline**: the character stays where they are, resting or sleeping at camp. The absence is resolved with the offline risk chain.
- **Scheduled events**: cooldowns, healing, weather changes and river levels are queued at game times, not polled.

| Real | Game |
| --- | --- |
| 15 minutes | 1 hour (about 6 km on flat ground with the rig) |
| 1 hour | 4 hours |
| \~2 hours | one night of sleep (8 h) |
| 1 day | 4 days |
| \~23 days | one season |
| \~3 months | one year |

**Not all of it in one year (user, 19 Dec, note for later).** Some content is out of reach within one game year (about 3 real months), on purpose: it is part of the game's philosophy. Some of the people who came to the continent before stayed more than one year.

**Exhaustion forces the rhythm.** Exertion (short-term) recovers with pauses. Exhaustion (sleep debt) recovers only with sleep, in camp, online or offline. Stages: tired → exhausted → breaking → **collapse**.

**Collapse** (at maximum exhaustion): the character drops where they stand, with no camp, shelter or fire, and stays unconscious longer than a normal sleep. The world goes on around them for that whole time, under the worst conditions; death is possible. They wake stiff, cold, maybe injured, and the journal tells what happened.

**Safety rule**: closing the game mid-walk never causes collapse; the character stops and makes the best camp their skill allows.

**Travel speed and the rig (decided, November).** Time can no longer be accelerated, so characters move fast for in-world reasons. Every character wears an exoskeleton, is highly trained, and pulls the **rig**: a mechanised cart that carries the camp, ropes and technical gear. Neither the rig nor the exoskeleton needs maintenance.

| Mode | Flat ground (game speed) | 1 km takes (game) | 1 km takes (real) | Notes |
| --- | --- | --- | --- | --- |
| With the rig | \~6 km/h | 10 min | 2.4 min | full camp and gear at hand |
| Without the rig | \~9 km/h | 6.7 min | 1.7 min | light; camp and gear stay with the rig |
| Rig folded and carried | slower (to tune) |  |  | narrow passages, steep ground |
| Crawling with loads | ferrying (below) |  |  | caves |

**Crossing time (decided):** the 100 km world takes about **4 real hours** (16 game hours) to cross on flat ground with the rig. Terrain slows both modes: slope, scree, sand, snow, bog, dense scrub, fords. Some ground is closed to the unfolded rig: climbs, crawls, ledges.

**The rig is a gameplay aid, not a survival risk (decided).** It cannot wear out, break, be destroyed or be carried off by a current. On climbs it becomes the **belay system**: anchored at each piton stop, and the rest of the gear is hauled up at each stop. This brings the climbing mechanic back.

**Leaving the rig.** The player can go on without the rig, faster but with no camp or gear. A rig left behind stays where it was and nothing harms it. Other players never see it, except after the owner's death, when it becomes part of the remains.

**Caves: folding and ferrying.** Underground, the rig can stay at the entrance, or be folded with the gear packed into technical bags. A narrow crawl is passed by ferrying, and every trip costs its time:

1. Take the bags off and fold the rig.
2. Crawl through with the first load.
3. Leave the load on the far side (unfold the rig if it went first).
4. Crawl back and take the next load.
5. Repeat until everything is across.

For n loads, that is 2n − 1 crossings. Three loads through a 20 m squeeze means five crossings. This is how a cave expedition costs real time, and why choosing what to take matters.

**Action time (decided, numbers to tune).** Run at R = 4, realistic actions would take far too long (a camp set-up 10 real minutes, a climbing pitch 10, a base camp 22). Play must stay dynamic and casual-friendly, so actions come in three kinds.

1. **Blocking actions**: what the player actively does (analyse, set up or strike camp, rappel, climb a pitch, cross a river, fill water, gather wood). They take **1.5 real seconds per realistic game minute, at least 3 s and at most 60 s**. The world clock keeps running normally meanwhile (60 s real = 4 game minutes). A long climb is cut into pitches of 60 s or less each.
2. **Background processes** run on the world clock at R = 4 and never block the player: cooking, the fire burning wood, drying, smoking meat, the wood store refilling, healing, nature recovery, food use.
3. **Movement** keeps the decided speeds. It is the one place where time is meant to be felt.

| Action | Realistic game time | Real time |
| --- | --- | --- |
| Look, analyse a spot | 1–3 min | 3–5 s |
| Fill water, dig a latrine, rappel 12 m | 10 min | 15 s |
| Cross a river, set up a bivouac | 15 min | 22 s |
| Set up a camp, top up wood, climb a 30 m pitch | 40–60 min | 60 s (cap) |
| Set up a base camp | 90 min | 60 s (cap) |
| Cook a meal (background) | 30 min | about 7 min, not blocking |

**Fast but not free.** A compressed action costs fatigue, water and food at the realistic rate: a base camp set up in 60 s tires the character as much as 90 minutes of work would. The choice between a bivouac and a base camp stays a real one.

**Sleep and long rests** are not compressed. The player can watch, act in camp, or log off; the offline rules cover that time.

**Later: filling the wait.** Text commentary on actions, animations and other fill-ups during blocking actions and background processes are to be designed.

Open questions:

- What can the rig not cross unfolded (swims, deep fords)? Settled 20 Nov: the rig always follows, floating if needed (RC4).
- How fast does a character move carrying a folded rig? Settled: the player never carries the rig; it is a crawling machine that moves by itself and stays at cave entrances (20 Nov, 16 Nov).
- Haul time per piton stop on a climb. Settled: no hauling and no pitons; the rig is the belay from below and protection is spits and slings (B5, CL).

## Fog of war and map knowledge

The player's map is knowledge, not truth: it shows only what the character saw, as it was when seen, with a timestamp.

| Level | States |
| --- | --- |
| Tile (1 km) | unknown · glimpsed (seen from afar, large features only) · visited |
| Cell (20 m) | unknown · remembered (as last seen) · visible now |

- **Viewshed**: real line of sight on the terrain from eye height: 2 m, a scanning device worn on the head (user, 24 Dec, TRANSMISSION 532). Relief hides valleys, summits reveal far; cover blocks sight; night, fog, rain and snow shorten range; perception, fatigue and injuries matter.
- Computed on stops and at intervals while travelling: long range on the 100 m grid, near range on the 20 m grid. A tile becomes glimpsed when enough of it is seen from a distance.
- **Underground**: mapped area = line of sight ∩ light range (see Detail sites).
- **Knowledge contains**: seen cells and last-seen time (compact bitsets), observed features with their state when seen, annotations, markers, drawn plan lines, the trail history, weather observations, and later knowledge from found maps at lower precision.
- **Zoom**: world view shows tiles; zooming in shows cells and cartographic detail; unknown areas stay blank paper.
- **Player map scale (user, 14 Dec, TRANSMISSION 384).** The player's map zooms from 2 m per pixel to 0.5 m per pixel, 1 m per pixel by default. Those values are calibrated on a 1920×1080 screen; on other screens the scale is normalised so the default view always shows about 2 km wide by 1 km high.
- **Names**: places get a generated name at discovery; the player can add an alias, shown under the name in their own handwriting style.
- **Forage markers**: detection (line of sight + short radius by target size, skill, light, season) then identification by knowledge: "?" → category ("berries?") → species (edible, toxic, medicinal). Markers fade as observations age or after harvest.
- **Hunting zones**: enough signs (tracks, droppings, sightings) create a zone note; Tracking skill sets its precision (species, abundance, season, overhunting).

**Map grid for sharing positions (user, decided 26 Nov).** The world map view can show a grid overlay with letters and numbers, so players can share where something is ("the lake in M14"). It is a map reference printed on the paper map, not a position fix: the character's position is still read by the player from the map (no GPS, L7). Values (accepted by the user, 26 Nov): off by default, a toggle in the world map view; columns lettered A to Y and rows numbered 1 to 25, about 4 km squares in a 100 km world (the square size scales with world size so the letters stay within A to Z); a finer 0–9 sub-grid inside a square when zoomed in ("M14 3-7": the first digit counts tenths from the west, the second from the north, both from 0). First built on the sandbox's paper map (user, 23 Dec, TRANSMISSION 500): drawn over the picture by the client, so no map is drawn again. The letters and numbers stand along the edges only, with no ID inside the squares, and the lines are a soft, light dark (user, 23 Dec, TRANSMISSION 501).

**Place names (decided 26 Nov, with the user's changes).** Decided so far: a generated name at discovery, the player's alias under it in orange italic handwriting, personal naming on the big paper map (JN4), names shown only on well-seen ground (5e), the geospot register with names and aliases, the team's own names in logbooks (LP7c). How names are made was never defined. Every term with its game effect.

- **PN0 Only the player gives real names (user, 20 Dec, TRANSMISSION 454; changed by the user, 22 Dec, TRANSMISSION 478).** The world has no generated place names.
  - **Big landmarks the player can interact with** (caves, ridges, glaciers, summits and the like) get a plain label at discovery: "Unnamed" and the kind, for example "Unnamed Ridge". The player can rename them at any time. Proposed for the rest of this group: cave networks, lava tubes, gorges, canyons, volcanoes, crags, lakes from 10 ha, islands in those lakes, falls from 10 m, geothermal spots, and the special places (natural arches, sea stacks and so on).
  - **Small, narrow or passage structures** (rapids, portages, cols and the like) get no label by themselves. Proposed for the rest of this group: climbing ways, springs, rock shelters, smaller lakes and falls, beaver dams, animal trails, crystal and fossil spots. The player can still name them.
  - **Zones:** the player can also name an area by drawing it on the map (as below).

  A real name is only ever given by the player, through a right-click action on the place or through the map's actions. This replaces the generated names of PN1 to PN5, PN9 and PN10 to PN17 (kept below as history); the player's names (PN7) and the first-discoverer rule in multiplayer (PN8) stand. The tutorial shows how to name, and the player builds their own map (user, 20 Dec, TRANSMISSION 455). Multiplayer naming (PN8) is to be talked over again. Further answers (user, 20 Dec, TRANSMISSION 456): the player picks the ink of a name, graphite black-grey by default, with white and orange offered, and the names follow the display rules of PN12 (size by significance, along their line without twisted or overlapping letters, two lines when long, a discreet halo only where needed); team names (PN6) are to be tried; the game-map corner shows only the grid square ("M14"); the Name action waits for the game's actions; to name an area the player draws its zone on the big paper map, so no landscape units or whole rivers are computed. A name may run on up to 4 lines, broken where the player presses Enter (never forced to 1 or 2), always centred, and can always be changed afterwards (user, 20 Dec, TRANSMISSION 457). PN0 overrides PN7 where they differ (ink colour).
- **PN1 What gets a name.** Features the Atlas already knows and that a walker would point at: summits and domes, cols and passes, ridges, lakes and tarns, rivers (one name from source to mouth), falls, gorges and canyons, glaciers, caves, valleys and basins, plateaus, volcanoes and craters, hot springs, dune fields, capes, bays and islands, large forests and mires. Small or common features (a pond, a boulder, a stream reach) stay unnamed and are described by type in Look. Large landscapes also get a name, shown at far zoom. Changed by the user (26 Nov): these large areas never follow the tile grid, so names do not look gridded; each one follows a landscape unit (a mountain range, a basin, a plateau, a dune sea, a lake district, a coast), spans several tiles, and can be much bigger than 10 km where the landscape is large.
- **PN2 Who names them (lore).** Nobody lived here, so no old names exist. The name is the one the explorer's field unit (the PDA) files when the feature is first seen well: a plain survey name describing what is there, as early cartographers did. It is the same for every explorer in a world (drawn from the seed, EN4), so players can talk about the same lake.
- **PN3 Built from what is really there.** A name joins a descriptor and a feature word, both taken from the feature's real data: rock colour from rock type (Black, Red, Grey, White), size (Great, Little), shape (Long, Round, Twin, Seven when several sit together, Broken, Needle for a sharp summit, Dome for a round one), height (Upper, Lower, High), water (Milky for glacier water, Salt, Hot, Still), cover (Pine, Reed, Moss, Ash), wildlife from the species database present at that spot (Marmot, Heron, Elk, Owl), sound or light (Loud Falls, Bright Water), wind side (Windward, Lee). Feature words by type and size: Peak, Horn, Dome, Needle, Tooth; Col, Pass, Saddle; Lake, Tarn, Water, Pool; River, Brook, Run; Falls, Cascade, Steps; Gorge, Narrows, Cut; Glacier, Icefield; Valley, Hollow, Basin; and so on. Examples: Black Horn, Long Water, Heron Run, Twin Cols, Milky Steps, Seven Tarns, the Ash Hollow.
- **PN4 Sound like real places, never copied.** Word lists are written by Claude under the writing standard: plain and varied, a few old landscape words (tarn, fell, scar, mere) for flavour, some names in the form "X of the Y" (Falls of the Twin Cols) and some linked to a neighbour (Upper and Lower, North and South). No real place names, no names of people, no invented language. A name is never repeated within a region and rarely in the whole world.
- **PN5 Revealed, not created.** All names exist from world creation; the player sees one once the feature is well seen (5e) or walked, at which point it is written into the geospot register with the date.
- **PN6 Team names.** When the player has found a site whose logbook named a place (LP7c), the team's name appears under the generated one in faded ink; the player can hide it.
- **PN7 The player's alias.** As decided: any named or unnamed feature or point can get an alias, in orange italic handwriting; a setting chooses whether the journal, the catalog and the Book use the alias or the generated name first.
- **PN8 Multiplayer.** Generated names are shared by everyone. Changed by the user (26 Nov): the first player to discover a feature can name it, and that name is shown to all players (the survey name stays in the register under it, and the name is credited "named by" the player's passport name). Other aliases stay private unless traded with a map (MP3).
- **PN9 Data and modding.** Descriptor and feature word lists, with the rules that pick them, are data files (MD L1), so names can be changed or translated; a world of 100 × 100 km holds a few thousand names.

**Place names: what is named, display and choice (user, 20 Dec, TRANSMISSION 452).** Builds on PN1 to PN9. Every term with its game effect.

- **PN10 What gets a name, and its rank.** Every summit and col of the land index, ridges, lakes from 10 ha (changed by the user, 20 Dec: only the bigger lakes; a cluster of 3 to 9 small lakes still gets one name, "Seven Tarns", and an island is named only in a named lake), falls from 10 m, gorges and canyons, glaciers from 10 ha, cave networks and lava tubes, single caves deeper than 50 m outside a network, geothermal spots, lake islands from 0.5 ha, volcanoes, the special places, rivers (one name from source to mouth, a tributary its own name up to the junction), and the landscape units (PN1: ranges, plateaus, basins, dune seas, lake districts, coasts, large forests, mires). Ranges and dune seas follow the terrain; the other units also end where the biome changes, so a forest across three biomes is three named forests (user, 20 Dec). Each name has a rank: 1 landscape unit, 2 major (lakes over 100 ha, the main summits, long rivers, large glaciers and canyons, volcanoes), 3 medium, 4 small. Values in data/game/sites/names.json.
- **PN11 Names are never baked into the map.** Which names show depends on what the player has seen and on the zoom, so the game places them as it draws. Each name carries its words, kind, rank and an anchor: a point, a line (rivers, ridges, cuts, the axis of a landscape unit) or a unit's ground. The world map and the game map read the same list.
- **PN12 How names look.** Size by rank: the less significant, the smaller. No halo around letters by default; a thin pale halo only on mid-tone ground where the name would be hard to read, and paper-white letters on dark ground (user, 20 Dec). Long names may run on two lines (before "of the", or at the middle space). Letters along a line never overlap and never turn sharply: a name that would bend too much moves along its line or is left out at that zoom, and a landscape name falls back to a straight axis. Cartographic colours: water names (lakes, rivers, falls, springs) in blue, ice in blue-grey, relief and the rest in dark brown; no italics. Landscape units in spaced capitals along their axis, rivers beside their line, following its bends, repeated about every 1 to 2 km; ridges and valleys along their axis; a summit's name beside its point with its height; a lake's name inside it.
- **PN13 On the game map.** When a feature is first well seen, its name appears large at the feature for about 4 seconds with one line of data under it ("summit, 2,340 m"), then shrinks and fades to its resting size. When many are found at once (from a summit), only the 3 highest ranks get the large display, one after another; the rest appear directly at resting size. Hovering a name makes it large for the moment and shows its details (kind, size, height, date found, alias, team name). The landscape unit's name is never drawn over the game map: on first entry it shows as a banner at the top of the map frame, after that as a small line in the frame's corner with the grid square ("Grey Fells, M14").
- **PN14 On the world map.** The world map shows ranks 1 and 2 at the whole-world zoom, rank 3 closer in and rank 4 at the closest zoom; landscape names fade out when close. Where labels overlap, the lower rank gives way, then the older discovery. Hover as on the game map.
- **PN15 Wildlife in names (user: the game's own species, never an absent one; method proposed).** A species can lend its name only where it lives: its own biomes include the place's biome, the height is within its range, and one of its zones fits the feature (a lake: lake, pond or marsh, reed bed; a col: alpine grass, rock and scree...). It must be easy to notice (visibility 3 or more, population medium or high). A one-word species is a descriptor ("Ridgehorn Col"); a longer one takes the form "Tarn of the Whistle Marmots".
- **PN16 Never twice in a region (proposed).** A name is never repeated within 12 km and is kept 30 km from its twin where possible; landscape and major names are never repeated in the world. Synonyms of the same fact are kept apart too, and the same fact with the same feature word counts as the same name in a region whatever its form ("Fir Caves", "Caves of the Firs"; user, 20 Dec). A name never borrows from a feature of its own kind. When no true name is left for a feature, it is named after its nearest named neighbour ("Black Horn Tarn", "Long Water Falls"); when even that fails, a small feature stays unnamed (PN1).
- **PN17 The word table (proposed).** The descriptors, feature words and pair words are in data/source/text/place_words.csv, each with the fact read from the land that must hold for it (listed in names.json and core/src/sites/names.rs). The user reviews the words on the review sheets and corrects the table.

### Observation by hovering (prototyped; superseded by Look, Observe, Analyse, OA1–OA5)

In the spirit of Fallout: the player rests the pointer on a thing, and after a short delay a floating text says what the character sees.

- **Delay:** 1.5 s of rest on the same thing (3 s for lore lines), so sweeping across the map never spams text. Moving away hides the text. On touch screens: tap and hold.
- **Length (decided):** at most three statements: what is seen; a line from the character's background; a line from experience ("like the slide near the ford"). The text wraps normally inside a narrow box (about 34 characters wide), so it always reads as a compact block, never one long line. The block can run to 6 lines when all three statements are present. It never clutters the screen.
- **Clarity** = light × distance × Observation skill, adjusted by how easy the thing is to read. Three levels: dim italic (vague, possibly wrong), grey (plain), cream (clear). Cadmium orange marks danger, electric blue marks water and routes; neither is shown at the dim level.
- **Low skill can be wrong.** A novice may read a death-cap look-alike as "might be edible"; the dim style is the warning.
- **No text at all** for what cannot be seen: beyond the sight range, behind relief or rock, or hidden. Lights (a fire) stay visible at night from far away, with their own night text.
- **Content** depends on background (for example surveyor, trapper, pilgrim), skill, experience and lore.

| Map | What can be observed | Sight range (clear, dusk, fog, night) |
| --- | --- | --- |
| Big map | special objects only, scarce: cols, scars, smoke, old forest, fords, ruins, cave mouths. Helps plan long or targeted moves. | 3.2 km, 1.8 km, 150 m, 250 m (map detail, TRANSMISSION 516) |
| Detail map | everything: tracks, plants, rock, springs, remains, dens. Crucial for exploration and progression. | 40, 24, 10, 6 m |
| Camp map | camp ground: flat, dry, wind, cold air, flood marks, wood, hazards. Once the camp is set, practical observations stop and a few lore lines replace them. | 60, 35, 12, 8 m |

## Movement

The player draws plans freely and moves by clicking a target; the walk follows a straight line, optimized only inside a narrow corridor, and repeated purposeful trips wear paths into the land.

**Planning layer**: freehand lines (smoothed) and named waypoints, stored in player knowledge. Pure drawings: no terrain reading, no pathfinding, never followed automatically.

**Click to move**:

- The straight line A→B is cut into slices every 20 m; the walker may shift sideways a limited amount per slice, within a corridor of \~20% of the distance, max \~200 m (to be tested), narrowing to a point at A and B.
- The cheapest way through the slices is chosen by energy cost (Tobler slope model + terrain + paths). The walker always moves forward, so it can never become global pathfinding.
- If the whole corridor is steep, the walker climbs it (forced hard slope); easy terrain afterwards resumes optimization.
- **Toggle** to a pure straight line (corridor width 0).
- **Preview** before committing: line colored by difficulty, time and fatigue estimate, obstacle markers, elevation profile.
- Uses **player knowledge only**: unknown cells count as average terrain; the route re-optimizes ahead as cells are revealed.
- **Obstacles**: avoided if the corridor allows; if blocking, the walk stops at the edge with choices (climb, ford, swim, tool, turn back); some are uncrossable.
- **While walking**: time runs, fatigue builds, checks at intervals (encounter, weather, nightfall, fatigue stage, new obstacle); the fading trail is drawn.

**Path magnetism (decided, November).** When the drawn movement line runs along an existing path (one the player or others created), local pathfinding snaps to that path. This makes travel simpler and gives paths value: the more a path is walked, the more it is worth. When the line clearly moves away from the path, it goes a new way. What counts is the angle of departure, whatever the length of the line.

**Paths**: per-cell wear, no paths at world creation.

- A crossing counts only on a purposeful trip (start to end ≥ \~300–500 m, route fairly straight), once per trip and once per game day per cell; trips between meaningful places count more.
- Levels: 1 trace (4 crossings), 2 track (\~10), 3 footpath (\~25), 4 trail (\~60). Higher levels move faster, help at night, may draw animals.
- Paths show only as continuous lines; the optimizer prefers them, so routes reinforce themselves.
- **Decay**: none for one game season after last use (\~23 real days), then one level per season (biome factor \~×0.7 to ×1.4); a trail vanishes after \~5 seasons of neglect. The offline cap limits loss to one level per long absence. Fading paths are drawn paler.
- Paths outlive the character.

**Path surfaces (moved here from the old backlog, 23 Nov):** no path forms on bare rock, and at most level 2 on dunes; decay follows the biome factor above.

| Surface | Max level | Wiped by | Cairns |
| --- | --- | --- | --- |
| Soil, grass, forest, marsh | 4 | slow decay after 1 season unused | — |
| Seasonal snow over soil | tracks on snow; path below kept | snowfall (tracks only) | — |
| Permanent snow, glacier | tracks only | snowfall | no |
| Rock, boulders, scree, rocky desert | none | — | yes |
| Dunes | 2 | strong wind | no |

**Cairns**: an action needing loose rock nearby (small \~15 min, large \~1 h, seen further). Landmarks, not paths: cut drift while in sight (getting lost, see Hiking), most of all in fog, snow and night. World objects: intact for one season, then slow wear (frost, rockfall, avalanches, animals); repairable; persist after death.

**Cairns in snow and fog (user, decided 30 Nov).** Cairns can also be built on snow terrain. A line of cairns marks a way that can be followed, and a cairn is seen through fog a little farther than the view range allows.

**Cairns in snow and fog: numbers (proposed 30 Nov).** A snow cairn needs no loose rock: packed snow and blocks, about 10 game minutes (×0.5 with Hiking as for stone cairns), on any snow or glacier ground. It lasts until the thaw or a heavy snowfall buries it (the season and weather rules), whichever comes first; a stone cairn on snow keeps the stone rules. In fog, falling snow and whiteout, cairns are drawn at 1.5 times the current view range (small) or 2 times (large), as a grey silhouette, and a cairn in sight cuts drift as a landmark (HK2b). A way of cairns: two cairns within that fog range of each other count as a handrail (HK3), so walking from one to the next keeps drift at the handrail level even in a whiteout. Cairns show on the map as the existing cairn symbol, and a line of them is joined by a faint dotted line once walked.

**Fading movement trail**: the Fallout-style lines behind the cross fade within hours of game time; separate from paths.

### Movement rules, November revision (decided with the prototype, 13 Nov)

These refine the click-to-move rules above. Where they differ, the reconciliation list at the end says what is still to settle.

**Finding the way is the player's (user, 24 Dec, TRANSMISSION 553).** This brings back the first click-to-move rules above and replaces what the prototype had made of them: no free search, no way through or round looked for, no bank followed. The walker goes from A to B, always forward, shifting sideways inside the wandering zone to the ground that tires least, until it arrives or is blocked. A long move with a cliff on the way ends at the cliff: several short moves are the better way to travel, and the tutorial teaches it. The points below hold where they agree with this.

- **What the walker avoids:** nothing in itself; dense forest, rough ground and slopes weigh by the fatigue they cost, inside the zone only. Cliffs, lakes and rivers play no part in the choice: they end the walk, or are waded. An obstacle within 40 m is stepped round when a step aside is enough (up to about 100 m wide), so that a pond or a rock does not end every walk (user, TRANSMISSION 554).
- **Shape of the route:** the least-curvature route first, never stepping steeper than the walkable limit (slope counts both ways: steep descents zigzag too). On a uniform slope too steep to go straight, the walker crosses it diagonally to the corridor's edge, turns, and comes back (switchbacks); whenever an easier line exists, it takes it. Climbing and descending cost effort of their own, so a route goes round a hill rather than over its shoulder.
- **If no walkable route exists,** the walker goes straight and pays for the hard ground.
- **Modes:** *climbing* = crossing a cliff or vertical rock; *couloir* = a narrow passage between rock on both sides, followed straight up or down its line, no zigzag inside; *steep slope* = a steep slope.
- **Paths:** a segment that overlaps a path follows it until the angle condition is reached, then leaves it. Tracks within 2 cells (40 m) of a path merge into it, and a junction links the last unmerged stretch to the path, unless a cliff, a lake or similar lies between.
- **Optimisation off:** the walker follows the segment straight and pays every slope (more exhaustion).
- **Trail drawing:** the fading line behind the player shows the real movement, not the segments. Drawing only: corners slightly rounded and a small wobble below the 20 m grid.
- **Effort score** (proof of the mechanism, numbers to tune): metres of easy walking equivalent = distance × slope effort × (1 + 2 × dense forest) × 1.5 when wading × 0.6 on a path, + 8 m per metre climbed, + 3 m per metre descended, + a fixed cost per river crossing (larger for a big river). On the test terrain, one long segment: straight line 10 142, local pathfinding 9 076, a player's chain of 5 segments round the forest with one crossing 7 210.
- **References:** IGN hiking trails (Vercors, Chartreuse, Belledonne, Écrins): switchbacks under rock bands, traverses along contours, couloir lines straight, trails along ridges and valley floors.

**To reconcile** (earlier decisions above vs the prototype): corridor of \~20% of the distance, max \~200 m, narrowing to a point at A and B (prototype: a fixed band of ±150 m); slices every 20 m with the walker always moving forward (prototype: a free search inside the band); the Tobler slope model; path levels 1–4 at 4 / 10 / 25 / 60 purposeful crossings with seasonal decay (prototype: one level at 3 walks, no decay); a blocking obstacle stops the walk at its edge with choices (climb, ford, swim, tool, turn back) versus going straight; routing only on player knowledge (unknown cells as average terrain).

**Settled with the user (13 Nov), implemented in v59:**

- **Corridor:** 20% of the segment's length, no upper limit for now, narrowing to a point at A and B (a lens).
- **No forward-only rule.** The walker searches freely inside the corridor, and stops when stuck or when the only way round is too long (more than 3× the segment). *Replaced (user, 24 Dec, TRANSMISSION 553): always forward, no search.*
- **Slope model:** whatever is more realistic and fits what is being built. Time uses Tobler's hiking function scaled to the rig's 6 km/h. Effort keeps its own energy curve plus height gained and lost.
- **Traffic and decay as in this doc:** purposeful trips only (at least \~400 m, fairly straight), once per trip and per game day per cell, levels 1–4 at 4 / 10 / 25 / 60 crossings, no loss for one season unused, then one level per season. Surface limits (rock, dunes) are not built yet.
- **Uncrossable ground** (cliff, lake, sea, hole): the player stops there and the segment is cancelled. Choices at the edge (climb, ford, swim, tool, turn back) are not always offered; that mechanic is under construction and will be filled in over time.
- **Vision:** the model first converges with full vision, then is tested and adjusted with real vision conditions (fog of war, night, relief).
- **Purpose of the terrain generator (Biome Atlas):** a tool for reviewing the generation model. All the knowledge, tweaks and debugging gathered in it will be used to build the final engine as efficiently as possible, in whatever language.

**Built in the sandbox (24 Dec, TRANSMISSION 545, 546), parts 1 and 2 of the movement plan:**

- **Drawing the way (user):** each left click adds a point; Move or Enter starts the walk, and stops it; Esc takes the last point back. The right-click menu waits for Look and Observe. The speeds ×1, ×10, ×60 and the walk without the rig are for the sandbox only; the game starts with the rig.
- **The way (553):** slices of 20 m from A to B, a shift sideways at each, never back; the least fatigue (slope, climb, plants, ground, snow, and a small cost for turning) inside a zone of 20 % of the length that narrows to a point at both ends. Slopes too steep to go straight are still crossed at a slant, in switchbacks. Cliffs, still water, gorges without banks and rivers too strong end the walk at their edge. **Only the cliffs drawn on the map stop the walk (user, 24 Dec, 547)**; other ground, however steep, is climbed at its price. *Proposed (Claude):* a 20 m cell is a wall when at least half of it is drawn as cliff.
- **Knowledge:** on the explorer's map only what was seen counts; unknown ground is average ground and is drawn dashed. Every 100 m, or sooner where known ground ends, the explorer looks round and the way is worked out again.
- **Shown before committing:** the line coloured by difficulty (*Proposed:* easy blue, moderate yellow, hard orange, very hard red, by effort a metre), a ring at each ford, a cross where the walk will end, and the Route box: length, time, hour of arrival, metres up and down, effort (a ratio: ×1 is easy flat ground, ×3 costs three times as much a metre), profile. The line is thin and quiet, with a pale edge so that it is not read as a contour. Ground never seen is told at the mean of the known ground, its steep slopes counted as the longer way they ask for. *Proposed:* the box opens above the actions.
- **The line behind** fades over 6 game hours (*Proposed*).
- **Obstacles (built 24 Dec, 548):** rivers by the rules of *River crossing* below, for the day, the hour and the weather; a river that cannot be waded stops the walk at its bank. Rivers freeze with the map and are walked over; lake ice carries from 10 cm, and thinner ice stops the walk at the shore (user: falling through comes with the body). **Snow (user):** no slowing up to 10 cm, slower and slower down to ×0.4 from 60 cm. **Night (NL7):** ×0.6 with the headlamp, ×0.4 under the stars without it, by the light at the hour each place is reached; a switch in the sandbox, on by default (user). *Proposed (Claude, 549):* the walk slows from dusk on (light under 0.2); it is never slower without a lamp than under the stars; a brook up to 1.5 m wide and 30 cm deep is stepped over; seasonal streams are dry under half their mean flow; the bed follows the ground of the bank, a steep stream having cobbles or boulders; the season's flow is worked out from the rain and the melt of the map, a storm multiplies it by 5, rain by 1.5; below a glacier the flow swings by 40 % in warm weather, highest at 17:00; fords coloured by difficulty, in four even steps.
- **Paths (built 24 Dec, 554, 556):** the rules above, with speeds ×1.05, ×1.1, ×1.2 and ×1.3 by level (user) and most of the slowing from plants and rough ground gone (user; *Proposed:* 60, 75, 90, 100 %). Snow slows on a path as beside it. The walker is drawn onto a path inside the wandering zone, or within 40 m on a short leg, and follows its line exactly; *Proposed:* they leave it once it turns about 30 to 37 degrees away from where they are going, more for a better path. A trip within 40 m of a path counts for it unless a cliff or water lies between. Drawn in dark brown: dots, short dashes, long dashes, a thin line, paler while fading. *Proposed (557):* grounds and plants not named by the user, see `path_grounds.csv` and `path_regrowth.csv`; start and end at least half the walked length apart. In the sandbox, "Again ×10" repeats the last walk once a day, and a date moved back counts as the same date a year later.
- **Not yet:** hot water, choices at an obstacle, getting lost, exertion; for paths: more wear between meaningful places, tracks on snow, wind on dunes, animals, cairns.

*The prototype iterations v60–v71, with the decisions taken along the way (v69, v70), are in the Appendix (Movement prototype).*

### River crossing (14 Nov)

**Decided (user):**

- Whether a river can be crossed on foot is a **yes/no** set by its **flow** and its **slope** (torrents are not crossable).
- If it can be crossed, a **difficulty** value and the **bed type** (rock is more dangerous than grass) set how hard it is.
- Difficulty sets the **crossing time** and the **risk** (risk mechanics designed in RC3).
- **Floods and droughts** change these values.
- **Geothermal water** can be uncrossable when too hot (limits in the values below).

**Values (decided 21 Nov)** (realistic orders of magnitude, confirmed 21 Nov):

- **Flow at a river cell:** drainage area × runoff (from rain and snowmelt) × a season factor. Depth and current speed follow from the flow and the slope (the usual hydraulic rules of thumb: wider and deeper as the flow grows, faster on steeper ground).
- **Crossable on foot** when all three hold:
  - depth under about 1 m (waist high);
  - depth × current under about 1 m²/s (the stability limit used for people in flood water);
  - not a torrent: bed slope under about 5% wherever the water is deeper than about 40 cm.
  - Otherwise the river is blocked like a lake (the walker stops at the bank). A gorge without banks stays blocked as before.
- **Difficulty 0–1:** mostly how close depth × current is to the limit, plus the width, then multiplied by the bed type:
  - sand or fine gravel ×1.0;
  - grassy banks ×1.05;
  - mud ×1.2 (sinking);
  - cobbles ×1.3;
  - boulders ×1.5;
  - bedrock slabs ×1.6 (slippery).
- **Crossing time:** wading speed from about 1.5 km/h when easy down to about 0.3 km/h near the limit, plus preparation (boots, load, rig) of a few minutes. This replaces today's fixed cost per crossing.
- **Seasons and weather:**
  - **flood:** flow ×3 to ×10, so a crossable stream can become uncrossable within hours;
  - **drought:** flow ×0.2 to ×0.5; seasonal streams run dry;
  - **snowmelt:** spring high water in mountain rivers;
  - **glacier-fed streams:** a daily cycle, low in the morning and high in the afternoon.
- **Geothermal water** *(decided 21 Nov)*: comfortable below about 38 °C, painful from 38 to 45 °C (adds difficulty), scalding above about 45 °C (uncrossable).

**Geothermal places (user, decided 24 Nov).** Geothermal spots come in classes from safe to dangerous. Safe ones are pleasant places to rest, with bathing and caring waters. Dangerous ones are reachable with a gas mask (found or ordered) and allow gathering dangerous collectibles and cooking. The classes in between mix benefits and drawbacks (cooking possible, but water too hot to cross, and so on). A geothermal spot is a detail map with dangerous spots (geysers, very hot rivers, hot mud…) and beneficial spots used by right-click actions. Non-toxic places allow a camp. Every element soothes the Mind, even the dangerous ones.

**Geothermal places: details (decided 24 Nov).** Each term with its game effect.

- **GT1 Five classes.** Set at world generation from the basin's activity (active or dormant volcano) and the distance to the vents; one class per spot, shown once observed, exact numbers by Analyse (Observation). 1 *Warm springs* (30–40 °C, clean water): rest, bathing, caring waters, camp. 2 *Hot springs* (40–60 °C): bathing at the cooler edges, slow cooking, water painful to cross, camp. 3 *Boiling field* (60–100 °C, mud pots, geysers): cooking in the pools, water uncrossable, thin crust, camp only on the margins. 4 *Fuming field* (gas in hollows): a gas mask for any long stay, sulphur and vent collectibles, no camp. 5 *Acid field* (acid pools, toxic gas): gas mask always, rare dangerous collectibles (ember crust, blue vent bloom, vermilion vein), acid wears gear, no camp. Classes 1 and 2 can also rise on deep faults with no volcano near (PL6).
- **GT2 The detail map.** Opened at the spot's footprint (HO2). Elements: pools (temperature shown at the clarity of the look), hot rivers, mud pots, geysers, fumaroles, steam vents (sight cut, drift), travertine terraces, crust zones (pale crust over boiling water: Look shows colour and steam, Analyse shows where it holds), gas hollows (invisible gas: signs are the smell, dead insects, no plants).
- **GT3 Right-click actions (benefits).** *Bathe* (classes 1–2, 30–60 game min): warmth to full, rest as at a good camp, Mind up, light injuries and cold injuries heal faster (caring waters, ×0.8 healing time while staying). *Cook in the pool* (class 3): boil without fuel (roots, eggs, fish). *Steam-dry* (classes 2–3): wet clothing slots dry fast. *Warm up* (any class): hands and feet. *Collect* (minerals of the geothermal collection). *Read the geyser* (Observe: its interval, then the next eruption is shown). *Photograph*.
- **GT4 Hazards.** Crust break-through: a QTE with its warning (RX7), Miss = a burn on the leg. Geyser spray: burns if too close at eruption. Hot rivers and pools: uncrossable above 45 °C (decided). Gas: without a mask, Stress rises, then Exertion, then dizziness (slower, drift), then fainting with a rescue roll; leaving the hollow clears it. Acid: gear loses WP, bare skin burns.
- **GT5 Gas mask.** New items: *gas mask* (GM-071, breakable: dangerous classes are optional) and *mask filters* (CO-034, consumable, about 4 game hours each). Found in lore places or ordered by balloon drop.
- **GT6 Camp.** Allowed on non-toxic ground (user): classes 1–2 anywhere solid, class 3 on the margins; warm ground gives a warmth bonus, steam wets gear left out.
- **GT7 Mind.** Every geothermal element soothes the Mind (user): a small Mind gain per game hour in the detail map, more while bathing; danger still raises Stress, so the two coexist (calm and alert).
- **GT8 Skills.** Observation reads crusts, geysers and gas signs; First aid treats burns; Cooking uses hot pools (step 60, light fuel). Render values accepted by the user (29 Nov, to tune in play): about 35% of crust patches hold; unread crust breaks on 45% of crossings; the crust QTE gives a 0.5 s warning then about 0.9 s to press; gas stages at doses 4 (Stress), 8 (Exertion, dizziness) and 12 (fainting), with a 60% chance to crawl out after fainting; Mind +2 per game hour in the field.

**Geothermal water: limits for cooking and bathing (user, decided 28 Nov).** Builds on the decided thresholds (comfortable below 38 °C, painful 38–45 °C, scalding above 45 °C) and GT1–GT8. One temperature ladder is used for every pool, so the player learns it once.

- **GW1 The ladder.** Below 30 °C *cool*: no bath benefit, only Warm up. 30–38 °C *comfortable*: full bath. 38–42 °C *hot bath*: full benefits, but a short time limit (GW2). 42–45 °C *painful*: no bathing; hands and feet only (Warm up), adds difficulty to a crossing (decided). 45–60 °C *scalding*: no contact, uncrossable (decided), too cool to cook. 60–85 °C *slow cook*. 85–100 °C *simmer and boil*. A pool's band is shown at the clarity of the look; Analyse gives the exact degrees (GT1).
- **GW2 Bath limits.** Comfortable: up to 60 game min per bath. Hot bath: up to 20 game min; past that, Exertion rises, then dizziness as in GT4 (slower, drift), cleared by getting out. Benefits (GT3) count only up to the limit. Mind from bathing: +3 per bath, at most 2 baths a game day; it adds to the small hourly gain of GT7 and is not a ritual (MR cap untouched). Drying after a bath (uses wetness per clothing slot, GS7, and Warmth, GS1): clothes come off for the bath and stay as they were, so the bath itself wets nothing. Getting out offers two choices. \*Dress at once\*: every worn slot gains +25 wetness (the skin's water soaks in), shown on the Wear body view. \*Dry off first\* (10 game min, a short wait with its icon): no wetness is added, but Warmth falls during those minutes by the air temperature, little on warm ground or by a fire (GT6), a lot in frost. Warm air (above about 20 °C) dries the skin with no cost either way. So in frost the player picks between a cold ten minutes and damp clothes; a fire or warm ground next to the pool removes the choice.
- **GW3 Drinking.** Class 1 water is clean: drinkable once cooled in the bottle (about 30 game min). Class 2 water is mineral: a few cups are fine; more in one day gives a stomach upset (the existing sickness rule, light). Class 3–5 water is never drinkable: boiling does not help and the filter (GM-006, CO-037) does not either, because it stops germs, not minerals. Look and Observe say so once the class is known.
- **GW4 Cooking in the pool.** Food goes in the pot (GM-003) set in the pool, or in its shell (eggs); never loose in the water. Slow cook (60–85 °C): eggs, fish, roots, at twice the time of a fire; meat only by Cooking step 60 (light fuel rule), at three times the time. Simmer and boil (85–100 °C): same times as a fire, and boiling makes stream water safe as on a stove. No fuel used. Class 4–5 pools are never used for food (gas and acid, GT4). Reaching a class 3 pool edge triggers the crust check of GT4 unless the crust there was read by Analyse.
- **GW5 Unknown water.** Before the class or band is known, Warm up acts as a hand test: it gives the band, and on scalding water (above 45 °C) it gives a light hand burn (First aid). A careful player Observes first.
- **GW6 Cold places.** Pools of classes 1–2 never freeze; snow melts around them, so they show from afar in winter (Look). Gear left in the steam gets wet (GT6) and, below 0 °C, freezes as any wet gear does. A bath in frost is the best warmth in the game, and the hardest moment is getting out (GW2).
- **GW7 Change over time.** A pool keeps its class and band, except after a geological event (seasons and events), which can move one pool up or down by one band; the player sees it only by looking again. Dormant basins never rise above class 2.
- **GW8 Numbers to tune in play.** Bath times, cooking multipliers, the drinking limit for class 2, cooling time for class 1.

**Was to define, now designed 20 Nov (RC1–RC5, in Food, river crossings and floods):** the risk mechanics (slip, soaked gear, swept away, cold), fords worth finding, swimming, the rig at rivers (it always follows, floating), judging a crossing by looking (clarity, skill).

**Decided, second pass (user, 14 Nov)** (replaces the "To define" line above):

- **Fallen tree over a stream** (the log jam already described in Natural events): a **temporary** crossing at **medium risk** (balance, slipping), usable even where the water itself cannot be crossed. It lasts until nature clears it.
- **Swimming** is needed for:
  - a river wider than 2 cells (40 m);
  - a stream too deep to wade that is neither a torrent nor fast (low flow);
  - any lake.
  - The rig floats and is towed: it does not slow the swimmer. Swimming obeys the same variables as wading (flow, current, slope, season, temperature).
- **Frozen lake:** crossable on foot, with risk.
- **Braided rivers** count as rivers and follow the same rules.
- **Risks:** wet gear, slip injury, swept away, cold, heat, drowning.
- **Kayak and canoe:** the game will offer them *(designed 24 Nov, KC1–KC10)*.

**Values (decided 21 Nov)**:

- **Swimming:** about 1.5–2 km/h. The current carries the swimmer downstream, about the current speed × the time spent in the water. Above about 1.5 m/s of current a river cannot be swum. Distance in open water is limited by endurance and cold (below about 10 °C cold becomes dangerous after about 10 minutes).
- **Frozen lake:** the ice must be about 10 cm thick to hold a walker. Thickness builds with the days below freezing and is thinner near inflows, outflows and hot springs. Thin ice raises the risk of breaking through, which leads to cold, wet gear and drowning.
- **Braids:** each channel crossed is judged on its own; the gravel bars between channels are walkable.
- **Risk roll per crossing:** the chance of each mishap grows with difficulty, the bed type, fatigue and the load. Cold and heat come from the water temperature and the time spent in it. Drowning only follows being swept away or breaking through ice, and is never instant: there is always a chance to recover.

**Still to define:** kayak and canoe, now designed (KC1–KC10). Fords and judging a crossing by eye: see RC1–RC2.

**Decided, third pass (user, 14 Nov)** (replaces the "Still to define" line above):

- **Fords exist but are rare.**
- **Crossing gear** (kayak, canoe, other water-crossing gear) belongs to a separate work section: **objects found in fixed places, encounters, and orders through the balloon supply drops paid with Exploration Points** *(designed: kayak and canoe KC, balloon drops BD, item database)*.
- **Crossings are found by contact.** Nothing tells the player where to cross from afar: they reach the bank, then **follow it and observe** to find a way over.
- **Observing a stream** gives information about it (whether it can be crossed, how hard, the bed, the current). Depending on skill and conditions it can also point towards an easier crossing ("shallower upstream").

**Water without banks (user, decided 24 Nov).** A river or stretch of water inside a tight canyon or gorge sometimes has no bank at all (the "no bank under a cliff" rule), so the ways forward are forced: swim, paddle, wade if shallow, climb the walls, or turn back. This can be seen before committing: Look (right-click) on the water or the gorge mouth says "no bank" and what the passage forces, at the clarity of the observation.

**Kayak and canoe, decided 24 Nov (user changes in KC1, KC2).** Builds on the river crossing rules (RC1–RC5), the Water skill, the rig that floats and follows (RC4), the reflex checks (RX), the cold-water clock and wetness (GS7), and drift (HK). Each term with its game effect.

- **KC1 The boats.** Kayak and canoe each exist in an **inflatable** and a **rigid** version (user, 24 Nov): four items. *Inflatable kayak* (GM-067): one seat, 5 kg, folds to 10 points in the rig hold, deck space 8 points. *Rigid kayak* (GM-068): one seat, 18 kg, rides on the rig's back on land (rig speed ×0.9), deck space 10 points, faster (+10%) and tracks better in wind. *Inflatable canoe* (GM-069): two seats, 12 kg, folds to 20 points, holds 24 points. *Rigid canoe* (GM-070): two seats, 25 kg, rides on the rig's back (×0.85), holds 30 points, steadiest on lakes. Kayaks are good in rapids, canoes poor. Inflatables fold into the rig but hole more easily on rocks (hull WP lower); rigid ones are faster and tougher but must be carried on the rig. All breakable (losing one only means walking and swimming again). Sources: the inflatable kayak is selectable at start; all by balloon drop (expensive, EP3); rare old rigid canoes at the remains of lost boat crews (L2, to repair first).
- **KC2 Where they go.** Any water cell the boat fits: lakes, rivers, the sea coast, and **the open sea to reach islands** (user, 24 Nov: possible, just very tiring). Away from the shore: Exertion and food cost ×2, waves from any wind above about 20 km/h, no rest until a landing (a long crossing needs a fresh start and good weather; the forecast matters), and fog brings drift. Generation still makes no atolls (too far to reach). Every river stretch gets a **water grade** from its slope and flow (data already in the river layer): Flat, I (riffles), II (rapids), III (big rapids), IV+ (not runnable: portage). Floods raise the grade by 1–2 or close the river (RC5); low water can lower it.
- **KC3 Moving on water.** Same click-to-move with a corridor as on land, on water cells. Speed on flat water: kayak 6 km/h, canoe 5 km/h (6 with two paddlers); the current adds downstream and subtracts upstream, and upstream is refused above about 1 m/s. On lakes, wind slows the boat head-on and raises waves above about 30 km/h (a capsize chance on open water, more for the kayak). Paddling costs Exertion and food like walking with a load (a new line in the GS2 table, about 350 kcal per game hour). Fog and night bring drift on big lakes (HK drift).
- **KC4 Rapids.** At the head of each rapid the move stops with a choice: *scout* (Observe from the bank: shows the grade and a line), *run it*, *line it* (canoe only: lower the empty boat on a rope from the bank, slow, safe unless Miss), or *portage* (carry round on the bank: slow, effort, the rig carries the canoe). Running is a reflex chain (RX3): 1 bar for grade I, 2 for II, 3 for III; an unscouted rapid adds 1 to the difficulty. Results: Perfect = clean; Good = wet (one slot soaked); Poor = capsize; Miss = capsize, a knock, and the hull is holed.
- **KC5 Capsize.** The paddler is in the water: the cold-water clock and the swept-away rules apply (RC3, the QTE with its warning, RX7). Kayak from Water 60: a roll QTE first (success = back up, only wet). The boat floats away and lands on the next bank or eddy; loose items not in a dry bag or the canoe pack may be lost (GS7 container flags). The rig keeps following, floating, as decided.
- **KC6 Skill.** No new skill: Water covers paddling. The Water step sets the highest grade the player may run with the kayak: I from 0, II from 30, III from 60; the canoe one grade lower. The Water smooth effects already scale mishaps (×0.5) and cold-water time.
- **KC7 Landing and camp.** Any bank cell can be a landing: the boat is hauled up. A boat left low on a bank can be carried off by a flood (an event, found later downstream or lost). Boats can be left in place and stay as a map mark (like gear left in place).
- **KC8 On the map.** Paddled stretches are drawn as a water trail (no path levels on water); scouted rapids get their grade mark; portages are walked on land and count for paths like any purposeful trip.
- **KC9 Wear and repair.** Hull WP drops on Poor and Miss runs and on rocky landings; a holed hull lets water in (slower, items wet) until repaired with repair tape or glue (Crafting and repair).
- **KC10 Rapids in the collections (user question), decided 24 Nov.** Light for the data: rapids are already part of the river layer, made once with the world (the global map is pre-generated). Only rapids of grade II and above get an entry (named, like summits), a few hundred to about two thousand per 100 km world; each entry is an id, a name, a grade and a position (about 20 bytes), and the save keeps only "run" flags with the best result (a few bytes each). A whole world's list stays under 50 KB. Collection: *Rapids › grade › 3/41*, counted when a rapid is run (any result except a capsize) or lined; scouted only = seen, not counted. Encyclopedia: one entry per river (name, length, grades along it, rapids run), not one page per rapid, so the book stays readable. A rapid changed by a flood (RC5) keeps its entry; its grade updates when seen again.

**Values (decided 21 Nov)**:

- **Fords:** wide, shallow riffles with a gravel bed, mostly on braids and below steps in the slope, roughly one per several kilometres of river. Once found, a ford is drawn on the map and stays.
- **Observe** is an action at the bank taking a few game minutes. What it tells depends on light, distance and Observation skill, like all observations: clear (exact), plain (approximate) or dim (vague, and for a novice possibly wrong).
- **The hint towards an easier crossing** covers a stretch of bank that grows with skill and light (about 100 m for a novice up to about 500 m for an expert, less at dusk or in rain). It names a direction (upstream or downstream), never an exact spot.

### Climbing play (proposal 14 Nov, decided with the user's review)

This builds on what is decided: climbing ways (Classic or Long Climb in parts of at most 100 m, grades 3–9, skill unlocks, one rope reused part after part, rappel at half the grade with a doubled or single rope), solo rules, the rig as belay system, and climbing a part as a blocking action. Alpine detail zones are a separate subject.

**1. At the foot.** Walking into the foot cell of a found way offers **Climb**. A preview card shows:

- each part's grade and height;
- the rope needed and whether it is carried;
- the estimated time and exertion;
- the conditions;
- a risk level, worded at the clarity of the observation, so a novice can misjudge it.

Two modes:

- **Belayed by the rig** (the normal mode): the rig anchors at each stop and hauls the gear. Slower, and a fall is caught.
- **Free solo:** the rig stays at the foot and is collected later, as when leaving the rig. Faster and lighter, but nothing catches a fall. Decided later: allowed on ways up to the climber's own skill grade.

**2. Effective grade.** Each part is played at its grade plus the conditions:

| Condition | Effect |
| --- | --- |
| wet rock (rain, or recent rain on a shaded face) | +1 |
| cold below 0 °C (hands) | +1 |
| verglas | +2, or closed |
| strong wind on an exposed wall | +0.5 |
| night without enough light | +1 |
| fatigue or injury | +1 to +2 |
| a sun-baked face at midday | +0.5 |

The base grade decides whether the way is open (decided). The effective grade decides the risk.

**3. One part = one blocking action.**

- Game time = part height ÷ climbing speed + about 10 minutes at the stop (anchor, haul). Speed runs from about 3 m/min when the effective grade is well under the skill grade to about 0.8 m/min at the limit; free solo is about ×1.5. A 40 m part takes roughly 25–60 game minutes, shown in real time as 1.5 s per game minute, at most 60 s.
- Exertion is spent per part, growing with height and effective grade. **Finishing a part counts as a rest** (decided): part of the exertion comes back at the stop before the next one.

**4. Risk per part.** The fall chance is set by Δ = effective grade − skill grade:

| Δ | Fall chance |
| --- | --- |
| ≤ −2 | about 0.5% |
| −1 | 2% |
| 0 | 5% |
| +1 | 15% |
| +2 | 35% |

- **Belayed:** the rig catches the fall. It costs time and exertion, with about a 10% chance of a light injury (hands, ankle). The climber may retry the part or retreat.
- **Free solo:** a fall is a serious injury, or death when high above the ground (the decided rule that death comes from stacked failures still applies: a fall near the foot is survivable).
- **Rockfall:** a separate small chance per part, raised by freeze–thaw weather and by a crowded or loose wall (the existing rule for climbing zones).

**5. Retreat.** At any stop the player can **rappel back down**: the rope can be pulled down (decided), but over unknown ground that means the way back is gone. On a Long Climb a **stop bivouac** is possible at a ledge, hung from the rig, when night or a storm comes (cold, little rest).

**6. Descending a way.** From the top cell, **Rappel** follows the decided rule (half the grade, the right rope length).

- **Doubled rope:** safe, and the rope comes back.
- **Single rope:** the riskier technique. About a 10% chance per part that the rope jams on pull-down. The player then climbs back up to free it (at that part's grade) or abandons the rope.
- A rope can also be left fixed as a retreat line, at the cost of the rope.

**7. After.**

- A climbed way is marked on the map (a tick on its badge), with a journal entry, and so is a failed attempt.
- Skill grows most when climbing near the limit (Δ about −1 to 0) and very little on easy ways.
- **Topping out** puts the player on the ground above, often a new viewpoint: a full look is taken there.

**Decided after review (user, 14 Nov):**

- **Free solo** is allowed on ways up to the climber's own skill grade (not 2 under).
- **Ledge bivouac:** allowed if the gear for it is carried.
- **Falls** are not a flat chance per part: they come from the climbing detail zone below. Points 3–4 above are replaced by it; the rest stays.

### Climbing detail zone (user design, refined; proposal 14 Nov)

Like canyons and caves, a climbing way opens its own detail zone, played as a short minigame.

**The wall** (user):

- A **face view** of the rock: the XY plane, with **9 depth layers Z** from −4 (set back) to +4 (sticking out).
- The wall is a mosaic of **polygonal rocks**, connected to their neighbours, scattered at random across XY and Z.
- **Rock difference (RD)** of a move = Z of the rock below − Z of the rock above. A rock on layer 1 above a rock on layer 3 gives RD +2: the wall leans back, so it is easier. The opposite gives −2: it leans out (overhang), so it is harder.
- **RD +3 or more is a rest. RD −5 or less is impossible.**
- Easy grades have mostly positive RD; hard grades have few rests and many negative steps.

**Play** (user):

- The climber picks the next rock among the nearest connected ones, rock after rock. Each move costs time and fatigue and carries a risk in proportion.
- **Bolts** can be placed on some rocks to stop a long fall. They are found, ordered or crafted *(item database: bolting kit; balloon drops; Crafting)*.
- **Roped fall:** the length is counted in rocks between the climber and the last bolt (it can be less than 1). The climber then **starts again from the last bolt**.

**Additions (accepted 14 Nov with the changes in Decided after review)** (open to change):

- **Scale:** a rock is about 1–2 m, so a 40 m part is roughly 25–40 moves and the wall about 10–15 m wide. The top row is the exit. The rig's anchor at the start of each part counts as the first bolt.
- **Hold quality** as a second property per rock: jug, edge, crimp, sloper, pocket or crack, drawn from the rock type (pockets on limestone, cracks and slabs on granite). Without it a slab can never be hard, though real slabs with tiny holds are. Hard grades then mix negative RD with small holds.
- **Two meters:**
  - **Pump** (forearms) belongs to the climb only. It fills with each move (faster on negative RD and small holds) and drains on rests and ledges. A full pump means a fall unless the climber is on a rest.
  - **Exertion** (the global need) is spent by the whole climb, as before.
- **Risk per move:** a base set by RD, for example:

  | RD | Base fall chance |
  | --- | --- |
  | +2 | 0.2% |
  | 0 | 1% |
  | −2 | 4% |
  | −4 | 12% |

  It is multiplied by the pump (×1 to ×3), by the hold, by the conditions (wet ×2, cold ×1.5, dark ×1.5) and by the gap between grade and skill.
- **Rope physics:** a climber falls about **twice** the distance above the last bolt, plus a little stretch.
  - The injury chance grows with the fall length and is higher where the wall leans back: a fall on a slab scrapes and twists ankles, a fall from an overhang is clean.
  - A fall onto a ledge, or onto the ground before the first bolt, is serious.
  - Free solo: any fall is a ground fall.
- **Bolt placement:** only on sound rocks (some are flagged loose), and it costs a few minutes. **Removable protection** (nuts and cams placed in crack rocks and taken back by the rig hauling) could come with the gear section.
- **Reading the wall:** rocks near the climber are shown exactly. Rocks higher up show their Z with an uncertainty that depends on Observation skill and light (±1 layer for a novice): real difficulty shows up close, as on alpine zones. Loose rocks show only to skill.
- **Auto-climb:** a way at least 2 grades under the skill can be resolved automatically, with the same risk model run in the background, so routine climbs don't become a chore. The minigame is for ways that matter.
- **Display:**
  - depth shown as shading (rocks sticking out lighter, set-back rocks darker);
  - reachable rocks outlined, each with its RD (+ / − and a rest mark);
  - a pump bar, the bolts carried, and the rope back to the last bolt;
  - one tap per move on a phone.

**Decided after review (detail zone):**

- Scale: rocks can be bigger (about 1.5 to 5 m across). A wall part is at most 100 m tall.
- Hold quality: accepted (jug, crack, pocket, edge, sloper, crimp; each changes grip cost and risk).
- Hold types (user, noted 3 Dec): climbing mode has the hold types, but in the prototype they do nothing. Keep them; their effects (which hold changes what) are to be assigned during development.
- The pump meter is accepted and named **Grip**: each move spends it, a rest (RD ≥ +3) refills it, and at 0 the climber falls. Exertion is the slower whole-day fatigue.
- Auto-climb: accepted for now (ways at least 2 grades under the player's grade).
- Fall, lightest rule: the fall length is the number of rocks climbed since the last bolt. The climber restarts at the last bolt.
- Bolts: all bolts are removable. At the top the player chooses to collect them with the rope, or to leave them.
- **Equipped way** (new definition): a way left with its bolts becomes equipped. It is a lasting mark on the map, like paths and cairns. The bolts stay on the wall and the next climb uses them, so the player needs fewer bolts in the bag. Bolts left there are not in the player's stock anymore.
- First render of a way face: Climbing Way Face prototype artifact (archived Claude artifact).

* RD and the wall's lean: ways come from cliff zones, so the terrain slope does not count. The lean and the RD mix come from the way's grade, and the grade comes from the cliff and its height (a 400 m cliff gives a long, high-graded way).
* Rock look on the face: the cliff's terrain sets the rock type (karst → limestone, shield and alpine → granite, desert → sandstone, volcanic → basalt). Each type has its own colour, texture and streaks (black and orange water streaks on limestone, bedding on sandstone, column joints on basalt, dykes in granite). Lichen grows more on high, dry, standing-out rocks; moss on low, recessed, wet ones. Wet rock, frost and dusk change the look.

### Climbing ways: balance from real topos (15 Nov, decisions in each item)

Game balance first, design second (user). Sources: six topos (a 140 m Vercors wall, Rocher de Gonson, Jalouvre, Petit Bargy, Eson) and eight rock photos (limestone, granite and gneiss, sandstone, schist). Each item carries the user's decision. Rejected: B1 fixed pitch lengths (the player places the protection; the rig belays), B2 grade profile along a way (long climbs are already graded), B3 pulling on bolts, B4 variants at belays. Reminder (user): climbing is a travel and exploration method, not a sport-climbing game.

**B5 · Bolt count, the cost of equipping.** A sport pitch holds about one bolt per 3 m (Eson: 9 to 13 bolts on 35 m; Jalouvre: 12 quickdraws per pitch). Easy, ledgy pitches need fewer (one per 5 m) and can use natural protection (trees, blocks, slings). Proposal: bolts needed per pitch = length ÷ 3 on steep ground, ÷ 5 on easy ground, minus natural spots; an equipped way needs none. This makes equipping a real bag and time cost, and equipped ways real value. Decided, reworded: the player decides where to place protection. There is no belay to place: the rig is the belay (decided), anchored at each stop. The game advises a distance (about 3 m between bolts on steep ground, 5 m on easy ground), and the fall is calibrated on the distance since the last protection: a longer run-out means a longer fall and a higher risk of damage, and fewer bolts used. In an exploration game the climber is more engaged than at a crag, so run-outs can be longer than the advice.

**B6 · Descent: walk off or rappel.** The topos show both: a path from the top (140 m wall, Petit Bargy) or rappel down the way (Jalouvre, Gonson). Proposal: if the ground above the way joins walkable terrain, the player can walk off (no rope needed, takes the map's time); otherwise the decided rappel rule applies. A walk-off way is easier to commit to, a rappel-only way needs the right rope. Decided, reworded: climbing is a travel option, so a way normally leads over the cliff to the ground above. Added option: at the top, the player can instead rappel the way back to its start, without going over the cliff.

**B7 · Rockfall under ledge bands.** Topos warn of falling stones under grassy, broken ledges ("watch for stones"), not on compact walls. Proposal: pitches under a ledge band carry a small rockfall risk, higher after rain or freeze-thaw, lower with skill (spotting it and choosing the line); a hit is a knock and stress, rarely an injury. Decided.

**B8 · The wall decides the grade, the rock decides the moves.** On the topos the hard ways sit on the steep, compact, streaked parts of the wall, and the easy ones follow broken ground, grooves, corners and ledges. Rock types from the photos: limestone (grey and black water streaks, pockets, ledge bands), granite and gneiss (cracks, corners, chimneys, blocky edges), sandstone (horizontal breaks, rounded edges, soft rock). Proposal: place hard ways on compact steep sections and easy ways on features; **sandstone when wet**: holds may break (a strong risk raise), so the player waits for it to dry. Decided.

**B9 · Crags cluster.** Ways are not spread evenly: the best wall holds many side by side (Eson: 11 ways on about 120 m of 35 m wall, 5a to 7c), and long stretches hold none. Proposal: keep the decided density on average, but group ways into sectors on the best walls (compact, steep, dry, with an easy foot), with a wide grade range inside one sector, so a sector is a place worth a camp. Decided, with a limit: a map cell still holds one climbing way. Clustering means CW cells placed side by side along the cliff where the terrain and rock make it coherent.

**B10 · Question: long ways and grade.** The decided rule makes high cliffs give high grades. In the topos, long ways are not harder: Petit Bargy (300–400 m) tops at 6a+, Jalouvre (180 m) at 6a+, while a 35 m crag (Eson) reaches 7c. A long way is hard by its length: exertion, time, weather and retreat, which the game already counts. Keep the rule, or let long ways spread over all grades and weigh their difficulty by length? Decided: the hybrid. the grade floor still rises with height, but more slowly (one grade per 200 m instead of per 100 m: under 200 m 3–9, 200–400 m 4–9, and so on), grades peak in the middle range, and length adds the difficulty: exertion spent per part grows with each part already climbed, so a long grade 5 can cost more than a short grade 6.

## Survival

Needs drain with time, effort and environment; shelter, fire, gear, skills and knowledge slow the drain; every logout is a rest that must be prepared.

**Shelter**: one set of protection values (wind, rain/snow, cold insulation, heat/sun, concealment, comfort) combined from four stacking sources.

| Source | Examples | Consumes |
| --- | --- | --- |
| Terrain | cave, overhang, forest, lee of a cliff | nothing |
| Fixed structure | cabin, wood shelter, rock shelter, igloo (CS9a), built tent | fuel and maintenance when heated; degrades over time, also offline |
| Mobile gear | tent, sleeping bag, hammock, tarp | wear only; weight and setup time |
| None | raw sleep | nothing, almost no protection |
| Fire | — | fuel |

- Each source has its own hazards: occupied caves, rockfall under cliffs (worse after freeze-thaw), falling branches in storms, floods on riverbanks, lightning on ridges.
- **Camp assessment at logout**: shelter values, supplies vs expected absence, known hazards. Offline consequences come only from risks visible then plus foreseeable weather.

**Resources**: calories, hydration, body heat (fuel), rest; biome makes some critical (water in deserts, fuel in alpine zones, food in winter). Needs chain (melting snow costs fuel). World resources are ecological, deplete when harvested, regenerate over time (also offline). Spoilage runs on the game clock.

**Reducing the drain**: tools (bow, knife, pot; durability and weight), skills (improve by doing), knowledge (discrete unlocks: edible species, preservation methods), recipes (ingredients + tools + fire + skill/knowledge).

**Game stats and technicals, decided 23 Nov.** First numbers for the needs, fatigue and clothing, to tune in play. Time scale: R = 4, so 1 game hour = 15 real minutes and a game day about 6 real hours. Already decided: needs drain with time, effort and environment; Exertion (short-term) recovers with pauses; Exhaustion (sleep debt) recovers only with sleep, with stages tired, exhausted, breaking, collapse; every value shows as a state with the number on hover; offline consumption falls into stasis; rest takes about a third of the time away.

- **GS1 The meters.** Each runs 0–100 and shows as a state in the top strip: Energy (food), Water, Warmth (body heat), Exertion (short-term effort), Exhaustion (sleep debt), plus Stress (decided underground, used everywhere) and Mind (decided). Wetness is kept per clothing slot (GS6).
- **GS2 Energy.** 100 = about 3,000 kcal of easy reserve. Use per game hour: sleep or rest 70 kcal, camp chores 120, walking on easy ground 250, uphill or rough ground 400, climbing or caving 450, swimming 600; cold adds 20–40%. Stages: Fed (above 60), Hungry (30–60: recovery −10%), Weak (10–30: speed ×0.85, more slips), Starving (below 10: no recovery of Exertion, weight loss, the Constitution check of the decided death chain over days, never hours).
- **GS3 Water.** 100 = about 3 litres in the body. Use per game hour: rest 0.1 L, walking 0.3 L, heavy effort or heat 0.5–1 L. Stages: Fine, Thirsty (above 40), Dehydrated (15–40: headache, speed ×0.9, more mistakes), Severe (below 15: collapse risk within about a game day in heat).
- **GS4 Warmth.** A balance per game hour between heat made (activity, food, fire, shelter, the sun) and heat lost (air temperature, wind chill, wetness, too little insulation). Stages, cold side: Comfortable, Chilled (fine work slower), Cold (shivering: energy use +30%, actions slower), Hypothermic (the IN2 condition). Hot side: Warm, Hot (water use ×2), Heat exhaustion, Heat stroke (IN2).
- **GS5 Exertion and Exhaustion.** Exertion builds with effort (about +10 per game hour of rough walking, +20 climbing) and drops with pauses (−15 per short break, Resilience 10; −40 per game hour of rest). Stages: Fresh, Tired (above 50: speed −5%), Worn (above 75: speed −15%, slips ×1.3), Spent (100: must stop). Exhaustion (sleep debt) builds about +4 per game hour awake and clears with a night of 8 game hours (2 real hours); its stages are the decided tired, exhausted, breaking, collapse.
- **GS6 Clothing slots.** Head, Head gear (helmet, lamp, glasses), Neck and face, Body (up to three layers: base, insulation, shell), Legs (base, shell), Hands, Feet (socks and footwear), Body gear (harness), Back (the pack). Each worn item gives insulation (warmth points), wind protection and waterproofing; the slot keeps its own wetness.
- **GS7 Wetness.** Each slot 0–100. It rises from rain (less under a waterproof shell), river crossings (feet and legs by depth, everything when swimming), sweat under a shell during effort, and melting snow. It falls slowly while walking in sun or wind, faster by a fire, on the drying line or under the tarp at camp (decided). A wet slot keeps only 40% of its insulation (down even less); wet feet bring blisters, and in cold, frostbite risk. What a bag holds stays dry or not by its container flags (VC2).
- **GS8 Where the numbers live.** All rates go in the data files (a needs table and the item stats), not in code, so they can be tuned and modded.

**Hunting**: species habitats, populations that grow and shrink, seasonal movement, overhunting that can empty a zone for years.

**Gear left in place**: leaving a rope, piton or cache removes it from the pack and makes it a world object. Recovering it is an action that needs access to its anchor; it wears while left (damp, floods, sun, each use) and can become unsafe. Later characters can find it.

**Offline risk chain**: risk occurs → reduced by shelter, gear, supplies, condition → outcome from nothing to discomfort, injury, serious injury, death. Death needs several failures stacking, never one unlucky event on a reasonable camp. The outcome is explained step by step on return.

### Camp mechanics (decided, November)

**A camp is a detailed zone.** When a camp is set up, the place becomes a detailed zone, like a zoomed detail site. It uses the same 0.5 m grid, the exact geometry, and procedural details: stones, roots, slope, wet spots, deadwood, the nearest water. The zone lasts as long as the camp: its map and the placement of every asset are kept until the camp is struck. It is then discarded from memory, and only the traces stay in the world (fire ring, flattened ground, cut wood).

**Two ways to set up:**

- **Quick mode** places every base asset automatically, correctly linked to the others.
- **Custom mode** lets the player place each asset.
- If quick mode cannot satisfy the rules, it says which rule fails and offers a degraded placement (with the penalties it brings) or switching to custom mode.

**Assets:**

| Asset | Placement rule |
| --- | --- |
| Shelter: tent, hammock or sleeping bag (bivouac) | Tent on flat, dry, sheltered ground. Hammock between two trees of the right spacing. Bivouac against a lee rock or bank. |
| Rig | Parked within reach; it is the store and the frame for a tarp. |
| Fire | Near the wood store, downwind of the shelter, on mineral ground, away from roots and overhanging branches. |
| Wood store | Within reach of the fire; dry deadwood gathered from around the camp. |
| Water bags | Near the sleep zone; filled at the nearest drinkable water. |
| Debris and misc stocks | Food hung or cached away from the sleep zone where animals roam; tools by the rig. |
| Tarp, latrine, drying line | Tarp over the work area, latrine downhill and downstream, line in the wind. |

The placement rules are core conditions:

- shelter out of the wind and off cold-air pools, flood lines and avalanche tracks;
- water near the sleep zone;
- fire near the wood and downwind of the shelter;
- hammock between trees;
- food away from where people sleep.

Every link that is met adds to the camp's quality (shelter value, warmth, rest).

**The rig** follows the player automatically. The player can choose to leave it at camp.

**Upkeep while in camp:**

- **Water**: no decay if the camp is close to drinkable water. Otherwise bags are drawn down as usual.
- **Food, idle or offline in camp**: slightly lower consumption than when exploring.
- **Long disconnection**: consumption keeps falling. As stores come close to running out, the character enters stasis: hunger stops before it can kill. A long absence can never cause death by starvation, but it still costs something: the character wakes weak and thin, with low morale and a lower Mind, and needs days to recover. Other offline risks (weather, flood, cold, animals) still apply as before.

Points that were open, now settled:

- Close to water: within about 150 m, one short trip (decided).
- Food: 0.85× idle in camp, falling to 0.5× after a game day offline; stasis below one day of food (decided).
- Camp quality score shown in the journal (decided).

**Camp placement numbers used in the camp renders (decided as working values, tunable).**

| Asset or rule | Number used |
| --- | --- |
| Tent ground | slope under 6°, not wet, no roots or rocks under the footprint |
| Hammock | two living trees 3.5–5.5 m apart |
| Bivouac | at least 60% wind shelter, slope under 12° |
| Out of the wind | at least 50% wind shelter at the sleep spot |
| Water bags | within 3 m of the sleep spot |
| Fire | 3–8 m from the shelter, downwind, on mineral or cleared ground, 2.5 m from trunks, no branches overhead |
| Wood store | within 3 m of the fire, not downwind of it (sparks) |
| Stove (no wood, or underground) | 1.5–4 m from the sleep spot, downwind or downdraught |
| Rig | within 5 m, on firm level ground |
| Food | hung from a living tree, or cached against a boulder, at least 30 m from the sleep spot; sealed in the rig underground |
| Latrine | at least 20 m from water, downhill and 20 m from camp; packed out in caves and canyons |
| Dead tree | no camp within its height |

**Camps in detail maps.** In caves and canyons the camp zone is drawn in the survey style. Every asset must sit above the flood line. Underground: no fire, food sealed in the rig, waste packed out, and the cave draught replaces the wind. In canyons: no fire under an overhang, driftwood from the debris line is the firewood, and waste is packed out.

**Camp quality** is shown as four parts (shelter, warmth, rest, safety) and a total out of 100.

### What each camp element does (decided in principle, numbers to tune)

Every camp element has a concrete effect in a game system. The camp quality score only sums those effects; nothing exists just for the score.

**Setup time and camp sizes.** Each asset costs setup time. Quick mode offers three sizes: **bivouac** (shelter, water, stove), **camp** (adds fire and wood store), **base camp** (everything: latrine, tarp, drying line). Skipping items is faster and only loses what those items do.

**Wood.**

- The rig carries one bundle of firewood, about one day of fire at normal use.
- In wooded ground the wood store refills on its own while the character is in camp, online or offline, as part of camp chores. It draws only on deadwood within about 25 m; that local stock runs out and regrows slowly (nature time, a few weeks).
- The action "gather wood" tops up the store now, or reaches farther for an hour of game time.
- After rain, deadwood is wet: less heat, more smoke. Wood kept under the tarp or in the rig stays dry.

**Fire level: the player chooses how fast wood is burned.**

| Fire level | One bundle lasts | Warmth bonus | Cooking | Drying by the fire |
| --- | --- | --- | --- | --- |
| Normal | 1 day | full | yes | full |
| Low | 2 days | about 60% | yes | slower |
| Very low | 4 days | about 25% (embers) | yes | none |

**Smoke: both bad and useful.** The plume follows the wind.

- Bad: smoke blowing into the shelter costs rest (which is why the fire goes downwind); smoke trapped in a cold-air pool or fog hangs over the camp; game keeps away, so hunting and trapping near camp are worse.
- Useful: smoke drives off insects (a real gain in taiga, marsh and mangrove seasons); with the right knowledge it smokes and dries meat and fish so they keep longer; the smoke column is visible from afar, which helps find the camp again.

**Wetness of clothes and gear (decided).** Clothes and gear carry a wetness level from 0 to 100%. Wet clothes lose warmth, which raises the risk of cold.

- Drying speed: in the wind and sun fastest, by the fire fast, inside the shelter slow. Air humidity and temperature scale all of them.
- When rain starts, the character takes the line in automatically, online and offline. Gear moves under the tarp if there is one and keeps drying at about 40%; without a tarp it goes into the shelter and dries at about 10%, and the shelter gets damp inside. Rain never wets gear that was on the line; it only slows drying.

**Latrine.** Not a bonus only. With no latrine, or one too close to water, that water source is fouled for a few days (a chance of illness when drinking from it), and the smell raises the risk of animals raiding the food. It matters little for one night and a lot for a camp held several days. In caves and canyons a waste bag goes in the rig: light, but it counts.

**Tarp.** A dry work area: cooking, repairs and crafting go on in rain without wetting gear. It keeps the wood store dry, lets drying continue in rain, and helps morale and rest in long rainy spells. It costs setup time and anchors (trees, the rig or poles). Pitched high in strong wind it flaps and costs rest, so it should be pitched low.

**Food rationing in camp: the player chooses the portion size.** Smaller portions stretch the stores over a long stay with no new food, but refill the stats less.

| Portions | Stores last | Stats refilled | Side effects |
| --- | --- | --- | --- |
| Full | 1× | full | none |
| Reduced (half) | 2× | about 60% | slow loss of weight and morale |
| Minimal (quarter) | 4× | about 30% | morale and Mind fall; weakness builds over days |

Rationing multiplies with the camp consumption rates already decided (0.85× idle in camp, 0.5× after a game day offline). The stasis rule still applies below one day of food. The player sets a default portion size and fire level for when they are offline.

### How the camp map is drawn (prototype V2)

The camp map is the most zoomed view, so it gets a richer look than the topographic maps while keeping their contours (which can be hidden).

- **Layers, bottom to top:** ground texture; sun shadows; rocks, logs and gear; tree crowns; animated layer (flames, smoke, darkness and light); hazard overlay; lines, labels and pick areas.
- **Ground:** per ground type: grass blades, needle and leaf litter, pebbles with light and shade, sand ripples, snow sparkle, drying cracks in silt and mud, flow streaks on water.
- **Light:** day (short shadows), dusk (long shadows, warm tint), night (dark, with pools of light from the fire, a lantern at the shelter door and the rig). Underground is always lamp light. Shadows come from relief, rocks and walls (traced toward the sun on the 0.5 m grid), tree crowns and gear.
- **Trees** are drawn by kind (spruce in layered needle rings, broadleaf in lit clusters) and become see-through over the camp gear, so nothing hides under a crown.
- **Fire:** stone ring, ash bed, logs charred at the centre, flickering flames, sparks, and smoke drifting downwind. The stove has a blue flame. Animation stops for players who reduce motion.
- A **zoom on the camp** view enlarges the gear area; gear and trees are drawn at high resolution for it.

**Campsites (proposed by Claude, decided by the user 29 Nov, CS1-CS10).** How the camp map works with the camp rules above, so a choice of spot is readable before the tent goes up.

- **CS1 Opening.** The camp map opens centred on the chosen spot, drawn in the Atlas legend style with the richer layers listed above. It is grown from the big-map cell and the place seed, so the same spot always looks the same and anything already built there (fire ring, shelter, traces) is still on it.
- **CS2 Kinds of site by terrain.** Each terrain gives its own kind of site, with its own risks: forest clearing (dead trees, roots); river terrace or gravel bar (flood line, cold air by the water); lakeshore (wind, insects); alpine col (wind, cold, lightning); boulder lee (rockfall); overhang or cave mouth (WS2, WS3); dune hollow (sand drift); snow or glacier (G5: snow walls, crevasse probing); geothermal margin (GT6: warm ground, gas); canyon ledge or dry bank (CN8: water rise); ridge wide point or portaledge (RM10, RM12); coast above the high-tide line (TD); tundra or bog (GC2: insects, wet ground); swamp (hammock only).
- **CS3 Reading the spot.** A Read the spot action shows the four parts of camp quality as a heat map over the area seen, with the hazards marked only where they have been seen or read: flood line, cold-air pool, dead trees, rockfall, avalanche path, animal trails (AT), gas, tide line.
- **CS4 Placing.** The player places the tent or bivouac, the fire and the food store on the 0.5 m grid; each placement rule (distance from water, from the fire, food downwind and away from the tent, flat ground) shows as met or not met. Quick camp places everything itself and names the rule it could not meet.
- **CS5 Quality card.** Before confirming, a card gives the camp quality, what helps and what hurts it, and the expected night (sleep, cold, Stress) in words.
- **CS6 Traces and return.** Leaving keeps the traces (fire ring, flattened ground, wood stack) and the spot becomes a known place (CA90) the player can return to; a known spot opens faster and keeps what was built.
- **CS7 Night, light and weather.** The night plays on the map: the lines taken in when wind rises, smoke turned into the tent with a wind change, rain pooling on badly chosen ground, the fire dying unless fed.
- **CS8 Animals.** Night visits and food raids (VC4, GC5) come from the animal trails and the food store's placement; a well-placed store and a hung bag lower the odds.
- **CS9 Base camp.** Staying several days makes a base camp: field structures can be built (a fire reflector, a wall of logs behind the fire that throws its heat toward the sleep spot; a drying rack, for food only: meat, fish and plants dried to keep longer (CO 30), and food on it is raided while nobody is at camp (GC5); a smoking frame; user, 30 Nov), the firewood is gathered within 25 m and runs out, and a latrine placed too close fouls the water and the ground.
- **CS9a Constructs.** At a base camp the character can build a wood shelter (simple, not a real house), a rock shelter (like a shepherd's shelter) or an igloo. Each takes 1 to 2 game days of work and consumes energy. The player acts at camp periodically: "continue building" spends game time and energy and raises the construct by 10%; the next session opens 1 h later in real time, so building is demanding. Each construct depends on the material at the site. (user, 30 Nov)
- **CS10 Render.** One camp map render on an Atlas sheet with three sample spots (forest clearing, river gravel bar, alpine col), showing the spot reading, placement with rule checks, the quality card and a night with a wind change.

**Camp map render values (Claude's proposal, 29 Nov, from the camp map render v2; to tune).**

- **CS11 Reading thresholds.** Read the spot marks a hazard when Fieldcraft reaches its threshold for that place: about 25–30 for a flood line shown by debris or wrack, 30–35 for cold-air pools and gas hollows, 35–40 for rockfall scars, bridged crevasses (reading counts as probing on a glacier) and spring-tide wrack, 40–55 for animal trails; the obvious things (a dead tree, a gully, seracs) are marked on arrival. At 35 the reading also foresees the night's wind change, and quick mode then looks for a spot sheltered from both winds. On a coast, 15 marks the fresh wrack (ordinary high tide) and 40 the old wrack (spring tides).
- **CS12 How cold the night feels.** Air temperature, minus wind × (1 − shelter) × 5, minus cold air × 3, plus the shelter (tent 7, bivouac 4, hammock 2, portaledge 3), plus the sleeping system the spot calls for (winter bag on a glacier 7, ridge 3, col 2), plus warm ground 4 × its warmth (GT6), plus the fire while it burns (2.5 × its level, 3–8 m away). Under a cave roof the cave's steady temperature replaces the air and the wind. Below 0 is cold (rest −30%), below −4 very cold (−60%).
- **CS13 Night effects.** Smoke into the shelter −40% rest for that quarter hour; a tarp pitched high in strong wind −15%; insects (GC2: active above 8 °C in wind below about 5 m/s) −25% outside a tent; portaledge rest × 0.7; a shelter open to a strong wind (under 50% shelter, wind above about 5 m/s) shakes and is noisy: rest falls by up to 55% at the strongest wind. Unfed fire: normal until 00:30, low until 02:30, very low as embers all night, 22:00 with no wood store. A flood, a tide, a crevasse or gas under the camp means moving it in the dark: Stress +10 to +12, about 1.5 h of sleep lost, gear wetness +40 for water. A branch, a stone or ice reaching the shelter is a light injury and Stress +8 to +10. An animal on a trail raids food that breaks a food rule or lies within 6 m of the trail, and wakes a sleeper within 15 m. Insects: a rock shelter and an igloo count as closed, like a tent; a wood shelter is open on one side (−25%) unless the fire's smoke reaches it (GC1). Gas under the camp follows the GT4 ladder while asleep (Stress, then Exertion, then dizziness): the sleeper wakes at dizziness and leaves the hollow; asleep while Exhaustion is at exhausted or worse, the fainting stage and its rescue roll come first. Sleep is counted against the 8 game hours of a night (GS5); the render counted 9.
- **CS14 Base camp numbers (CS9).** Deadwood within 25 m = 0.12 bundle per metre of log plus the place's scattered wood (1–3 bundles); the chores burn the nearest first; the rig's bundle is used last; wood from farther costs 1 game hour a bundle. With no latrine, or one breaking its rules, the smell doubles the raid risk from day 2 and the water is fouled from day 3 (about 10% illness a day if drunk unfiltered). Raid risk 5% a night with the food rules met, 40% without. Field structures need wood on the spot: fire reflector 40 game min (1 bundle of deadwood; the fire's warmth at the sleep spot × 1.6 while it burns), drying rack 40 (GM-052: food only, meat, fish and plants dried to keep longer, CO 30; food on it loses a share each hour nobody is at camp, GC5), smoking frame 50 (GM-053: meat and fish smoked over it keep longer, CO 50; its smoke keeps insects off the work area, GC2; food on it is raided while nobody is at camp, GC5); structures go on free, level ground near the fire, never in water; they are drawn at real size on the camp map, half-transparent while planned, and stay as traces; Crafting 50 halves the times. Constructs (CS9a) are built in 10 sessions of +10%, each a tenth of the work: wood shelter 10 game h, about 400 kcal of Energy a session (CS19), 4 bundles of deadwood within 25 m taken from the firewood, shelter 85%, warmth +8; rock shelter 16 game h, about 640 kcal a session, 6 movable blocks within 20 m or 35% stony ground within 12 m, shelter 95%, warmth +7; igloo 8 game h, about 320 kcal a session (cold adds 20–40%), 70% snow within 10 m and a freezing night, shelter 100%, warmth +6, the air inside never below −2 °C. All need level ground (slope 10° or less), off water, rock walls and known hazards; a finished construct becomes the sleep spot.
- **CS15 Traces and return (CS6).** Traces fade with the days away: flattened ground about 2 weeks, the trampled ring and the latrine about a month, the wood stack about 2 months (rotting after), field structures and a wood shelter about a year (the wood shelter then falls in), an igloo about a month (it melts), the fire ring and a rock shelter stay. Coming back, quick mode reuses the flattened ground, the fire ring (only if it is still downwind) and the wood stack: fire ring −10 game min, flattened ground −5, wood stack its setup time. With Camping 90 (known places) the whole setup is halved and night rest is × 1.1.
- **CS16 Setting up camp costs energy.** Every piece of camp work (pitching the shelter, the fire, the wood store, the latrine, the tarp and the rest) spends Energy (calories, GS2) as well as game time. (user, 30 Nov; calories instead of Exertion, user, 30 Nov)
- **CS17 Setup effort (numbers for CS16).** Camp work burns Energy at the camp-chores rate (GS2, 120 kcal per game hour) over its setup time (SETUP times): a bivouac with the stove about 40 kcal, a camp with fire and wood store about 125 kcal, a full base camp about 175 kcal. Snow ground (digging the platform, cutting the snow wall) and wind above about 5 m/s make the work x1.5. What the traces save (CS6: old fire ring, flattened ground, wood stack) is not spent, and Camping 90 halves the setup and its calories with it. Wood gathered beyond 25 m (CS14, 1 game hour a bundle) is heavy work, at the rough-ground rate: about 400 kcal a bundle. Reading the spot (10 game min) costs nothing: it is looking, not working. Camp work spends no Exertion (user, 30 Nov: calories instead of Exertion). What carries to the next morning is the time: setup keeps the character awake, which adds to Exhaustion (GS5: about +4 per game hour awake) and shortens the night. A long setup at dusk after a long day therefore shows the next morning as sleep debt.
- **CS18 Showing the setup cost (user, 30 Nov).** Not rendered on the camp map. The tutorial's camp session (GM5 session 2, needs, camp and rest) tells the player that making camp costs game time and calories (CS16, CS17) and what follows: a hard setup at dusk after a long day leaves the character more tired the next morning. On the big map, the Make camp action (IX3) shows its approximate cost before the camp is built, for example "Make camp · about 60 game min, about 125 kcal"; the estimate counts only what has been seen (snow ground, wind, traces of an earlier camp).
- **CS19 Energy for camp work and constructs.** Decided by the user, 30 Nov: calories instead of Exertion. The "energy" of CS9a and CS16 is Energy, the food reserve (GS2), not Exertion (GS5). Camp work burns Energy at the camp-chores rate (GS2, 120 kcal per game hour, CS17); a construct session burns it at the rough-ground rate (GS2, 400 kcal per game hour, cold adds 20–40%, CS14). Neither spends Exertion. A wood shelter (10 game h) then costs about 4,000 kcal, a rock shelter about 6,400, an igloo about 3,200: one to two days of food, which is what makes a construct a real investment. (The render still spends Exertion per session: to change at production, RENDER\_INDEX 13j.)

**Gear looks are data (prepared for customisation).** Every piece of gear is drawn by one function per kind from a skin: model, fabric colour, accent colour, pattern. Customising later means adding models, colours, patterns or decals to the skin list; the camp rules, placement and footprints never change.

| Gear | Skin in the prototype |
| --- | --- |
| Tent | model (dome, ridge, tunnel), fabric colour, accent colour (poles, ridge), pattern (plain, ripstop, camo) |
| Hammock | fabric colour, pattern |
| Sleeping bag (bivouac) | shell colour, pattern, bivy cover colour |
| Tarp | fabric colour |
| Rig | frame, body and lid colours |
| Drying line | clothes colours |

**Decided: gear looks are cosmetic only for now.** No skin changes any game value, so customising never becomes an optimisation choice.

**Graphics and art direction, decided 24 Nov.** User inputs: some items shown in game have choosable patterns and looks, earned by completions or special structures; the user will not draw: Claude pre-generates every picture (items and variations, plants, animals…) when the game is built; a simplified vector look in the RimWorld spirit is fine as long as patterns can change; for animals and photos, a generator that stacks ground, sky, background and subject. Method proposed, in this order: (1) style rules, (2) which objects take looks and the pattern system, (3) start and unlockable looks, (4) the picture generators, (5) the production pipeline; then a style board render to approve before anything is built.

- **AD1 Style rules.** Flat vector shapes, 2–4 tones per shape (base, shade, light, a darker outline of 1.5–2 px), no gradients except sky and water, no textures except the map's dot and hatch grammar. Game views see items and characters from above at a slight angle (as on the camp map); encyclopedia plates and photos use a side view. Colours from the world palette (paper cream, graphite, the Atlas earth and vegetation tones); cadmium orange and electric blue stay for the player, the route and alerts. The topographic map style never changes; pictures live in panels, the camp and detail maps, and the Book.
- **AD1a Camp close-ups (user, 20 Dec).** The camp ground at close scale (metres and centimetres, top view) is an exception to AD1: natural things there (trees, plants, ground, rocks, water) are drawn by stacking generated layers: for a tree, several noisy, translucent, roughly round layers, smaller at each step (a cone seen from above), each with holes in it, its own circular gradient (darker in the centre, lighter at the edge) and a colour shift from layer to layer. Made things (tent, gear, items, the character) keep the flat AD1 style with an outline, so they stay readable on the richer ground. First test: a conifer on a plain debug background.
- **AD2 Objects that take looks.** Only what is seen often and is personal: the rig (shell, frame, lid), the exoskeleton (accent parts), the back pack worn, the outer jacket (body layer 3), the helmet, the tent, tarp and hammock, the boats (hull), the rope sheath, the journal cover and the passport card frame (multiplayer). Everything else keeps one fixed look per item and variation (the "Name variations" column).
- **AD3 The pattern system.** A look = model (where the item has several, e.g. tent dome, ridge, tunnel) + base colour + accent colour + one motif. A motif is a vector pattern clipped to the item's paint zone and tinted with the two colours, so every motif works on every object. Looks are saved by id, so mods add colours and motifs as data.
- **AD4 Start set.** Colours: Field olive, Slate, Rust, Sand, Glacier blue, Graphite, Cadmium orange, Cream. Motifs: Plain, Two-tone, Stripe, Ripstop grid. All base models. Chosen at character creation (kit screen, CB5) and changeable at camp.

* **AD5 Unlockable looks.** Earned, never bought (EP stay for supplies), cosmetic only (decided), each with a journal line when earned. Motifs tied to deeds: Contour lines (10 summits performed), Ridge chevrons (5 ridges A to B), Strata bands (10 fossil digs), Ammonite spiral (one Excellent dig), Karst dots (one cave surveyed 100%), Flowstone drips (a cave of more than 2 km performed), Riffle waves (20 rapids run), Crevasse cracks (a named glacier crossed), Basalt hexes (a volcanic summit), Lichen camo (the rock-finger special place, already named in Special places), Ship rust (the wreck place, idem), Track prints (25 animal species identified), Feather (specimens, feathers complete), Pressed leaf (the flora of one biome complete), Star chart (30 nights slept out under a clear sky), Aurora (a rare sky event seen). Colours: one per biome lived in for long (Moss, Ochre, Tundra grey, Lagoon, Ash…). Trims: Gilt edge for any Flawless completion (CT2), Black edge for surviving a Catastrophic one. Oddities can give unique one-off looks (the land's gift).
* **AD5b Looks die with the character.** Looks are earned by a character and die with the character, like the encyclopedia (user, 24 Nov).

- **AD6 Picture stacker (photos, encyclopedia plates, catalog pages).** A picture = layers drawn back to front: sky (time of day, weather, season and moon from the real game state); far background (the real horizon from the heightfield seen from that spot, as a silhouette); middle ground (the biome's vegetation in its season colours); ground (the cell's ground type); subject (species, structure, item or person); then light and air (dusk tint, fog, rain, snow, haze) and framing (photo: light grain and vignette; drawing: a line-only version for the journal and the fossil drawings, MF6). Same layers for every subject, so all pictures share one look.
- **AD7 Living things.** Generators by body plan, fed by the species database. Animals: quadruped, bird, fish, reptile or amphibian, insect; parameters (size, leg length, neck, tail, ears or horns, beak, fins), colour slots and markings (spots, stripes, mask, bands), 3–4 poses (stand, feed, move, rest), young and adult. Plants: tree, shrub, herb, grass, fungus, lichen; parameters (height, crown shape, leaf shape and size, flower, fruit) and seasonal states (leaf, bloom, fruit, autumn, bare). Species are invented, so the generator's output is the species' look. Lookalikes (FO 80, E3) are drawn close on purpose, differing in one or two details.
- **AD8 Items.** One drawing function per item kind (the 150-item sheet), with its variations, three wear states (new, worn, broken: scuffs, patches and tears as overlays) and the AD3 paint zone where it takes looks. Fossils and crystals: generators like the fossil-dig parts (FX) and crystal habits (cube, prism, needle cluster, geode) by mineral.
- **AD9 Production.** At build time the generators run once and export every picture as SVG plus raster atlases at the needed sizes; a contact sheet per family is made for review (the user approves or asks for changes, family by family); the SVG files stay in the repository so modders can replace any of them. At runtime only the picture stacker and the looks are drawn live (a few layered shapes, cheap).

**More unlockable looks (proposal 27 Nov, to review).** Adds to AD5 (looks earned by deeds, never bought, shown hatched with the deed text when locked, lost at death). Each look is earned once per character; deeds point only to existing mechanics. Prefix UL.

- **UL1 New motifs (20).** Tide lines (gather at 10 different low tides, TD4); Spring moon (see a spring tide and a full moon on the same night); Geyser plume (read 5 geysers, GT); Hot spring rings (bathe in 10 hot springs); Canoe grain (paddle 100 km, KC); Fog bank (cross a whiteout, MT 80); Snow crystal (spend 30 game days in winter); Dune ripples (cross a dune sea); Mangrove roots (camp in a mangrove); Cairn stones (build 20 cairns); Footpath (one of your paths reaches level 4); Lost team insignia (complete a lost team chain; one emblem per team); Passport stamps (collect 5 stamps, PP5); Specimen label (100 encyclopedia entries); Crystal facets (find 10 crystals); Bone (an Excellent fossil dig); Portaledge (a suspended camp, RM12); Ice column (climb a frozen waterfall); Candle (30 dusk journals in a row, MR2); Dawn (keep 20 morning intentions, MR3).
- **UL2 New colours (6).** Glacier blue (cross a glacier), Oxide red (sleep on a volcano), Peat brown (cross a mire), Salt white (cross a salt flat), Tidal grey-green (live 10 days on a coast), Aurora green (see an aurora).
- **UL3 New trims (4).** Stitched (repair 50 items), Worn brass (100 game days on the continent), Rope braid (100 climbing parts or pitches), Moss edge (find a death monument).
- **UL4 Objects.** The looks apply to the objects decided in AD2 plus the boats (kayak, canoe) and the wait icons' frame colour is unaffected (interface colour stays the player's choice).
- **UL5 Production.** Generated with the art generator's motif system (AD3) at build; mods can add looks with their own deeds (MD L1).

**Art generator validated (user, 24 Nov).** The generator style (v2: looks, animal body kinds, plants by season, picture stacker with terrain types) is approved. Every animal and plant variation must be generated: all body plans, poses, young and adult, markings, and all seasonal states for every species of the database. More unlockable looks will be added while the game is built.

**Music and sound, decided 24 Nov.** Builds on the lore answers (music a subject of its own, mostly what can be generated; mood: wilderness films first, a bit of Death Stranding and Stalker; contemplation), the special places that unlock camp and ambient tracks (decided), Mind's sounds without a source (MA2), the surrounding-sounds readout (Game UI) and the settings (GM7). Each term with its game effect.

- **MU1 Silence first.** The base of the game is the soundscape, not music. Music is rare and comes at moments, then leaves; most of the time the player hears only the place. The slow pace (tutorial philosophy) is carried by sound too.
- **MU2 The soundscape (always on, generated live).** Layers mixed from the real game state: wind (speed, gusts, exposure, the wind arrow), water (stream, river, falls, sea, by distance and flow), rain, hail, snow on the hood, thunder with its real delay; animals from the patches nearby and the biome, by season and hour (dawn chorus, night insects, a distant call); footsteps by ground and wetness; the rig's hum and creak; fire at camp. Underground: drips, the draught, echo set by the room size, the stream's roar growing before a flood.
- **MU3 Music is generated, not recorded.** A small music engine plays pieces from data: scale and mode, tempo, instrument set, motif rules, all per biome and mood, seeded by place and time so no two are the same. Instruments are synthesised or come from free (CC0) sample sets: piano, nylon guitar, soft strings and pads, flute, bells, kalimba, a breathy low choir pad, drones. Claude writes the engine and the music data when the game is built; everything stays in data files (moddable).
- **MU4 Biome palettes.** Forest: Dorian, guitar and soft pad. Alpine and glaciers: Lydian, bells and high strings, long reverb. Steppe and plains: open fifths, slow flute. Desert: sparse plucked strings over a low drone. Tundra and polar: Aeolian, glassy pads, very slow. Coast: Mixolydian, slow arpeggios. Volcanic ground: low drones and metal resonances. Caves: no melody, only drones and the cave's own sounds.
- **MU5 Mood from the character.** High Mind: more melody, warmer chords. Low Mind: detuned drones, broken motifs, sounds without a source (MA2), never jump scares. High Stress: a soft pulse under the music. Night: sparser. Storms and danger: music stops, only the weather is heard.
- **MU6 Moments that call music.** First light and dusk, a summit reached, entering a biome for the first time, a performed structure (a Flawless completion gets its own closing cadence), a special place discovered (its theme), the journal ritual at camp, death (an end theme), the yearly helicopter. A cooldown keeps cues rare (about one every 20–40 real minutes at the default setting).
- **MU7 Unlockable tracks.** A special place's theme becomes a camp track (decided), played at camp from the rig; listed in the Book like a collection; dies with the character like the other unlocks.
- **MU8 Interface sounds.** Quiet PDA clicks and ticks; the reflex warning tone with the status pop-up; the QTE ring ticking; a soft paper sound for the journal and the map. Never loud, never more than one at a time.
- **MU9 Settings.** Separate volumes for soundscape, music, interface; music frequency (off, rare, normal, often); a mono and subtitles option for sounds that carry information (a roar upstream, thunder) for deaf and hard-of-hearing players: the surrounding-sounds readout already gives them as text.
- **MU10 Multiplayer.** Music is local to each player. The soundscape includes the other player's sounds only in earshot (rig, voice calls), which matters for the decided Mind rule on meeting other players (MP4).

**Global mood (user, decided 24 Nov).** The music's overall mood can move between two poles: contemplation, with Tibetan-like, eerie music (singing bowls, long drones, overtone singing), and unease, with music that sounds wrong and slightly discordant (detuned, out-of-scale neighbours, pitch drifts). Mind, Stress, the place and the moment set where it sits between the two.

**Music tuning from the prototype (user, 24 Nov).** Keep: the low overtone-singing voices (liked on the desert palette), the Desolation layer (Fallout-like: distant metal, wind in pipes, machine groans) and the long-form sections with breathing pauses. Keep low: the drone (never dominant, least of all in caves), bells (soft attack, few high partials), water bubbles (the stream is mostly flow and babble), rain plocks (rain is mostly a soft patter and leaf ticks). The heartbeat stays clearly audible. Water must not sound like wind: muffled swells of moving water ("flooshes") over a dark flow. The overtone voices sing: two singers, the whistle tone walking the harmonic series as a slow melody, with vibrato and tremolo. Prototype: Music Engine (claude/music\_engine.html), validated by the user 24 Nov (v5: cave drone and drips tamed).

**MU11 Blended biomes, decided 24 Nov.** Biomes blend on the map (mosaic), so the sound blends too, but not in the same way for every layer. The blend weights are the share of each biome in the cells around the player (about 1 km, weighted by distance and by what is in sight). *Soundscape:* blended continuously by those weights (birds, insects, wind texture, ground sounds of each biome, each at its share). *Music:* two scales played at once would clash, so each section (MU, 1.5–3.5 min) takes the **dominant** biome's palette (mode, tempo, lead), and borrows from the second biome when it holds more than about a third: its pad or its texture (bowls, overtone voices, desolation) at a lower level, or its lead instrument now and then, re-tuned to the dominant scale. *Changes:* when the dominant biome changes, the drone and pads crossfade over about 20 s and the key moves at the next section boundary, through a shared note, so walking across a boundary never sounds like a cut. Global mood (contemplation to unease) applies on top of the blend. Hysteresis (user, 24 Nov): the dominant biome changes only when the new one's share is at least 15 points above the current one and stays ahead for about one real minute; borrowing from a second biome starts above 35% and stops below 25%. Walking along a boundary never makes the music flip back and forth.

## Food, river crossings and floods (20 Nov)

**Aspect 7 · Food: gathering, hunting, fishing, cooking.** Today there are only rations and forage markers; cooking is in the backlog.

- **FD1 Where food comes from.** Foraging (plants, fungi, berries, roots, by season, SE7), traps and snares (set, then checked later), active hunting and fishing (the reflex checks on the big map), shore gathering at low tide. Each source is tied to the fauna and flora database and to the encyclopedia: an unknown species may be useless or poisonous. Decided (user, 20 Nov), added: canned and freeze-dried food, from the starting gear, the balloon drops and the automated distributors.
- **FD2 Food as values, not recipes.** Each food has energy, water, weight, how long it keeps, and risks (raw meat, unknown fungi). Cooking is a few simple methods (raw, boiled, roasted, dried, smoked) that change those values; no long recipe lists. Decided (user, 20 Nov), changed: it can be more complex and include plants. Everything can be combined; not everything can be eaten, and some things become edible once the skill is high enough. Skill also rules the quality of the cooking and how much of the produce is lost.
- **FD3 Fire and other heat.** Corrected (user, 20 Nov): there is fire. Campfires are allowed; what does not exist is wildfire started by lightning (the "no fires" of the thunderstorm rules). Cooking sources: campfire, the stove (rig and a small carried one), an electric grill or any other coherent source, and cooking on the spot on geothermal water or hot rock.
- **FD4 Keeping food.** Fresh food spoils by heat and time; drying and smoking make it keep; cold seasons and caves keep it longer; the rig has a cool box. Decided.
- **FD5 Food and the land.** Taking only what you need keeps acceptance; over-hunting or stripping a patch lowers it, and the herd patches and plants of that area thin out for a while (L5, MA3). Decided.

**Aspect 8 · River crossings and floods.** Crossings are a fixed cost today; floods were an open question (answered by RC5).

- **RC1 Read the water.** Each crossing point has depth, current, width, bed (sand, gravel, boulders) and temperature, from the flow and the season (snowmelt in spring, low in late summer, frozen in winter). Observe shows them roughly; skill sharpens the reading.
- **RC2 Choose the way.** Wade (with poles, unclipped pack), swim (rarely, light load), cross on ice in winter (thickness from SE5), find a natural bridge or stepping stones, or go round to a ford. The move preview gives the risk before committing.
- **RC3 What can go wrong.** Slip and get wet (gear wetness, cold), lose an item to the current, be swept downstream (a reflex check, then a rescue roll by distance and rocks). Cold water and night make it worse.
- **RC4 The rig at rivers.** Decided (user, 20 Nov), changed: the rig always follows the player across, floating and tied to them; it does not affect the crossing, except for the movement speed already set.
- **RC5 Floods.** Floods come from heavy rain or a fast snowmelt upstream, with warning signs the player can read (rising water, colour turning brown, rumbling, debris). They raise every crossing for hours to days, block canyons and flood low camps; caves already follow the outside flood speed. A flood can change a few crossings and gravel bars for good (the part of the water layer it rebuilds). RC1–RC5 decided (RC4 changed as above).
- **RC6 Step-over brooks (user, 7 Dec).** A stream under about 1 m wide, and a seasonal brook when dry, is stepped over: no crossing action, no crossing time and no risk. Most small streams cost nothing to cross; the crossing rules (RC1 to RC3) apply from about 1 m.

**The rig, as a machine (user, 20 Nov).** A crawling machine that can climb, float, walk, swim and slide a little; it cannot make itself smaller (which is why it never enters caves or narrow places).

## Character

A character is built in layers, from slow to fast: background, attributes, needs, conditions, skills, knowledge and traits; every value shows as a state, with the number and its breakdown on hover.

**Background** (chosen at creation) sets attributes (same total budget for all), body size, a few starting skill levels, starting knowledge, a starting kit, and 1–2 traits. The background is now the situation of character creation (SI1, 23 Nov). The start location stays random.

| Attribute | Affects |
| --- | --- |
| Strength | carry capacity, climbing, building, butchering |
| Constitution | fatigue buildup, cold and heat tolerance, illness resistance |
| Agility | footing, falls, crossing obstacles |
| Perception | detection radius, spotting danger |
| Composure | resistance to fear, loneliness, darkness |

**Body size** (from background): small fits tight squeezes and eats less but carries less and reaches less; large carries more, reaches and braces better, resists cold, but can't pass tight squeezes and eats more.

| Need | Model | Recovery |
| --- | --- | --- |
| Food | kcal: short-term fed reserve + long-term body reserve | eating |
| Water | hydration, faster loss with heat, effort, fever | drinking (untreated water = illness risk) |
| Heat | core temperature from a heat balance | shelter, fire, dry clothes, food |
| Exertion | short-term breath and muscle | short pauses, in play |
| Exhaustion | sleep debt, leads to collapse | sleep only (in camp, online or offline) |
| Mind | clarity and stability | fire, shelter, good meals, views, discoveries, naming places, writing the journal |

**Conditions**: injuries with a body location (leg, hand/arm, torso, head) and type (sprain, cut, fracture, burn, frostbite, blisters), each with healing time and infection risk; illnesses (hypothermia, heat stroke, dehydration, food poisoning, waterborne illness, infection, fever); states (wet, soaked, frozen extremities, load). Every death comes through a chain with warning stages.

**Skills** (0–100, learned by doing, diminishing gains, no farming of easy repeats). **Final list, decided 21 Nov (16 skills):**

- *Activities*
  - **Climbing**: ways, grades 3–9, long climbs, free solo, bouldering, frozen waterfalls.
  - **Mountaineering**: glaciers, crevasses, snow bridges, cornices, snow travel, avalanche signs, ridges and their mini-game, crevasse self-rescue.
  - **Canyoning**.
  - **Caving**: moving, rigging and camping underground, and diving the sumps.
- *Body*
  - **Hiking**: moving on foot, drift (getting lost), route choices on the map, cairns.
  - **Resilience**: long walking days and heavy loads with less fatigue.
  - **Observation**: the clarity of every look, reading terrain and walls, spotting loose rock and rockfall signs, surveying and mapping, general species identification (the detailed reading goes to Tracking, Fishing and Foraging).
- *Nature*
  - **Water**: reading and crossing rivers, swimming in cold water and currents, reading ice on lakes and rivers.
  - **Weather**: reading the sky, forecasts with confidence, flood warnings.
  - **Tracking and hunting**: animal signs and animals.
  - **Fishing**: fish and fishing spots.
  - **Foraging**: plants and fungi, edible, toxic or medicinal.
- *Technical*
  - **Camping**: fire, shelter, camp spot, wood.
  - **Cooking**: edibility, cooking quality, preservation, losses (FD2).
  - **First aid**: wounds and injuries, pharmacy items, plant remedies.
  - **Crafting and repair**: tools, clothing, gear, the rig, machines and electric gear.

Not skills: geology, minerals, crystals and fossils (finding them needs no skill); rope work (known from the start, see Knowledge); field notes; composure (the Mind stat covers it). Older entries in the Appendix keep the old skill names (Navigation, Alpinism, Speleology, Fieldcraft). New skills never break saves.

**Skill families, decided 22 Nov.** The 16 skills are shown in four families, in this order, in the skills list here and in the game's Stats window (one group per family with a separator and a small family title, as the decided UI groups panels):

- **Activities** (each opens its own detail map or mini-game): Climbing, Mountaineering, Canyoning, Caving.
- **Body** (the character's own abilities): Hiking, Resilience, Observation.
- **Nature** (reading and using the living world): Water, Weather, Tracking and hunting, Fishing, Foraging.
- **Technical** (camp, care and making): Camping, Cooking, First aid, Crafting and repair.

The progression sections below follow the same order. Each skill line in the Stats window shows its level, its current step and the next unlock.

**Knowledge**: discrete unlocks (species, recipes, places). Separate from skills. **Rope work is known from the start** (rigging, anchors, belay, rappel, ascent): the Climbing, Caving, Canyoning and Mountaineering skills and better gear only add possibilities (harder or longer set-ups) or efficiency (faster, less effort, less risk).

**Traits**: from background or earned in play (near-death, great success, repetition, encounter, long ordeal). Rare, data-defined triggers; some evolve (*Fear of water* → *Steady in the current*); each written into the journal with its moment; soft limit on active traits; die with the character.

**Display example**: Water "Thirsty" → hover: 41 / 100 · −3.2 per hour (heat ×1.4, climbing ×1.3).

### Character creation

**The flow (user, 23 Nov).** 1. Choose a **situation** (a profession or activity that fits the lore, from a set): it sets the base attributes. 2. Choose a **positive trait (+1)** and a **negative trait (−1)**: the balance must be 0, unless the situation allows otherwise. 3. Choose the **starting gear**. Two ways to do it: through **storytelling choices** (default), which tell a little of the lore with an RPG feel ("What defined you when you were…", "What did this event trigger in…", "You decided that…"), or from **tabs** with the numbers (an advanced option, a game parameter chosen when the world is built).

**Character creation, content, decided 23 Nov (situations reworked in SI1–SI4, decided 23 Nov).**

- **CB1 Attributes.** The five attributes (Strength, Constitution, Agility, Perception, Composure) start at 3 on a 1–5 scale. A situation gives +1, +1 and −1, so every character has the same total (decided: same budget for all). The situation also sets 1–3 starting skills at 10–30 (PG4), a few known species or techniques, a suggested kit, and the journal's voice (JN1).
- **CB2 Situations: replaced by SI1 below (23 Nov); first list kept for the record.**
  1. *Mountain guide*: Strength +1, Constitution +1, Perception −1; Hiking 20, Mountaineering 20.
  2. *Field scientist* (geologist, biologist): Perception +1, Composure +1, Strength −1; Observation 30, Foraging 10.
  3. *Field medic*: Composure +1, Perception +1, Strength −1; First aid 30.
  4. *Cave rescuer*: Agility +1, Composure +1, Perception −1; Caving 30, Climbing 10.
  5. *Trapper*: Perception +1, Constitution +1, Composure −1; Tracking and hunting 30, Camping 10.
  6. *Boat crew survivor* (a lost crew): Constitution +1, Strength +1, Agility −1; Water 30, Fishing 20.
  7. *Surveyor*: Perception +1, Agility +1, Constitution −1; Hiking 20, Observation 20.
  8. *Salvage mechanic* (ex-company crew): Strength +1, Agility +1, Composure −1; Crafting and repair 30.
  9. *Seeker* (pilgrim, grieving, looking for answers): Composure +1, Constitution +1, Agility −1; Hiking 20, Weather 10. **Exception:** may take two positive and two negative traits.
  10. *Banished convict*: Strength +1, Constitution +1, Perception −1; Resilience 20, Camping 10. **Exception:** one negative trait is imposed by the past, and the balance may be −1; in exchange, a larger starting kit.
- **CB3 Positive traits (+1).** Sure-footed (slips ×0.8), Iron stomach (food poisoning ×0.5), Cold-blooded (feels the cold later), Keen eye (Observe range +20%), Steady nerves (stress builds slower), Packhorse (+20% weight before slowing), Night owl (one night sight tier better), Quick learner (+25% gains in one skill family), Light sleeper (wakes when danger nears the camp), Calm in water (no panic when swept away).
- **CB4 Negative traits (−1).** Fear of water, Fear of heights (stress on exposed ground), Claustrophobic (stress in squeezes and caves), Weak stomach, Feels the cold, Short-sighted (Observe range −20%), Clumsy (slips ×1.2), Bad knee (slower and riskier downhill), Haunted (lower starting Mind, nightmares), Loner (bigger sanity malus near other players, MP4). Negative traits can be overcome by doing, as decided (Fear of water becomes Steady in the current after enough crossings).
- **CB5 Starting gear.** The items marked "Always at start" come with everyone. The player then fills the rig hold (120 points) and the day pack from the items marked "Selectable at start", within a starting allowance set by the situation (counted in EP prices). Each situation offers a ready kit in one click; it can be changed item by item.
- **CB6 Storytelling mode (default).** Short questions with blind answers (user, 23 Nov): their effects are not shown while answering. At the end, a review screen shows every result (situation, attributes, traits, skills, kit), where the player can tweak anything, with a short background text synthesised from the answers, to copy and paste or share. The questions:
  1. "What defined you, before the continent?" sets the situation.
  2. "What happened, that brought you here?" offers event answers, each pairing a positive and a negative trait ("I lost someone" gives Steady nerves and Haunted).
  3. "What did it leave in you?" lets the player swap one of the two traits.
  4. "What did you decide to bring?" offers the situation's kit in a few variants (light, heavy, scientific).
  5. "What do you hope to find?" changes no numbers: it writes the first journal entry and sets its tone. The player can switch to the tabs at any moment and back.
- **CB7 Tab mode (advanced).** Tabs Situation, Traits, Gear, with every number shown; turned on as a world option at world creation.
- **CB8 The rest.** (user, 23 Nov) The player chooses the first name; the family name is pre-generated from the background, a lore detail shown on the character sheet and on the passport (a character card that can be shared in multiplayer). Body corpulence is the player's choice (it replaces "body size set by the background"). A Random button for each step. In multiplayer, each player creates their own character on joining.

**Passport (user, decided 26 Nov).** The passport needs a style, a theme and its information fields; its photo part is ripped off.

**Passport: details (decided 26 Nov).** Builds on CB8 (first name chosen, family name from the background, a shareable character card in multiplayer), AD2 (the passport frame takes looks), CT6 and PN8 (the passport name on boards and on named places), SI1–SI4 (situations, the past life named plainly only on the review screen), L8 (the yearly helicopter), DN2 (the death site as a lore place), the UI palette and the writing standard. Every term with its game effect.

- **PP1 Why the photo is gone (lore).** A custom of the yearly flights: before boarding, explorers tear the photo out of their passport and leave it with whoever saw them off, or with nobody. The logistics teams, superstitious since the military teams vanished, encourage it: a face left behind is a reason to come back. Changed by the user (29 Nov): the photo stays in the passport, but the whole photo square is a corrupted print (shifted bands and specks, drawn from the seed), so the face cannot be seen (user, 29 Nov: corrupted print only, over the full square). Nothing is ever put in its place.
- **PP2 Style.** A printed travel document from the sending body, in the game's look: cream paper, graphite ink, a fine guilloche pattern in the background (drawn from the seed, so each passport differs), stamps in cadmium orange, typed fields in the mono font, handwritten entries in the alias hand (orange italic). It wears with the character: creases with the days, a water stain after a soaking (GS7), a burn mark after a fire accident; the frame or cover takes the player's look (AD2).
- **PP3 Theme: who issued it.** The sender is any non-commercial body (lore answers): a survey office, a university consortium, a foundation, a ministry with a long name, a religious order, a penal administration for "the sentence". Each world draws a few senders; the character's sender comes from the situation (SI1) and is printed at the top with its emblem (a simple generated seal) and the flight number of the year.
- **PP4 Information fields.** Typed by the issuer: family name and first name; nationality left blank ("not required for this destination"); date of issue; sender; flight (year and number); landing (game date and the map grid reference, as "M14"); purpose of stay, worded by the issuer from the situation and never plain ("field observation", "personal", "in lieu of sentence", "unspecified"); distinguishing marks, one dry line per visible trait ("Reads small print at forty paces" for Keen eye, "Left knee, see medical" for Bad knee); a signature line the player can sign with the mouse or leave blank.
- **PP5 Stamps.** A few pages that fill as the character lives: the entry stamp at landing; one stamp per year at the helicopter (L8, "stayed" or "returned"); a small stamp for each lost team found complete (LP8) and each place named first in multiplayer (PN8). Few by design, so each one counts; they are not a second catalog.
- **PP6 Where it is seen.** Always carried, weightless, never lost (like the watch). Opened from the Stats screen; in multiplayer a compact card (name, sender, flight, landing square, days on the continent, stamps, places named, alive or dead) opens when another player's name is clicked on a board, a named place or a trace. It never shows skills, stats or situation. A "Copy as text" button gives the background text of CB6 with the passport fields, for sharing outside the game.
- **PP7 After a death.** The passport is stamped with a cross, the game date and the grid square, and stays with the body at the death site (DN2): the next explorer can find and read it, spoiled photo and all.
- **PP8 The passport book (user, decided 26 Nov).** The character keeps a passport book to store copies of the passports met: other players' cards in multiplayer, the passports found with the dead (PP7, DN2), and the papers of lost team members found at lore places (LP6). Opening any of them offers "Copy into the passport book"; the copy keeps the fields, stamps and spoiled photo as they were that day (copying the same passport later updates it). Filled by the player's choice, never automatically. Details proposed with it: a tab of the Book (Book > Passports), weightless, sorted by date met with a short line saying where; like the encyclopedia it dies with the character (E6).

**Situations reworked, and more choices, decided 23 Nov.** It replaces the job list of CB2. A situation is no longer a profession but what drives the character here: an inner force, something forced or faced, a half-reluctant yes, or the wish to start again. The name is short and a little cryptic; the past life (and its skills) only shows through the background text and the review screen.

- **SI1 Fourteen situations**, each with its attributes (+1, +1, −1) and the skills the past left behind.
  1. *The one who could not stay* (restlessness, always leaving): Constitution +1, Agility +1, Composure −1; Hiking 20, Resilience 10.
  2. *The debt* (a contract signed to pay what is owed, reluctant): Strength +1, Constitution +1, Perception −1; Crafting and repair 20, Camping 10.
  3. *The empty chair* (grief; the place someone always talked about): Composure +1, Perception +1, Strength −1; Observation 20, Weather 10.
  4. *The sentence* (exile chosen over prison): Strength +1, Constitution +1, Perception −1; Resilience 20, Camping 10. Exception: one negative trait imposed by the past, balance may be −1, a larger starting kit.
  5. *The call* (faith, a sign, a voice that will not stop): Composure +1, Constitution +1, Agility −1; Hiking 20, Weather 10. Exception: may take two positive and two negative traits.
  6. *The run* (fleeing someone or something): Agility +1, Perception +1, Composure −1; Hiking 20, Tracking and hunting 10.
  7. *The returned* (a survivor of a lost crew, back again): Constitution +1, Strength +1, Agility −1; Water 20, Fishing 20.
  8. *The trail* (a parent's or a stranger's logbook to follow): Perception +1, Agility +1, Constitution −1; Observation 20, Climbing 10; starts with one lost team logbook (lore chain).
  9. *The silence* (a life burned out; wanting nothing but quiet): Composure +1, Constitution +1, Strength −1; Camping 20, Cooking 20.
  10. *The form* (signed up for science without quite reading it): Perception +1, Composure +1, Strength −1; Observation 20, First aid 10.
  11. *The dare* (a bet, a challenge, nothing left to lose): Agility +1, Strength +1, Composure −1; Climbing 20, Caving 10.
  12. *The clean slate* (a new name, a new life): no shift (3 everywhere); one skill of the player's choice at 20.
  13. *The promise* (came for someone who could not): Composure +1, Constitution +1, Perception −1; First aid 20, Foraging 10.
  14. *The blank* (does not remember why they came): random shifts and two random skills at 10–20, shown only at the review screen; one hidden trait revealed later in play.
- **SI2 Traits: four more each** (14 each). Positive: Good memory (forage and animal notes age half as fast), Light eater (food ×0.9), Patient (Analyse −20% time), Strong grip (Grip spent ×0.9). Negative: Heavy eater (food ×1.1), Impatient (Analyse +20% time), Fear of the dark (stress at night and underground without a lamp), Restless sleeper (rest ×0.9).
- **SI3 Seven questions, five or six blind answers each.** "What defined you, before the continent?" now answers with the situations, in their own cryptic words. Two more questions: "Who did you leave behind?" (sets the tone of the outside news tickets, JN5, and of some internal encounters; no numbers) and "What do you fear most out here?" (offers the matching negative trait, or keeps the one already given).
- **SI3a "Who did you leave behind?": the six blind answers (decided 30 Nov, user).** Cryptic, like the situation answers; each one picks the set of personal news tickets (NA6, sheet Tickets) and the people-left-behind passing thoughts (PT4). No numbers, no other effect. (1) "Someone who keeps the light on." → a parent, tickets P1. (2) "Someone who still sets two plates." → a partner, tickets P2. (3) "Someone small, who asks when." → a child, tickets P3. (4) "Someone who would have come too." → a friend, tickets P4. (5) "Nobody. That was the point." → nobody, tickets P5. (6) "Someone with four legs and no patience." → an animal, tickets P6. The review screen names the answer plainly ("Left behind: a parent").
- **SI3b Placeholders in the tickets (decided 30 Nov, user).** Only one slot stays: {SENDER}, the sender printed on the passport (PP3). No home town and no ex's name are generated, since no rule makes them: home news is headed "HOME TOWN" or "PERSONAL NOTICE", and the ex's podcast serial (S4) never names the ex ("hosted by the ex-partner of a serving explorer"). S4 is drawn only for the situation The dumped one, the only one with an ex in it; answer (2) keeps its own gentler partner tickets.
- **SI4 Coherence.** Questions 2, 3 and 7 offer only traits that fit the situation; every question has a Random answer; the review screen names the past life plainly ("before: mountain guide"), so the player always knows what they have.

**Two more situations (decided 26 Nov, from the user's ideas).** Same format as SI1; names and numbers can change. Both help the game talk about society as a whole.

- **SI15 The dumped one** (left because of a break-up; came to be somewhere the other person had never been): Constitution +1, Strength +1, Composure −1; Hiking 20, Cooking 10. Journal voice: written to the ex, as "you", bitter and funny, softening as the months pass. Starts with a phone that has no signal and a few hundred photos (LD-002) it cannot stop scrolling at night (Mind − at night while kept in Bags, + the day it is left in a cache). Offered negative trait: Restless sleeper.
- **SI16 The terminally online one** (came to survive where others failed and to crack the mystery the forums argue about; a little conspiratorial): Perception +1, Agility +1, Composure −1; Crafting and repair 20 (taught by videos), Weather 10, Observation 10. Journal voice: theories, numbers underlined, imaginary arguments with people from forums, slowly running out of audience. Starts with a notebook already full of theories (a Book tab, "Theories", where oddities get filed). The land never confirms or denies a theory (the game never lies): each oddity seen adds Stress at first, and Mind later, once the character stops needing it to mean something. Offered positive trait: Pattern seeker (spots oddities one Observe step earlier).

### Skill progression

**Common frame (PG), decided 21 Nov.**

- **PG1 Ten steps.** Every skill runs 0–100 in ten steps of 10, as Climbing does. Inside a step, effects grow smoothly; at each step boundary something new opens (an action, a method, a gear use, a place).
- **PG2 Five kinds of effect.** Cost (stats used or gained), time (shorter actions), risk (fewer slips, mistakes, losses), unlocks (actions, methods, gear uses), access (places and ground that need the skill).
- **PG3 Learned by doing, where it matters.** Gains come from doing the thing near your limit (new ground, bad weather, night); repeating the easy and the known gives almost nothing. Rough pace: step 30 in a few game weeks, step 60 in a game season, step 90 after a long focused year. **The acquisition speed can be changed in the game settings.**
- **PG4 Start and loss.** The background sets 1–3 skills at 10–30 at the start. Skills never drop with time; a new character after a death starts from their own background.

#### Activities

**Climbing (CL), decided 22 Nov.** Rock climbing on ways (Classic and Long Climb), the climbing mini-game, bouldering on the big map. Builds on what is decided: grades by step, long climbs, free solo up to the own grade, auto-climb 2 grades under, fall chance by Δ, the Grip meter, the rig as belay, protection placed by the player.

- **CL0 Steps already decided (kept).** 0–10 grade 3, 10–20 grade 4, 20–30 grade 5, 30–40 grade 6, 40 Long Climbs up to 3 parts, 50 up to 6 parts, 60 no limit, 70–80 grade 7, 80–90 grade 8, 90–100 grade 9. Each step below adds one competence beside it.
- **CL1 Growing it.** Most gain near the limit (Δ about −1 to 0, decided), more on a new way, in wet, cold or dark, and on long climbs; a way already climbed gives a third; an auto-climb gives a third; bouldering gives a little.
- **CL2 Smooth effects (0 → 100).** Grip spent per move ×1 → ×0.7; Grip refilled at a rest ×1 → ×1.4; time at each stop (anchor, haul) 10 → 5 min; time to place a bolt ×1 → ×0.5; energy per part ×1 → ×0.8; condition penalties softened (wet ×2 → ×1.5, cold and dark ×1.5 → ×1.25); rockfall risk under ledge bands ×1 → ×0.5 (B7).
- **CL3 Competences, one per step.**
  - **0–10 Bouldering.** A boulder is a short rock step on the big map, 2 to 6 m high, too small to be a way: boulders in boulder fields, small rock bands, the step at a cliff foot. Each has a grade (3 to 6, from the rock and randomness), seen by Observation before trying. Climbing it is one action of 2 to 5 game minutes, no rope, no protection, no Grip meter: one check against the grade gap (Δ), the conditions (wet, cold, dark) and fatigue. Allowed up to the own grade. Success: the character is on top and the rig crawls up by itself. Failure: a fall from that height, a knock under 3 m, a knock and a sprain chance from 3 to 6 m. It lets the walker cross small rock steps that otherwise block the line, and reach small tops.
  - **10–20 Downclimb.** On a way under the own grade, the climber can climb back down the last moves to the previous protection or stop, instead of falling or rappelling. Cost: each move down takes 1.5× the time and 1.5× the Grip of the same move up, and carries the same fall risk; the height climbed back down earns no skill.
  - **20–30 Quick clipping.** (replaces Natural protection: the mini-game has no slings or trees) Placing a spit costs Grip while hanging; from this step it costs half the Grip, so protection can be placed on harder ground.
  - **30–40 Good rests.** The climber finds rests on less: a rest refills Grip from RD ≥ +2 instead of +3.
  - **40–50 Ledge bivouac.** On a long climb, a big ledge between parts can hold a night camp (the rig is hauled up, a cold and exposed camp); with a portaledge, a suspended camp can also be set where there is no ledge (RM12).
  - **50–60 Retreat.** From the middle of a part, the climber can rappel off by leaving one bolt or sling behind (lost from the stock), instead of finishing the part.
  - **60–70 Fast and light.** On parts at least 2 grades under the own grade, an option halves the stop time and the protection advised, for more risk.
  - **70–80 Falling well.** The rig always catches the fall; what varies is the damage, set by the run-out since the last protection (decided, B5). From this step that damage is halved for the same run-out, so longer run-outs become a real option.
  - **80–90 Cold rock.** On dry rock, the cold penalty is gone (cold still costs warmth).
  - **90–100 Flow.** Grip refills slowly on any easy section (RD ≥ +1), so long easy ground never pumps.
- **CL4 What it does not do.** No snow or mixed ground (Mountaineering), no reading of rock far above (Observation, decided), no rope technique (known from the start), no climbing underground beyond the decided free climb to 6 m (Caving). Frozen waterfalls are the exception: they are climbed with the Climbing mini-game, so the grade allowed on ice is the Climbing grade, and the Mountaineering skill lowers the ice-only penalties (unstable blocks, intense cold), up to half at Mountaineering 100.

**Frozen waterfall climbing (user rules, decided 22 Nov).**

- Once a waterfall is frozen, it can be climbed with the same mini-game as rock, with changes: the cold is more intense, and there are more unstable blocks.
- Grade and type are set as for a cliff (from randomness and wall height). The grade shows on the map only while the fall is frozen, and it stays the same from one freeze to the next.
- Gear cannot be left in place on ice (no equipped ice ways).
- Spits work in both rock and ice (no special gear), but ice needs **2 spits per protection point** instead of 1.

**Mountaineering (MT), decided 22 Nov.** Snow, ice and high ground: snow travel and avalanches on the big map, glacier detail maps (G1–G8), the snow and ice steps of Ridge mode (R3), the ice-only side of frozen waterfalls.

- **MT0 Who gates what.** Rock steps on a ridge use the Climbing grade; snow and ice steps (snow crest, cornice, steep snow, ice step), glacier hazards and avalanche reading use Mountaineering. Glaciers are never closed at 0: a novice can go on, at high risk.
- **MT1 Growing it.** Gains from time on glaciers, steep snow and snow or ice ridges, in cold, wind or whiteout; from Analyse on features; from a self-rescue. Little on gentle known snow.
- **MT2 Smooth effects (0 → 100).** Speed in deep snow with snowshoes or skis ×1 → ×1.3; slips on snow and ice ×1 → ×0.4; Analyse time ×1 → ×0.5, and its result more exact (bridge strength from "weak or strong" to its real value); probing time halved; self-rescue success +0 → +40 points; ice-only penalties on frozen waterfalls up to half (CL4).
- **MT3 Steps.**
  - **0–10 Snow walker.** Walking in snow; snowshoes work (slow but steady).
  - **10–20 Crampons and axe.** Crampons on hard snow and ice up to 30°; a slip on snow gives a self-arrest chance with the axe instead of a slide.
  - **20–30 Avalanche signs.** Slopes in sight show a danger mark from the signs (recent slides, cracks, hollow sounds, wind loading); before, only the decided magnitude warnings.
  - **30–40 Steep snow.** Slopes of 30–45° and couloirs become passable with crampons and axe; before, the walker goes round.
  - **40–50 Skis.** Skis can be used: fast on gentle snow and downhill (about ×2), with a fall risk; before, snowshoes only.
  - **50–60 Crevasse jump.** Crevasses up to about 1.5 m can be jumped (G3), with a risk on the landing; before, detour or bridge only.
  - **60–70 Self-rescue.** Climbing out of a crevasse on the rig belay (G4, G6) is twice as fast and much more likely to succeed.
  - **70–80 Cornices.** Corniced crests can be walked: the safe line on the solid side is shown after a study; before, cornice steps in Ridge mode are forbidden. **What a cornice is:** an overhanging lip of wind-packed snow built out over the lee side of a sharp crest, with empty air under it; the real edge of the rock lies a few metres back under the snow. **Where:** on snow-covered crests whose lee side is steep (ridges in winter above the snowline, snow and ice arêtes, cirque rims, plateau edges above a cliff), on the lee side given by the prevailing wind (the fixed lee factor of SE4). **When:** they grow through winter, are largest in spring, collapse in spring warmth and sun (the cornice fall event, already decided) and are gone in summer. **In Ridge mode:** a cornice step on the crest (R3); walking on its lip can break it (a fall down the lee face and a small avalanche). Before this step: go round it on the windward face (a steep snow step, slower) or leave the ridge by an escape point. From this step: a study shows where the solid ground ends, and the crest can be followed on the windward side of that line. **On the big map:** corniced rims are drawn with the scallop mark (already decided) once seen; walking close to the edge on the lee side carries the same break risk.
  - **80–90 Whiteout.** On snow and glacier in whiteout, drift is halved, and MS placed by compass hold their line (G8).
  - **90–100 Alpine speed.** Time spent under seracs and on avalanche slopes counts ×0.6 for the risk (moving fast and light), and cold on snow and ice costs less warmth.
- **MT4 What it does not do.** No rock steps (Climbing), no altitude effort (Resilience), no lake or river ice (Water), no snow camp rules (Camping).

**Canyoning (CY), decided 22 Nov.** Descending canyons in their detail map: abseils on a pull-down rope, jumps, slides, downclimbs, swims, walks (C1); commitment after the first pull-down (C2); water level from the catchment. The rig follows round, out of reach.

- **CY0 Canyon grades (new).** Canyons have no grade yet. Proposal: each canyon gets a grade 1–6 from its biggest drop, its swims and potholes, and its length after the point of no return; it shows once the entry has been observed. A grade is open up to the own level (see the steps); walk-back canyons with no rope (C2) are always open.
- **CY1 Growing it.** Gains from canyons near the own grade, new canyons, jumps, slides and swims, higher water and cold water; little from a canyon already done at the same water.
- **CY2 Smooth effects (0 → 100).** Cold in canyon water ×1 → ×0.7; time to rig an abseil ×1 → ×0.5; mishap chance on jumps, slides and downclimbs ×1 → ×0.5; the catchment reading before going in (when the water will rise) from ±50% to ±10%.
- **CY3 Steps.**
  - **0–10 Beginner.** Grade 1 and walk-back canyons.
  - **10–20 Pool reading.** A pool's depth is read from the edge (enough or not for a jump); before, the player must swim down to check it or jump blind.
  - **20–30 Slides, grade 2.** Natural slides can be taken (fast, a knock risk); before, they are downclimbed or abseiled.
  - **30–40 Potholes.** A swimmer held in a pothole can climb out with a real chance; before, only the rope or luck gets them out.
  - **40–50 Escape spotting, grade 3.** Escape gullies are seen from the canyon floor when passing them; before, only by survey (decided).
  - **50–60 Water timing.** The catchment reading gives the hour of the rise and how high it will go.
  - **60–70 Fast rigging, grade 4.** Abseils on natural anchors are set in half the time.
  - **70–80 High water.** Canyons can be entered one water level above normal (stronger flow, more fun, more risk); before, only at normal or low water.
  - **80–90 Siphon sense, grade 5.** Siphons and undercuts show as danger marks before the player reaches them.
  - **90–100 Refuge, grade 6.** When the water rises, the nearest ledge above the flood line is shown.
- **CY4 What it does not do.** No rope technique (known from the start), no river crossing outside canyons (Water), no flood forecast from the sky (Weather), no cave water (Caving).

**Caving (CV), decided 22 Nov.** Moving, rigging, analysing and camping underground, the meander mini-game, sumps (caving consolidated rules of 15 Nov). The rig stays at the entrance.

- **CV1 Growing it.** Gains from new passages surveyed, holes rigged and unrigged, meanders crossed, long trips, cold water and floods; little from passages already known.
- **CV2 Smooth effects: the scaling table already accepted on 15 Nov is kept** (movement speed ×0.85 → ×1.15, rigging and analysis time ×1.25 → ×0.75, stress levels removed 0 → 2, fatigue cost ×1.2 → ×0.8, injury chance ×1.5 → ×0.5, stone drop error ±25% → ±5%, short climb slip 24% → 2%), with concealed leads found within Caving + light strength (decided).
- **CV3 Steps.**
  - **0–10 Caver.** Walking, crawling, rigging holes and horizontal ropes (rope work known from the start), swimming at the surface, the free climb up to 4 m (decided risk action).
  - **10–20 Tight squeezes.** The tightest squeezes (a flag on some squeezes) become passable, with a standard bag only; before, they stop the caver.
  - **20–30 Higher climbs.** The free climb from 4 to 6 m (decided, harder risk action) is open; before, 4 m is the limit.
  - **30–40 Draught reading.** At a junction, analysis shows which way the draught goes, pointing towards the bigger unexplored part.
  - **40–50 Meander craft.** Moving in the meander mini-game costs half the Exertion.
  - **50–60 Good camps.** An underground camp on a good spot (S11 score) gives full rest; before, rest underground recovers about three quarters.
  - **60–70 Flood line.** The flood line and the dry refuges above it are shown within the light's range, without a survey; before, only high-water marks found by survey (decided).
  - **70–80 Long sumps.** With diving gear, sumps longer than 20 m or deeper than 5 m can be dived; short sumps need only the gear, from any level.
  - **80–90 Fast unrigging.** Unrigging (last in, first out, decided) takes half the time.
  - **90–100 Cave sense.** If every light fails, the caver can still move back along passages already surveyed, very slowly, in the dark.
- **CV4 What it does not do.** No rope technique (known from the start), no outdoor climbing (Climbing), no canyon (Canyoning); the rig never enters a cave (decided).

#### Body

**Hiking (HK).** Moving on foot on the big map, off and on paths. Resilience covers the body (fatigue, load); Hiking covers the technique.

- **HK1 Growing it.** Gains per kilometre walked off path, more on rough ground, at night, in fog or rain, and on ground never walked before; almost none on known paths. Decided.
- **HK4 What it does not do.** No star reading (the map stays north-up), no map drawing (Observation), no fatigue or load limits (Resilience), no snow travel (Mountaineering). Decided.
- **Getting lost = drift (decided 21 Nov).** The player always sees exactly where the character is, the seen terrain and the fading line of past moves. Getting lost means **drift**: the walk slides off the chosen line, and the character ends somewhere other than aimed; the map shows it plainly and the next move corrects it. Drift must be frequent and felt, in many conditions (rules in HK2 below).

**Hiking rules, decided 21 Nov.**

- **HK2a Where drift happens.** Drift comes from anything that makes holding a line hard, and the causes add up:
  - *seeing:* night, dusk, fog and low cloud, rain, snowfall and whiteout, sand or dust storm, heat haze, low sun in the eyes;
  - *featureless ground:* dense forest and scrub, dunes, snowfields, flat tundra and steppe, bog flats, salt flats and wide beaches, karst plateaus full of dolines, broad gentle slopes with no landmark;
  - *the walk itself:* long segments (drift grows with the distance from the last landmark), rough ground that forces detours (boulders, fallen trees, bog pools);
  - *the body and Mind:* fatigue, cold and low Mind add drift.
- **HK2b What cuts drift.** A landmark in sight (a peak, a cairn, a tower, the sea), a path (none on level 2 and above, half on level 1), a handrail (HK3 step 80), a compass (step 40), and the Hiking skill.
- **HK2c How it shows.** The marker slides off the line during the walk; the real track is drawn on the fading line. At low skill the drift is only noticed at the end; with skill, the character notices it on the way and stops when it passes a limit (about 30% of the segment length at 0, 10% at 50, 5% at 100).
- **HK2d Smooth effects (0 → 100).** Speed on rough ground +0% → +25%; slip and trip risk ×1 → ×0.4; energy per km on rough ground ×1 → ×0.85; drift ×1 → ×0.25; the travel time shown before a segment from ±40% to ±5%; (cairns moved here from Camping, 23 Nov) cairn building time ×1 → ×0.5, and a cairn stands 1 → 2 seasons before it starts to wear.
- **HK3 Steps.** Short line and Easy line are both available from the start. Steps 20, 30, 60 and 70 open ground that the walker cannot cross before.
  - **0–10 Walker.** Short line (straight, steeper) or Easy line (follows the contours, longer, less energy).
  - **10–20 Known ground.** Walking back along your own fading line is faster (×1.1) and never drifts.
  - **20–30 Boulder fields.** Fields of big blocks become passable (slow, ankle-twist risk); before, the walker goes round.
  - **30–40 Bogs and mires.** Quaking bog and tussock ground become passable (slow, soaking and sinking risk); before, impassable.
  - **40–50 Bearing.** With a compass, a segment can be walked on a bearing: drift is halved on it.
  - **50–60 Pace choice.** Steady, Fast (×1.2 speed, more energy, water and slips) or Careful (×0.8, half the slips, quieter for animals).
  - **60–70 Scree running.** Loose scree can be descended fast (about ×2), with a fall risk that shrinks with skill; before, scree is crossed slowly or not at all when steep.
  - **70–80 Broken rock.** Rough lava fields become passable (slow, injury and gear-wear risk); before, impassable. Karst pavement (deep cracks) can be crossed at any level (user, 6 Dec, TRANSMISSION 273): before this step far more slowly (×0.5 of its pace, Proposed) and with more passive injury risk (×2, Proposed); from this step at its normal pace and risk.
  - **80–90 Handrails.** A segment can follow a handrail (stream, coast, crest, valley floor, lake shore): no drift on it, even at night or in fog.
  - **90–100 Pathfinder.** Game trails show where they really exist (valley floors, along water, between grazing and drinking places) once seen, and count as level 1 paths; your own lines become paths twice as fast, and other players can follow them.
- Dropped: Route sense (the hint towards a better line).

**Resilience (RS), decided 22 Nov.** The body over a long effort: fatigue, recovery, the pack. The rig carries the camp and heavy gear and always follows, so the pack matters most away from it (climbs, caves, canyons, short trips) and on long days.

- **RS0 Name.** The skill is named Resilience (was Endurance) and the attribute of the same name is renamed Constitution (fatigue buildup, cold and heat tolerance, illness resistance, set by the background). The attribute is the fixed base; the skill is what training adds on top.
- **RS1 Growing it.** Gains from long days of effort, big height gains, a heavy pack, effort in heat or cold, and pushing on while tired; almost none on short easy days.
- **RS2 Smooth effects (0 → 100).** Fatigue buildup ×1 → ×0.7; recovery per hour of rest ×1 → ×1.3; food and water used by effort ×1 → ×0.9; pack weight carried before the speed penalty +0% → +20%; speed penalty of a heavy pack ×1 → ×0.6.
- **RS3 Steps.**
  - **0–10 Day walker.** Normal fatigue stages.
  - **10–20 Short breaks.** A 10-minute break on the move (small action) takes off a little fatigue; before, only real rest does.
  - **20–30 Good packing.** +2 points of carry space (strapping things outside the pack; was "one more bag row", changed by VC3, 23 Nov).
  - **30–40 Heat walking.** Effort in heat uses less water (×0.85) and heat stroke comes later.
  - **40–50 Long day.** About 2 more game hours of effort before the fatigue stage jumps (useful to reach camp after dusk).
  - **50–60 Two bags.** Only where the game already counts bags and trips (caves and canyons, the bag rule of 15 Nov: one bag at full speed, two at a penalty, more means ferrying with 2n − 1 trips): two bags move at full speed, and each ferrying trip takes 25% less time. Nothing is detected outside these explicit rules, so nothing to exploit.
  - **60–70 Short nights.** A short night or a broken sleep costs less the next day.
  - **70–80 Push on.** An action that holds off one fatigue stage for about 2 game hours, paid back double later.
  - **80–90 Thin air.** Effort at high altitude costs less, and acclimatisation is twice as fast.
  - **90–100 Iron legs.** Walking on a good path (level 2 and above) on gentle ground builds almost no fatigue.
- **RS4 What it does not do.** No cold tolerance or illness resistance (the Constitution attribute), no footing or speed on rough ground (Hiking), no grip on rock (Climbing's Grip meter), no Mind.

**Observation (OB), decided 22 Nov.** How well the character sees and understands: the clarity of every Look, the Observe action, Analyse on the big map, general species identification (the detailed reading belongs to Tracking, Fishing and Foraging). The Perception attribute stays the fixed base (detection radius, spotting danger).

- **OB1 Growing it.** Gains from each Observe and Analyse that finds something new (a species, a sign, a hazard, a place), more in poor light, at long range or through vegetation; nothing from looking again at what is known.
- **OB2 Smooth effects (0 → 100).** Clarity (light × distance × Observation, decided) rises so the clear and plain bands reach about 1.5× further; Observe and Analyse time ×1 → ×0.5; detection radius for small targets +0% → +40%; chance of a wrong identification at the dim level ×1 → ×0.2; uncertainty on rock read higher up on a climb ±1 layer → exact (decided rule).
- **OB3 Steps.**
  - **0–10 First look.** Look and Observe as decided.
  - **10–20 Binoculars.** Binoculars double the Observe range for animals, routes and features; before, they only enlarge the view.
  - **20–30 Movement.** During a walk, a large animal moving in sight stops the walk with a short notice, without an Observe.
  - **30–40 Hazard eye.** Observe shows loose rock, rockfall signs under ledge bands and unstable ground in sight (decided: loose rock shows only to skill).
  - **40–50 Panorama.** Observe from a summit or a high point reveals twice the usual area (summits already reveal a wide area, R8).
  - **50–60 Night eyes.** One better night sight tier than the light gives.
  - **60–70 No false certainty.** At the dim level a wrong species is never shown as sure: a doubtful identification shows "?" instead.
  - **70–80 Through leaves.** Near objects (under about 50 m) seen through vegetation no longer drop a clarity level (decided rule).
  - **80–90 Changes spotted.** Seen ground stays on the map as it was last seen (decided, v66: knowledge never fades). From this step, an Observe marks what has changed in sight since it was last seen: a new rockfall or slide, a fallen tree across a path, flood marks, a snow bridge gone, a path grown over. Before, the map simply updates without pointing out the change. (Replaces Long memory.)
  - **90–100 Naturalist eye.** At first sight, any species shows at least its group ("???? · hoofed animal"), even without a sign.
- **OB4 What it does not do.** No species names in detail (Tracking, Fishing, Foraging), no analysis in caves, canyons, glaciers or ridges (the skill of the place), no weather reading (Weather).

#### Nature

**Water (WA), decided 22 Nov.** Rivers, lakes and the sea on the big map: reading and crossing water (RC1–RC5), swimming, ice on lakes and rivers (SE5). The rig always follows, floating (RC4).

- **WA1 Growing it.** Gains from crossings near the own limit, swims, cold water, crossings on ice, and reading a crossing before it; little from easy fords already crossed.
- **WA2 Smooth effects (0 → 100).** Wading limit (depth and current together) +0% → +30%; mishap chance per crossing (slip, lost item, swept away) ×1 → ×0.5; swimming speed 1.5 → 2 km/h (the decided range); distance carried downstream while swimming ×1 → ×0.7; time before cold water becomes dangerous 10 → 15 min; the hint towards an easier crossing covers 100 → 500 m of bank (decided range); ice thickness read by analysis ±50% → ±10%.
- **WA3 Steps.**
  - **0–10 Wader.** Wading calm, shallow water; swimming only in still or slow water (current under about 0.5 m/s).
  - **10–20 Ford finder.** Observe at the bank can give the hint towards an easier crossing (upstream or downstream, decided); before, it only describes the spot.
  - **20–30 Dry packing.** (replaces Stepping stones, which RC2 already gives everyone) The preparation before a crossing (decided: a few minutes for boots, load and rig) is halved, and gear gets soaked half as often when the character slips or swims.
  - **30–40 Swimming in current.** Rivers up to about 1 m/s can be swum; before, 0.5 m/s.
  - **40–50 On the ice.** Lake and river ice is read precisely, and a break-through gives a real chance to climb out (with or without ice picks) before the cold wins.
  - **50–60 Swept away.** The reflex check when swept away is twice as likely to succeed, and the chance to reach a bank or an eddy grows.
  - **60–70 Cold water.** Distance that can be swum in cold open water doubles (lakes, sea inlets, fjords).
  - **70–80 Rising water.** On a river in sight, Observe shows the trend of the flow (rising or falling, and how fast), so a flood can be seen coming before its other signs (RC5).
  - **80–90 Strong current.** Rivers up to the decided absolute limit (about 1.5 m/s) can be swum.
  - **90–100 River sense.** An item lost to the current is shown where it stranded downstream and can be picked up again.
- **WA4 What it does not do.** No sumps or cave water (Caving), no canyon water (Canyoning), no flood forecast from the sky (Weather), no fish (Fishing).

**Weather (WE), decided 22 Nov.** Reading the sky and forecasting. Weather is simulated as moving systems shaped by the terrain; anyone who knows real meteorology can read it from honest observations, and the skill adds precision: from plain notes at low skill to forecasts with confidence and flood warnings for known canyons and caves; fixed per observation; never the exact future (all decided). An Observe always includes a look at the sky; the forecast shows in the environment block (top left).

- **WE1 Growing it.** Gains when the character's forecast meets what really happens (the game knows both), from Observing changing weather (fronts, storms, fog forming), and from living through bad weather; little in long stable spells.
- **WE2 Smooth effects (0 → 100).** Forecast reach 3 h → 48 h; error on temperature and wind in the forecast ±5 °C / ±30% → ±1 °C / ±5%; the confidence shown with each forecast grows truer (a low-skill forecast can claim too much); sky reading inside an Observe takes no extra time from 50.
- **WE3 Steps.**
  - **0–10 Sky notes.** Plain notes: "clouds building to the west", "cold tonight".
  - **10–20 Wind.** Wind direction and strength as numbers, and the felt cold (wind chill) estimated.
  - **20–30 Storms.** Storm cells in sight show their direction of travel; the flash-to-thunder distance is counted for the player (decided rule, done by hand before).
  - **30–40 Rain timing.** The next rain within the forecast reach, with its hour (±).
  - **40–50 Fog and frost.** Night and morning valley fog and frost hollows are forecast for the area in sight.
  - **50–60 Flood warnings.** For known canyons and caves, the flood risk from rain upstream and its delay (decided).
  - **60–70 Snow and thaw.** Snowfall amounts and the start of a thaw are forecast (useful for snow bridges, avalanches and spring floods).
  - **70–80 Fronts.** An approaching front is drawn on the map as a band with its expected arrival.
  - **80–90 Season turns.** First frost, lake freeze-up and break-up are predicted a few days ahead.
  - **90–100 Weather eye.** Forecast reach up to 3 days, with honest confidence; still never the exact future.
- **WE4 What it does not do.** No avalanche reading of a slope (Mountaineering), no river reading (Water), no catchment reading in a canyon (Canyoning), no camp spot choice (Camping).

**Tracking and hunting (TH), decided 22 Nov.** Animal signs, animal patches and hunting zones on the map, traps and snares (set, then checked later), active hunting by a reflex check on the big map (designed 24 Nov, RX5), butchering (Strength attribute), the animal side of the encyclopedia. Hunting beyond need lowers the land's acceptance (decided, L5).

- **TH1 Growing it.** Gains from finding and reading signs, identifying a species, following a trail to its patch, a successful catch or hunt, a species met for the first time; little from a zone already well known.
- **TH2 Smooth effects (0 → 100).** Sign detection radius +0% → +50%; age of a track read ±1 day → ±1 hour; how close the character can get before a patch flees ×1 → ×0.6 of the distance; snare catch chance ×1 → ×2; meat and hide lost in butchering 40% → 10%.
- **TH3 Steps.**
  - **0–10 Signs.** Tracks, droppings, calls and feeding marks open an entry as ???? with that sign (decided).
  - **10–20 Group.** A sign gives the animal's group ("???? · hoofed animal", decided).
  - **20–30 Age and heading.** A track shows how fresh it is and which way the animal went.
  - **30–40 Snares.** Snares can be set on game trails and checked later (small game); before, only found carcasses and the reflex hunt.
  - **40–50 Wind.** The wind is shown relative to a patch; approaching from downwind halves the flee distance.
  - **50–60 Zone outline.** A well-known zone gets its polygon outline on the map (decided rule).
  - **60–70 Big game.** Large animals (deer size and up) can be hunted; before, small game only.
  - **70–80 Follow the trail.** A fresh trail can be followed as a move: the walk keeps to the track until the patch is in sight or the trail is lost.
  - **80–90 Overhunting.** Zone notes show abundance and overhunting, so the player can hunt without emptying a zone (decided precision).
  - **90–100 Stalked.** A predator patch that follows the character shows on the map with its distance (low acceptance brings animals that stalk, MA3).
- **TH4 What it does not do.** No fish (Fishing), no plants (Foraging), no general first sight of a group without a sign (Observation 90), no cooking of the meat (Cooking).

**Fishing (FI), decided 22 Nov.** Fish are a background density per stretch of water (decided), with spawning runs by season (SE7); active fishing is a reflex check on the big map (designed 24 Nov, RX6); fish species go into the encyclopedia.

- **FI1 Growing it.** Gains from catches, a species caught for the first time, new waters, and hard conditions (cold, current, ice, night); little from the same pool again.
- **FI2 Smooth effects (0 → 100).** Catch chance per attempt ×1 → ×2; time per attempt ×1 → ×0.6; hooks and line lost ×1 → ×0.3; the fish density of a stretch read by Observe from "some" or "none" to a real estimate.
- **FI3 Steps.**
  - **0–10 Hand line.** Line fishing from the bank of rivers and lakes.
  - **10–20 Good spots.** An Observe on water in sight shows the best spots (pools, eddies, inflows, drop-offs). Map scale (user, 22 Nov): the map is large-scale and small lakes and streams are hard to read, so on small waters the spots and the fish density are given as text in the Observe result; only large lakes, rivers and the sea get small marks on the map.
  - **20–30 Night lines.** Lines can be set and left overnight, then checked (like snares).
  - **30–40 Fish traps.** A trap can be built in a small stream (a stone weir or a basket), set and checked later.
  - **40–50 Ice fishing.** A hole through lake ice (from the safe thickness, SE5) allows fishing all winter.
  - **50–60 Spawning runs.** Runs are known in advance (where and when, SE7) and give big catches for a few days.
  - **60–70 Shore and estuary.** Fishing from rocky shores, beaches and estuaries, timed with the tide.
  - **70–80 Spear.** In clear shallow water, fish can be taken with a spear (no line), at the cost of time and wet feet.
  - **80–90 Stock.** A stretch shows how many fish are left, so it is not emptied (as Overhunting, TH).
  - **90–100 Big fish.** The largest fish (big runs, lake and sea fish) can be landed; before, the line breaks.
- **FI4 What it does not do.** No shellfish or shore gathering at low tide (Foraging), no cooking or drying (Cooking), no swimming (Water).

**Foraging (FO), decided 23 Nov.** Plants and fungi: forage markers (detection, then "?" → category → species: edible, toxic, medicinal; decided), harvesting by season (SE7), shore gathering at low tide (FD1), the plant side of the encyclopedia. Harvest beyond need lowers acceptance (decided). As for fish, the map is large-scale: one marker stands for a patch, and the detail is given as text in the Look or Observe result.

- **FO1 Growing it.** Gains from identifying a species, harvesting it, in a new season or biome, and from getting a risky identification right; little from a known patch.
- **FO2 Smooth effects (0 → 100).** Detection radius for plants and fungi +0% → +50%; harvest yield ×1 → ×1.5; harvest time ×1 → ×0.6; wrong identification at the plain level ×1 → ×0.2 (the dim level belongs to Observation).
- **FO3 Steps.**
  - **0–10 Gatherer.** Common plants and berries; the background gives a few known species.
  - **10–20 Category at once.** A detected patch shows its category ("berries?") straight away; before, "?" until picked.
  - **20–30 Shore.** Shellfish and seaweed at low tide, timed with the tide.
  - **30–40 Roots.** Roots and tubers can be dug (with a tool): food in every season.
  - **40–50 Fungi.** Mushrooms can be identified to species; before, every mushroom stays "uncertain".
  - **50–60 Medicinal.** A plant's medicinal use is shown (it feeds First aid remedies).
  - **60–70 Ripening.** A marker shows when the patch will be ripe, so the player can come back.
  - **70–80 Gentle harvest.** Harvest leaves the patch able to regrow faster, and its stock is shown.
  - **80–90 Lookalikes.** A deadly lookalike is always flagged, even at a plain reading.
  - **90–100 Rare plants.** Rare species (special places, high ground, oddities) can be found and identified.
- **FO4 What it does not do.** No cooking or edibility after cooking (Cooking, FD2), no remedies made (First aid), no fish or animals (Fishing, Tracking and hunting).

#### Technical

**Camping (CA), decided 23 Nov.** Camps on the big map: the three sizes (bivouac, camp, base camp), shelter, campfire and other heat (FD3), the wood store, tarp and drying line, camp placement away from hazards, and the offline risk chain (decided). Closing the game mid-walk makes the best camp the skill allows (decided).

- **CA1 Growing it.** Gains from camps set in hard conditions (cold, wind, rain, snow, a new kind of ground), and from nights that went well; little from the same camp in fine weather.
- **CA2 Smooth effects (0 → 100).** Setup time ×1 → ×0.6 (and the fatigue of the compressed action ×1 → ×0.8); chance to light a fire in wind or wet ×1 → ×2; wood or fuel used ×1 → ×0.7; rest gained at camp +0% → +15%; offline risks at camp ×1 → ×0.6.
- **CA3 Steps.**
  - **0–10 Camper.** The three camp sizes, shelter, fire with dry wood.
  - **10–20 Spot reading.** Analyse at a place gives its camp score (wind, cold-air pool, flood line, hazard zones), as underground (S11).
  - **20–30 Wet fire.** A fire can be lit in rain or with wet wood (lower chance); before, dry wood and shelter only.
  - **30–40 Storm pitch.** Tent and tarp are pitched to hold in strong wind: no rest lost to flapping, no damage.
  - **40–50 Snow shelter.** In deep snow, a snow trench or snow cave can be dug as shelter without a tent (warm, slow to dig, melts away).
  - **50–60 Banked fire.** The fire lasts the night on half the wood, and its embers relight it at once in the morning.
  - **60–70 Natural shelter.** Natural shelters (defined below: rock overhangs, cave entrance zones, root hollows) show on an Observe and count as a tent.
  - **70–80 Water at camp.** (replaces Cairn builder; cairns moved to Hiking) Melting snow and boiling water use half the fuel, and Spot reading also shows a spring or seep near the camp.
  - **80–90 Quick break.** Breaking camp takes half the time, and packing keeps the gear dry.
  - **90–100 Known places.** A camp set again on a former camp spot takes half the time and gives better rest.
- **CA4 What it does not do.** No cooking (Cooking), no forecast (Weather), no repairs of tent or gear (Crafting and repair), no buildings (pristine world, decided).

**Wood and natural shelters, defined 23 Nov.**

- **WS1 Wet wood.** Deadwood has a wetness: dry, damp or wet. It gets wet in rain and snow, after a thaw, on the ground in wet biomes (rainforest, swamp forest, bog woods) and in driftwood at the water's edge; it dries in a few dry days, faster in wind and sun. Wood in the wood store under the tarp stays dry, and wood beside a burning fire dries in a few hours (decided background processes). Wet wood is hard to light (Camping 20), burns slower, smokes and gives less heat.
- **WS2 Rock overhangs.** A rock wall that leans out over dry ground: at the foot of cliffs and ledge bands, under big boulders, in limestone and sandstone country most of all (the shelter table already lists "overhang"). It keeps rain off and cuts wind on one side. It sits under a rock face, so the rockfall risk under ledge bands (B7) applies; canyons already forbid a fire under one (decided).
- **WS3 Cave entrance zones.** "Cave mouth" was a loose word: it is the cave entrance zone already decided (15 Nov), the first metres of a cave in daylight, which is a camp when the rig is there. Dry, out of the wind, at the cave's steady temperature; a river entrance floods with its stream.
- **WS4 Root hollows.** The pit and the overhanging root plate left by a big fallen tree, or the space under the roots of a big tree on an eroded bank, in old forest. One person fits; dry-ish, out of the wind, damp in rain. Fallen trees after storms (decided event) make new ones.
- **WS5 On the map.** At the map's scale these are small: each shows as a small shelter mark once seen by an Observe, with its kind in the Look text.

**Cooking (CO), decided 23 Nov.** Turning what is gathered, caught and carried into food: food as values (energy, water, weight, keeping time, risks), combinations of everything, edibility, cooking quality and losses set by skill (FD2), heat sources (FD3), keeping food (FD4). Methods are a short list (raw, boiled, roasted, dried, smoked) plus combinations; preservation methods are knowledge unlocks (decided).

- **CO1 Growing it.** Gains from cooking a new food or a new combination, from preserving food that then keeps, and from cooking in hard conditions (wind, wet, little fuel); little from the same meal again.
- **CO2 Smooth effects (0 → 100).** Food lost in cooking (burnt, spilled, wasted parts) 30% → 5%; energy gained from the same food ×1 → ×1.25; cooking time ×1 → ×0.7; food poisoning chance from risky food ×1 → ×0.3; the meal's comfort (a small Mind lift from a good meal) +0 → +1 level.
- **CO3 Steps.**
  - **0–10 Camp cook.** Raw, boiled and roasted; canned and freeze-dried food (decided) needs no skill.
  - **10–20 Safe water.** Boiling water is always safe (decided by the world); from this step, water from a known clean source can be judged drinkable without boiling (saves fuel), with a small risk.
  - **20–30 Combinations.** Two or three foods can be cooked together into one meal that keeps the best of each (energy, water, taste).
  - **30–40 Drying.** Meat, fish, fruit and mushrooms can be dried (sun, wind or fire); dried food keeps for weeks and weighs less.
  - **40–50 Bitter and toxic.** Some foods that are inedible raw become edible after the right treatment (soaking, long boiling, leaching): acorns, some roots, some fungi (FD2, "edible once the skill is high enough").
  - **50–60 Smoking.** Meat and fish can be smoked over a slow fire for long keeping (months in cold seasons).
  - **60–70 Light fuel.** Meals need half the fuel (lids, embers, hot stones, geothermal water and hot rock used well).
  - **70–80 Field rations.** Mixed rations (dried meat, fat, berries) can be made: high energy, light, long keeping, for long trips away from the rig (caves, ridges, glaciers).
  - **80–90 Salt and ferment.** Salting (sea salt or salt springs) and fermenting become possible, for keeping without fire.
  - **90–100 Feast.** A rare full meal at a base camp lifts the Mind by one level for a day and speeds rest.
- **CO4 What it does not do.** Finding and naming food belongs to Foraging, Fishing and Tracking and hunting. Butchering is not a skill: it is part of hunting (its loss is in TH2). Remedies belong to First aid. Lighting a fire is not a skill: it is part of Camping (CA2, Wet fire).

**Drying, smoking and field-built structures (user, 23 Nov).** Drying and smoking (CO3 steps 30 and 50) can use gear or machinery (the rig's stove and cool box, a carried dryer or any coherent device) or a structure built in the field (a drying rack, a smoking frame). **Rule for every field-built structure:** it needs the right elements around the camp (deadwood, branches, stones) and it is taken down when the camp is lifted, leaving nothing behind (respect for the land).

**First aid (FA), decided 23 Nov.** Caring for the body: wounds by body part and severity (IN1), conditions over time (IN2), care with the kit, the pharmacy and field remedies (IN3), no rescue until the helicopter, the rig's shelter and stores speeding healing (IN4). Shown as afflictions in the top strip (IN5).

- **FA1 Growing it.** Gains from treating a real injury or condition, more for a new kind, a serious one, or care in hard conditions (cold, dark, far from the rig); nothing from treating what is not there.
- **FA2 Smooth effects (0 → 100).** Healing time of treated wounds ×1 → ×0.7; infection chance of a treated wound ×1 → ×0.3; time to give care ×1 → ×0.5; care items used per treatment ×1 → ×0.6.
- **FA3 Steps.**
  - **0–10 Basics.** Dressing cuts and blisters, rest, warming up, drinking.
  - **10–20 Read the body.** Each affliction shows its stage, its trend (better or worse) and the time before the next stage.
  - **20–30 Splints.** A sprain or fracture can be splinted; a splinted leg can walk slowly instead of not at all.
  - **30–40 Cold injuries.** Hypothermia and frostbite are rewarmed the right way (no rewarming damage), and recover faster.
  - **40–50 Remedies.** Field remedies (teas, poultices, salves) can be made from plants that Foraging identifies as medicinal (FO 50).
  - **50–60 Strong medicines.** Antibiotics and strong painkillers are used at the right dose; before, a risk of side effects or of wasting them.
  - **60–70 Heat and sun.** Heat stroke, sunburn and snow blindness are treated faster, and improvised eye protection can be made.
  - **70–80 Infection.** An infected wound can be cleaned and treated in the field; before, only antibiotics stop it.
  - **80–90 Push through.** A splint and a painkiller let a hurt leg or hand work at a reduced penalty for a few hours (to reach the rig or camp), paid back with a longer healing later.
  - **90–100 Stabilise.** A critical injury can be stabilised far from the rig: it stops getting worse until real rest.
- **FA4 What it does not do.** No Mind or morale care (Mind, rituals), no prevention of food poisoning (Cooking), no finding of medicinal plants (Foraging), no fatigue (Resilience).

**Crafting and repair (CR), decided 23 Nov.** Making and mending: tools, clothing, bags, ropes and gear (durability and weight, decided), field-built structures (taken down when the camp is lifted, decided), salvaged gear from the lost teams (often damaged, L3), electric gear, the rig, and the machines met in mercantile encounters (automated distributors, exploration computers, L4). Gear failures come more often with low acceptance (L5, MA3).

- **CR0 Conflict settled (decided 23 Nov).** The doc says "neither the rig nor the exoskeleton needs maintenance" (November), while the skill list puts the rig under Crafting and repair. Proposal: no routine upkeep stays true; the rig can still be damaged by events (a fall, a flood, a gear failure from low acceptance), and the skill repairs that damage.
- **CR1 Growing it.** Gains from repairing real damage, making a new kind of item, restoring salvaged gear, and working in hard conditions (cold hands, rain, dark); little from the same repair again.
- **CR2 Smooth effects (0 → 100).** Repair and crafting time ×1 → ×0.5; materials used ×1 → ×0.6; durability restored by a repair 60% → 95%; wear of gear in use ×1 → ×0.8 (careful handling); chance to break an item while working on it ×1 → ×0.2.
- **CR3 Steps.**
  - **0–10 Mending.** Sewing, patching, taping and knotting clothing, bags and tent.
  - **10–20 Field tools.** Simple tools from the land (digging stick, spear, cordage, snare loops), from materials found around (decided rule for field-built things).
  - **20–30 Salvage.** Damaged gear found at the remains of lost teams can be restored to use; before, it is used as it is or taken apart for parts. Repurposing belongs here too (decided 23 Nov): salvaged material can stand in for real gear in exploration, with lower quality and faster wear. Examples: an electric cable from a crash as a rigid rope for horizontal lines and short descents (the rigid rope type already exists, "crafted or salvaged", caving rules), metal rods or bolts as anchors, a sheet of canvas or plastic as a tarp, a metal panel as a sledge or a reflector, tubing as a splint frame. Each repurposed item says what it can replace and what it cannot (a cable never holds a climbing fall). At 0–20 only obvious uses are offered; from 20 the full list.
  - **30–40 Rope check.** Ropes and anchors, carried or left in place, show their exact wear and whether they are still safe (decided: gear left in place wears and can become unsafe); a worn rope can be cut down to shorter safe lengths at a camp.
  - **40–50 Electric gear.** Lamps, batteries, chargers and solar panels can be repaired, and charging wastes less.
  - **50–60 Field structures.** Racks, frames, a stretcher or a sledge take half the time and fewer materials.
  - **60–70 Rig repair.** Damage to the rig (CR0) can be fully repaired in the field; before, only made good enough to move.
  - **70–80 Machines.** A broken automated distributor or exploration computer can be restarted, opening its trade or its data.
  - **80–90 Improvise.** A missing part can be replaced by an improvised one in any repair (lower quality, but it works).
  - **90–100 Master hands.** A repair brings an item back to full quality, and crafted items reach the good grade.
- **CR4 What it does not do.** No buildings (pristine world, decided), no cooking (Cooking), no remedies (First aid), no rope technique (known from the start).

## Injuries, Mind and acceptance, death (20 Nov)

**Aspect 4 · Injuries, illness and care.** Falls, crevasses, cold and bad food all hurt, but nothing says how a body is hurt and healed, and no one can come to help until the helicopter.

- **IN1 Wounds by body part.** An injury sits on a part (head, torso, arms, hands, legs, feet) with a severity (light, serious, critical). The part decides what it blocks: a hurt hand weakens climbing and ropework, a hurt foot slows walking, a hurt head blurs the map at the edges.
- **IN2 Conditions over time.** Besides wounds: hypothermia, frostbite (hands, feet, face), heat stroke, sunburn and snow blindness, dehydration, food poisoning, infection of an untreated wound, exhaustion illness. Each grows if ignored and fades with the right care.
- **IN3 Care with what you carry.** A first-aid kit with graded items (dressings, splint, disinfectant, painkillers, antibiotics, blister care), plus field remedies from the flora that the encyclopedia identifies as medicinal; a wrong plant can poison. Decided (user, 20 Nov), widened: more care items and medicines than a kit and herbs (a full pharmacy and care gear list, graded like the other gear, to build).
- **IN4 No rescue.** No one comes until the yearly helicopter (L8): a serious injury far from camp means choosing between resting where you are, crawling back, or pushing on. The rig at a ridge or glacier exit is the closest help: its shelter and stores speed healing.
- **IN5 Shown with the rest.** Injuries and conditions appear as afflictions in the top strip (U layout), with the body part on hover; no separate health bar. IN1–IN5 decided (user, 20 Nov).

**Healing time and painkillers, decided 23 Nov.** User limits: the worst healing never exceeds 2 weeks of real time; a good camp and long rest speed healing a lot; a painkiller must help for at least 30 real minutes, centred on 1 h to 1 h 30. Time scale reminder: R = 4, so 1 real day = 4 game days, 1 real hour = 4 game hours, 2 real weeks = 56 game days.

- **HT1 Base healing by severity** (untreated, still moving about, poor rest: the slowest case).
  - *Light* (cut, blister, bruise, mild sprain, light burn): 2–4 game days (½–1 real day).
  - *Serious* (deep cut, bad sprain, broken hand or finger, frostbite stage 2, bad burn): 8–16 game days (2–4 real days).
  - *Critical* (broken leg or arm, deep wound, severe frostbite): 28–56 game days (1–2 real weeks).
  - **Hard cap:** no injury lasts more than 14 real days from the moment it happens, whatever the player does (only the death chain can end it sooner).
- **HT2 Rest speeds it a lot.** The base time is multiplied by where the character spends the time: moving or acting ×1; bivouac ×0.6; camp ×0.45; base camp or the rig ×0.35; a good camp spot (high camp score) a further ×0.85. Long rest (a full night, or time offline at camp) applies the camp factor in full; short breaks do not.
- **HT3 Care speeds it too.** Proper care (First aid, FA2) multiplies by down to ×0.7, and care items or remedies by a little more. Example: a broken leg, worst case 56 game days (14 real days); splinted, treated and resting at a base camp: 56 × 0.35 × 0.7 ≈ 14 game days (3–4 real days), most of it passed offline.
- **HT4 Offline.** Healing goes on offline at the rate of the camp the character rests in, so most healing happens while the player is away (rest takes about a third of the time away, decided).
- **HT5 Painkillers.** A painkiller removes the pain penalty of injuries (slower actions, less speed, more slips) but not what a part cannot do (a broken leg still needs a splint). Duration: plant remedy 2 game hours (30 real min); standard painkiller 4 game hours (1 real hour); strong painkiller 6 game hours (1 h 30 real). One dose at a time; taking more than the day's limit (3 standard or 2 strong per game day, i.e. per 6 real hours) brings side effects (drowsiness, nausea, slower healing). While it works, the worsening of an injury still shows in coloured text, so pushing on stays a choice made knowingly.
- **HT6 Conditions (IN2)** run on their own, shorter clock: hypothermia, heat stroke, dehydration and the like change over game hours, not days.

**Aspect 5 · Mind and the land's acceptance.** The Mind gauge exists and MP4 now feeds it; acceptance (L5) is hidden. How the two work together is not set.

- **MA1 What moves the Mind.** Down: long nights, darkness with no lamp, storms, fear (a fall, a crevasse), hunger and cold, meeting other people (MP4), internal encounters. Up: views from summits, new discoveries, a good camp, sunrise and sunset, routine (eating, writing the journal).
- **MA2 What a low Mind does.** First small signs (the edges of the map flicker, sounds without a source), then slips in judgement (the move preview shows wrong times), then internal encounters (voices, nostalgia) and parked hallucinations. Never a hard game over by Mind alone.
- **MA3 Acceptance stays hidden, but readable.** The player never sees a number. The land shows it: low acceptance brings more storms, mist and gear failures, animals that flee or stalk; high acceptance brings clear mornings, animals that let you watch, easier oddities. Decided (user, 20 Nov), added: acceptance can also be read through some encounter items, the experience of special places, and maybe skill combinations.
- **MA4 Mind and acceptance linked.** A high acceptance slows the loss of Mind; a very low Mind makes the player act in ways the land dislikes (waste, hoarding), so both can spiral, in either direction.
- **MA5 Rituals.** Small optional acts that steady the Mind and please the land: building a cairn, writing in the journal at dusk, leaving a place as it was found. Decided (user, 20 Nov): good idea, with the journal at dusk and in the morning; their mechanics are MR1-MR8 (decided 27 Nov). MA1–MA5 all decided.

**Mind rituals: mechanics (proposal 27 Nov, to review).** Builds on MA1-MA5 (Mind, acceptance, rituals at dusk and morning), JN2 and JG7 (dusk and morning journal with an editable draft), LM1-LM3 (low Mind), SA4 (rituals lower the accident risk), the Mind meter (GS1, 0-100), cairns (Hiking) and tea (CO-018). Prefix MR.

- **MR1 What a ritual is.** A short, optional act at its own moment that steadies the Mind; never required, never punished when skipped (only the bonus is missed). Each ritual counts once per game day.
- **MR2 Dusk journal.** Open from an hour before sunset to three hours after (game time). Keeping the day's draft gives Mind +3; changing at least one sentence or writing a line of one's own gives +2 more (attention is rewarded, not word count). Seven dusk entries in a row make a quiet streak: the Mind drifts down 10% slower the next day; breaking the streak costs nothing.
- **MR3 Morning intention.** Open from dawn to three hours after. The morning page offers 3 or 4 plan lines from the day ahead (a place in sight, rest, gather, mend, explore a site); the player picks one. Doing it during the day (reaching the place, resting at camp, gathering food...) gives Mind +3 at dusk and a line in the journal ("I did what I said I'd do this morning"); not doing it gives nothing.
- **MR4 Small rituals.** Sit and watch: a new action at a summit, a lake, a viewpoint or at sunset, 10 to 30 game minutes, Mind +2 to +5 by how striking the place is (summit, first sight of a named place, aurora), once per place. Tea at the fire: one tea or coffee (CO-018) by a fire, Mind +1. Building a cairn: Mind +1. Leaving a camp as it was found (packed, nothing left): a small acceptance gain (MA3). Each once per game day.
- **MR5 Scale.** All rituals together give at most +10 Mind per game day. Below Mind 30 they count 1.5 times, so they are the gentlest way back up beside rest, a good camp and good food (SA4, LM1).
- **MR6 Low Mind.** At very low Mind the dusk draft follows the LM3 ladder; writing a line of one's own still counts. A ritual is never offered as a pop-up: a small candle mark appears in the environment block while a ritual window is open.
- **MR7 Multiplayer.** Rituals stay personal; nothing is shared or compared.
- **MR8 What rituals never do.** No EP, no score, no catalog entry; the only rewards are Mind, a journal line and, for leaving a camp clean, a little acceptance.

**Acceptance in multiplayer (user, decided 25 Nov).** In a shared world, the land's acceptance is the average of the living characters' acceptance; when a character dies, its share leaves the average.

**No harm between players (user, decided 25 Nov).** Knife, bow and spear never harm another player: no player-versus-player harm, at least for now. Harm to one's own character can only come as a side effect of a low Mind and a low acceptance, defined below (SA1–SA4 and LM1–LM6, decided 25 Nov).

**Accidents from a low Mind (decided 25 Nov).** Defines the harm to one's own character asked for above: always an accident, never something the character chooses.

- **SA1 Accidents, not acts.** The character never decides to hurt itself. A low Mind (MA2: slips in judgement) and a low acceptance (MA3: gear failures) only raise the chance that an ordinary action goes wrong.
- **SA2 Which actions.** Actions with a tool or a risk that already have a check or a reflex bar: butchering and cleaning a catch (knife), cutting wood (saw and hatchet), shooting the bow, spear fishing, cooking over fire, climbing moves, crossings. Low Mind already narrows the bar (RX13, cursor ×1.1); with SA, a Miss on these actions can also give a minor injury (a cut hand, a burn, a twisted ankle, IN1) instead of a plain failure.
- **SA3 How much.** Mind above 30: nothing extra. Mind 10–30: a small chance on a Miss. Mind below 10: a larger chance. Low acceptance adds the decided gear failures at the bad moment (a knife slips, a hatchet head loosens, a bowstring snaps).
- **SA4 Signs and way back.** The journal notes it ("my hands are not steady today"); the injury is treated with First aid like any other (IN3). Rest, a good camp, the rituals (MA5) and a lifted Mind make the chance fall again. Never deadly by itself (MA2: no game over by Mind alone).

**Mind over time and the end by choice (user, decided 25 Nov).** SA1–SA4 accepted, with these changes. A long-lasting low Mind is dangerous in the long run, though not deadly by itself (it is not a basic need like food or warmth), as low acceptance is indirectly. Past a certain point the accidents are framed as self-harm, and the journal is the medium: it does not have to be overtly suicidal, but it can write, for example, "Knife slipped today. I feel I wanted it." A player can end their character's adventure by choice with a cyanide pill item. Intent (user): part of the game's experience of introspection, contemplation and goals, not cruelty.

**Mind over time and the end by choice: details (decided 25 Nov).**

- **LM1 Long-term low Mind.** Mind below 30 for more than about 3 game days: meals give less (energy gain ×0.8: no appetite), rest is 20% lower, Exertion recovers more slowly. Below 10 for more than about 3 game days: these double, and readings slip more (MA2: wrong move times, doubtful Observe). Never a direct death: the danger is what it does to food, warmth and judgement over days.
- **LM2 The self-harm threshold.** Below Mind 10 for several game days, SA accidents become more frequent and the journal frames some of them as half-wanted (as in the user's example). There is no "harm yourself" action: it stays inside the SA accidents, and lifts as the Mind lifts.
- **LM3 Journal tone ladder.** The journal generator (JN2) has a tone by Mind: steady, tired, dark, then self-directed. Self-directed lines are rare (at most one every few game days), never describe how, and come back up the ladder as the Mind recovers, so the journal also shows the way back.
- **LM4 The capsule.** New item CO-036 Cyanide capsule: every explorer carries one from the start (issued with the kit), 1 g, never lost by accident. Used only from Bags, never from a quick menu: a two-step confirmation with a short quiet pause (music turns to contemplation, MU), then the player writes or keeps a last journal entry; death then follows the decided rules (DN1–DN5: the body and journal stay as a lore place, the next explorer, the solo end). In multiplayer it ends only that character (its acceptance share leaves the average).
- **LM5 No reward.** Ending by the capsule gives no EP or score bonus (DN5 score as it stands), so it is never optimal play, only a choice.
- **LM6 Content note (user, decided 25 Nov).** No setting turns these themes off. A single line at the start of a new game names them, always paired with the promise of the game's beautiful moments and completions. No real-world support link.

**Aspect 6 · Death and the next explorer.** It is set that the encyclopedia is lost after a death (E6) and that the next explorer comes on the next helicopter (L8). The rest is open.

- **DN1 What stays in the world.** The world keeps everything the dead explorer changed: ropes and anchors in sites, depots, cairns, notes, the rig where it stopped. The next explorer can find them.
- **DN2 The body as a lore place.** The place of death becomes a small lore place for the next explorer: the last camp, the journal (readable, so the story and some hints carry over), the gear left (salvaging, L3).
- **DN3 What the next explorer brings.** A fresh character, a fresh map (no GPS, L7), no encyclopedia; Decided (user, 20 Nov), changed: the next explorer starts with no EP at all.
- **DN4 The rig.** The rig waits where it stopped; reaching it again is the first goal of the next explorer, or the helicopter brings a new one if it is lost (expensive). Replaced (user, 20 Nov): the next explorer comes with a new rig, as a new person. The old rig turns into a natural death monument (a landmark taken back by the land) holding one random item from the old rig: with a special bonus if the dead explorer's Mind was positive at death, with a penalty if it was negative.
- **DN5 Solo end.** In solo mode, a death ends the year's run with its score (EP5); the player can then go on with a new explorer in the same world, or start a new world. DN1, DN2, DN5 decided; DN3 and DN4 changed as above.

## Death and restart

Death is game over for the character, not the world: a new character starts in the same world with nothing but what they can find.

- **Remains** at the death spot hold the inventory and a **death note** (map notes, last journal entries, traits). They decay with weather, scavengers and time, also offline. Death inside a permanent, weather-resistant shelter stops the decay.
- Remains exist only in world truth: found by luck and the real player's memory, never shown or hinted.
- **New character**: chosen background, no map knowledge, no skills from the dead one; random start that passes a fairness filter (walkable, water and shelter nearby, not extreme for the season), seeded from world seed + death count.
- What survives in the world: paths, cairns, survey marks, caches, ropes and pitons, named places.
- **Offline death** is possible but needs stacked failures; injuries and sickness are the usual offline outcomes.

## Items and containers (23 Nov)

**Item database started (23 Nov):** the Sheet Game Item Database (archived Claude artifact) lists a first 142 items (155 by 25 Nov) by type (Consumable, Consumable gear, Wearable, Gear/Machinery, Lore/Data, Misc) and tier (1 Basic to 5 Advanced), with WP, power and fuel, PS and IT, weights, food values, skill links, source, start selection, criticality and a first EP price; its Fields sheet explains each column. Numbers are first proposals, to review.

**Item numbers and the water filter (user, decided 27 Nov).** The numbers proposed in the item database are accepted as they stand (weights, wear points, volumes, EP prices, drop fees; still tuned in play). The water filter (GM-006) is kept, with charges: each filter cartridge (CO-037) cleans a set amount of water and is used up; cartridges come from balloon drops, are found at lore places, or are crafted (a field cartridge of charcoal, sand and cloth, Crafting, fewer litres). Boiling still makes water safe without a filter (Cooking 10).

**Item rules (user, 23 Nov).**

- Items needed for basic exploration actions (not survival) never break for good: at 0 WP they keep working, only slower, until repaired. Marked "Indestructible" in the item database (rig, rope kit, harness, helmet, headlamp, hiking boots, compass, big paper map, quickdraws, bolting kit, standard cave bag, day pack, self-rescue kit, field journal; added by the user 23 Nov: survey kit and tools alike (hand lens, rock hammer), ice axe and crampons, and every back pack). The test (user, 23 Nov): an item is indestructible only if losing it would block a basic exploration action; an item that can be replaced by a better or lesser one, or whose loss only makes things slower or riskier, can break (caving lamp: the headlamp replaces it; snowshoes: deep snow is only slower; avalanche probe: crossing a bridge is only riskier; binoculars: only less range; camera: fossils can still be drawn and noted). Ice axe and crampons stay indestructible because steep snow, couloirs and glacier ice are closed without them.
- The descender and the ascenders are one item, the rope kit; without it most play is impossible, so it never breaks; wear only slows its use.
- The exoskeleton has no wear, no weight and no interaction whatsoever (gameplay and lore tweak); only the rig can be damaged and repaired (CR0).
- No ice anchors: only regular spits, which work in rock and ice (2 per point in ice, decided).

**Volume and containers, decided 23 Nov.** What exists: cave bag points (standard bag 12, big bag 24; 10 m of rope = 1, 12 spits = 1, 12 slings = 1, personal kit = 3), caches and depots as world objects that persist and slowly decay, food hung or cached away from camp, things buried or uncovered by moving dunes, the rig carrying the camp, a base camp cabinet.

- **VC1 One volume unit everywhere.** The cave bag point becomes the game's volume unit, everywhere: **1 point ≈ 3 litres**. Every item gets a volume in points (small items in fractions, packed by PS: 12 spits = 1 point). Weight stays separate: a container is limited by points, the character by weight (Constitution, Resilience).
- **VC2 Containers.** A container is an item with a capacity in points and a few flags: waterproof (yes/no), passes squeezes (yes/no), where it sits (worn, inside another container, on the rig, fixed in the world). Proposed sizes: back packs (one worn at a time; more packs added 23 Nov at the user's request): day pack 10, climbing pack 8 (no climbing penalty), canyon pack 14 (waterproof liner, floats), trekking pack 18, expedition pack 28 (cannot pass squeezes, hinders climbing); standard cave bag 12, big speleo bag 24, dry bag 2, waterproof drum 2 (rides inside a bag, as decided), first-aid case 1, rig hold 120, rig cool box 8, base camp cabinet 20 (collections), balloon drop crate 30.
- **VC3 The bag on screen.** The UI's Bag shows the day pack (or the cave bags underground) as rows of items with a points gauge. Resilience 20 "one more bag row" becomes "+2 points of carry space" (strapping things outside the pack).
- **VC4 Caches.** Any container, or a bundle, can be left as a cache: a map mark, a world object that persists, decays and can be found by later characters (decided). Its risks follow the spot: food is raided by animals unless hung or sealed; floods, rockfall and avalanches can bury or sweep it; dunes bury and uncover it.
- **VC5 Hideouts in nature.** Natural spots hold a cache with no container and protect it: rock crevice 4 points (dry, animal-proof), root hollow 8 (damp, animals can reach), rock overhang 20 (dry, open to animals), cave entrance zone 40 (dry, steady temperature; floods in river entrances). They are found by Observe, like natural shelters (WS2–WS4).
- **VC6 Lore places.** Remains of lost teams and crash sites hold fixed containers (a crate, a locker, a wreck hold, a tent half buried) with a capacity and a content generated once, at first discovery: salvage, found old gear, a logbook. They do not refill; what is taken is gone, and what the player leaves there stays like a cache.
- **VC7 In the item database.** Three columns are added: Volume (points), Container capacity (points), and the container flags (waterproof, passes squeezes).

# Part IV · Sites and detail maps

## Detail sites

Caves, canyons, wells, cliff routes and boulder chaos are local 1 m maps entered from the world map; walking gives a sketch, surveying gives the real shape and hidden ways.

**Geometry truth (decided):** in detail sites, exact shapes are the truth. Walls, ledges, water levels and passages are polygons and polylines in whole-number millimetre coordinates, so every machine computes the same result. Movement collides against those shapes directly. Light, wetness, fog and travel cost live on a 0.5 m grid rebuilt from the shapes whenever they change (a collapse, a flood), so the grid can never disagree with the walls.

### Caves

- Exist almost only in soluble rock (limestone); rare lava tubes and granite fissures.
- Passages follow old water levels and river courses, from sinkholes to resurgences, along layers and fractures; several levels as the valley deepened (upper dry, lowest active and flooded). Always come out in the same formation and valley.
- Networks have **loops**: parallel galleries, mazes, levels joined in several places.
- Spaces: horizontal crawls, round tubes, vertical squeezes and chimneys, canyons, chambers, short wells, deep shafts. Clearance per cell decides what body size and pack can pass; in tight spots the pack is pushed ahead or left behind.
- **Sumps** need rare diving gear; the far side can be a dead end.
- Stored as a passage network (graph with width, height, water, level) made at world creation; drawn on demand as sparse 1 m chunks.
- Total darkness (light is a resource), constant temperature, no weather; risks: floods after rain upstream, getting lost, falls, cold water.

### Seeing and surveying underground

| Light | Range |
| --- | --- |
| Candle | \~2–3 m |
| Torch | \~5 m |
| Headlamp | \~10 m |
| Strong lamp (rare) | \~20 m |

- Mapped area = line of sight ∩ light range. In big chambers only lit walls are mapped.
- **Sketch** (by moving): smooth centerline, approximate width, rough profile; main gallery and obvious side passages.
- **Survey** (action, station by station every \~10–20 m): real bumpy walls in plan and profile, true widths and heights, high-water marks, and **concealed leads** (floor crawls, avens, high windows, fissures; some dead ends).
- Concealed leads have a stored difficulty; a survey reveals those within Caving + light strength; below that, a "possible lead" marker. Deterministic: repeating finds nothing new.
- No tools needed; compass, measuring cord and clinometer make it faster and more precise. Low skill drifts; closing a loop corrects it.
- Survey stations stay as chalk or stone marks and slowly wear.

### Vertical links

Each vertical link has separate difficulties going down and going up.

| Feature | Down | Up |
| --- | --- | --- |
| Free-hanging shaft | rappel | ascend only a rope left in place |
| Overhanging window | rope from above | aid climb (pitons, sometimes crampons on ice or mud) |
| Small step (< \~3 m) | climb down | climb up |
| Mud slope | slide (one way) | often impossible without gear |

- Ropes and pitons left in place are world objects that ease later passage, wear out, and stay for later characters.
- **Climbing**: short natural climbs (bouldering) are a single action with a skill check; complex climbs open their own detail map (designed: climbing ways and the climbing detail zone).

### Camps and caches underground

Same shelter rules: steady temperature, no weather, but damp, cold, darkness, and flood risk on active levels. Caches are world objects that persist and slowly decay.

### Cave exploration (caving minigame)

Cave exploration is a targeted minigame of its own, in its own detail zone. Its three pillars are **analysis**, **gear management** and **rest and comfort management**. It builds on the Cave and Canyon Surveys render: plan and extended elevation, several levels, floods rising from the stream or backing up from the base river, constrictions sumping first, refuges on high ground, concealed leads found by survey. Marked *(proposed)* = my proposal, to review; the rest is the user's decision. All the proposals in this section were decided by 21 Nov.

**Diversity.** Diversity is the key: a cave can be one blind hole with nothing at the end, or a deep system that takes several trips. *Example cave types and rough shares (not classes)*: Decided (16 Nov): no cave classes. Each cave is pseudo-random from the geology and hydrology of its place; the rows below are only examples of what can come out.

| Class | Share | What it is |
| --- | --- | --- |
| Blind hole | 30% | one shaft or a short passage, a choke or a pool at the end |
| Short cave | 25% | under \~150 m: a gallery, a chamber, maybe one pitch |
| Stream cave | 12% | an active streamway between sumps, oxbows above the flood line |
| Swallet / pothole | 12% | a stream sinks and drops by pitches and meanders; floods come from behind |
| Through cave | 6% | two or more entrances on different levels |
| Multi-level system | 8% | fossil levels over an active one, linked by shafts and ramps |
| Phreatic maze | 4% | a grid of tubes; floods back up from below |
| Lava tube / fissure | 3% | outside limestone; simple, long, few pitches |

**Rig access.** Decided (16 Nov): the rig never enters a cave. Since every cave starts outside, the rig is deployed at the camp by the cave entrance; deploying it there (automatically or by hand) is required before going in. Everything inside goes in bags.

**Cave elements.** A cave can hold everything a real cave has; the generator populates passages with them. Each one sets mobility (speed and effort), comfort (wet, cold, wind, stress), its flood behaviour, and the choices and structure it gives. *(Working values, accepted, to tune; speed is relative to walking a gallery = 1.)*

| Element | Speed · effort | Comfort | Flood | Choices and structure |
| --- | --- | --- | --- | --- |
| Gallery, tube | 1 · low | — | fills by level | main axis; light range limits what is mapped |
| Chamber, hall | 0.8 · low | stress down | high points stay dry | rest and camp spots, landmarks, side leads on its walls |
| Pillars, columns | — | — | — | split the way, natural anchors (sling), landmarks that cut the chance to get lost |
| Formations, rimstone pools (gours) | 0.5 · low | wet feet | pools fill first | slow, careful ground; gours hold drinking water |
| Boulder chaos | 0.4 · high | stress up | boulder tops stay dry | hidden ways between blocks (concealed leads), risk of a block moving |
| Sand and gravel banks | 0.8 · low | — | dry only above the flood marks | the best camp floors |
| Mud banks | 0.6 · med | dirty | mud grows after each flood | mud jams rope tools: more wear, slower ascents |
| Slippery slope | 0.3 · med | stress up | becomes a mud slide after a flood | handline (rope rule below) or slide one way |
| Crawl | 0.25 · high | wet, stress up | low: sumps early | bags pushed ahead; one bag per caver |
| Laminator (flat bedding plane) | 0.15 · very high | soaked if wet, stress high | first place to sump | the commitment point of many caves; ferrying |
| Squeeze | 0.1 · very high | stress very high | sumps | pass check by body and bag size; bags pulled through one by one (2n − 1) |
| Meander | 0.3 · high | wet, stress up | floor floods, the top stays dry | bridging between walls; no gear (push on the walls, tight space); crossed by the meander minigame below, with ways up and down |
| Pool, lake | wade 0.4 · swim 0.2 | soaked, cold | rises fast | wade, swim (bags float in a drum), or find a bypass |
| Streamway, torrent | 0.5 · high | soaked, cold, noise stress | the most dangerous place | follow the water down or up; cascades become pitches |
| Vertical or diagonal hole (pitch) | rope | wet if the water falls in it | fills from the bottom | rope rule below |
| High passage (window) | rope | stress up | — | rope down and up the other side, or a traverse line across |
| Upward passage, aven | climb | — | dry | no climbing gear in caves; see Upward passages below |
| Sump | dive only | — | — | rare diving gear; the far side can be a dead end |
| Draught at a constriction | — | wind chill, cold up | — | a strong draught means a big continuation beyond: a lead to study |

**Upward passages (decided).** Climbing as on cliffs is not really possible in a cave, so there is no climbing gear underground.

- **In a meander:** going up uses the relief (bridging between the walls), with no gear; it is only difficult: slow, tiring, with a slip risk.
- **In a room, not high:** one risk action (a climb check with a fall risk). *(Decided: up to about 4 m, can be raised a little.)*
- **In a room, too high:** unreachable from below, or reachable another way: from a passage above, or from another entrance. Reached from above, it is a hole and takes the rope rule; once rigged, its rope also serves to climb up from below.
- **Several entrances:** a cave can be explored from several outdoor entrances. Each entrance is its own way in; when two surveyed parts meet, the junction joins them into one cave and opens through trips.

**Rope technique (user rules).**

- Ropes are used for: holes at any angle (vertical or diagonal), high passages (a room with a hole and a passage on the other side: go down, or go horizontally to reach the passage), and slippery slopes (meanders take no rope: see the meander minigame).
- The rope length needed is the distance, rounded.
- Ropes cannot be cut to the length wanted, except at a camp (outside the cave or inside). The player needs a set of ropes for all situations, and often gets it wrong.
- No minigame for rope technique. The only randomness is the type of each anchor point: it needs either a **Spit** (a bolt drilled in the rock) or a **Sling** (around a block, column or rock bridge).
- A hole needs **3 anchor points** at its head. A horizontal rope needs **1 anchor point every 2 m**. A big hole can need several ropes; a **junction** between two ropes is made on **2 anchor points**.
- Every rope can be used to climb back up, and is collected on the way out.

*(Details, decided 15 Nov: slope rule, traverse anchors, rope lengths, spits, rigging time.)*

- A slope at 45° or more is a hole (3 anchors); under 45° it is a handline (1 per 2 m). A traverse line of L m takes ceil(L / 2) + 1 anchors (one at each end).
- Rope lengths found or ordered: 10, 15, 20, 25, 30, 40, 50, 60, 80, 100 m. Cutting at camp is free; offcuts stay as short ropes. A rope too long works (the rest stays coiled at the bottom, extra weight). A rope too short means a junction with another rope, or turning back.
- Three rope types (decided 15 Nov): **climbing** rope (dynamic, for climbing ways), **speleo/canyon** rope (static; does not take water, so no extra weight when wet), and **rigid** rope (crafted or salvaged, heavier and stiffer, defined in RR1–RR7). Weight about 70 g per metre for speleo rope.
- Spits work as on climbing ways (decided): each one can be left in place or taken out on the way back. A spot left with its spit stays equipped for every later trip and needs no new spit; a spit taken out goes back in the bag. Slings are collected with the rope.
- Rigging time (decided: 30 to 60 s real per rope): rigging one rope is one blocking action under the action-time rule (1.5 real s per game minute), held between 30 s and 60 s real. Game cost stays realistic for fatigue, cold, food and light: a spit about 15 game minutes (drilled by hand), a sling or an equipped spot about 3. So 3 slings take 30 s, 3 new spits 60 s. Derigging a rope: 10 to 20 s. The anchor type of a spot is known once seen in the light, or studied from below.
- Ropes and anchors left in place stay as world objects that wear (existing rule) and keep the way open for the climb back.

**Rigid rope (decided 26 Nov).** Closes the "to define" of the third rope type; builds on CR 20 (salvage and repurposing), the caving traverse rule, spits and equipped spots, and the item database (CG-006, CG-007).

- **RR1 What it is.** A stiff line made at camp from salvage (the world is pristine: cable, wire, straps from lost-team remains). Salvaged cable (CG-007) is its raw material, not a second rope doing the same job.
- **RR2 Uses.** Allowed: traverses and handlines (the caving traverse rule), short descents up to about 15 m, fixed lines left on easy steps. Never: climbing ways, any fall, pull-down abseils in canyons (too stiff to pull through), glacier rescue.
- **RR3 Left in place.** It is meant to stay: a rigid line left behind marks the passage as equipped, like a spit, and other players can use it.
- **RR4 Handling.** Rigging takes 1.5 times as long as with static rope; a 30 m coil takes 3 points of bag space; it cannot be cut to length after it is made.
- **RR5 Wear.** It never fails suddenly while it has wear left; at low wear, Look shows a warning; at zero it breaks on the next use (a fall check on a descent).
- **RR6 Making it.** At a camp, Crafting 20, from salvaged cable or a bundle of scrap. Changed by the user: about 5 game minutes for 30 m (shorter lines in proportion).
- **RR7 Lengths.** Changed by the user: minimum 15 m; longer lines as far as the cable allows.

**Gear and bags.** *(Decided 15 Nov; bags: standard 12 / big 24 points.)* Gear travels in **cave bags** of fixed volume and weight. One bag per caver moves at full speed, two at a penalty; more means ferrying (2n − 1). A bag must pass a squeeze: the largest bag sets what can go through. Contents to choose:

- the rope set; spits and the hand drill; slings; rigging carabiners and connectors;
- light: lamp, spare power, a backup light (light is a resource);
- food, a stove, a survival blanket and a small shelter for a hot point;
- a waterproof drum for what must stay dry (see Wet gear below);
- survey kit (compass, measuring cord, clinometer); a wetsuit for wet caves; rare diving gear.

**Rest points, camps and depots.** *(Decided 21 Nov.)*

- **Rest point:** anywhere dry and roomy. With a stove and blanket: eat, warm up, recover Exertion, lower stress. Short.
- **Underground camp:** above the flood line, ideally on sand. Sleep, dry clothes, study the cave, cut ropes, hold a depot. Same camp rules as before (no fire, waste packed out, the draught replaces the wind).
- **Depots:** bags left at chosen points (existing cache rules, slow decay). A push beyond a camp carries only what the next stretch needs.
- **Expedition plan:** a deep cave is done in several trips: rig and stock, then push from the camp, then derig on the way out. A trip is limited by light, food, cold, and the flood forecast at the entrance.

**Comfort.** *(Decided 21 Nov.)* Underground the air stays at the mean temperature of the place, saturated with water, with no weather.

- **Wet:** dry, damp, soaked. Water from crawls, pools, streams, waterfalls in pitches. Only a camp (dry clothes, stove) dries you.
- **Cold:** builds with wet × draught × time standing still (rigging, waiting, studying); moving warms. High cold slows every action and ends with hypothermia.
- **Stress:** builds in squeezes, laminators, darkness, exposure on ropes, water noise, unknown ground; lowered by rest, light, known ground and a nearby camp. High stress makes checks and estimates worse.
- **Exertion:** the existing whole-day fatigue; crawls, squeezes, meanders and ascents spend it most.

**Analysis.** *(Decided 21 Nov.)* Going further takes time spent studying, at the cost of light, cold and food. All results are fixed per skill (repeating finds nothing new).

- **Survey** (existing): real shape, widths, heights, concealed leads.
- **Measure a pitch:** a stone drop gives the depth with an error that shrinks with skill (±25% at low skill, ±5% high); a survey from the bottom gives it exact. This is where rope sets go wrong.
- **Read the anchors:** which spots need a spit or a sling, and how many.
- **Read the draught:** its direction and strength point to a continuation and its size.
- **Read flood signs:** mud lines, foam and debris on the ceiling give the flood height, so which places stay dry.
- **Study at camp:** compile the survey, list the open leads, estimate the ropes and anchors the next push needs, guess links to other caves or to the surface.

**Wet gear and the drum.** Decided: the waterproof drum is not an inconvenience. It rides inside a bag and never counts as a bag; only bags slow the caver and limit squeezes. *(Details accepted 15 Nov, with the changes below.)*

- A bag gets soaked when it goes under water: a swim, a flooded crawl or laminator, a pitch under a waterfall, a flood. Bags only splashed stay damp, with no effect.
- What is soaked outside the drum (decided 15 Nov): spare clothes are useless until dried at a camp; fire and stove lighters fail; unsealed food spoils within a day. Survey notes are not affected, and speleo rope does not take water. Clothing will probably be a simple slot system (feet, body, hands, head, body gear, head gear; decided in GS6), and wetness applies per slot.
- Inside the drum everything stays dry. The drum holds a small fixed volume (about 6 L), so choosing what goes in is the decision: dry clothes, lighter, spare power, survey notes, the first-aid kit.
- Ropes, spits, slings, the drill and metal gear do not care about water.

**Decided after the first cave render (15 Nov).**

- **No swimming under water without gear.** Pools and lakes are swum at the surface; a sump (no air) needs diving gear.
- **Meanders take no gear**: the caver pushes on the walls in a tight space. A meander can lead up or down: its exit may sit higher or lower than its entry.
- **Top view** carries floor contour lines (survey style), on surveyed ground.
- **Side view** is the projected elevation with layers (as in the Cave and Canyon Surveys render): same direction as the top view, passages drawn back to front, hidden ones dashed.
- **Movement:** the view is zoomed around the caver, limited by the light's range. The player taps a point on the top view or the side view; the caver moves slowly to it, bound to the floor. At a hole, a climb or anything that needs rigging, the move stops and offers a choice. Analysis can be done at any moment and covers the light's range.

**Meander minigame (decided).** A meander opens a side-view maze:

- The maze is made of horizontal lines (the meander's ledges, seen from the side), interrupted in places. The caver moves along a ledge, and goes up or down to another ledge where it is interrupted. Some ledges are cut by a wall, forcing the caver back to find another way.
- The maze's entry matches the passage on the map: same height and same Z position (it can span several ledges). Its exits are the other continuations, with the same size and position as on the side map. An exit to the side is drawn dotted on the maze background (it can span several ledges too).
- If water runs at the bottom of the meander, the maze has water at the bottom too.

**Decided after the second cave render (15 Nov).**

- **The maze is a true maze on the vertical plane:** ledges are floors and ceilings, walls are walls. The caver never passes through a ledge or a wall; going up or down needs an opening in the ledge. Entry and exits are not standard: they sit where the passages meet the meander.
- **The meander can flood:** the water rises in the maze, cells under water close (no swimming under water), and the caver must climb or get out.
- **Rigging follows the move the player picks:**
  - A hole with a passage on the other side: a horizontal move takes the horizontal rule (1 anchor every 2 m); a vertical move takes the hole rule (3 anchors at the head).
  - A passage in the middle of a hole: once on the hole's rope, a horizontal move takes 1 anchor in the middle of the rope, then the horizontal rule to the passage.
- **Display:** the side view is always seen from the less compact of south and east (this hints at the cave's shape, accepted). Walls are organic, not blocky; after analysis they become bumpier and more detailed. In the side view, connected rooms and passages merge without borders across their joins; hidden outlines are dashed. The meander maze is drawn as rock: bumpy ledges and walls.

**Decided after the third cave render (15 Nov).**

- **Meander mazes:** generated at random per meander. Their length and height come from the meander on the cave map; their layering comes from its nature (a narrow cleft has more ledges, an active one is more cut, a deeper incision has more walls). A maze is always solvable, unless the meander has no way on (a dead end). An entrance counts as a way on.
- **For the engine:** a cave, its mazes and their checks (solvable, water coherent) are generated at the cave's first discovery or opening, from the world seed, then kept.
- **Water and geology must agree.** A stream only runs downhill. A swallet's sink is its highest wet point. A resurgence is the lowest point of its stream. A terminal sump sits at the low end of its stream. A sump above the entrance exists only upstream, as a perched upstream sump fed from above, and is labelled so. Every generated cave runs this water check.
- **Horizontal rigging is progressive:** place an anchor, advance 2 m, place the next, and so on. The caver can stop or change direction at any point. Each spot shows whether it needs a spit or a sling only when reached. The rest of the line stays unknown until then.
- **Collecting anchors:** the caver only needs to stand on an anchor to collect it. Grouped anchors come out together: the 3 at a hole's head, or the 2 of a junction. A rope comes back to the bag once it holds nothing. This gives a progressive unrigging feel.
- **Skill (now set by the Caving progression, CV2 scaling table, 22 Nov):** faster movement, faster rigging, less stress, less fatigue, quicker analysis, fewer injuries.

### Caving: consolidated rules (15 Nov, for engineering)

One place that gathers every decided rule from this section; the detailed blocks above stay as the record.

**Structure and generation**

- Cave classes and shares as proposed (blind hole 30%, short 25%, stream 12%, swallet 12%, multi-level 8%, through 6%, maze 4%, lava/fissure 3%). The rig stays at the cave entrance: this is the standard rule (decided 15 Nov, replacing the earlier proposal of rig access in about 1 cave in 15); the player manages the bags.
- Caves hold every real element (element table above), each with mobility, comfort, flood behaviour and structure effects.
- Several outdoor entrances can open into one cave; surveyed parts that meet join, and through trips open.
- Water coherence as above. Generation and checks happen at first discovery and are kept.

**Seeing, moving, analysing**

- The view is zoomed around the caver and limited by the light's range, following the passages. Seen once, a place stays on the map.
- The player taps a point on the top view or the side view; the caver moves slowly to it along the floor. At a hole, a climb, a swim, a meander or anything that needs rigging, the move stops and offers a choice.
- Analysis can be done at any moment and covers the light's range. It brings floor contours (1 m, bold every 5 m), bumpier and more detailed walls, hidden leads, true lengths and flood marks.
- The top view uses survey symbols and organic walls. The side view is a projected elevation from the less compact of south and east, same direction as the top view, passages back to front, connected passages merged at their joins, hidden outlines dashed.

**Ropes**

- Ropes are used for holes at any angle, high passages, passages across or in the middle of a hole, and slippery slopes. Meanders take no rope.
- Length needed is the distance, rounded. Lengths 10, 15, 20, 25, 30, 40, 50, 60, 80, 100 m. A rope is cut only at a camp, so the player carries a set and often gets it wrong.
- Three rope types: climbing (dynamic), speleo/canyon (static, takes no water), rigid (crafted or salvaged).
- Each anchor spot needs a spit or a sling, at random. A hole needs 3 anchors at its head. A horizontal rope needs 1 anchor every 2 m (ceil(L / 2) + 1). A slope of 45° or more is a hole. A junction between two ropes takes 2 anchors. Big holes can need several ropes.
- Rigging follows the chosen move: a horizontal move takes the horizontal rule, a vertical move the hole rule. A passage in the middle of a hole takes 1 anchor on the hole rope, then the horizontal rule.
- A hole is rigged as one action of 30–60 s real. A horizontal rope is rigged step by step, driven by the player (decided 15 Nov): the anchors are not known in advance. The player starts by placing the first anchor, advances 2 m, then is offered either to set a new anchor (whether this spot takes a spit or a sling is known only now) or to go back to the last anchor. Timing as proposed: 1.5 s per game minute, 3–12 s per anchor; spit about 15 game min, sling about 3.
- Spits work as on climbing ways: left in (the spot stays equipped) or taken out.
- Every rope serves to climb back. Anchors are collected by standing on them, last in, first out (a chain of dependent objects): on a long hole, every anchor met while going up comes out, but the head cannot come out while anchors remain below it (junctions, or a passage line hanging on the rope); a horizontal anchor cannot come out while the ones placed after it remain. Groups come out together; a rope returns when freed.
- A hole can only be rigged from its top; seen from below it is out of reach.

**Upward passages and meanders**

- No climbing gear underground. In a meander, going up uses the relief. In a room, a low upward passage (about 4 m or less) is one risk action; a higher one is unreachable from below, or reached from above (another passage or entrance) where it becomes a hole.
- A meander opens the meander minigame: a true maze on the vertical plane. Ledges are floors and ceilings, walls are walls; going up or down needs an opening in a ledge. Entry and exits sit where the passages meet the meander, with the same height and size; an opening spanning several ledges is one open space. Side ways are drawn dotted on the far wall and taken by stopping on them. Water at the bottom if the meander has water; the maze can flood; cells under water close. Once crossed, the meander is known.

**Water**

- No swimming under water without gear. Pools and lakes are swum at the surface; a sump needs diving gear.
- Floods rise from the stream or back up from sumps and the base river; constrictions sump first; dry rooms and sand banks above the flood line are rest spots.

**Gear, comfort, rest**

- Bags are kept simple: one or two standard bags move with no back and forth; more means ferrying (2n − 1). A big speleo bag holds twice as much but cannot pass a crawl, a laminator or a squeeze; it is left there as a depot and picked up later. The waterproof drum rides inside a bag and never counts as a bag.
- Wet gear: a bag is soaked only when it goes under water. Outside the drum, spare clothes become useless until dried at a camp, lighters fail, and unsealed food spoils within a day. Survey notes are not affected. Clothing is a simple slot system, decided in GS6 (feet, body, hands, head, body gear, head gear), with wetness per slot.
- Comfort: Wet, Cold (wet × draught × time standing still), Stress, Exertion. Rest points, underground camps (sleep, dry, study, cut ropes, depots), multi-trip plans.
- Analysis also covers: pitch depth by stone drop (±25% at low skill, ±5% high), reading the anchors, the draught and the flood signs, and study at camp.
- Skill scaling as in the table below (proposed, subject to change).

**Still open:** diving gear and depots kept between trips: decided 27 Nov, DV1-DV6 and CD1-CD5 below (rigid rope: RR1–RR7, 26 Nov) (clothing slots: GS6; skill curves: CV2; bag capacity: 12 and 24 points, decided 15 Nov; the rest is in the to-do list, Items).

**Diving and cave depots (proposal 27 Nov, to review).** Builds on S9 (sumps: chains, notation, dry bypass; diving minor), CV 70 (long sumps over 20 m or 5 m deep with Caving 70; short sumps with the gear only), the diving gear GM-050, the drum and bag rules (cave bags, wet gear), cold water (wetsuit WE-016), VC4 (caches), the flood rules and refuges (CV 60), and lore places. Prefixes DV and CD.

- **DV1 The kit.** GM-050 diving set: mask, fins, a small cylinder with its regulator, a line reel and weights; 12 kg, 6 bag points, worn with the wetsuit. Rare: balloon drop only at a high price, or found at boat wrecks and lake camps of the lost teams.
- **DV2 Air.** One cylinder = about 40 game minutes of air at rest; effort and Stress use it faster. Refilled at the rig at camp (2 game hours, rig power). The dive preview shows the rule of thirds: a third in, a third out, a third kept.
- **DV3 A dive.** Kitting up (10 game minutes), then the sump leg as one blocking action per stretch: about 10 m a game minute, slower in narrow or silty water. The first passage lays a line from the reel; the line stays (like a rope left rigged) and later dives follow it faster and safer. Surfacing in the air bell or the passage beyond opens the rest of the cave.
- **DV4 Risks.** Silt-out (visibility drops to nothing: follow the line, a short reflex check if there is none), line snag (QTE), cold-water clock (halved with the wetsuit), Stress rising with depth and darkness; a check that goes wrong costs air, not life at once: turning back early is always offered.
- **DV5 Skill and limits.** No new skill: Caving decides what can be dived (CV 70), Water decides the speed and the cold. Diving happens only in cave sumps and resurgence pools; open lakes and the sea are never dived.
- **DV6 Carrying through a sump.** Gear crosses in the drum or in sealed bags, one bag per trip (ferrying 2n-1 applies), so big pushes beyond a sump take several dives.
- **CD1 A depot.** Any spot underground where the player leaves items (bags, food, ropes and anchors left rigged) is stored as a change of the world, like a cache, and stays when the player leaves the cave. It shows on the cave survey with its contents.
- **CD2 Time underground.** Above the flood line nothing happens to a depot except sealed rules: unsealed food spoils as decided, batteries keep their charge. Below the flood line a flood can carry items downstream (they end up at the next low point of the leg, or are lost in a sump); the refuge marks (CV 60) show safe spots. Ropes left rigged lose wear points slowly (a little per game month) and break only at 0, as decided for ropes.
- **CD3 Animals.** Only the cave entrance zone follows the surface raid rules (VC4); deeper depots are left alone.
- **CD4 Multiplayer.** A depot belongs to the one who left it for 1 real week (like a drop lock, BD10), then anyone who finds it can use it. Decided (user, 27 Nov): the 1-week owner lock is kept.
- **CD5 After death.** Depots stay in the world as found items for whoever comes next, the player's next character included.

**Added after the fourth cave render (15 Nov).**

- **The maze follows the light:** inside a meander only the cells the light reaches along the open space are seen (ledges and walls stop it; water does not). Unseen parts, exits included, are not drawn or tappable, and the way on's height is not given until it is seen. Seen cells stay known. This keeps exploration without spoilers.
- **Unrigging is last in, first out** (rule above). A hole whose junction was taken down is rigged only down to that point; going lower needs rigging again.
- **Bags and the rig** (rule above). *(Numbers accepted 15 Nov:)* a standard bag holds 12 points, a big bag 24; 10 m of rope = 1 point, 12 spits = 1, 12 slings = 1, the personal kit (light, food, stove, drum) = 3. A bag can be left only if the rest still fits in the others.

**Skill scaling (accepted 15 Nov for now, subject to change).** Skill s from 0 to 100.

| Effect | Formula | s = 0 | 30 | 60 | 90 | 100 |
| --- | --- | --- | --- | --- | --- | --- |
| Movement speed | × (0.85 + 0.3 s) | 0.85 | 0.94 | 1.03 | 1.12 | 1.15 |
| Rigging and analysis time | × (1.25 − 0.5 s) | 1.25 | 1.10 | 0.95 | 0.80 | 0.75 |
| Stress | levels removed | 0 | 0 | 1 | 2 | 2 |
| Fatigue cost | × (1.2 − 0.4 s) | 1.20 | 1.08 | 0.96 | 0.84 | 0.80 |
| Injury chance | × (1.5 − s) | 1.50 | 1.20 | 0.90 | 0.60 | 0.50 |
| Stone drop error | 25% − 20% s | ±25% | ±19% | ±13% | ±7% | ±5% |
| Short climb slip | 22% (1 − s) + 2% | 24% | 17% | 11% | 4% | 2% |

Stress loses one level at skill 50 and two at 90. Fatigue and injury chance are not modelled in the render yet.

### Cave climate and the cave entrance zone (15 Nov)

**Cave air (decided).** The cave temperature is the average temperature of the biome, influenced by day and night temperatures: even where the biome averages 18 °C, the cave is colder. *(Decided 15 Nov:)* T cave = T mean − k × (T mean − T night mean), where k is the cold-trap factor of the entrance: 0.35 for a hole in the ground (cold air sinks in and stays), 0.2 for a crack, 0.1 for a side or river entrance. (Proposals in this subsection accepted 15 Nov.) Constant all year, no weather inside.

**Cave water (decided).** Its temperature depends on where it comes from. Water entering by the entrance has the outside water's temperature. The deeper the cave, the colder the water, down to a minimum of 3 °C. *(Decided 15 Nov:)* water from the entrance drifts toward the cave temperature over about 200 m of passage; water fed from inside (inlets, seepage) starts at the cave temperature; below that, it cools by 1 °C every 50 m of depth, never under 3 °C. Cold water feeds the Cold comfort and the risk of a swim or a soaking.

**A cave always starts outside (decided).**

- Entering a cave opens first the cave's surroundings: the same as a camp detail map, at the same scale, with the cave entrance in it (trees, grass and herbs, a river or stream when there is one, rocks drawn with the topography, the rocky entrance). Always a top view. The surroundings, like the cave type, vary with the terrain and the biome.
- The entrance's look depends on the type of cave: a side entrance (a porch in a slope or cliff), a hole in the ground (a shaft, often in a doline), a crack (a fissure), a river cave (a resurgence where the stream comes out, or a swallet where it sinks), and so on.
- The player walks to the cave entrance, then the caving play defined above begins.

**The entrance zone is a camp (decided).**

- When the rig is with the player, each cave entrance zone automatically becomes a camp. The camp gear is set automatically at the entrance, or picked by the player, as in the camp system.
- The player goes to the rig, then chooses the gear to carry into the cave (the bags).
- Every camp item can be set or left packed. A player can choose not to pitch the tent, so as to take it into the cave, use another tent, and so on.
- The rig stays at the entrance (standard rule). If the player comes out by another exit, it is without the rig: the rig stays at the camp of the first entrance. The player must come back to that camp to pick up the rig, the same way as packing up a camp.

*(Links, accepted 15 Nov:)* each entrance of a cave has its own entrance zone; an exit without the rig puts the player outside in that exit's zone with only what was carried. The entrance zone is also where the flood warning signs show first (rising stream, muddy water).

### Cave model: calibration from real surveys (15 Nov; decided 16 Nov: see the decisions after the list)

Source: Scialet 46 (CDS38 bulletin). Then the Gouffre Berger 2022 synthesis survey and Scialet 30, 33, 35, 37 and 38, attached by the user (surveys read as images, rigging sheets, temperature and draught readings, dye tracings); the proposals that come from them follow this list. Proposed adjustments for the cave generator, to validate:

- **Alpine "staircase" profile.** Deep limestone caves alternate a narrow meander with a shaft series, again and again. Steps (ressauts) of 4–14 m are the commonest drop; shafts are mostly 20–70 m and 6–10 m wide; 100 m shafts are rare and 200 m ones exceptional. Short horizontal links between the shafts.
- **Meanders.** 0.5–2 m wide, about 2 m high (often much higher), 50–100 m long between pitches, with steps of 8–14 m inside them.
- **Rooms.** From 6 × 10 m to 30 × 20 m, ceilings 10–30 m, often floored with collapse boulders; boulder chokes (trémies) can be unstable and blow a strong draught.
- **Slopes.** Inclines of 30–50° over 10–25 m between levels (50°+ already counts as a hole).
- **Draught.** 50 l/s to about 1 m³/s, rarely several m³/s. It reverses with the season (blows out in summer, in in winter). A draught is the main clue that the cave goes on: analysis should report it.
- **Water.** Streams of 1–5 l/s in the middle of a system, main rivers around 100 l/s, springs 30–400 l/s at 6.5–13 °C. Sump water 7–9 °C. Sumps 10–570 m long and 5–60 m deep.
- **Floods.** Calibration: the water can rise 7–8 m per hour and over 30 m in 5 hours; a passage can flood 50 m above its dry level.
- **Mud.** Soft (thixotropic) clay is a real hazard: slow, slippery, fatiguing.
- **Cold traps.** A shaft entrance at altitude can hold ice: about −1.5 °C at −60 m in a cave at 1530 m. Proposal: a hole entrance in a cold biome may trap cold air and be colder than the climate rule gives, with ice deposits near the entrance.
- **Geology.** Passages follow faults and the strike of the beds; the dip sets the general direction of the cave.
- **Rope.** A shaft cave needs about its depth in rope (a 126 m cave with P24 and P15 used about 120 m).
- **Trips.** Deep trips last 7–20 hours; deep caves have a bivouac around −500 m.

**Decided on the calibration (16 Nov).** The numbers above are reference only.

- Shaft, step, meander and room sizes: pseudo-random from geology and hydrology.
- Water entering: from the nearest outside stream; with none nearby, only water from inside the cave. Temperatures as already decided.
- Flood speed follows the speed of the flood outside.
- Rope: the generator only makes the holes; how much rope to bring is the player's call. A depth can be out of reach if that is physically coherent.
- Trip length and bivouac depth: the player's choices. Any part of the cave that is not narrow can host a bivouac, but not every spot is safe: the player judges it by analysis and real-life knowledge.

### Proposals from the real surveys (15 Nov, decisions in each item)

Each item carries the user's decision. Rejected: S10 dye tracing, and C4 (canyon pieces shared with caves, canyons linked to cave exits). Sources: Gouffre Berger 2022 synthesis, Scialet 30, 33, 35, 37, 38 and 46. Canyon proposals rest on the canyon passages in these caves and on usual canyoning practice: the bulletins hold almost no canyon reports.

**S1 · Five cave archetypes.** The generator picks one per cave (with mixes). Decided: every length and every level of complexity must be possible, from a short cave to a deep system; diversity is the key. The archetypes come from terrain and geology: Revised 16 Nov: no class is picked; these shapes come out of the geology and hydrology, they are not categories.

- **Shaft cave**: pitches stacked one under the other, little horizontal spread (Torca de la Xana: 570 m deep inside about 150 m of plan).
- **Staircase river cave**: meander, pitch series, again and again, then a long river gallery with cascades and pools (Berger: −1122 m over about 4 km).
- **Resurgence cave**: mostly horizontal, entered from the bottom, a river and a chain of sumps (Bournillon, Méaudret, Grotte des Planches).
- **Cliff cave**: a shaft on the plateau plus windows opening in the cliff face below (Scialet d'Isa, Œil du Lapin); it ties caves to climbing ways.
- **Maze level**: a fossil level of crossing galleries above or beside the active river (Candy, Planches).

**S2 · Multi-entrance systems and through-trips.** One network can have many entrances (the Berger system has about ten, joined to the Fromagère and the D35). A **through-trip** goes in by one entrance and out by another, abseiling on a **pull-down rope** (doubled rope through a ring, pulled down from below): the rope comes back with you but needs twice the pitch length, and the way back up is cut. Fits the decided rule that the rig stays at the first entrance. Decided: multiple entrances were already in the doc. Pulling the rope down is allowed only once a second exit is known (found and connected); until then it is refused, since cutting the way back serves nothing.

**S3 · Rigging closer to real rigging sheets.** Real sheets read like "P71: 81 m of rope; head 2 spits, rebelay at 15 m, 10 m, 15 m, 10 m". Proposal: a hole keeps its **head** (2–3 anchors), then gets a **rebelay** (1 anchor) every 10–20 m, and sometimes a **deviation** (1 anchor off to the side to keep the rope off the rock). Rope needed = about 1.1–1.3 × the drop plus the head traverse (P50 → 56 m, P60 → 70 m, P71 → 81 m). Anchors can be a spit, a sling, or a **natural anchor** (block, pillar, rock thread: a sling, no spit). A pitch where the rope rubs (no deviation placed) wears the rope. Decided. This extends the earlier hole rule (3 anchors): the 3 anchors are the head; a longer drop adds its rebelays and deviations.

**S4 · Question: climbing up underground.** Many leads in the surveys are found by climbing up (climbs marked E 10, E 20, E 30; the Berger's "upper levels"). We decided no climbing gear underground. Keep that, or allow a slow **aid climb** on a lead seen by analysis: spits, time and risk, opening upper levels? Decided: still no climbing gear underground. The free climb decided earlier (4 m, a risk action) is raised to 6 m: up to 4 m an ordinary risk action, 4–6 m a harder one (more effort, a fall risk set by skill). Higher leads stay out of reach or are reached by another way.

**S5 · Draught.** Measured: an entrance blowing 2–4 m/s at 5 °C while the outside was 23 °C; another drawing in at 0.8 m/s at 18 °C. The draught reverses with the season and is strongest in squeezes and boulder chokes. Proposal: analysis reports the draught (direction, strength); a choke or squeeze with draught means the cave goes on; the draught adds wind chill in narrow places. Decided, as long as it is clear for the player: a plain cue (the lamp's flame or a breath of mist leaning, a cold breath, a strength word), not numbers.

**S6 · Entrance zone temperature.** Measured in one cave in summer: entrance gallery 10.4 °C, further in 9.5 °C, then 7 °C, lake water 5.9 °C. Proposal: over the first 50–150 m the air blends from the outside temperature to the cave temperature. Shaft entrances at altitude can be **cold traps** (ice at −60 m at 1530 m), and a **snow shaft** can hold snow all year. Decided.

**S7 · New cave elements** (beyond the current table; decided):

- **Boulder choke** (trémie): a heap of blocks; a way through may exist between them; can be unstable.
- **Slide** (toboggan): easy down, hard or impossible back up without a rope.
- **Window** (lucarne): an opening in a shaft wall onto a parallel shaft or passage.
- **Ledge traverse** (vire): a ledge along a shaft or above a deep canyon passage, often with a handline.
- **Low airspace** (voûte mouillante): water close to the roof; in a flood it closes into a sump.
- **Rimstone pools** (gours) and **potholes** (marmites) in the river bed.
- **Wet pitch**: a pitch under a waterfall; rig away from the water at more anchor cost.
- **Moonmilk**: soft white wall and floor coating, very slippery.

**S8 · Digging.** Many leads in the bulletins are opened by digging (38 sessions to open one entrance; 24 m³ cleared from one shaft). Proposal: a slow **dig** action on a choke or squeeze that has a draught, taking several game days and food, opening a new passage. A long project the player can return to. Engine cost (answer to the user's question): light. The passage behind the choke is generated with the rest of the cave at first discovery and stays hidden; digging only adds time to a counter on that choke and opens the passage when the counter is full. Nothing is generated or simulated while digging. Decided: yes, but rare.

**S9 · Sumps.** Survey notation "S1 (370 m; −16 m)": length and lowest depth. Sumps come in chains (S1 to S5) with dry passages between, sometimes with a camp after S1. A sump can have a dry **bypass** (the Berger's "Sup Siphon"), found by analysis or by climbing. Without diving gear a sump stops the player (decided). Decided: diversity is the key (lengths, depths, chains, bypasses); diving stays minor for now.

**S11 · Long trips and underground camps.** Trips lasted 7–20 hours; the Berger has camps at −500 m and −860 m and a bivouac at −1000 m. Proposal: a camp spot is scored (dry, flat, out of the draught, above the flood line); a good one gives better rest. Decided, as far as it fits skill, analysis and fun: analysis shows the score, skill reads it better, and the effect stays easy to read.

**S12 · Hazards from the reports.** Falling stones in a shaft when someone moves above (wait in a sheltered spot); an unstable block in a choke (a 200 kg block fell beside a caver); soft clay. Each is placed by the generator where it makes sense (shafts under a choke or scree, clay in low parts that flood). Decided, with the user's list of risks: the stress and effort gauges, climbing, flooding, falls on horizontal lines (belayed, so a short fall: a knock and stress, little injury), and soft-clay galleries (slower, more effort, slipping, gear clogged and heavier).

**S13 · Survey labels.** The render can use the real notation: depths at key points (−236, −500), P 44 for a pitch, R 7 for a step, E 20 for a climb, C 10 for a cascade, S1 (length; depth) for a sump, a dashed line for an unexplored river course, numbered entrances. Decided, in English notation (not a French game): P 44 = pitch of 44 m, St 7 = step of 7 m, Cl 20 = climb of 20 m, Wf 10 = waterfall of 10 m, S1 (370 m; −16 m) = sump 1 with its length and depth, depths written −236 m, a dashed line for an unexplored river course, entrances numbered.

**C1 · Canyon elements.** Abseil (on a pull-down rope from a chain or a natural anchor), jump into a pool (check the depth first), natural slide, downclimb, swim, walk. Dangers: potholes that hold a swimmer, undercuts and siphons, the rope rubbing, cold water. Decided: the abseil is the general single-rope mechanic already documented.

**C2 · Commitment.** After the first pull-down abseil there is no way back up: only the end or an escape gully. Before going in the player reads the catchment and the weather, and carries rope for twice the longest drop. Decided. Some canyons need no rope at all and can be walked back up: diversity is the key.

**C3 · Canyon water and clothes.** Speleo/canyon rope takes no water (decided). Cold water limits time in the water, tied to the clothing slots (a wetsuit as body gear, item WE-016, CN5). The water temperature follows the cave rule: that of its source. Decided. In a canyon the rig follows the player (unlike a cave), and camping is possible, as documented.

### Canyons

- Any river or stream whose banks are cliffs can be a canyon, even a narrow couloir; a gorge is a larger structure (PL5, user, 17 Dec).
- Form where steep streams cut into hard rock: sandstone slots, limestone gorges, granite canyons. Types: wet (permanent flow), water-filled (pools, potholes, seasonal), dry slots (storm floods only).
- Features: drops (rappel), jumps (check pool depth), slides, swims, potholes, log jams, deadly siphons, rare escape routes found by survey.
- **Commitment**: after pulling the rope down there's often no way back; the interface shows commitment and known exits.
- Ropes need at least twice the drop to be pulled down; anchors natural or built; ropes can jam.
- Cold water (wetsuits are rare gear). Water level follows season, snowmelt and rain upstream, including rain fallen while offline.
- The profile along the stream is the main view; from the rim you see in but not the floor.
- A spring can come out in a canyon's wall and a river can sink at its foot, but no canyon leads into a cave (PL5, user, 17 Dec; replaces the earlier links to cave entrances and tunnels).

### Floods

- Water level comes from hydrology: rain over the upstream catchment raises it after a delay set by catchment size.
- Flash floods are deadly where the passage or canyon floods.
- Anticipation: weather reading (Weather), catchment reading (Canyoning, Caving), and high-water marks revealed by survey.
- **Safe spots**: canyon ledges above the high-water mark, cave rooms that don't flood (from geometry). Survivors wait until water drops, hours to days, spending food, water, light and Mind; this pairs with forced offline rest.

**Canyoning full play, decided 23 Nov.** Builds on C1–C3, the Canyoning skill (CY0–CY4), the canyon detail map (floor and rim, exits, refuges), the flood rules, the cold-water and wetness rules (GS7), the bag rule, and the rig following round (HO5). Every term below is given with what it does in the game.

- **CN1 Where it plays.** A canyon is a big-map zone (a river-filled gorge where no bank fits under the walls). Stepping on its head opens the canyon detail map: top view in survey style plus a side strip showing drops, pools and the water line, as in caves. The view follows the sky light between the walls, so the action bar offers Analyse, not Observe (OA4). Tap to move along the floor; each obstacle stops the move and offers its choices.
- **CN2 What a canyon is made of.** Built once, from the zone: stream flow, bed slope and rock. Steep steps in the bed become drops; hollows below them pools; hard narrow beds narrows and potholes; fallen blocks chokes. The rock sets the style: sandstone gives dry or narrow slots, limestone pools and potholes, granite big slides and deep pools. Side ravines and low walls give escape gullies. Diversity first: short or long, dry or wet, one drop or twenty.
- **CN3 Obstacles and their mechanics.**
  - *Walk / hop the boulders*: normal floor move, speed from the bed, a small slip chance.
  - *Downclimb* (up to \~4 m): one action, same check as bouldering, costs Exertion; a failure drops you in the pool below or gives a knock.
  - *Jump* into a pool: saves the rope and the rigging time. The pool depth must be read first: Look gives a guess, Analyse a sure answer (clear water, a stone thrown). Up to 3 m anyone; higher needs the Canyoning step. Jumping into a shallow pool = leg injury.
  - *Slide*: a smooth chute into a pool; very fast; a knock if the chute is rough or the pool shallow; harder slides open with the skill (CY 20).
  - *Abseil* (rappel) on a pull-down rope: the rope is passed through the anchor and both strands go down, so it needs twice the drop length (C2). Pulling it from below ends the way back (CN6). Rigging time as caves; in a waterfall the abseil is wet and cold and the pull can jam (a pull check; Analyse of the line before going lowers it).
  - *Swim*: pools and flat stretches; uses the cold-water clock (CN5); in narrows the current pushes.
  - *Pothole*: a round water hole with a high lip. Getting out is an action: climb out if the lip is low, else a harder exit costing Exertion. In strong flow the water circles and holds the swimmer: a reflex check.
  - *Siphon or undercut*: water vanishing under a rock. Swimming into it in current is deadly. Look flags "the water disappears", Analyse confirms the safe line; Canyoning 80 sees it at once.
  - *Choke*: blocks to climb over or crawl under (the bag rule applies under).
- **CN4 Anchors.** The world is pristine, so there are no bolts or chains: anchors are natural (a tree, a jammed block, a rock bridge) or a spit the player places. A spit left in place marks the drop as equipped for the next time (as on climbing ways); taking it back is not possible after a pull-down, so it stays. Rare remains of lost teams can hold an old anchor (unsafe until checked).
- **CN5 Water and cold.** Each canyon has a water level from its catchment: low, normal, high, flood (closed, decided). High water deepens jumps but makes potholes hold, abseils in falls hit hard, swims pushed (open at CY 70). The water temperature follows its source (decided). Cold-water clock: each game minute in the water costs Warmth by water temperature and clothing; the wetsuit (WE-016, body slot) cuts it to about a third; sun on a dry ledge warms back. Bags: the canyon pack floats and keeps a dry part; other bags soak (GS7).
- **CN6 Commitment.** Before the first pull-down the player can walk back up. The point of no return is marked on the canyon map once passed; after it, only the end or an escape gully gets out. Escape gullies show on the floor from CY 40, before only by survey (decided).
- **CN7 Gear check at the head.** A preview card lists: rope needed (twice the longest known drop; unknown drops shown as "?"), harness, rope kit, helmet, wetsuit, canyon pack, spits. The canyon map stays unknown below the first bend until walked, so the first descent is a gamble on rope length.
- **CN8 Time, rest and the rig.** A descent takes about 1–8 game hours. Ledges above the flood line are rest spots and bivouacs; banks can hold a camp (decided). The rig drives round on the rim to the planned exit (start of the escape gully or the end) and waits there, out of reach (decided).
- **CN9 Grade (CY0 made exact).** Grade = the highest of: biggest drop (<10 m 1, 10–20 m 2, 20–35 m 3, 35–50 m 4, 50–70 m 5, >70 m 6) and water (swims only 1, potholes 3, potholes with strong flow 5), then +1 if the stretch after the point of no return is longer than 2 km, capped at 6. Shown once the head has been observed; corrected as the canyon is learned.
- **CN10 Knowledge.** From the rim a canyon shows only as a gorge. A descended canyon gets a tick, its grade and its obstacle list in the journal, and its survey on the canyon map; the big map keeps the canyon line, equipped drops and exits.

**Canyon review (user, 29 Nov, decided).** After the first canyon render. Every choice in the canyon shows what it costs and risks, as far as the character knows it (time, Exertion, cold, risk, whether the way back stays open); an unknown height or depth is shown as unknown. Whenever a spit is used, the choice says so in its own colour (amber), with the number left; a drop with no natural anchor is marked the same way on the map. On any drop, Jump anyway is always offered, so a character with no rope is never simply stuck: its chance of death, from the height and the pool, is given in words (EC3), and death follows DN1-DN5. Camping in the canyon: on a ledge above the flood line, or on a dry bank (not at high water) (CN8). The rig follows on the rim but is not shown on the canyon map (changes CN8, where it waited at the exit, and fits C3): wherever it can reach the canyon it lowers rope and spits on its line and takes back what is handed up; reach value from the render, to tune: a wall of 60 m or less on one side. At the head, a height indicator compares the canyon's height loss (from the map), the summed known drops, the rope the longest known drop needs, the rope carried and the rope in the rig (CN7). Choke: climbing over is dry but a loose block can knock; crawling under is a little faster, soaks and chills, and is closed at high water.

**Escaper (user, 29 Nov, decided).** A textile release device (item GM-073, 90 g, after the real BEAL Escaper), a permanent tool: indestructible and always at start (user, 29 Nov). An abseil is either doubled and pulled down, or single on the Escaper; there is no single-strand abseil that leaves the rope behind (user, 29 Nov). In every rope rappel (canyon drops, ridge escapes and gendarmes, climbing-way descents) it lets the character abseil on one strand of the rope and pull the whole rope down afterwards, so a rope as long as the drop is enough instead of twice the drop. It needs an anchor like any abseil (natural, or a spit, which stays). High risk: it can release before the bottom, which is a fall from part of the height (injury or death by the same landing rule as a jump); the risk is shown in words before use. Values in the render, to tune: 7% a use, x1.5 in a waterfall, x0.6 at Canyoning 100.

### Alpine zones

- Triggered near a difficult summit or a difficult glacier zone. Top view only, with finer local cells (about 2 m on glaciers, 1 m on summits). They are zoomed views of the same mountain, refined locally.
- The map shows zones (névé basin, crevassed ice, icefall, ice face, moraine, rock rib, rock wall, ridge and steps, easy ground), each with its risk and what it demands. The player chooses which zones to cross and which to engage.
- **Cell by cell**: you only know what you have seen; a drawn line is a plan, not a promise. Real difficulty shows up close, and turning back is decided on the ground. Commitment points are marked before you cross them.
- **Always visible** in sight: snow bridges, open crevasses, seracs, cornices, ridges, rock steps. **Revealed by skill** (Mountaineering, Analyse): bridge strength, hidden crevasses, cornice overhang, loose rock, descent anchors.

### Ridges (early notes; the landmark design is in Ridges, 17 Nov)

A ridge is a chain of distinct features stored in the world, not a smooth slope.

| Feature | Stored | Ways through |
| --- | --- | --- |
| Easy crest | width, exposure | walk, scramble |
| Knife-edge | width, which side drops | straddle, traverse below the crest |
| Gendarme (tower) | height, rock quality, both flanks | over the top, bypass left or right (often loose), rappel the far side |
| Notch (brèche) | depth, both walls | downclimb, rappel, climb out the far side |
| Step / cliff band | height, grade | climb, rope solo, gully around it |
| Crack | width, length, grade | jamming, chimneying, rope solo |
| Slab | angle, friction | delicate climbing, much harder wet or iced |
| Cornice | overhang, side | stay well back on the other side |
| Loose band | rockfall risk | move fast and early |

- **Geology shapes ridges**: granite gives clean cracks, big gendarmes and solid slabs; gneiss and schist give blocky steps and loose bands; limestone gives cliff bands, slabs and sharp notches. Fracture spacing sets how often towers and notches appear.
- **Landmarks vs on-the-spot finds**: big features (towers over \~10 m, deep notches, major steps) are visible from afar and go on the map once seen, and can be named. Small features (short steps, cracks, loose bands, thin knife-edges) appear on no map until seen up close or studied.
- **Display**: known features are drawn on the crest (▲ tower, V notch, ⊥ step, wavy crack, double line knife-edge, scallop cornice). A ridge profile, unrolled along your line, docks under the summit map like the cave profile: the studied stretch shows every feature, the rest only what was seen from afar.

### Solo rules

- Everything is **free solo**: no partner, no belay from anyone, no crevasse rescue by another person.
- The rope stays useful alone: rappels, fixed lines to protect a passage or a retreat, hauling, self-belayed rope solo on hard pitches (slow: climb, rappel, re-climb to clean).
- **A rope can always be pulled down after a rappel**, anywhere. Doing it above unknown terrain is close to suicidal: the way back is gone. Leaving it fixed keeps a retreat line but costs the rope.
- A crevasse fall alone depends on self-rescue (skill, gear, luck) and is often fatal.

### Plan and profile views

- Profile docked under the plan, same frame; opens when vertical features are in view, can be pinned.
- Shared cursor with an orange guide line; player cross and selection shown in both.
- Depth tint and level labels on the plan; your level solid, others dashed.
- Default **unrolled** profile along the passage or route; optional **projected** profile with the plan's horizontal scale.
- Vertical moves play out in the profile; fog and knowledge apply to both.
- On the surface, the profile shows the elevation of a previewed move.
- Continuous zoom from surface to site, surface shown as an inset.

## Detail maps with several levels (decided)

Caves and canyons use the same conventions as real surveys.

**Data.** The cave or canyon is stored as a 3D network: passage centrelines with floor height, roof or wall height, and width. Each level gets its own grid built from that network. Shafts, ramps and canyon exits link the grids. Water is worked out across linked levels, so a flooded lower gallery can back up a ramp or shaft into the level above.

**Plan view.**

| Element | Drawing |
| --- | --- |
| Level the player is on | solid walls in that level's ink, full colour, contours and boulders |
| Levels below | dotted walls, faded cool fill, water at low opacity |
| Levels above | dashed walls, translucent fill, drawn over the active level |
| Roofed section (tunnel under a natural bridge) | dashed walls under rock hatching |
| Shaft | circle with a hatched rim and its depth (P21) |
| Ramp | chevrons |
| Canyon rim | cliff line with ticks pointing into the gorge |
| Trail on the rim | dashed brown line |
| Rappel | black triangle and its height (R12) |

When the player moves to another level, the active level switches with them.

**Side views.**

- **Extended elevation** (main view): unrolls the player's route, so passages never overlap. Level changes show as a shaft drop.
- **Projected elevation** (overview): the whole cave seen from one direction. A passage behind a nearer one is dashed and faded; passages are drawn back to front.
- **Canyons:** sky above, rock under the floor, the rim as a dashed line, and natural bridges as rock blocks over the tunnel.

**Canyons.** A canyon is a detail map with two levels: the floor and the rim with its trails. The rim trail can cross the canyon over a natural bridge. Exits (start, escape gullies, end) link the floor to the rim. Refuges are ledges and shelves above the flood line. Flash floods follow the agreed rule: no entrance at all until the water is back to normal.

**Climbing zones (superseded).** Climbing is now handled by climbing ways (14–15 Nov), Ridge mode (17 Nov) and the glacier mini-game (20 Nov). These first ideas on events near climbing zones still apply to those sites:

- No big-map mountain event (avalanche, landslide, debris flow, rockfall) is placed within a buffer around a climbing zone. This keeps the zone and the big map from contradicting each other.
- Inside the zone, events can happen and are reminded on the big map: a triggered avalanche (the common case), and rarely a serac fall, a cornice collapse or rockfall.
- Big-map weather sets the conditions in the zone: snow load, and freeze–thaw cycles that raise the rockfall risk.

**Open points.**

- Wave speeds and time limits: tune in play tests.
- What the player inside a zone perceives, per zone type (sound, water colour, draught).

## Ridges (17 Nov)

**The user's spec (decided).**

- New landmark structure: the **ridge** (arête). It replaces the ridges the terrain generator makes today (two cliffs with a strip of ground between them, or two cliffs back to back).
- A ridge is a natural-shaped line (a curve, or a chain of natural-looking segments) from point A to point B. On each side of that line is a rock face or a cliff. The line plus its two faces is the ridge structure.
- Ridges can be in any biome, terrain and height, not only high mountains. They bring diversity, carry summits, and make mountaineering a way to travel there.
- A and B are the entrances and exits. Neither of them may be in water.
- The faces are possible ways in by climbing routes: one or more per ridge, on one side, the other or both. Climbing a face route lands on an intermediate point between A and B.
- Entering by A or B starts the mountaineering mini-game in Ridge mode: a detailed map of the ridge. The line A–B is cut into many small steps of varying difficulty and stakes, using tools, choices, effort, fatigue and various constraints, all subject to events.
- The player travels the steps, rigs them with rope, places anchors and may choose between paths (a ridge can have several paths), manages fatigue and reads the weather.
- A summit can sit on the ridge, reachable from A, from B and by a face climb. It need not be in the middle of A–B; it can be offset.

**Proposals R1–R11, all accepted (user, 17 Nov).**

- **R1 Size and shape.** Length from about 150 m (a forest limestone crest) to 3–4 km (a high-mountain traverse). Each face has its own height along the line (5 to 400 m), so the two sides are rarely equal. The crest line rises and falls with 0 to 2 summits and several notches.
- **R2 Ridge kinds by terrain**, from the local geology: granite ridge (high mountain), limestone crest (forest, valley), sandstone fin (dry lands), volcanic dyke (lava terrain), coastal ridge ending at sea cliffs (A and B still on land), snow and ice arête (cold heights). The kind sets the rock, the holds, loose rock and the natural anchors.
- **R3 Steps in Ridge mode**, each a node with a grade, exposure, time, effort and the protection it allows: easy crest walk, scramble, knife-edge, slab, gendarme (go over it, round it on a face, or rappel off it), notch (rappel in, climb out), loose band, snow crest or cornice in the cold. Paths can split and join again.
- **R4 Rope and anchors** follow the rules already set: the player decides where to rope up and how long a pitch is; longer unroped or unprotected sections mean a higher fall risk. Natural anchors (horns, blocks, trees) cost nothing; placed anchors come from the gear. Rope can be pulled back after a rappel only if the way on is known to go through (same idea as caves).
- **R5 Ways in and out.** Ways in: A, B, and the top of each face route (Climbing-way mini-game, then Ridge mode from that intermediate point). Ways out: A, B, the face routes (down-climb or rappel), and marked escape points where a face is short enough to rappel. Each escape point is a node in Ridge mode.
- **R6 Weather on the ridge.** Wind always counts as Exposed. Lightning risk under storms, so the forecast and the escape points matter. Rain or ice raise the grade of rock steps. A bivouac is possible on wide nodes, never safe in a storm.
- **R7 Rig.** Decided (user, 17 Nov): the rig comes along with the player during the ridge (it follows round, like a far-away belayer) but cannot be reached until the player leaves the ridge. On exit (A, B, a face route or an escape point) it is there.
- **R8 Summits.** A summit is a landmark: its height is shown on the map, it is seen from far, and standing on it reveals a wide area of the map (a reward). Summits get their own collection (Summits > biome > 1/n).
- **R9 On the map** (revised by the user, 22 Dec). A ridge is drawn as a natural shape: its rock, contours and shade, with no line or hachures over it. Its path shows only while the pointer is on the ridge: a thin crest line with its ends A and B, shown once seen. Summit triangle with height. On the live map (user, 22 Dec, for later): once discovered, each entry point of a ridge (the ways in of R5: A, B and the tops of its face routes) is marked with a 45° cross (×), and the ridge's name is written along it. The marks and the name stay on the map, without hover. The name is the player's, or "Unnamed Ridge" until the player renames it (PN0). After Ridge mode: the paths walked and the escape points, shown the same way (Proposed). Face routes are dotted once found by Observe at the foot of the face. New legend entries. Built for the sandbox's 20 m map and paper map (`client/src/ridges.ts`); what depends on the player (seen, walked) comes with M3.
- **R10 Generation.** Ridges are placed after relief and hydrology, so no stream crosses one. Their faces count as cliff terrain for the Climbing-way cells. The old cliff-pair ridges are removed from the generator. The Atlas is changed only when asked.
- **R11 Discovery.** A ridge is seen from far as a landmark. Its steps stay unknown until walked or watched through binoculars (step type and grade only, not the details). Its face routes are found by observing from the foot of the face.

**Ridge mode played step by step, decided 23 Nov.** Builds on R1–R9, the climbing-way mini-game, the Grip meter, the skill gates (rock steps by Climbing, snow and ice steps by Mountaineering, MT0) and the rig following like a far-away belayer (R7).

- **RM1 The view.** The ridge is a chain of nodes from A to B, with branches that split and join (R3). The top shows the crest from above, the bottom its unrolled profile (decided display); known steps show their features, unknown ones only what was seen from afar. Analyse from a node reveals the next stretch exactly (decided).
- **RM2 One step at a time.** The player picks the next node. Before committing, the step shows: its kind (crest walk, scramble, knife-edge, slab, gendarme, notch, loose band, snow crest, cornice), its grade, its exposure (1 to 3), the time, the effort (Exertion) and the risk.
- **RM3 How to pass it.** Each step offers its ways: *unroped* (fast, a fall is not caught), *roped* (slower, the rig belays from afar, a fall is caught and its damage set by the run-out, as on climbs), and for some kinds a third way: a gendarme can be climbed over, turned on a face (a traverse step) or rappelled off; a notch is rappelled into and climbed out of.
- **RM4 When it becomes a climb.** A step at least 2 grades under the climber's level resolves at once (as auto-climb). A step nearer the limit opens a short section of the climbing mini-game (rock by rock, Grip, rests), never more than about 30 m. Snow and ice steps use the same mini-game with the ice changes (frozen waterfall rules).
- **RM5 Exposure.** Each step adds Stress by its exposure (more with Fear of heights, less with Composure and Steady nerves). High Stress raises the risk of every step until a rest on a wide node.
- **RM6 Time and weather.** Every step costs game time; the weather moves on meanwhile (forecast shown). Rain or ice raise rock grades; a storm brings lightning risk on the crest (R6); wind always counts as Exposed. At nightfall the player bivouacs on a wide node (R6) or leaves by an escape point.
- **RM7 Ways out.** At an escape node the player can rappel down the face to its foot (rope length shown); the rig is waiting there (R7). A and B and the face routes are ways out too (R5).
- **RM8 Summits.** A summit node reveals a wide area of the map, adds to the Summits collection and to the geospot register (R8).
- **RM9 Size.** A step covers 20 to 80 m of crest: a 1 km ridge is about 15 to 40 steps and takes 3 to 8 game hours (45 minutes to 2 real hours), so a long traverse is a real day's outing.
- **RM10 Ledges (user, 23 Nov).** Some steps have a ledge just off the crest where the climber can rest (Grip, Exertion and Stress recover), as on a wide node.
- **RM11 Face routes as a way to rest (user, 23 Nov).** Once a climbing way up a face is found, it can be rappelled down and climbed back up: the climber can go down to rest under the ridge (with the rig at the foot) and come back to the same node to go on.
- **RM12 Suspended camp (user, decided 23 Nov).** With a portaledge (a new item: a hanging platform with a fly sheet), the climber can camp hanging from anchors where there is no ledge: on a face, under the crest, or on a long climb between parts. Opened by Climbing 40 together with the ledge bivouac. It needs 2 spits or natural anchors, sleeps one, gives about 70% of a ground camp's rest, is cold and exposed (wind always Exposed), and is never safe in a storm (lightning, R6). The rig stays out of reach, so only carried food, water and gear count.

**Ridge mode: time and the traverse (user, decided 29 Nov).**

- **RM13 Time of a step.** Each ridge step is a blocking action under the general rule, kept as it is: 1.5 real seconds per game minute, at least 3 s and at most 60 s (a 40 game-minute step takes 60 s). The world clock keeps its normal pace meanwhile (60 s real = 4 game minutes); fatigue, food and light are charged for the step's full game time. No other cap. The wait is filled as decided (Filling the wait, passing thoughts).
- **RM14 Traverse mini-game (the user's balance design, decided 29 Nov).** Knife-edges and loose bands get a light mini-game of their own for crossing along the crest; the other steps keep the rules above (hard steps already open the climbing mini-game, RM4). The user's design (decided 29 Nov, replaces the minesweeper grid tried the same day: without exact numbers it was too hard, and it did not feel like a ridge), a balance mini-game: the character moves along the ridge automatically while the player keeps a cursor inside a zone with keys or arrows (as in the reflex checks). Platforms stop the balancing: the player rests there and an anchor is placed automatically. If the player has kept balance for a set number of seconds and the last anchor is more than 4 m behind, an anchor is placed in the progression. A fall brings the character back to the last anchor (unless the anchor fails), and balancing starts again after a 1 s pause. The path seen from above looks like a ridge: bumpy, slightly winding, with the drop on each side (contour lines and terrain colours). An anchor can fail: the fall is then as serious as if it had held, and the anchor is removed (kept from the first design). Values from the render, accepted by the user on 29 Nov (tuned in play), revised the same day by the user: the balance bar has four bands, black, orange, green and deep green. Black for more than 0.5 s is a fall. Orange holds but is more tiring (Exertion rises fast); green is fine. Only 3 s in the deep green places an anchor, and only when the last anchor is more than 4 m behind (roped only). Weather and grade weigh more, and Mountaineering helps more: the bands narrow with grade, rain, verglas, fresh snow, wind and snow crests, and widen strongly with Mountaineering; the drift grows with grade, weather and snow and shrinks with Mountaineering; foot slips (sudden kicks) come more often on hard grades, wet rock, verglas and fresh snow; wind comes in gusts, strongest on snow crests, weaker for a skilled mountaineer; Exertion speeds the drift with the reflex-check factors (Tired x1.1, Worn x1.2, Spent x1.35, RX2); a platform rest takes Exertion down by 15 and Stress down by 8 (user, 29 Nov: platforms reduce Stress). In Ridge mode (wired 29 Nov at the user's request): a knife-edge or loose band less than 2 grades under the climber's level, passed unroped or roped, opens this traverse with the step's length and dry grade (weather is applied by the traverse itself), the weather, Mountaineering, the rope choice and the character's Exertion and Stress; the traverse charges Exertion, Stress and injuries itself, and the clock runs on in real time while it plays (RM13); steps 2 grades or more under the level still resolve at once (RT7). Target set by the user: a grade 5 snow and ice crest in wind is almost impossible for a beginner and a challenge for an experienced mountaineer (a test bot at Mountaineering 0 never finished it; at 80 it finished every run, with many falls). Other values: walking speed 0.7 to 1.4 m/s by grade; platforms every 12 to 26 m; a fall within 4 m of the anchor is a knock, within 10 m a light injury, beyond that serious, and unroped always serious; anchor failure 10%, 20% on loose bands.

**Ridge traverse mini-game: details (decided 29 Nov, superseded the same day by the balance mini-game in RM14; RT8 looks by rock and weather, RT6 fall levels and anchor failure, RT7 auto-resolve and RT9 score still apply).** Builds on RM14 (the user's grid), RM3 (unroped or roped, the rig belays from afar), RM4, RM5, RM13, the climbing face render (rock looks, weather states) and the catalog score (CT2). Prefix RT; every term with its game effect.

- **RT1 Grid size.** One cell is about 2 m of crest: a 40 m knife-edge is 20 cells long, an 80 m loose band 40. Width 3 cells (the crest and one cell down each side), 5 on a broad loose band. The character starts on the first row; the step is passed on reaching the last.
- **RT2 Moving and revealing.** A click on a cell next to the character (8 directions) moves there. Stepping on a cell reveals it: a plain cell with no Fall cell around also reveals its neighbours (as an empty square opens a field in minesweeper); a cracked cell shows 1 to 3 levels of cracks for 1, 2 or 3+ Fall cells around it. Unrevealed cells show only the rock texture.
- **RT3 How many Fall cells.** Set by the step: knife-edge about 12% of cells, mostly on the side columns; loose band about 22%, anywhere. Plus 3% per grade above F, +5% in rain, +10% with verglas (or the step is closed, as decided); fresh snow hides cracks (a cracked cell looks plain until the character stands next to it).
- **RT4 Reading the rock.** Before the first move some cells are shown already: 1, plus 1 per 20 points of Mountaineering, plus 3 if the step was analysed (RM1). No new skill step.
- **RT5 Anchors.** Anchor cells (a horn, a crack, a block) show a small mark once revealed; a click on one places an anchor (no gear spent, decided). Roped (RM3): the rope runs from the last anchor. Unroped: anchors are not used, and every Fall is at the worst level.
- **RT6 Falls.** Stepping on a Fall cell is a fall. Seriousness by cells walked since the last anchor: 0 to 2 a knock (Stress +10); 3 to 5 a light injury; 6 or more a serious injury; unroped a serious injury and a long climb back. Anchor failure: 10% (20% on a loose band); the fall is as serious as if it had held and the anchor is removed (decided). After a fall the character is back at the last anchor (or the start of the step) and the Fall cell stays marked.
- **RT7 Auto-resolve and time.** A step 2 grades or more under the climber's level resolves at once (RM4), so easy knife-edges stay quick. The grid is played at the player's pace; the step's game time and costs are charged as in RM13, plus a few game minutes per fall.
- **RT8 The look.** Cells drawn from the ridge's rock (granite, limestone, sandstone, volcanic, snow and ice crest) with the climbing face's methods (texture, mottling, lichen, streaks) and the weather state (wet darker, verglas glints, fresh snow over the cracks, wind shown by blowing grit). Cracks follow the rock's grain.
- **RT9 Score.** A traverse with no fall counts as a clean step in the catalog score (CT2 value 1); each fall counts as a Miss.

**Mountaineering full play, decided 23 Nov.** Builds on the Mountaineering steps (MT), Ridge mode (RM), the climbing-way mini-game, frozen falls (CL4) and the rig rules (R7). No new screen: mountain routes are chains of pieces the game already has.

- **MO1 Where it plays.** Walking parts stay on the big map (steep snow and couloir movement modes). Crests use Ridge mode, rock, ice and mixed steps use the climbing mini-game, glaciers use the glacier maps. Couloirs and mixed faces are "ways", found like climbing ways: Look or Observe from the foot or from the opposite slope, then marked on the map.
- **MO2 Couloirs.** Played step by step like Ridge mode. Grade from steepness (I 30–35°, II 35–40°, III 40–45°, IV 45–50°, V 50–55°) plus the snow state (powder, soft, crust, firm, ice), shown once observed. Each step: kick steps (cheap on soft snow), front-pointing (needed on firm snow and ice, costs more Exertion), or a rest on axe. The MT steps decide which grades are open. Hazards: rockfall rising with afternoon sun on the face, slides after fresh snow or warming, a cornice at the top exit (MT 70). Best climbed early, while the snow is firm.
- **MO3 Mixed ground.** Steps with rock and ice together are played in the climbing mini-game with the ice look of frozen falls: Climbing grade, ice penalties halved by Mountaineering (CL4). Conditions change: verglas after a freeze-thaw night, dry rock in late summer, more snow in spring. The grade shown is the one of the last observation.
- **MO4 Summits.** Each top has a spot height on the map. Reaching one adds a journal entry and a summit view: a wider Look radius in clear weather that reveals far terrain as roughly seen. The easiest way up is the normal route; harder ways are noted in the journal. A summit cairn follows the Hiking cairn rules; no flags or registers (pristine world).
- **MO5 Descents.** Options: the same way down (downclimbing costs, CL 10), a walk-off, a rappel (spits or natural anchors, rope kit), or a glissade on snow (fast, needs a safe run-out seen below; refused on ice or above rocks). Tired raises the slip risk on every option. Skis are parked for later.
- **MO6 Timing.** Snow is firm at night and in the morning, soft and heavier in the afternoon. When a route is planned on the map, the game suggests a start time and a turn-around time from route length, light and the forecast. It never forces it.
- **MO7 Altitude.** Above 2500 m, effort costs +10% per 500 m. Each night slept above 2500 m acclimatises one step (−5% each, up to the full penalty), and acclimatisation is lost after 5 game days lower down. Sleeping more than 500 m above the last night without acclimatisation gives a headache (small Mind penalty for the day). Resilience 80 halves the cost and doubles the speed of acclimatisation. Numbers to tune.
- **MO8 The rig.** The rig cannot follow up a route: it waits at the foot or drives round to the planned exit (as in R7). On the route only carried food, water and gear count; nights are bivouacs, ledge camps or suspended camps (RM12).

**Mountaineering mechanics, decided 23 Nov.** What each term does in the game.

- **MM1 Snow state.** Every snow cell has a state from the snowpack clock (SE4): night frost makes it firm, sun and warmth make it soft, a freeze after a thaw makes a crust, old hard snow and couloir beds turn to ice. The state sets the cost and slip chance of each step. Look shows it once seen; Analyse gives it for the next hours.
- **MM2 Kick steps.** The default step on soft snow and crust up to 40°: normal steep-snow speed, Exertion ×1 per step, small slip chance (grade vs Mountaineering). Not possible on firm snow above 40° or on ice.
- **MM3 Front-pointing.** Needed on firm snow above 40° and on ice (crampons and axe required): Exertion ×2 per step and it spends Grip, the climbing meter, because the calves tire. Grip at 0 = a slip.
- **MM4 Rest on axe.** A short action on any snow step: refills part of Grip and Exertion, costs time, exposed to wind and falling stones.
- **MM5 Self-arrest.** When a slip happens on snow, a reflex check: success stops the slide (chance from Mountaineering, slope and snow state; ice almost never); without an axe or below MT 10, no check. Failure = a slide down to the run-out.
- **MM6 Run-out.** Each snow slope gets a run-out tag from the ground below it: safe (gentle snow, bruises), rough (rocks or trees, injury), deadly (a drop or crevasse). Look shows it once the foot of the slope has been seen; unknown run-out = treated as rough in the preview.
- **MM7 Glissade.** A descent action on soft snow from 20° to 40°: four times faster, little Exertion, refused on firm snow, ice, or an unseen or deadly run-out. A slip during it calls the self-arrest check.
- **MM8 Verglas.** A condition on rock steps after a thaw-then-freeze night: +2 to the grade, or closed (already in the climbing conditions). Gone once the sun warms the rock.
- **MM9 Walk-off, alpine start, turn-around time.** No new mechanic: a walk-off is normal big-map walking; start and turn-around times are the planner's suggestion (MO6); acclimatisation is MO7. Cornice: MT step 70.

**Render review (user, 19 Nov).** Climbing and mechanics of the test render: all OK. Map look: the ridge must blend with the terrain around it; no dark hachures; use the Atlas way of drawing rock and cliffs, with rock colour blended with the surrounding ground; render a ridge both alone and inside a massif. Done in render v2 (rock strokes can be switched off).

**Placement on the terrain (user, 19 Nov).** Generated ridge shapes were problematic (scree far from a coastal face, crests too curvy). Ridges are placed where the topography already has one: a topographic ridge found on the sheet becomes the landmark ridge. No minimum length. Tried in render v3 on two real Atlas sheets: a ridge finder (crest that falls steeply on both sides, at the sheet's rock steepness, grown so it is not cut into pieces, water excluded so A and B are on land) finds 29 and 36 ridges, matching the Atlas's own cliff-pair ridges; the chosen one is sharpened into the landmark and blended into the sheet's ground. Its steepness thresholds are a first pass, to tune.

**Ridge junctions (user, 19 Nov, note only, no render yet).** Ridges can meet and cross. Example: a peak born where two ridges cross, or where one ridge meets the start of another (like the three medians of a triangle meeting at one point). The ridge finder keeps today only the longest line of each connected crest; junctions will need their own handling (a shared node, each branch its own ridge with its own A/B).

## Glaciers (20 Nov)

**The user's spec (decided).**

- The glacier detail map (mini-game) starts every time the player steps onto a glacier zone, whatever the way in.
- The detail map is a zoomed view of the glacier with its seracs, crevasses, snow bridges and other features visible.
- The player clicks or chooses an exit point (OP) on the map, then freely places the intermediate points (MS) to reach it. An OP need not be on the edge of the map.
- Each terrain or glacier feature reached or crossed brings risk, effort, effects on the character's stats, and choices.
- When the OP is reached: on non-glacier ground, the mini-game stops and the big map returns; on glacier, a new detail map is generated there, and so on.
- So a short glacier session can reach a rocky summit or cross a glacier zone, and a long chain of sessions allows ascents of glacier summits or big glacier explorations.

**Proposals G1–G8, all accepted (user, 20 Nov), with the changes below.**

- **G1 Where the features come from.** Each detail map is grown from the big map's ice (HO1) and placed by how ice really moves: crevasse fields where the bed steepens (across the flow), at the edges (slanting) and where the glacier widens (along the flow); seracs and icefalls where the slope passes about 25°; a bergschrund at the top under the rock; moraines on the sides; meltwater streams and moulins on bare ice low down. So the same glacier always looks the same, and the player can learn to read it.
- **G2 Season and hour.** Snow bridges are many and strong in winter and spring, mornings and cold nights; thin or gone in late summer and in the afternoon sun. A bridge hides its crevasse: hidden crevasses show only as a hint (a sag, a line of a different snow colour) until observed or probed. Late summer bare ice shows every crevasse but leaves fewer bridges.
- **G3 Placing MS with a preview.** While the player places the MS, each leg shows its cost before confirming (as in the Move preview): time, effort, and a risk mark for each feature it crosses. Crevasse: detour, jump (narrow ones) or a bridge. Snow bridge: probe, then cross. Serac zone: risk grows with time spent under it and with heat, so speed matters. Icefall or bergschrund: an ice climb (Climbing-way style).
- **G4 Alone on the glacier.** No partner to hold a fall, so solo gear counts: crampons, axe, probe, a rope trailing as a self-rescue line, spits (no ice screws: regular spits, 2 per point in ice), a self-rescue kit. A crevasse fall becomes a short self-rescue event (climbing out with the gear, or not). Decided; with G6, the self-rescue can use the rig as the belay.
- **G5 Exit points and stops.** An OP can be anywhere; one on glacier opens a new map centred on it, overlapping the last one so the view does not jump. The player can also stop and camp on the glacier (tent on snow), never safe in a storm or under seracs.
- **G6 Rig.** Same rule as ridges and canyons: the rig follows round, out of reach, and is at whatever exit the player comes off the ice. Decided (user, 20 Nov): the rig follows the player on the glacier, so camping on the ice is possible, and a crevasse self-rescue can use the rig as the belay (G4 still holds).
- **G7 Kept on the big map.** Lines walked, crevasses and bridges seen stay on the big map's glacier layer, and age with the season (a bridge seen in spring may be gone in August). Decided (user): yes, but it must stay readable on the big map (few, clear symbols).
- **G8 Weather.** Whiteout hides the features: travel by compass and the MS already placed; fresh snow hides crevasses; heat raises serac and bridge risk.

**Glacier map: review of the render (user, decided 29 Nov).**

- **G9 Leaving the ice ends the map.** Any leg that runs off the ice stops at the ice edge: the glacier detail map ends there and the big map returns with its own rules for rock, cliffs and slopes. Nothing off the ice (rock, cliffs, moraine, a lake) is ever walked inside the glacier map; the preview shows the part beyond the edge greyed with "leaves the ice".
- **G10 The route stays editable.** In the final game the player can at any time change the exit point (OP), stop the walk, and add, move or remove MS; after a stop (Stop, turn back, crevasse rescue) the remaining MS and the OP are kept and the route starts again where the character stands.
- **G11 Zoom (postponed, to do at build).** The final glacier detail map must be at least four times closer than the test render (about 0.6 m per screen pixel instead of 2.4) to judge crevasses and bridges properly; this needs the Atlas symbols redrawn at their own size for the close view (the hybrid-scale rule of the standard map view), not an enlarged picture of the sheet.

## Ridge junctions, encounter system and detail-map hand-over (19 Nov)

**Task 1 · Ridge junctions.**

- **RJ1 Ridges from the watersheds.** The Atlas already computes drainage. The lines between two catchments (the divides) are every crest of the sheet, and they form a network by nature: a point where three catchments meet is a junction. A landmark ridge is a stretch of that network where both sides are steep (the current finder's test). Junctions and branches come for free, with no guessing. Decided (user): yes, but ridges must stay a rare landmark: fairly common in some biomes, very rare in others (a rarity setting per biome).
- **RJ2 A crest graph.** Nodes: ridge ends (A/B), junctions, summits, cols and notches. Edges: ridge stretches, each with its own steps. A junction node is a summit when it is higher than every branch next to it (the triangle-medians case), a col or gap when lower. Decided.
- **RJ3 Play on the graph.** In Ridge mode, a junction is a choice point: carry on, take a branch, or go down an escape. Linking several ridges through summits (a traverse or a horseshoe round a valley) becomes possible, and recorded as a feat in the journal. Decided.
- **RJ4 Pruning.** Short side branches below a set prominence (for example under 20 m of drop) stay plain terrain, so the graph keeps only real ridges. Decided.

**Task 2 · Encounters.**

- **EN1 A director.** One system paces encounters, as in games with an AI storyteller: it reads the character's state (needs, injuries, the land's acceptance, weather, light, recent encounters) and chooses the kind and intensity, building tension and then letting the player rest. Rejected for now (user, 19 Nov).
- **EN2 Two triggers, one rule.** Hidden places are seeded across the map (evenly spread, tagged by biome and terrain). Between them, the chance of a distance or time encounter grows with distance and time since the last one, so long dry spells are rare but the timing stays unpredictable. Decided.
- **EN3 Encounter cards.** Each encounter is a card in a database: kind (hostile, mercantile, salvaging, oddity, internal), conditions (biome, season, weather, time, acceptance, gear, skills), weight, cooldown, and possible follow-ups. Chains of cards make small stories across days (a lore place found, then the matching logbook further on), written into the journal. Decided (user), with two types of card: single encounters, independent of each other and repeatable; and chained events, played once only.
- **EN4 The same for everyone.** Draws come from the world seed and the place, so in multiplayer two players at the same hidden place meet the same thing, and a solo replay of a seed is consistent. Decided.

**Task 3 · Big map to detail map hand-over.**

- **HO1 Detail grown from the big map.** Every detail map is built from the big map's own ground at that spot (the way the ridge render refines the Atlas sheet), plus local detail from a seed of that place. The two always match: the same cliffs, water and slopes. Decided.
- **HO2 Clear triggers.** A detail map opens when the player enters a site's footprint (cave mouth, canyon head, ridge A/B or face route, camp, lore place) or when an encounter calls for one; never by surprise in plain terrain. Decided (user), with a possible exception for glaciers: the glacier detail map stays on as long as the player is on the ice, whatever the way in or out (to be explained later). Explained 20 Nov: see Glaciers.
- **HO3 Exits that move you.** Each detail map has mapped exits (A/B, face routes, escape points, cave entrances, canyon exits). Leaving by another exit puts the player at that spot on the big map, so a site can be a way through. Decided.
- **HO4 One clock, saved changes.** The world clock runs on in the detail map; the big map world keeps a light tick meanwhile (weather, rig, supply drops). Changes left in a site (ropes, anchors, depots, notes) are saved per site and found again on the next visit. Decided.
- **HO5 Rig per site.** The rig rule follows the site type, as already decided: caves, it stays at the entrance camp; canyons and ridges, it follows but cannot be reached until the exit. Decided.

# Part V · Encounters, knowledge and other players

## Encounters, detail maps and reflex checks (19 Nov)

**Encounters (user, decided in principle).**

- Hidden places, placed at random, trigger an encounter when the player comes near them.
- A distance or time based encounter also exists, so a player who never passes a hidden place still meets encounters.
- Kinds: hostile, mercantile, salvaging, oddities, and internal ones (nostalgia, rig malfunction, voices, etc.).
- Answered (L1–L4, 19 Nov): mercantile = balloon supply drops, automated distributors and exploration computers paid with EP, and other players; salvaging = the rare remains of the lost teams (lore places).

**Encounter skeleton (user, decided 25 Nov).** Encounters represent the full spectrum of life's interactions. They can be safe or dangerous, simple or complex, lead to gains or to nothing. Formats vary: branched choices (like a gamebook, "livre dont vous êtes le héros"), discussions, hybrids like visual novels, or no choice at all, only something seen or reflected on. They can be short, quick action or slow-paced; everything in between is allowed. **Time:** in solo an encounter stops time, and save/load brings the player back into the encounter (no automatic resolution, except after a critical crash or bug). In multiplayer the player in an encounter is no longer visible to others and reappears after it; time is not frozen (decay, illness and the rest go on), but stats cannot fall below the near-death or critical state during the encounter. (This can be used to cheat; accepted.) Changed 26 Nov (user): in a world set to No pause, encounters do not stop time either; the floors then apply in solo too (EC5).

**Encounters: details (decided 26 Nov, with the user's changes).** Builds on the skeleton above, EN2 (hidden places plus a growing distance/time chance), EN3 (cards: single and repeatable, or chained and played once), EN4 (draws from the world seed and the place), the five kinds (hostile, mercantile, salvaging, oddity, internal), the lore (pristine land, no harm between people, rarely people and never sure they are real, no guns), the reflex checks (RX), the picture stacker (AD6), the journal (JN), music cues (MU6) and modding (MD). Every term with its game effect.

- **EC1 One engine, six node types.** An encounter is a small graph of nodes; any format is a mix of them. **Scene**: a few lines of text, with at most an optional decorative picture (EC9), one button (Continue); nothing to decide. **Choice**: 2 to 5 options, gamebook style, each leading to another node. **Dialogue**: visual-novel style, a speaker's symbol and lines, the player picks replies. **Check**: a test that sends to a success or a failure node (EC3). **Action**: an embedded mini-game already designed (a reflex check, a short climbing section, a crossing, a dig). **Outcome**: applies effects and ends the encounter, or opens the next card of a chain.
- **EC2 Options show their conditions.** An option can need a skill step, an item in Bags (by item ID), a trait, a level of Mind, the land's acceptance, a known encyclopedia fact, the time of day or the weather. Options the character cannot take stay visible, greyed, with the reason (as in the right-click menu), unless the card marks them hidden (for surprises).
- **EC3 Three kinds of check, no hidden dice.** **Gate**: open or closed by a skill step or an item, shown before choosing. **Reflex**: a reflex check (RX bar or QTE) whose grade (Perfect, Good, Poor, Miss) picks the branch. **Odds**: a chance shown in words before choosing ("likely", "uncertain", "unlikely") from the gap between the needed and the actual skill step; the roll comes from the seed (EN4), so reloading a save does not change it.
- **EC4 Effects only through existing systems.** Needs (GS1), injuries and illness (IN, HT), Mind and Stress, the land's acceptance (MA), items by ID from the item database, EP (one-time, EP2), encyclopedia facts and collections, a map mark (IX5 layers), a journal line (JN3), a flag that opens a chained card. Many encounters give nothing but a few lines to read and a journal line: beautiful and useless is a valid outcome.
- **EC5 Time inside an encounter.** Solo with Real pause or Slowed time: the clock stops during an encounter; the save stores the current node. Changed by the user (26 Nov): in a world set to No pause there is no pause in encounters either, and multiplayer never pauses; there the clock runs and the floors below apply. A step can carry a game-time cost (waiting out a storm under an overhang: 3 game hours); in solo the clock jumps by that cost at the end and needs drain for it; in multiplayer the real time passes anyway and the cost is added only if it is longer. Floors during an encounter (multiplayer, and solo time jumps): each need stops at the start of its last stage (Starving, Spent, before collapse, Freezing), injuries and illness stop at critical; normal rules resume at exit.
- **EC6 Disconnecting and crashes.** Solo: closing the game inside an encounter saves at the node and resumes there; disconnecting is never a pause (Pause, 25 Nov), so the normal offline rules apply to the time away. Multiplayer: a player who disconnects inside an encounter reappears at the encounter's place when they return, and resumes at the node; offline rules apply to the time away. After a critical crash or bug only, the encounter ends by its marked safe option.
- **EC7 Intensity tiers and pacing.** Tier 0 Scene (about half of all draws), tier 1 one choice, tier 2 a branched encounter (several nodes, maybe a check), tier 3 long or slow ones (dialogues, chains over days). EN2 picks the place or moment; the card's weights pick the tier, with a cooldown per card and per tier so long ones stay rare. The land's acceptance shades the draw (MA3): low acceptance gives more unease and hostile cards, high gives more wonders.
- **EC8 Who you can meet.** Animals and the land itself (hostile, wonders); machines: automated distributors and exploration computers (mercantile, dialogue in a dated machine voice); traces of lost teams (salvaging, logbooks LD-004); figures never confirmed as real (a distant camp light, footprints that stop); the character's own inner voice and the voices (internal, dialogue at low Mind or Stress); other players in multiplayer are never cards, only real encounters.
- **EC9 Presentation.** Changed by the user (26 Nov): no hand-made pictures for encounters (the user produces no images). An encounter is text, with an optional decorative picture that is never needed to play it: an item or object drawing (from the item generators, AD8; some objects are generated only for encounters), a pattern (AD3 motifs), a small landscape from the picture stacker (AD6), a small symbolic icon, or nothing. How it appears, Fallout style: an eye symbol blinks on the map over the character, long enough to cover loading, then the encounter window opens. A PDA-style window over the map: text with the coloured keywords, the options with their conditions; dialogue mode shows the speaker's symbol and a line at a time. The character's stats and statuses (needs gauges, afflictions, boosts, gear strip) stay visible during the encounter. A journal line is written at the end; a music cue can play (MU6, cooldown). Keyboard: number keys for options, Space to continue.
- **EC10 Writing and modding.** Cards are data files (MD L1) with the nodes, conditions and effects; text has variants by situation, trait and Mind so repeats read differently (JN3). Claude writes the first library at build: per kind and biome, a mix of tiers, plus the chains of the lore places (L2). The encounter lists are pre-generated by Claude when the time comes (part of the build, user 26 Nov), not generated while playing. Method decided 26 Nov: a fixed library of hand-written cards in a database (like the fauna and flora DB, written and reviewed batch by batch); at play time the game only fills small slots in the written sentences (species from the species DB for the biome, season and hour; weather; time; place name; a line by situation or Mind) and picks among 2 to 4 written variants of key lines; it never builds sentences. Chains, dialogues and long encounters are fully fixed. Style notes from the user: avoid mechanical sentence openers ("Then"); short sentence runs suit fast or tense moments, descriptions need longer, flowing sentences; unusual comparisons ("a sky the colour of dishwater") are fine but kept rare, since they can read as cryptic; humour works and is welcome (first samples reviewed by the user 26 Nov).
- **EC11 Ideas, one per kind and tier (examples to write).** *Scene*: moss deer crossing a river at dawn (sighting, Mind +); a night of falling stars over a glacier; a whole valley silent for a minute. *Choice, hostile*: the ice bear on your trail (IC1): climb a boulder, retreat into the water, stand tall and shout, leave meat behind. *Action*: a rockfall in a gully (RX7) inside a short story about a goat path. *Slow*: a storm under an overhang, and a wounded snow fox crawls in; share the shelter or chase it (acceptance, Mind, its tracks later). *Mercantile*: a distributor that only opens after a repair (Crafting 70) and trades for EP; a cache note from another explorer "take one, leave one". *Salvaging, chain*: a crashed rescue helicopter searched compartment by compartment, a logbook that points to a second site days away; never weapons (lore). *Oddity*: a stone ring where the compass needle spins; a lake that stays mirror-flat in a gale; humour: a marmot steals your spoon and watches you eat with your fingers. *Internal, dialogue*: at low Mind a voice that knows your situation's past (SI1 "the empty chair"); the rig's diagnostics talking to itself in the night.
- **EC12 Multiplayer.** Decided (user, 26 Nov): each player plays an encounter in a separate instance and at a separate location; two players never share one encounter.

**Writing standard (user, decided 26 Nov).** Applies to every text written for the game: encounters, story, lore, journal, news tickets, encyclopedia lines. Quality first. Texts must read as written by a person, not a machine: no bland or robotic sentences. Literacy: able to say a simple thing simply and a complex thing well, and to know when to write literature and when it is too much. Room for nuance, philosophy, dark themes and happy ones. Inspiration from real texts is welcome, copying is not: never reproduce or closely paraphrase an existing text (hard rule). The style notes gathered in EC10 apply to every game text, not only encounters (user, 26 Nov): "then" is not forbidden but stays rare and never chains events mechanically (user, 27 Nov: at most 1 line in 30 per library, never a written sentence opener); the same for "than" and "as if" (user, 30 Nov: not forbidden, very rare or mastered), short runs of sentences only for fast or tense moments, unusual comparisons rare. Each text library has a style check in its build script that refuses a line breaking these rules before the user reviews it.

**Background in the narration (decided 26 Nov).** The character's situation (SI1), traits and skills colour the texts without locking them: about 1 card in 4 carries a line written for a situation or a trait (a memory, a reaction, a closing sentence); the core of a card never depends on it. Skill steps change what the character notices (a tracker sees that the fox's paw is cut, not broken). A few cards and chains exist only for some situations (for example a chain for "the trail" or "the promise"). Reference: the eleven review samples (claude/encounter\_samples.md), approved by the user on 26 Nov as the tone to aim for.

**Mature themes (decided 26 Nov).** The user wants swearing and sexual themes, alongside the dark themes already allowed, in extreme situations or once the game is settled. Builds on the writing standard, LM3 (journal tone ladder), LM6 (one content line at a new game, no setting to switch dark themes off), the situations (SI1) and the encounter cards (EC2 conditions). Every term with its game effect.

- **MT1 What is in.** Swearing, as real people swear: rarely, under strain, in the character's own register. Sexual themes as part of adult lives: desire, loneliness, sex remembered or implied, affairs and jealousy in lost-team logbooks, bodies that miss someone. Written frankly, never as an explicit description of sex acts. Dark themes as already allowed: death, grief, despair, starvation, cruelty of weather and luck.
- **MT2 When.** Not in the first game days and not in the tutorial: mature lines unlock after about 10 game days on the continent (about 2.5 real days), and earlier only in extreme states (Mind under 10, Stress at its top stage, Starving, a critical injury). Most cards carry none; they stay rare so they keep their weight.
- **MT3 Whose voice.** A character's register comes from the situation and traits: some never swear, some swear when tired, some swear as breathing. The journal voice and the internal voices follow it.
- **MT4 Hard limits.** Nothing sexual involving minors, ever, in any form. No depicted sexual violence. No slurs against groups of people. Self-harm stays within LM3 (never how). Lost-team members are adults and fictional.
- **MT5 The content line.** The single line at a new game (LM6) names it plainly: dark themes, strong language and sexual themes appear later in the game, always beside the promise of beautiful moments and completions. No setting to switch them off, as with dark themes (LM6), unless the user decides otherwise. Level (user, 26 Nov): the first five mature samples (claude/encounter\_samples.md, "Mature, default") set the default level; a harsher set was written for comparison ("Mature, extreme"). Decided (user, 26 Nov): the default level stays as set; the extreme level can exist but stays very rare (extreme states, MT2, and situations gone sour); news tickets are about half in each register, half default and half harsher satire.

**Lore places and logbook chains (decided 26 Nov, LP7 reworked and decided the same day).** Builds on L1–L3 (rare remains of the lost early teams, each a small detail map, salvaging allowed), the lore answers (labs, camps, altars and crafted temples, very rare failed industrial sites, survivors never certain, no harm between people, no guns: military teams vanished without their weapons), VC6 (fixed containers filled once), DN2 (a death site becomes a lore place), HO1–HO2 (detail map grown from the ground, opened on entering its footprint), EN3 (chained events played once), CR 20 (salvage), the situation "the trail" (starts with a logbook), the music palette "Lost team site", and the encounter writing rules (EC10, Writing standard). Every term with its game effect.

- **LP1 Kinds of lore place.** Scientists' last camp (tents, a survey tripod, sample crates); field lab (a prefab hut, roof fallen in); crashed rescue helicopter; boat wreck on a shore or in a lake; failed drilling or petrochemical camp (very rare, one or two per world); supply depot (a cache of crates under a tarp); a line of survey posts (a team's benchmarks, one every few hundred metres); a grave or memorial cairn; an altar or crafted temple (human-made after the emergence, very rare, natural look-alikes exist); a military camp left empty (tents, ration crates, never a weapon). Player death sites (DN2) join the list as the game goes on.
- **LP2 Teams and their routes.** Each world holds 4 to 8 lost teams drawn by the seed from a written library of team stories (LP12). A team has members, a year of landing (0 to 10 years after the emergence), an aim (a summit, a crater, a lake, a coast to map) and a fate that is never certain. Its 3 to 6 sites lie along a route the generator traces on real terrain: from a landing spot (coast, lake shore, flat valley floor) along valleys and passes toward the aim, so the route makes sense to anyone reading the map. A world draws only teams whose sites its land can hold (PL8).
- **LP3 How many.** About 25 to 40 lore places in a 100 × 100 km world: the chain sites (LP2), plus single remains with one note or none. They are hidden places (EN2), found by contact or by Observe (a glint, a straight line where nature has none, a tarp colour), and the Hiking or Observation skill does not reveal them from afar.
- **LP4 The detail map.** Small (50 to 150 m across), built from the site kind, the terrain and the years since (LP5). It shows the structure, fixed containers (VC6), things to read, salvage, an old anchor where it fits (unsafe until checked, CN4), and hazards with their own checks: a rotten floor (fall, minor injury), a sagging roof (Observe shows it), sharp metal (hand check, gloves protect), an animal denning inside (a sign shows it, HB5). Actions by right-click: Search (a few game minutes per container), Read, Take, Photograph, Analyse (Observation: dates the site to within a year or two and tells which team it was, once that team is known).
- **LP5 The land takes them back.** What is left depends on the years since and the biome: in the first years gear lies where it was dropped; after 4 to 8 years it is overgrown; after 9 to 12 trees grow through the structures. Deserts bury sites in sand, tundra and ice keep them almost intact, rainforest swallows them fastest, coasts rust them. Paper suffers too: a damaged page shows gaps ("…") where words are lost, so the oldest sites tell the least.
- **LP6 Logbooks and pages.** A logbook (LD-004) belongs to one team member; its pages are spread across that team's sites, numbered by day so the gaps show. Reading a page copies it into the Book (a "Found pages" tab, by team and by day) and writes a journal line. A page can carry story, a hint to another site, knowledge (a species fact, a crossing, a cave entrance with its hazard), or nothing at all. The page itself can be taken, left, or copied and left.
- **LP7 Hints, never coordinates.** A hint describes the place in words a walker would use, built from what the generated world really holds (user question, 26 Nov: fixed prose cannot name a black cliff or a thumb-shaped lake that may not exist). LP7a Landmark finder: When the world is made, for each chain site the generator lists the features within about 1 to 3 km that the Atlas already knows: lakes (size, long or round from length over width), rivers (size, a fork, a fall, a gorge), cliffs and their rock (basalt black, limestone white or grey, sandstone red, granite grey: the rock types already drawn), summits and cols (height above the surroundings), ridges, glaciers, dunes, forest edges, a hot spring, another lore place. It keeps the one to three that are rarest in the region, so the hint points to one place only, and measures direction and walking time from the previous site of the chain. LP7b Written sentences, real slots: Each page with a hint is written in the member's voice with slots for those features ("the \[long\] lake under the \[black\] cliffs, \[two days\] \[north\] of the \[falls\]"), and each feature type has several written phrasings, so the words always match the map. LP7c The team's own names: The team named places in their own words ("we called it the Thumb"); the page gives that name with its description, and the player's map keeps its generated names, so the player connects the two. LP7d Checked once: At world creation the generator checks that, from the previous site and within the stated walking time, only one place matches the description; if not, it adds a feature or picks another site spot. LP7e Fallback: Where the land has nothing distinctive, the hint follows the way instead ("follow the river down until it splits, take the left arm, half a day"). Route reading (user accepted option A, 19 Dec; the reading rules Proposed): each fallback page has a second line with a `{WAY}` slot, written in the member's voice; the generator reads the team's walked route on the 200 m grid and fills `{WAY}` from the route phrasings (`data/source/text/route_phrases.csv`): up to three steps (RP rows: along a river up or down, across a river, over a col, along a crest, by the sea or a lake, up or down a valley, through forest, over ice, across flat ground, a long climb or descent), crossings first, then the longest stretches of 1 km or more, put back in walking order; an end that says where the site lies, from its need (RE rows: by the river, on the top, at the pass, by the sea, by the lake, in the open, under the rock, at the cave, in the trees); and the walking time and direction (RW shapes for one, two or three steps). A step that only repeats the end is dropped. Pages without that line, or a route with nothing to read, keep the plain fallback. The player reads the hint against the map; a "Mark on map" action draws a dashed circle where the player thinks it is, and that guess can be wrong. Hiking or Observation do not solve hints: reading the land does.
- **LP8 A chain from start to end.** A chain is a team's story told by its sites. It can be entered at any site (each points back and forward), plays once per world (EN3), and ends at the last site without a full answer: a farewell page, a camp folded neatly with nobody in it, footprints that stop, a photograph of something just out of frame. Completing a chain gives one-time EP (EP2) and fills a new collection, "Lost teams" (Book > Collections > Lost teams 2 / 6).
- **LP9 Salvage.** Containers are filled once at first discovery (VC6), by site kind: found old gear (MI-004, a worn version of an item in the database: a frayed static rope, a stove that needs Crafting, a torn tarp), salvage scrap (MI-003), sometimes a gas mask and filters (GT5), batteries or a lamp, old food (canned food may have spoiled: food poisoning risk, IN2). Never weapons, ammunition or explosives. Taking is allowed and costs no acceptance (L3); nothing can leave the continent anyway.
- **LP10 "The trail".** A character with this situation starts with one logbook of one team in the world, chosen by the seed among teams whose first site lies within about 10 to 20 km of the landing. The book's first pages are readable at once, its later pages are missing, and its first hint points to that site.
- **LP11 Multiplayer.** Lore places are shared: a searched container stays empty for everyone ("searched by an explorer", like taken crystals CF5); a page taken by one player is gone for the others, who find the stone moved and nothing under it; a copied page stays. Encounters at a lore place still play in separate instances (EC12).
- **LP12 Writing.** Claude writes the team stories at build: about 12 to 16, so each world draws a different set. Each member has their own voice (a pilot's clipped notes, a botanist's careful lists, a cook's letters home), each team its own theme (grief, faith, ambition, love, comedy, plain bad luck), and none explains the land. Example from the samples: *Rescue flight R-7*, pilot Mara and technician Grieve; sites: the crash clearing, the ridge cairn, a camp by a river with a second tent pitched later, a jacket folded inside a cave mouth; the compass "was right", and the chain never says about what.

**Detail maps (user).** The places that open a detail map: caves, canyons, camps, some encounters, lore places, ridges, glaciers (decided 20 Nov). Lore places are the rare remains of the lost early teams (L2).

**Reflex checks on the global map (user; form and details decided 24 Nov, RX1–RX16).** A quick-time or reflex check, for: active hunting (different from traps and snares), fishing, and walking accidents (sliding on snow, being carried off by water, getting stuck in mud, etc.).

**Reflex check form (user, decided 24 Nov).** A classic bar check: a coloured zone in the centre of a bar and a moving cursor that stops when the player decides. The zone width, the cursor speed and the number of tries depend on the difficulty. The coloured zone can be graded, so success is not only yes or no. Checks can also take a QTE form (quick-time events: a prompt to answer in time).

**Reflex checks: details, decided 24 Nov.** Fills the gaps of the user's form; each term with its game effect.

- **RX1 The bar.** A horizontal bar with a centre zone in three grades, from the middle out: Perfect, Good, Poor; outside them is Miss. The cursor sweeps from end to end and back; one press (Space or click) stops it. Result value: Perfect 1, Good 0.7, Poor 0.35, Miss 0. Zone colours are the fixed status colours (green, yellow, orange, red), never the player's interface colour.
- **RX2 Difficulty to numbers.** The gap = task difficulty minus skill step (both 0–10). At gap 0 the zones are Perfect 6%, Good 16%, Poor 30% of the bar; each step of gap narrows them by 15%, each step in the player's favour widens them by 15%. One sweep takes 1.2 s at gap 0, faster as the gap grows (×1.1 per step). Conditions speed the cursor: Tired ×1.1, Worn ×1.2, Spent ×1.35, numb hands from cold ×1.2, night without light ×1.15. The Agility attribute slows it (×0.95 per point above 3).
- **RX3 Tries.** Two ways, set per use: *best of* (1–3 tries, the best one counts; tries come from skill and gear) and *chain* (2–4 bars in a row that must all land; the result is the lowest one). A *drifting zone* variant makes the zone slide along the bar (a fish pulling).
- **RX4 QTE.** A key or direction prompt appears with a ring that closes; answering in time succeeds, early or wrong fails. Graded by how fast: the first third of the ring = Perfect, then Good, then Poor. Ring time 0.6–1.5 s by skill; sequences of 1–4 prompts for long events. Used for sudden events where the player did not choose the moment.
- **RX5 Active hunting.** Approach: a bar (best of 1) set by Tracking and hunting and the wind (TH 40); Miss = the animal flees. Shot: a bar, best of the arrows ready (bow GM-025) or 1 throw (field spear GM-057). Perfect = clean kill; Good = kill after a short blood trail (followed on the map); Poor = wounded animal flees (followed only from TH 70, else lost; lost arrow chance); Miss = flees, arrow lost or found by Look. Overhunting rules unchanged (TH 80, L5).
- **RX6 Active fishing.** Bite: a QTE when the line twitches (strike in time). Fight: a chain of bars with a drifting zone, 1 bar for a small fish up to 4 for a big one (FI 90). Perfect = landed fast; Good = landed; Poor = landed, line or hook lost on a second Poor; Miss = fish gone, hook lost chance.
- **RX7 Walking accidents.** QTE events from the existing rules: snow slip → self-arrest (MM5: Perfect stops at once, Good after a short slide, Poor slides halfway to the run-out, Miss to the run-out); swept away in a river (RC3, Water 50 doubles the ring time); stuck in mud (alternate two keys before the ring closes, sinks a stage on Miss); thin ice break-through (Water 40); rockfall dodge under ledge bands (B7); pothole hold in canyons (CN3). Each lists its four outcomes in its own rule.
- **RX8 Where and when.** The check opens small, near the character on the map, in the PDA style. The game clock does not stop (only the solo pause option stops or slows it) but the event is resolved in a few real seconds. Checks never run offline: an event while away is resolved by a roll at the Good-level expected value of the character's skill.
- **RX9 Settings and access.** Reflex difficulty in the settings: slower cursor and wider zones (×1.5), or auto-resolve (each check becomes a roll with the same odds as an average player at that gap). One key for all bars, remappable; colour-blind safe (zones also carry labels and patterns).
- **RX10 Skill gain.** A Perfect gives a small extra skill gain to the skill used; Miss still gives a little (learning by doing).

**Reflex checks: what changes them, decided 24 Nov.** A check of every rule that touches the bar or the QTE. *Already decided* items are only gathered here; *new* items are proposals. One rule for all: bars are changed by **cursor speed** and **zone width**, QTEs by **ring time**; a modifier never changes the outcome table.

- **RX11 Skills (already decided).** The skill step of the action sets the gap (RX2): Tracking and hunting (approach, shot; TH 40 wind halves the flee distance; wounded animals followed from TH 70), Fishing (bite, fight; FI 90 big fish), Mountaineering (self-arrest MM5, needs MT 10 and an axe), Water (swept away: WA 50 doubles the success, here the ring time ×2; thin ice WA 40), Canyoning (pothole hold, CN3), Climbing (rockfall dodge on ways, B7). *New:* Quick learner adds its +25% to the RX10 gain inside its family.
- **RX12 Attributes.** Agility slows the bar cursor (decided, RX2). *New:* Perception lengthens the QTE ring (×1.05 per point above 3, ×0.95 per point below): the character notices sooner. Composure keeps Stress down, which matters through RX13.
- **RX13 Meters and conditions.** Fatigue stages, numb hands and darkness speed the cursor (decided, RX2). *New:* high Stress (the cave rule "high stress makes checks worse" made exact): cursor ×1.15 and ring ×0.9; an injured arm or hand: cursor ×1.2 for bars that use the hands (shot, fish fight, self-arrest), a painkiller removes it (HT5); low Mind: cursor ×1.1.
- **RX14 Traits that change how often a check comes.** Sure-footed (slips ×0.8) and Clumsy (slips ×1.2) change how often a slip QTE fires, not the QTE itself (decided). Bad knee: more slips downhill (decided).
- **RX15 Traits that change the check (new values).**
  - *Calm in water*: no panic when swept away (decided) = the swept-away ring is not shortened. *Fear of water*: panic = ring ×0.7 in every water QTE; once overcome, *Steady in the current*: ring ×1.2.
  - *Fear of heights*: on exposed ground (steep snow, ridges, ledges) cursor ×1.1. *Fear of the dark*: the darkness factor becomes ×1.3 instead of ×1.15. *Night owl*: no darkness factor under moonlight.
  - *Keen eye*: Perfect zone +10% for shots; *Short-sighted*: −10%.
  - *Strong grip*: the drifting zone in fish fights moves ×0.9 slower, and the self-arrest ring ×1.1.
  - *Patient*: approach bars ×0.9 cursor speed; *Impatient*: ×1.1.
  - *Steady nerves*: Stress rises slower (decided), so RX13 comes later.
- **RX16 Gear.** Tries come from gear (arrows ready, RX5). *New:* no axe = no self-arrest check (decided, MM5); gloves in the cold remove numb hands for checks; a lamp removes the darkness factor where it lights.

**Reflex check warning and keys (user, decided 24 Nov).** Before a QTE, a short warning delay (0.5 s by default, tweakable in the settings): the status pop-up appears beside the character (slipping, swept, exposed, poisoned…), then the QTE starts. The QTE keys are configurable in the settings (with the bar key).

## Storytelling and journal

Storytelling is a core pillar: the systems produce events, the journal records them in the character's voice, and the world keeps the traces.

- **Journal** in first person; the voice reflects the background (a botanist names plants precisely, a guide speaks of weather technically, a medic describes injuries clinically), then Mind and traits change the tone (precise when well, fragmented when exhausted, unreliable when Mind is low).
- Every system emits story events: crossings, discoveries, weather, injuries, encounters, offline nights, collapses, floods, traits earned.
- **Places build a history**: generated name, player alias, what happened there and when. The map becomes a memoir.
- **Stories outlive characters**: death notes, remains, old trails, cairns, survey marks, gear left in place.
- A dedicated design session is still to come (encounters, events, journal generation, interface).

**Story: the shape of it (decided 26 Nov).** The user wants to settle the story before the bulk of the text is written (encounters, journals, observations, passing thoughts). This builds on what is decided: no main plot and no final answer (lore answers Q21-40), contemplation at the core, the yearly helicopter (L8), lost teams (LP1-LP12), the journal (JN1-JN7), the situations (SI1, SI15, SI16), encounters (EC1-EC12; the director EN1 was rejected), mature themes (MT1-MT5) and death (DN1-DN5, LM4). Nothing here adds a quest or a goal.

- **NA1 Five layers, none required.** The story is what the player lives through, in five layers that run side by side: (1) the character's own arc, from the situation; (2) the lost teams (LP chains); (3) the land's unanswered questions; (4) the outside world in the news tickets; (5) what the player does: map, catalog and journal, the memoir (JN4, JN6). The only fixed frame is the year until the helicopter.
- **NA2 The year as frame.** Four loose movements, told only through text and never shown as stages: **Arrival** (the first \~10 game days: practical, surprised, mature themes still locked by MT2); **Settling** (the voice opens: memories, the arc begins); **Deep** (the long middle: the land's questions and the lost teams, tone set by Mind); **Before the flight** (the last \~2 game weeks: thoughts turn to going back or staying). Decided (user): the helicopter date is known from the landing, printed on the passport (PP4), with a countdown in the Book.
- **NA3 Personal arcs.** Each situation gets one inner question and a short arc of 4 to 6 beats: internal encounter cards, journal lines and passing thoughts. A beat unlocks by conditions, not by a director: days on the continent, Mind band, deeds (first summit, first animal killed by the character's hand, 30 days without meeting anyone, finding a lost team's grave), items kept or cached (the dumped one's phone). The arc never turns into a lesson and ends only at the helicopter choice or at death. Examples: the empty chair, "can the chair stay empty without being left behind?"; the debt, "what is owed, and to whom?"; the promise, "whose promise was it, really?"; the dumped one, "who am I writing to?"; the terminally online one, "does being right matter with nobody watching?".
- **NA4 The land's questions.** A fixed set of unanswered threads, each with many small clues spread across oddities, lore pages, places and tickets: the cloud (why it came, why it lifted), the fast greening, the compass anomalies, the voices, the entropy when things leave, the vanished ("went"), the strong places, the acceptance itself. Every clue is a true observation; no clue settles its thread, and two players can read the same clue differently. Proposed: every character has a **Questions** page in the Book listing the threads met and the clues found, with no answers; for the terminally online one it becomes the Theories tab (SI16), with their own bent notes.
- **NA5 Lost teams carry the human story.** As decided (LP12: 12 to 16 team stories written at build). They hold the big human themes the character does not have to live: ambition, faith, love and jealousy (like the botanist), cowardice, kindness, each ending open.
- **NA6 The outside world in serials.** A few ticket threads continue over the year, 3 to 8 tickets each (the island reality show, the senator's son on the flight, the renamed colour blue, the ex's podcast, a sender's budget cut). Personal tickets come from the CB6 answer "Who did you leave behind?". About half in the default register, half harsher (MT5). Tickets arrive as decided: in drop crates (BD11) and from exploration computers.
- **NA7 Recurring presences, no characters.** No people to talk to (lore). What comes back: the inner voice at low Mind; the exploration computers as a running comic thread (same firmware, different moods, satisfaction surveys); and, proposed, **known individuals**: an encounter card can name one animal in a region (an old ice bear, a one-eared fox) and meet it again; effect: text and one encyclopedia note only, the animal is still part of its patch. Decided (user): known individuals are kept.
- **NA8 Death passes the story on.** The dead character's paper journal at the body (DN2, JN7) is a lore page for the next explorer; the new character's thoughts can react to it ("Someone wrote 'sorry' on the last page. I don't know to whom.").
- **NA9 Endings.** At the helicopter: go back or stay (stay = new game+). One end page built from the arc's state, the questions met, the teams found, Mind at the end and the data overview (JN6). Death and the capsule keep their own last page (LM4). No good or bad ending, no score on the story.
- **NA10 Writing order at build.** Samples first for the user's review, then bulk: (1) passing thoughts (PT8); (2) Look and Observe texts (species, features, weather, places); (3) journal sentence grammar (JN3); (4) encounter library (EC10); (5) personal arcs (NA3); (6) lost team stories (LP12); (7) ticket serials (NA6); (8) end pages (NA9). Started 26 Nov at the user's request: Sheet "Text Library" (archived Claude artifact), one sheet per text kind; first: Thoughts batch 1 (155 draft lines for review), Triggers (34, each pointing to an existing mechanic), Fields. Offline copy: project docs claude/text\_db/. Resumed 30 Nov (user) after the design was closed and checked. All libraries drafted 30 Nov (sheets Arcs, Teams, Tickets, Endings, Tutorial added beside Encounters); quality review by the user at the end. Paused 27 Nov (user): text generation waits until the remaining design is done, so that new mechanics and screens are not missed when the libraries are finished. State at the pause: thoughts 578 (target about 1,000), Look 307 + Look species 1,426 (draft), journal 369 (target 700 to 800, more non-"I" Mind and body lines needed); not started: encounters, personal arcs, team stories, ticket serials, end pages, tutorial texts.
- **NA11 Copy a text's ID (user, decided 30 Nov).** A small, discreet button beside the texts shown in play copies the text's ID (as in the Text Library: PT-0742, JN-0311, EN-104, LS-0233...), so a problematic text can be found while playing and sent to Claude or edited by hand.
- **NA11a Details of the copy button (proposed 30 Nov).** What is copied: the ID, then a tab and the text as shown (slots filled), so the line can be pasted into a message as it is. Where one view joins several texts (a journal day built from fragments, an encounter with its nodes, an end page built from blocks), the button copies every ID in that view, one per line, in reading order. Where it sits: a 12-px icon at the right end of the text's own line or box, in the interface's dim colour, brighter on hover; on the log and the journal one per entry. A Settings switch "Show text IDs" (default on until release, then off) hides the buttons for players who do not want them. Copying uses no game time and works with the game paused.

## Journal, and minerals and fossils (decided 21 Nov)

**Aspect 9 · The journal.** *Review:* the Storytelling section above (8 Nov) still holds; these points settle how the journal works with the later decisions (the game never lies, Q33; the dusk and morning ritual, MA5; the journal at the place of death, DN2).

- **JN1 Two layers, so the game never lies.** A **Log** written by the game: short, factual, always true (times, places, events, numbers). A **Journal** written by the character: their voice, by background and Mind; at low Mind it can be wrong or fragmented, but it is always shown as the character's words, beside the true Log. Decided.
- **JN2 Writing as a ritual.** At dusk and in the morning, the game drafts the entry from the day's events; the player can keep it, cut it or add their own lines. Writing steadies the Mind (MA5) and takes a little game time. Decided.
- **JN3 How entries are written.** A sentence grammar fed by the story events, with tone layers for background, Mind, weather and place; works offline, no server. Decided, with a hard requirement: the writing must be **very diverse, credible and human-like** (no visible templates, no repeated lines; varied rhythm, small hesitations, private asides). A richer generator can come later on top.
- **JN4 The map as memoir.** Every named place links to the journal pages written there; a pin on the map opens them. Decided, plus **personal naming**: the player can name places themselves on the **big paper map** (opened from the bag or at camp).
- **JN5 Outside news in the margins.** The short news of the balloon drops is **printed on a small square ticket-like paper in a fax-like font**, attached to the journal margin, out of step with the day lived. Decided.
- **JN6 The year as a book.** At the helicopter, or at the end of a run, the year's journal becomes a book with its maps and photos (the data overview of Q16); it can be exported. Decided.
- **JN7 After a death.** The paper journal stays at the place of death and can be read by the next explorer (DN2); the Log does not (it is the encrypted database, E6). Decided.

**Journal generator (decided 27 Nov, with the user's conditions).** The third text library (NA10). Builds on JN1-JN7 (journal in the character's voice, dusk and morning ritual with an editable draft), JN3 (diverse, credible, human-like), EC10 (fixed written lines with slots, never built word by word), LM3 (tone ladder), MT2 (mature lines unlocked), the triggers of the passing thoughts and the writing standard.

- **JG1 Shape of an entry.** Dusk entry: 3 to 7 sentences in this order: an opener (day or weather), 1 to 3 event sentences, an optional aside, a Mind sentence, a closer (plan or night). Morning entry: 1 or 2 sentences (sleep, weather, plan).
- **JG2 Whole sentences, not grammar.** Every fragment is a complete written sentence with small slots ({place}, {species}, {day}, {days\_to\_flight}); the generator only picks, orders and fills. This is how JN3's "sentence grammar" is read: assembly of written sentences, so nothing reads as a template.
- **JG3 Fed by the day's story events.** Moves (long, short, hard ground, drift), places (first seen, summit, lake, crossing, col), animals, food, body (cold night, injury, wet, insects), finds (lore place, page, cairn, crate, cave, fossil), things made, encounters (the EC4 journal line) and news tickets.
- **JG4 Choice rules.** Events ranked by weight (summit, lore page, serious injury, first sight of a named place first; routine last); one fragment per part; order follows the day; no fragment repeats within 30 game days; each entry mixes at least one long and one short sentence; at most one comparison per entry; the opener skips the weather if an event already carries it.
- **JG5 Voice layers.** An aside from the situation or a trait in about 1 entry in 4 (Background in the narration); the Mind sentence follows the LM3 ladder (steady, tired, dark, self-directed lines rare and never "how"); mature lines only when MT2 allows; skill steps change what is noticed (a proper meal line from Cooking 50).
- **JG6 Truth.** Like thoughts (PT5): opinions can be wrong, facts come only from what the character knows. No invented game events (user, 27 Nov): a line may never state a game event that did not happen ("climbing was hard" with no climb that day). Invented private moments and feelings are welcome ("I enjoyed walking today") as long as they fit the logged state, Mind band included (no happy walk on a low-Mind day). Each fragment lists, beside its event, every other game fact it states (a path, a fire, a tent, a crate holding food, "no notable event today" for the quiet-day lines); it is picked only when all of them are in the log. Slots are typed by part ({species} is an animal in an ANIMAL line, a plant or fungus in a FOOD line); a sentence that starts with a slot is capitalised; day numbers at the start of a sentence are written in words.
- **JG7 The draft.** The ritual shows the assembled draft; the player can delete or swap any sentence (another variant of the same part) and write their own lines, which are kept as written.
- **JG8 Size and style.** About 700 to 800 fragments (40 event kinds with 6 to 10 variants, 60 openers, 60 closers, 120 asides, 40 Mind lines). First person, past tense; sentences may be long and flowing (30 words at most), "then", "than" and "as if" very rare (writing standard), comparisons rare. Variety (user, 27 Nov: too many "more than"): the same construction must not keep coming back; the build refuses the library if "than" appears in more than 1 fragment in 40 or "more than" in more than 1 in 100, and an entry never uses the same construction twice. Real sentences only (user, 27 Nov: the text felt choppy): every fragment is one or two complete, flowing sentences in the narrative spirit of the first batch, with one style from start to finish; the build refuses any sentence under 7 words and any fragment under 10. Text Library, sheet "Journal": the whole library rewritten in that style, 369 fragments (27 Nov). A demo assembler (claude/text\_db/journal\_demo.py) builds sample entries from an invented day log with these rules.
- **JG9 Sentence control and transitions (proposal 27 Nov, to review).** The user found too many consecutive sentences starting with "I", which made entries read like a list. (a) Openers: no two sentences in a row start with "I", and no opener word is used twice in one entry; the library keeps at most about a third of its fragments "I"-led (now 124 of 369; 80 rewritten to open with a time, a place, an object or the land). (b) Connectors, added by the assembler between event sentences: time order ("Later,", "By the afternoon,", "Further on,", "Towards evening,"), contrast when the day turns from good to bad or back ("But", "Still,", "Even so,"), and the Mind sentence after a hard day ("All the same,", "Despite all that,"). At most 2 connectors per entry, never on two sentences in a row, never on the first sentence, the aside or the closing; "Then" at most once per entry and only now and then; no contrast word before a sentence that already holds "but". Connectors go only on past-tense event sentences, never before "I'm" or "I feel". (c) Repeats: no fragment twice within 30 game days (JG4), checked across entries. (d) Later, if needed: joining two short related event sentences with "and" or a semicolon when the result stays under 30 words. Rules shown working in claude/text\_db/journal\_demo.py.

**Aspect 10 · Minerals, crystals and fossils.** All are **useless: no stats, no gear value; the pleasure is in seeking them** (Q40). Natural only; nothing leaves the continent.

- **MF1 From the Atlas geology.** Each Atlas rock type (limestone, sandstone, granite, basalt and volcanic, metamorphic) has its own minerals, found where they form: veins in cliffs, geodes in lava and limestone, cave formations (calcite, aragonite, gypsum flowers), hot springs (sulphur, travertine), river gravels and scree below cliffs. Decided.
- **MF2 Fossils on a new land.** Sedimentary rocks, badlands and riverbeds hold fossils, although the continent is only years old. Some look like ancestors of living species, some like nothing known. Never explained (Q4, Q5). Decided.
- **MF3 Finding them.** Observing (encyclopedia rock entries give hints) with good light; events (thaw, flood, rockfall) expose new faces. No skill is needed (decided 21 Nov). **Crystals** are simply collected and analysed, the challenge is their **rarity**; **fossils** get an excavation mini-game (designed 23–24 Nov, below). Decided.
- **MF4 A fixed list.** The number of crystals and fossils is **fixed by the collection list**: each one exists once on the continent. **No acceptance change** from finding or taking them. Decided (replaces the proposal). A world without the host rock does not hold it (PL11).
- **MF5 Names and collections.** Invented names like the species (a descriptive name plus a Latin-like one). Collections: Minerals > rock type, Fossils > layer; each new one earns once (EP2). Decided.
- **MF6 What is kept.** **Crystals** are taken and analysed (kept in the rig or a base camp cabinet; one can be the item left in a death monument, DN4). **Fossils are never carried**: they are photographed, drawn and noted, and the hole is filled in after the dig. Nothing leaves the continent (answer 8). Decided.
- **MF7 Rare ones.** Rarity is the whole reward; the rarest belong to special places and oddities. No crystal or fossil gives stats. Decided.

**Fixed collection lists, decided 24 Nov.** The first full lists are in the Sheet "Crystals and Fossils" (archived Claude artifact): 50 crystals in 8 host-rock collections plus 2 unique ones (the Listening Stone, the Chaotic geode, renamed by the user from Aurora geode), 41 fossils in 8 layer collections plus 1 unique one, each with an invented name and a Latin-like name (MF5), a real model kept for design only, and the fields below.

- **CF1 Collections.** Minerals › limestone, granite and shield, basalt, volcanic glass and ash, sandstone and desert, schist and marble, salt pans, geothermal (6 each). Fossils › reef limestone, lagoon limestone, marine shale, delta sandstone, volcanic ash, river gravels and badlands, coal-swamp beds, cave deposits (3–6 each).
- **CF2 Once per world.** At world generation each entry is placed once, in a cell of its host rock or layer, at a spot of its exposure kind (outcrop, scree, river cut, cave, inside a nodule, vent rim, bedding surface). If the world has none of its host, the entry is absent, and the collection shows "x of y present in this world".
- **CF3 Rarity sets how hidden it is.** Common: in a large host area, at the surface, seen by Look at plain clarity. Uncommon: needs Observe and good light. Rare: hidden (inside nodules that must be broken, in caves). Very rare: a special exposure (deep cave rooms, ledges, or revealed only after a flood, a rockfall or a thaw, MF3). Unique: tied to one special place.
- **CF2a Placing them (slice 5, user, 20 Dec).** Host rock from the four rock kinds plus ground and terrain style: schist and marble in folded mountain belts (crystalline with a strong tectonic strike, in mountain country), granite and shield on the rest of the crystalline rock (accepted proposal). Entries of one collection keep apart from each other (accepted proposal). The uniques wait for the special places and are tied to one each. Entries found only after a flood, a rockfall, rain or a thaw (FS-006, FS-011, FS-017, FS-022, FS-032) are not placed at world creation: the world keeps the zone where their event can reveal them, and when such an event happens there in play, a chance per event places them (user: placed at random beforehand they would likely never be revealed); the event side belongs to the live world, later.
- **CF4 Finding and keeping.** Crystals: a hint on one cell, a collect action (rock hammer for nodules), analysis at camp with the hand lens adds the analysis facts (MF6). Fossils: a hint, then the excavation mini-game at the listed dig level (FX6); never carried.
- **CF5 Multiplayer (decided: the proposal).** A fossil stays in the ground, so every player can dig and record it. A crystal is taken: should it then be gone for the others (true to "each exists once"), or should each player have their own copy of the crystal list (fair, but less true)? Proposed: gone for the others, but the empty spot shows "taken by an explorer" and still counts as *seen* in their collection, without the analysis facts.
- **CF6 Moddable.** The lists are data files (MD1): a mod can add entries, collections or exposure kinds.

**Fossil excavation mini-game (user, decided 23 Nov).** A personalised dirt zone with a grid overlay. The player picks a grid square and removes its first layer of dirt; a dirt-coloured gauge shows, square by square, the layers gone through. Analysis gives the nature and composition of the dirt and a hint on how promising it is; the player can keep digging following that information. The layer just above a fossil part must be removed with the brush, or the part is damaged. Once a part shows, the player draws its contour, without touching the part but inside the square, or the part is damaged. The fossil's level is set by its number of parts, its dirt layers and the grid size (resolution). At the end an excavation score is set and recorded; the fossil information and the EP depend on the score. The fossil is checked in the collection even if it was destroyed or heavily damaged (finding and trying are rewarded).

**Fossil excavation: details, decided 24 Nov.** Fills the gaps of the user's design; each term with its game effect.

- **FX1 The dig site.** A fossil spot is found by Observe on fossil ground (MF2: sedimentary outcrops, badlands, eroding banks, riverbeds), as a "bone fragment" or "shell imprint" hint on one cell. Opening it shows the dig zone: a top view of the ground, 2 to 4 m wide, with its own soil look (the personalised dirt zone) and the grid over it.
- **FX2 Layers.** Each square has its own column of layers, 3 to 8, from the place's rock: topsoil, sand, silt, clay, gravel, marl, ash, and the fossil-bearing bed. Layers follow the ground (a sloping bed is deeper on one side), so neighbours help guess. Each layer has a colour (shown in the gauge) and a hardness that sets the time per removal (soft sand \~2 game min, hard marl \~8).
- **FX3 Tools.** Trowel (the existing digging tool GM-023): removes one layer at full speed. Brush (new item GM-066 Field brushes, light, breakable): removes one layer at a third of the speed and never damages. Using the trowel on the layer just above a part damages it (a chip: −20% of that part's state, more on hard layers). Breaking through with the trowel into the part's own layer is a crack (−50%).
- **FX4 Analyse a square.** A short action (\~3 game min): names the next layer down ("grey clay, fine") and gives a hint of how promising the square is, worded cold / warm / hot ("sterile gravel", "bone grit in the matrix", "stained clay, a bone is close"). Hot = a part is in the next 1–2 layers of this square; warm = in a neighbour square or deeper. The hint is honest but can be vague ("warm" never says which neighbour). No skill (MF3).
- **FX5 The contour.** When a part shows, the square zooms in and the player draws a closed line around it with the mouse, inside the square. Touching the part = damage along the touched length. Tightness = part area ÷ area inside the line: a tight line around a complex shape scores high; a loose box scores low but safe. One try per part; it can be redrawn once at a time cost.
- **FX6 Level.** Level 1–5 from the parts (2–12), the layers (3–8) and the grid (4×4 coarse, easy → 10×10 fine, more squares to read). The level is shown after the first Analyse; rare fossils (MF7) are level 4–5.
- **FX7 Score.** Each part: found 40 + intact state × 30 + tightness × 30 (0–100). Excavation score = the average over all the fossil's parts (parts never found count 0). Bands: 85+ Excellent, 65+ Good, 40+ Fair, 15+ Poor, below Damaged. Time does not lower the score (contemplative), it only costs game time, food and light. The best score per fossil is the one kept.
- **FX8 Rewards.** Collection tick on the first part found, whatever the state (user). Encyclopedia: the more of the score, the more facts (name and layer at any score; shape and age guess at Fair; full drawing and links at Good; a rare remark at Excellent). EP = fossil level base × score (minimum 10% for the find). Then the record is made (photo, drawing, notes, LD-003) and the hole filled (MF6).
- **FX9 Time and conditions.** A dig takes 1–6 game hours and can be left and resumed (the site keeps its state). Rain turns open layers to mud (slower, brush only); frost hardens them; dark needs a lamp. A camp beside the dig is allowed.

## Encyclopedia and collections (16 Nov)

**Decided (user).**

- Meeting a new species (animal or plant) opens or updates its encyclopedia entry with what was learned. The more interactions, the more the entry fills.
- An entry can be partial: an animal known only by its footprint is shown with **????** for its name.
- Collections update with the encyclopedia and show a status per branch, for example **Fauna > Mammals > Tundra > 1/8**.
- A species counts in a collection only once the classification it needs is discovered. An animal known only by its footprint, with neither its type nor its name, does not count.

**E1 · An entry is a set of facts.** Each species has the same slots, taken from the species database: signs (track, droppings, call, marks), group (mammal, bird, tree, fungus…), name, Latin name, habitat and height range, activity time, season events, diet, size, behaviour, danger, food value (meat, edible parts), toxicity, medicinal and other uses, lookalike. The entry shows its slots filled so far (for example 5 of 14) and grey slots for the rest, so the player sees what is still to learn. Decided.

**E2 · What each interaction teaches. Decided.**

- Finding a sign (track, droppings, call, feeding marks): opens the entry as **????** with that sign. Tracking skill can read the group from it ("???? · hoofed animal").
- Observing from afar: group, size, behaviour, activity time; the name if the skill or a known lookalike allows it.
- Seeing it again in other places, hours and seasons: habitat, height range, activity, season events.
- Close encounter, hunting, fishing, butchering: diet, danger, food value.
- Plants and fungi: seeing gives group and look; picking and handling gives the name and the edible parts; the known effects come from eating (risky) or from study.
- Study at camp (the analysis already decided): turns notes into the Latin name and the links between species (predator and prey, lookalikes, who spreads whose seeds).

**E3 · The name shown.** Nothing known but a sign: **????**. Group known: **???? · hoofed animal** or **???? · mushroom**. Name known: the descriptive name; the Latin name appears after study. A wrongly identified lookalike stays wrong in the entry until the player learns the difference (the risk of the "?" → category → species chain). Decided.

**E4 · Collection rule.** A species counts in a branch (Fauna or Flora > group > biome) once its group and name are known and it was met in that biome. One species living in several biomes counts in each biome where it was met. The total of each branch (the 8 in 1/8) comes from the species database for that biome. Decided.

**E5 · Question: specimens.** The database lists keepsakes (shed antlers, feathers, pressed flowers, shells, pellets). Should they form their own collection beside the species collection (for example Specimens > Feathers > 3/11), or only add a picture to the species entry? Decided (yes): specimens form their own collection beside the species collection.

**E6 · Question: whose knowledge.** The encyclopedia belongs to the character (each player learns for themselves). What a new character keeps after a death was open: keep the encyclopedia, keep only part of it, or start over? Decided: nothing is passed on after a death. The new character starts with an empty encyclopedia and empty collections. Lore: the character's database is encrypted and dies with them.

**Catalog of performed structures (user, decided 24 Nov).** Every performed structure (summits, caves, rapids, and the like) has a page that shows and lets the player consult: its completion score, the success of the progression (0% catastrophic, 100% flawless), its topo, a description and its location, plus anything else useful. In multiplayer, each known structure has a small leaderboard that can be consulted.

**Catalog: details, decided 24 Nov.** Fills the gaps of the user's catalog; each term with its game effect.

- **CT1 What gets a page.** Fixed structures that can be *performed* from start to end: summits, caves, climbing ways, couloirs and mixed ways (MO1), canyons, ridges (A to B), rapids of grade II+ (KC10), named glaciers (crossed or topped), fossil digs (FX). A page opens at the first attempt, even a failed one; it is "performed" at the first completion.
- **CT2 Completion score (0–100).** One rule for all types: every step, obstacle or check along the way gives a value (reflex grades Perfect 1, Good 0.7, Poor 0.35, Miss 0; auto-resolved steps count 0.7, clean ones 1). Score = 100 × the average, then minus 5 per fall, 10 / 20 / 40 per light / serious / critical injury, 3 per item lost or left behind, 15 if the rig had to rescue; never below 0. Labels: 0 Catastrophic, 1–29 Rough, 30–59 Shaky, 60–84 Clean, 85–99 Fine, 100 Flawless. Fossil digs use their own excavation score (FX7).
- **CT3 Progression.** A retreat or an escape is an attempt, kept with how far it went ("reached 70% of the way") and its score so far. Caves also show a **survey completion** bar (share of the known cave surveyed), separate from the trip score.
- **CT4 The page.** Name (generated, plus the player's own name from the paper map, JN4), type and grade; **location** (height, coordinates on the paper map, a "show on map" button); **topo** drawn from what the character recorded: cave survey plan and elevation, climbing-way face with the line climbed, ridge profile, canyon side strip, rapid sketch with the line run, summit route on the map; unknown parts dashed; **description** written by the journal generator from the structure's data (rock, length, height, features, hazards); **stats** (length, height gained, pitches, drops, obstacles); **attempts list** (game date, season, weather, water or snow state, gear carried, time taken, score, how far); best score and first completion; photos taken there; link to the journal page; the player's own note.
- **CT5 Knowledge rules.** Only what this character saw and did (nothing leaks): a topo is built from the character's own survey or sketch. The catalog belongs to the character and is lost at death like the encyclopedia (E6); the world keeps the traces (equipped ways, cairns, paths).
- **CT6 Leaderboard (multiplayer).** On a structure the character knows: the top 5 and the character's own rank, each line = explorer name (passport: first and family name), best score, time, game date, completions; a "First" mark for the first completion in that world; dead explorers stay, marked †. Kept in the host's world save (the simulation owns the truth, so scores are not editable by clients) and updated when a player is connected. A setting hides all boards for those who want a quiet game. No Mind effect (it is not meeting another player, MP4). No board for glaciers (user, 29 Nov): each crossing has its own start and end points, so attempts are not comparable; the glacier page stays in the catalog as a personal record.
- **CT7 Where.** Book button › Catalog tab, beside Journal, Encyclopedia and Collections, filtered by type, region and status (attempted / performed / flawless). On the map, Look on a known structure gives a short line, and a click opens its page.

## Multiplayer, field science and Exploration Points (20 Nov)

**Aspect 1 · Multiplayer.** Newly opened by L4 (another explorer is another player); not designed yet.

- **MP1 One world, separate landings.** Players share one world seed; each lands by their own helicopter at a different place. No lobby: meeting another player is an encounter.
- **MP2 Finding each other without GPS.** Positions are never shown (L7). Players find each other through signs: cairns, written notes, tracks, a tent seen from a ridge, a short-range radio that only works in line of sight (from a summit or a ridge).
- **MP3 Shared traces.** Ropes, anchors and depots left in a site (HO4) stay for the others. Two players who meet can copy each other's map and encyclopedia entries: knowledge is what they trade.
- **MP4 The land and groups.** The land accepts lone explorers: two travelling together is fine, a larger group lowers the acceptance of all of them (L5). Decided (user, 20 Nov), changed: meeting another player hurts the Mind (sanity), so it is better to keep apart. Players who force themselves to stay together see the penalty shrink over time down to zero. When a third player joins, the penalty is bigger, in proportion to the size of the group, and can still be overcome the same way.
- **MP5 Asynchronous first.** Start with traces only: other players' cairns, notes, ropes and depots appear in your world, without meeting live. Live meetings come later. MP1–MP5 decided (user, 20 Nov).

**Multiplayer: details (user, decided 28 Nov, with changes in MS5 and MS7).** Builds on MP1–MP5, GM1 (self-hosted), hosting and build order (the host opens a port, no central server), pause (none in multiplayer, R = 4), the offline rules, MD8, CT6, BD10, CD4, PN8 and the network notes.

- **MS1 Two ways to host.** The same game runs either as *host and play* (a player opens their world to others from the menu) or as a *dedicated server* (no window, for a PC, a home server or a rented machine that stays on). Both use one port, set in the settings; the README explains port forwarding. No account and no central list exist.
- **MS2 Invite code.** The host copies one invite code (address, port and world code in one string) and sends it however they like. Players paste it in Multiplayer, or pick it from their own list of saved servers. On a home network, servers are found without a code. The "server list" of MD8 is this saved list.
- **MS3 Joining.** Connect, then a world page: world name, host, game date and season, players known to the world, its rules (permadeath option, mature setting, boards on or off), and the mod list with differences marked (MD8). Missing data mods are downloaded from the host; scripts need the player's consent (MD8). Then: start a new character (creation as in solo, own helicopter landing, MP1) or continue the character already in that world.
- **MS4 Who you are.** On first launch the game makes a private key on the player's computer; the server knows each player by its matching public key and keeps their character under it. No password and no account. The key can be exported and imported from the settings (a new computer, a backup); a lost key means the character in that world cannot be reached again.
- **MS5 The clock while the server is off.** Decided (user): when the server is off, the world is frozen. The owner loads the last server save and launches the server; every clock, timer and background routine (weather, seasons, tides, needs, offline rules, locks such as BD10 and CD4) restarts from where the save stopped. Time while the server is off does not exist for the world, so the one-week locks count only time with the server running.
- **MS6 The server owns the truth.** Players send intents (move to, act), the server resolves them, as the simulation already owns the truth (CT6). Reflex checks are timed on the player's computer and checked by the server within a latency allowance (RX). The slow pace makes up to about 300 ms comfortable. A lost connection follows the offline rules (decided).
- **MS7 Host powers.** Password or list of allowed keys, kick and ban by key, maximum players (set freely by the host, user: maps can be huge, so the only limit is the host computer), boards on or off, scheduled restarts. World rules are fixed at world creation. The host cannot edit characters, move them or give items; when the host plays, they are a player like any other.
- **MS8 Traces first (MP5).** Cairns, notes, ropes, anchors, depots (CD4), named places (PN8), crates (BD10) and death sites (DN2) left by others appear in your world; they are seen only when the character sees them (L7, no positions).
- **MS9 Live meetings (later stage).** Two characters in sight make an encounter (MP1) with the Mind rule (MP4). Between them: talk (text shown above each character, within earshot only), hand over items (both confirm), copy maps and encyclopedia entries (MP3). The short-range radio (MP2) carries text in line of sight. No global chat, since positions are never known. No harm between players (decided).
- **MS10 Saves and versions.** The world save lives on the host, backed up every game day (the last 7 kept). A world moves to another host by copying its save folder; keys keep the characters. Server and players must run the same game version and the same mod versions; a mismatch gives a plain message naming what differs. Boards (CT6) belong to each world; there is no board across worlds.

**Aspect 2 · Field science and photography.** The lore says the land accepts scientists, poets and photographers: their work becomes play. Parked (user, 20 Nov): too early, to come back to later.

- **FS1 Instruments.** Camera, notebook (notes and sketches), sample kit (rock, plant, water), and simple measures: thermometer, compass, clinometer, the watch's altimeter.
- **FS2 The right instrument for each fact.** Encyclopedia slots (E1) open with the matching method: a photo for an animal's behaviour, a sample for a mineral, a measure for a summit's height, a sketch for a landform.
- **FS3 Photo mode.** Framing a subject in sight; quality depends on light (the light tiers, golden hour), distance and the subject. The best photos go to the journal and the collections.
- **FS4 Field reports.** Photos, samples, maps and notes are sent through an exploration computer or handed over at the yearly helicopter, and earn Exploration Points.
- **FS5 Care and weight.** Samples weigh, photos use battery and storage, notebooks get wet, delicate samples break in a fall.

**Aspect 3 · Exploration Points economy.** EP exist but what earns and spends them is not set.

- **EP1 Earned by knowledge, not goods.** Decided (user, 20 Nov): points of interest discovered, surface map coverage, successful survival actions, encyclopedia and collection entries, site surveys (partial, total, room by room, etc.), events, oddities, etc.
- **EP2 Each thing pays once.** Decided (user, 20 Nov), changed: earning is absolute and one-time: each thing earns once, never again, and there is no daily reward.
- **EP3 What EP buy.** Balloon drops (gear, food, batteries), services of exploration computers (weather forecast, battery charge, a hint about an encyclopedia entry), items from automated distributors. Decided (user, 20 Nov): balloon drops must be extremely expensive; gear and items are priced by how critical they are.
- **EP4 In step with the lore.** EP are the countries funding science, not trade: earning them never lowers the land's acceptance; hoarding goods still does. Decided.
- **EP5 Solo score.** In solo mode, the EP and feats of each year, counted at the helicopter, are the score of the run. Decided.

**Balloon drops: base rules (user, decided 24 Nov).** Called from the camp device (the computer at camp), paid with EP. The drop target is a free cell next to the camp. The balloon can drift. Delivery takes from 8 game hours to 4 game days, so the player must plan and be patient. In multiplayer, a drop is locked to the player who ordered it for one real week. If, after a death, the player creates a new character in the same permanent world (solo or multiplayer), the dead character's drop opens automatically.

**Balloon drops: details, decided 24 Nov (crate rule changed by the user).** Builds on L8 (unmanned balloons, subject to chance), EP3 (extremely expensive, priced by criticality), the drop crate (30 points), JN5 (the news ticket), the decided world clock (paused only by the solo pause option) and the item sheet (Source column, EP price). Each term with its game effect.

- **BD1 Where to order.** The camp device is the rig's terminal, usable once a camp is set (camp or base camp, not a bivouac). Exploration computers found in the world (EP3) can also take an order, for a drop zone next to them.
- **BD2 What can be ordered.** Every item whose Source includes "Drop" in the item database. Never: the rig, lore items, field-built items, found-only items. One order = one crate: up to 30 points of volume and 40 kg.
- **BD3 Price.** Sum of the items' EP prices plus a flight fee (proposed 150 EP) plus 2 EP per kg. Extremely expensive on purpose (EP3): a drop is a planned event, not a shop. The order screen shows the total before confirming, and the EP are paid at once.
- **BD4 Delivery window.** The flight time is drawn between 8 game hours and 4 game days (user), shown as a window ("between day 41, 14:00, and day 43"). Storms on the way delay it; the window updates as the weather changes. The clock runs offline, so a drop can land while the player is away.
- **BD5 The drop zone and the landing ellipse.** At order time the player confirms the zone (the free cell next to the camp). The map shows a landing ellipse around it, drawn from the forecast wind at arrival; it grows with the wind and shrinks with Weather skill (better forecasts).
- **BD6 Drift.** The real landing point is drawn in that ellipse from the actual wind: calm 0–200 m, windy 200 m–2 km, storm up to 5 km. The terrain where it lands matters: open ground (fine), forest (the crate hangs in a tree: a short climb or cutting the lines, Climbing or Crafting), water (the crate floats: it drifts with the current until it beaches), a ledge or a cliff (a climbing way to reach it), a glacier (crevasse risk around it).
- **BD7 Finding it.** The crate carries a short-range beacon (line-of-sight radio, as decided for players, MP2): the rig shows its direction within about 3 km. Beyond, it shows only when seen. A landed balloon envelope is visible from far in clear weather.
- **BD8 Lost flights.** A small chance that the balloon never arrives (about 3% in good weather, 15% if a storm crosses its path); a news ticket says so, and half of the EP are refunded. Lore: the land does not always let things in.
- **BD9 The crate.** Waterproof and animal-safe (World containers). The crate can never be carried, by anyone (user, 24 Nov): once it touches the ground, the land fixes it there (a crate in water drifts until it beaches, then it is fixed). Opening is a short action. The empty crate can stay as a cache (30 points); the envelope and lines can be salvaged (canvas as a tarp, lines as cord; Crafting step 20). What is left behind decays slowly; packing it out keeps the land clean.
- **BD10 Locks (user rules made exact).** Multiplayer: the crate is locked to the ordering player for one real week; others see it but cannot open it; after the week anyone can open it. After a death: pending flights still land at the old zone; when the same player starts a new character in the same world, every crate of the dead character opens automatically (in multiplayer it then follows the normal rule after the week).
- **BD11 Limits.** One balloon in flight per character at a time. Landing frightens nearby animals (their patch moves, as decided). Each crate carries the fax-like outside news ticket (JN5).

**Drop crate lifetime (user, decided 25 Nov).** A balloon drop crate breaks down and disappears 1 game month (1 real week) after landing, full or empty, so crates do not pile up on the map in multiplayer. A new drop landing on the same spot as an older crate destroys the older one, full or empty.

# Part VI · Look and interface

## Visual style and interface

- **UI redesign pending (user, 21 Dec).** The user is working on a new design and theme for the interface (panels, menus, frame, colours): the interface look below and in "Game UI" is no longer the base for new UI work, and a separate section will hold the new one when it comes. The fonts stay the same. Maps, close-ups and the other map-like views keep the look already decided (this section's map grammar, colours and cartographic conventions). In-game images (photos, encyclopedia plates, animals, flora and the like) keep the engine and content already described but get a slightly different rendering style the user is developing.
- **Direction of the new interface look (user, 23 Dec, TRANSMISSION 493).** Chosen together with the user. The PDA feel stays, perhaps with the placement decided in "Game UI". Buttons and borders have relief, in the manner of Fallout 2 or an old window system, and can carry a discreet 8-bit texture of few pixels, or something less retro with personality. Base colours stay dark and fit the mood. The text's font, colour and style may change, and other fonts may be tried (this opens the "fonts stay the same" of 21 Dec). 26 mock-ups to choose from (Proposed) are kept outside the repository, in `style-reference/interface-styles`.
- **Base of the new interface look: Zone detector (user, 23 Dec, TRANSMISSION 496).** Grimy grey-green plastic, dark screens with red read-outs, titles on label tape. IBM Plex Mono for everything functional; EB Garamond for the title screen and everything literary. The red of the text is lighter than in the first mock-up. Gauges are a ruled scale with a sliding cursor in the status colour. Borders of boxes and screens are thin; buttons keep their relief. An observation history shows the latest Look and Observe lines with their time.
  - **Placement (user, 23 Dec, TRANSMISSION 497; replaces the bottom-right block of "Game UI").** Surroundings top left with Legend under it; statuses top centre; Condition top right; Observations bottom left; actions bottom centre; bottom right, one box with the ten buttons in two rows (Stats, Rig, Wear, Hands, Bags / Book, Log, Settings, Centre, Zoom), the same surface as the folded Observations. First built over the sandbox's test map (user, 24 Dec, TRANSMISSION 529, 530): the compass with the wind's and the sun's arrows is in Surroundings; what has no value yet stays empty and what does not work yet is greyed with the milestone that brings it. Proposed (Claude): in a narrow window the ten buttons lose their icons, then Observations and the ten buttons go above the actions.
  - **Details (user, 23 Dec, TRANSMISSION 497).** Text in a golden yellow (user, TRANSMISSION 498, kept 499; light red before), thin borders (panel 4 px, screen 2 px at 1600 × 900). Box titles are bigger than the text, with spaced letters, on worn label tape with a visible texture, cream by default (user, TRANSMISSION 499; acid yellow before). Text and boxes stay small to leave room for the map.
  - **Settings (user, 23 Dec, TRANSMISSION 497).** The player can change the text colour, the border colour, the colour of the title tape (TRANSMISSION 498), the interface size and the place of the boxes by click and drag. In the game since 23 Dec, except the place of the boxes, which comes with the game screen that holds them.
  - **The book (user, 23 Dec, TRANSMISSION 497)** lies in a deep casing, as if stored in a box.
  - **Statuses (user, 23 Dec, TRANSMISSION 498).** The row at the top is split by type (environment, self and so on), with at least five colour nuances by strength and kind of effect.
  - **Floating text of the character (user, 23 Dec, TRANSMISSION 498)** sits under the cross, in gold (user, TRANSMISSION 499), and must stand out clearly from the map.
  - The look is approved for building (user, 23 Dec, TRANSMISSION 499). Details built as in the fourth mock-up (Proposed; the user can still change them): status groups Environment, Self, Movement and Gear, an empty group being hidden; one scale for statuses and needs: helps a lot #3FE3B0, helps #9AD455, neutral #A9C6D6, to watch #FFF36B, hinders #FFAB2E, harms #FF6A3A, critical dark text on #FF2F55; each level also has marks (one or two up, a square, one to four down) so colour is never the only sign; without room, the mild states keep only their symbol; thoughts with a dark outline. Text colours Gold (#F7CF46 on near-black), Light red, Orange, Green, Cyan, White or a free one, made lighter when it would be hard to read; border colours Grey-green, Graphite, Blue, Rust, Olive, Plum or a free one, which gives its hue only so the casing stays dark; tape colours Cream, Acid yellow, Orange, Red, Green, Blue, Black or a free one, with dark or white letters by its lightness; size 70 to 130 %; boxes snap to edges and to each other, stay on the screen, move with the arrow keys too, and can be reset; the Observations box shows the newest line first and folds; passing thoughts, journal pages and place names count as literary, the Log stays in the interface font.
- **In-game image style base (user, 21 Dec).** The base for rendering in-game images (photos, animals, flora, encyclopedia): a retro-console look made from a picture. Shrink it to 192 px wide (box average), reduce it to 64 colours (4 even levels each of red, green and blue), add a 4×4 ordered (Bayer) dither at a quarter strength so the pattern shows only where two shades meet, and show it with hard square pixels (no smoothing). Reference picture kept locally outside the repository (a photo, never committed). A starting point the user will refine.

Topographic map grammar plus an instrument look, in a retro-futurist frame: graphite panels, cream white, cadmium orange and electric blue accents. Mockups live on the Map Style Mockups canvas (archived Claude artifact).

| Role | Color |
| --- | --- |
| Graphite (frame) | #1C1E22 |
| Cream white | #EFE6D2 |
| Cadmium orange (player, trail, alerts) | #E8632B |
| Electric blue (route, selection, instruments) | #2F7DF6 |
| Contour / index contour (day) | #B98A63 / #8A5232 |
| Water line / fill (day) | #2F6FB0 / #C3DCE4 |

- **Day field map**: cream paper, brown contours (20 m, index every 100 m), cliff hachures, blue water by flow width, green vegetation tints and tree symbols, marsh dashes.
- **Night instrument map**: glowing blue contours on graphite; shorter viewshed.
- **Biome extensions**: dune sand, salt flat, snow, glacier ice, tundra, rainforest, basalt, peat bog.
- **Type**: changed 29 Nov (map overlays review): two fonts only, IBM Plex Mono for data and UI, EB Garamond for names; no italics on the map; aliases in orange.
- **Symbols**: player cross, cave, spring, ford, camp, hut, forage "?" (unknown, category, faded), hunting zone, cairn, site marker, shaft, well, squeeze, aven, cache, survey station.
- **Fog states** visually distinct: visible, remembered (veiled), glimpsed (faint), unknown (blank paper).
- **Screen**: map left, side panel right (time, weather, condition gauges, current cell, actions with time cost, journal); header with plate and time; footer with scale and legend.
- Never rely on color alone: patterns, line styles and symbols also carry meaning.
- Everything is drawn as vectors; rendered tiles are cached at a few zoom levels; fog and trail are overlay layers.

### Cartographic conventions

The map follows Swiss and IGN 1:25 000 sheets: clean land-cover areas, relief by contours and a light hillshade, no drawn crest lines.

- **Contours never stop:** brown on soil, grey on rock, blue on ice; every fifth is thicker. They are left out only on water and on faces drawn as cliffs. Intervals: 20 m in mountains, 10 m in hills, 5 m on plateaus and lowlands, 2 m in karst detail.
- **Rock:** cliffs as a line with teeth pointing downhill, scree as dots, boulders as small triangles.
- **Forest density:** dense, ordinary and open woodland by tint and symbol spacing; conifer triangles, broadleaf circles, tropical dots. Density will drive travel speed and sight range.
- **Legend button:** each map has a legend listing only the symbols it actually uses.
- **Labels:** waterfall heights are the lowest priority and are dropped when they would cover another label; every label stays inside the sheet.
- **Drawing order:** stream lines, then lakes and the sea over them (a river stops at the shore), then river water over the coastline (no shore line across a river mouth), then waterfalls.

## Game UI (16 Nov)

**Decided (user).** PC is the main development target for now (phone later). The map view is the key: the interface sits on the sides, grouped and compact, with small, sharp (not pixelated) console-like type and icons. This replaces the earlier screen layout (map left, side panel right).

- **North arrow**, always pointing up.
- **Wind arrow** showing the wind direction over time; red when the character is exposed, green when sheltered.
- **Status badges** (the needs: food, water, heat, exertion, exhaustion, Mind), going from red to green.
- **Gear badges**: buffs or functions given by equipped gear.
- **Movement badges**: boosts and afflictions on movement.
- **Clock** and **temperature** indicator.
- **Surrounding sound** information.
- **Buttons:** Note (draw on the game map), Map (the whole discovered map), Move (confirms a multi-segment move), Observe, Actions (opens the list of actions).
- **Right-click** opens a context menu tailored to the clicked target (Fallout style); actions whose conditions are missing are shown but refused, distance to the target included.
- **Buttons:** player stats, bags, rig, wearable equipment and handheld items.
- **Legend** opened by a small floating button in a corner.
- **Observe:** now named Look (see Look, Observe, Analyse below): hover with the debounce already set, or right-click > Look. Right-click is the default; the choice is in the settings.
- **Status pop-ups:** each new status (exposed, sheltered, poisoned, hot, and so on) pops up in small coloured text next to the character, then rises and fades. On by default; can be turned off in the settings, since the badges already show it. First mockup (with the proposals U1 to U8 shown): Game UI design canvas (archived Claude artifact).
- **Passing thoughts (user, decided 26 Nov):** short text lines pop up over the cross that stands for the character, like status pop-ups but in another colour or in italic, to fill moving actions and waiting times. The same lines can also show under the progress bar of long actions, beside the action steps and statuses already shown there. Details: card "Passing thoughts: details" below.

**Passing thoughts: details (decided 26 Nov, with the user's change).** Builds on the user's rule above, the status pop-ups, the writing standard, the journal (JN1, JN2), the tone ladder (LM3), mature themes (MT1-MT5) and the encounter library (EC10).

- **PT1 Look.** Italic, in the interface colour chosen in Settings (Amber by default), a little paler; never in the status colours (red to green stay for statuses), so a thought is never mistaken for a status. One line over the cross, 12 words at most (PT8); it rises and fades more slowly than a status pop-up (readable for about 4 to 6 real seconds). A status pop-up always comes first: a thought waits or is dropped.
- **PT2 When.** A thought is triggered, never periodic (user, 26 Nov): by the situation (a need or condition changing stage, the weather or light turning, an action starting or reaching a step, a wait beginning) or by a structure or object coming near (a named feature first seen, a river bank, a cliff foot, a lore place, a cairn or path, an animal patch or sign, a forage marker, a carcass, a hot spring, a cave mouth). The trigger list is kept with the text library. Thoughts can show during big-map moves, blocking actions, camp chores, waits, and moves and rigging in detail maps. Never during a reflex check, an encounter, a climbing move or an open menu.
- **PT3 How often.** The 45 to 90 real seconds are a debounce, not a timer (user, 26 Nov): when several triggers fire close together, one thought shows and the others wait or drop; nothing appears without a trigger (silence first, as with music, MU1). Setting: often / sometimes (default) / rare / off, read as trigger sensitivity (how many triggers may speak). Off hides every thought, not only dark ones; the LM6 rule on dark themes is unchanged.
- **PT4 What they are about.** Only things the game already knows: what is in sight at its current clarity (Look facts), the weather and the light (sharper with Weather steps), needs and conditions at their current stage ("Feet are wet. Again."), the action under way, a named place seen for the first time (and a lost team's name for it, LP7c), the situation and traits (about 1 line in 4, as in "Background in the narration"), news tickets and the people left behind (CB6 answers), the LM3 ladder at low Mind, and mature lines only when MT2 allows them.
- **PT5 Truth.** A thought is the character's voice, like the journal: opinions, worries and jokes can be wrong. It never states a fact the character does not know, never reveals anything hidden (an unseen crevasse, a hidden place, a hidden trait) and never gives a number the interface does not show. A guess reads as a guess ("probably", "looks like"): the game never lies (Q33).
- **PT6 Under the progress bar.** A long action shows its name, its step lines (for example "Placing the spit, 2 of 3"), its status changes, then one thought line in italic below them. The thought changes at most once per step.
- **PT7 Kept or not.** The last 20 thoughts can be read again in the Log popover, in italic, for the ones missed. The dusk journal draft (JN2) may use one of the day's thoughts as raw material. Nothing else is stored.
- **PT8 The library.** Written by Claude at build, like the encounter cards (EC10): lines tagged by context (activity, biome, weather, hour, season, need stages, Mind band, situation, traits, skill steps, recent events), with small slots (place name, species, weather word) and written variants. Target lowered to about 1,000 lines (user, 26 Nov), more only where repeats show in play; a line does not come back for about 30 real days. The writing standard and the style notes apply. Style of thoughts (user, 26 Nov): simple, like the barks of Fallout and isometric RPGs: first person, status and mood first, descriptive or passive, natural speech ("I can't feel my fingers.", "Wow. Wind's deadly tonight.", "It's getting dark, I need to find a spot.", "Damn, I've put out two cups again."). No orders to oneself ("Find a spot", "Stay sharp" sound patronising) and no one-word sentences ("Summit."). Mostly 2 to 10 words, 12 at most; comparisons rare, "like a" allowed. Fewer lines are fine if each one says the state clearly.
- **PT9 Multiplayer.** Each player sees only their own thoughts; nothing is shown over other players' crosses.

**Filling the wait (decided 27 Nov, with the user's changes).** For blocking actions (1.5 s real per game minute, 3 to 60 s real) and waits. Builds on PT6 (progress bar with action name, steps, statuses and one thought line), the passing thoughts, the art direction (AD1, flat vector, interface colour; AD9 generated at build, moddable), MU2 (live soundscape) and OB 20 (a big animal in sight stops the walk). Prefix FW.

- **FW1 The wait panel.** A small panel just above the bottom centre of the map: the action icon on the left, the action name and its step line, a thin progress bar with the game time left ("about 40 min") and the real time left in small type, the thought line in italic below (PT6). It never covers the character.
- **FW2 Animated icons.** One small looping icon per action family, 32 to 48 px, line drawing in the interface colour, 2 to 4 tones like the AD1 style, a loop of 1 to 2 s, made as vector frames at build (SVG with CSS or a sprite sheet, not a GIF, so it stays sharp and takes the interface colour). Families: make camp (tent rising), cook (pot with steam), boil water, collect wood (branches gathered), fire (flames rising), rig (rope and anchor), cross a river (waves and legs), swim, paddle, analyse (lens scanning), observe (binoculars sweeping), sleep (moon and slow breath), repair (needle or tape), craft (knife and cord), fish (line and float), snare (loop), dig (trowel), fossil (brush strokes), write the journal (pen), photograph (shutter), wait for weather (cloud and drops), ferry (bag going back and forth), order a drop (balloon), bathe (ripples and steam). Added after reviewing the doc for blocking actions without an icon (27 Nov): harvest a plant (IX3), gather at low tide (IX3, TD4), butcher (TH2), check the body (GC4), pack up camp, build a cairn, leave a cache (VC4), take a specimen (E5), salvage (CR 20), collect a rope and its anchors (cave unrigging), inflate a boat (KC1), give first aid (FA), dry gear by the fire (GS7), dry or smoke food (CO 30, CO 50), cut an ice hole (FI 40), study at camp (OA5), set a fish trap (GM-054), read a geyser (GT). 42 families in all, validated by the user 27 Nov (paddle, snare, butcher as a cleaver, rope as a spiral, ice hole, swim redrawn). Reference files for production: claude/ui/wait\_icons.js and claude/ui/UI\_RENDER\_METHOD.md.
- **FW3 Variations.** Two or three variants per family picked at random (a different pot, smoke drifting left or right, a fish that bites or not), plus a light layer from the moment: night (dimmer, moon in the corner), rain (drops), snow, wind (lines leaning). Mods can drop in their own icons (MD L2). Changes (user, 27 Nov): the icon for waiting out the weather shows only clouds, since the moment layer already adds the rain or snow; the journal pen stays on the sheet. Style (user, 27 Nov, after comparing both): rounded line icons (round line ends and joins, soft curves), as in the first prototype; the square retro-futurist set was tried and dropped. The full set is drawn for review before production; the icon style is a mod slot of its own, so a mod can replace the whole set (a retro-futurist set is a good candidate for a mod).
- **FW4 The map keeps living.** During the wait the map does not freeze: cloud shadows pass, the wind arrow turns, the light shifts with the clock, animal patches move on their hour, the soundscape goes on (MU2). Nothing new is invented for the wait; only what the world already does.
- **FW5 Thoughts during the wait.** The trigger rule stands (PT): a wait begins (S07), a step is reached (S06), a need changes stage, the weather turns. The debounce keeps them rare. Changes (user, 27 Nov): a short wait (under about 15 s real) carries one thought at most, since faster ones cannot be read; only a long wait (over 30 s) can carry two or three. One thought channel only: a thought shows either over the cross or under the progress bar, never both at once (under the bar while the panel is open, over the cross otherwise), and the thoughts of the wait share the debounce and queue of all other thoughts, so a triggered thought and a wait thought never overlap.
- **FW6 Interruptions.** A threat in sight (OB 20), a weather turn to M2 or more, or a need reaching a bad stage pauses the action with a short choice (go on, stop): the time spent so far stays spent, the progress kept.
- **FW7 Settings.** Animated icons on or off (a still icon instead), the thought line on or off; nothing shortens the action itself.

**Secondary screens (decided 27 Nov, with the user's changes).** Builds on the Game UI decisions (PDA look, interface colour chosen in Settings, bottom-right block: Stats, Rig, Wear, Hands, Bags, Book, Log, Settings, Centre, Zoom; key letters), VC3 (bags as rows with a points gauge), GS1-GS7 (meters, clothing slots, wetness), IX2 (two hand slots), skill families and progression (PG, steps), E1-E6 and CT (encyclopedia, collections, catalog), PP8 (passport book), NA4 (Questions), LP6 (found pages), MU7 (camp tracks), MD7 (mod panel), JG7 (journal draft). Prefix SS.

- **SS1 One window, over the map.** A secondary screen opens as one PDA window in the middle of the map (about 70% of it), the map still visible and alive around it; one window at a time, the same key closes it; Esc closes. Opening a screen never pauses the game; only the pause method of a solo world does (decided). Status pop-ups and passing thoughts stay visible above it.
- **SS2 Shared layout.** Title bar with the screen name and its key, tabs on the left when the screen has several, content in the middle, a detail pane on the right (what the cursor is on: numbers with their breakdown on hover, as decided for badges), and an actions row at the bottom. Change (user, 27 Nov): the actions row is a function-key bar in the manner of old computers and PDAs: boxed keys of equal width spread evenly across the window, each with its key and label, always visible, greyed with a reason when an action is not possible. Only text, lines and small icons in the interface colour; status colours red to green for states.
- **SS3 Bags.** Columns for each container carried (back pack, cave bag, dry bag, drum...) as rows of points with a gauge (VC3), weight below; the rig hold appears as a column only at the rig or at camp; drag and drop between containers, Hands and the ground; wet items marked with a drop; a filter (food, tools, rope, medical, collection).
- **SS4 Stats.** Left: name, situation, attributes (1-5), traits. Middle: the needs as 10-segment gauges with stage word and trend arrow, conditions and injuries by body part. Right: skills grouped by family, each with its level bar, current step and next unlock (decided). A tab for the passport. Change (user, 27 Nov): everything in strict columns (label, gauge, value, stage), each column aligned the same way on every row, numbers right-aligned.
- **SS5 Wear.** A body outline with the slots (GS6), each slot showing the item, its insulation and its wetness (GS7); body total for warmth and wetness; looks (AD) change from the detail pane at camp. Change (user, 27 Nov, final): the body view shows only the state of the body parts of IN1 (head, torso, arms, hands, legs, feet; the hands drawn left and right), each part filled faintly with its state colour (wet, cold, injured, fine) and shaped like the part, no squares. Equipment is a separate overlay: each worn item is drawn as a border that wraps around the body outline over the part it covers, one ring per clothing layer (base, mid, shell from inside out), so the number of layers reads at a glance; a wet item's ring turns water blue. Only the clothing slots of GS6 exist (no sleeves, no extra slots); the list beside the figure gives item, insulation and wetness. Validated render (user, 27 Nov): A-pose figure with separated parts, state fill at 0.35 opacity, equipment rings dashed. Reference files for production: claude/ui/wear\_body.svg and claude/ui/UI\_RENDER\_METHOD.md (the game only sets fill colours and shows or hides rings).
- **SS6 Hands.** Two hand slots (IX2) with what each holds and what it blocks (climbing moves need free hands); a quick swap list of the items that can be held.
- **SS7 Rig.** Rig state (it never breaks; event damage and repair, CR0), power and batteries, the hold (120 points) and the cool box, camp gear set or packed, and at camp the drop terminal (BD1) with orders in flight.
- **SS8 Book.** Tabs: Journal (pages by day, the dusk and morning draft to edit, JG7), Encyclopedia, Collections, Catalog, Questions (NA4), Found pages (LP6), Passports (PP8), Camp tracks (MU7); the Theories tab replaces Questions for the terminally online one. A search box and a "show on map" link on every entry with a place.
- **SS9 Settings and mods.** Settings as decided (GM7: visual, sound, graphics, interface colour, pause method shown read-only, passing-thought sensitivity, reflex options, keys); the mod panel (MD7) as its own tab. Log stays a popover (decided).
- **SS10 Phone and small screens.** The same window full screen, tabs as a top row, the detail pane below the content.

**Coloured keywords (user, 22 Nov).** In every game text (Look, Observe, Analyse results, journal, log, pop-ups, tutorial), bad, good and important keywords or notions are shown as coloured text, so they read at a glance. The three colours are set with the interface palette and stay consistent with the decided danger orange and water blue.

**Keyword colours: details (proposal 27 Nov, to review).** Builds on the user's rule above, the palette (cadmium orange for danger, electric blue for water and selection), the interface colour chosen in Settings (amber, green, cyan, white, red) and "never colour alone". Prefix KW.

- **KW1 The three colours, fixed whatever the interface colour.** Bad = cadmium orange #E8632B (danger, loss, injury, a need getting worse). Good = moss green #8FC46B (gain, healing, success, a need easing). Important = cream #EFE6D2 in bold (a new place, a new species, a choice that cannot be undone). Water words keep electric blue #2F7DF6 as decided. With the green interface colour, good switches to a pale lime #C9E48A so it stays distinct; with the red interface colour, bad gets a dotted underline as well.
- **KW2 Never colour alone.** Each keyword also has a weight or mark: bad words get a thin underline, important words bold, good words neither; a colour-blind setting adds small glyphs (▼ bad, ▲ good, ◆ important).
- **KW3 Which words.** Tagged in the data, never guessed: the text libraries carry markup ({bad:...}, {good:...}, {imp:...}), and the game tags stat words by itself (need stages, statuses, injuries, items lost or gained, EP).
- **KW4 How many.** At most two coloured words per sentence, one per passing thought; a whole sentence is never coloured.
- **KW5 Where.** All game texts as decided (Look, Observe, Analyse, log, pop-ups, tutorial, encounters, journal); in the journal and on paper documents (passport, tickets) the colours are softened to inks (rust, faded green, dark ink bold) so the page still looks like paper.
- **KW6 Settings.** Keyword colours on or off, colour-blind glyphs on or off.

**Text renders review (user, decided 29 Nov).** From the first render pass of the text surfaces (artifact "Text Renders", claude/render/text\_renders.html).

- **Keywords softer, never underlined.** Changes KW1: the keyword colours are softened (warm orange for bad, green for good, cream bold for important, blue for water, mixed toward the text colour) and no keyword is ever underlined, on screen or on paper.
- **No advice in game texts.** A text never gives advice that reveals a mechanic ("wet gloves would be a poor idea"). Such a line appears only when a skill gives that knowledge, tagged with the skill (for example REPAIR, from Repair 20), as a knowledge line, not as advice. Applies to encounters, Look, Observe, Analyse and thoughts. Refused options keep their reason (EC9).
- **Fonts are a setting, with defaults.** Settings has a font choice for the interface (default IBM Plex Mono) and for the journal (default EB Garamond). Journal fonts offered: EB Garamond, Spectral, Kalam, Patrick Hand, Special Elite. Final defaults (user, 29 Nov, second thought): EB Garamond for the journal and book pages, IBM Plex Mono for the interface; the other candidates stay offered in Settings. Printed documents (passport, tickets) keep their own fixed type.
- **Journal layout.** Compact text in short paragraphs (the day; the body and finds; the mind and the plan) with a small gap between them, no first-line indent and no ruled lines (user, 29 Nov). The passport seal carries the sender's name once around its ring.
- **Ticket.** The fax look stays, at a readable resolution.
- **Encounter eye.** The eye that blinks over the character is drawn in the player's cadmium orange, outline only, with no background; the stats strip under an encounter is laid out in even columns.
- **Alias.** The alias is only the name the player gives to a place (PN7), typed by the player, never generated; it is separate from the passport name (CB8). The passport carries no alias.

**Map overlays review (user, decided 29 Nov).** From the render pass of the map overlays (artifact "Map Overlays", claude/render/map\_overlays.html).

**Two rules for every map and planner (user, decided 29 Nov).**

- **Planners know only what was seen.** Every movement preview (big map, glacier, ridge, cave, canyon, any detail map) warns about, costs and marks only features the character has seen; nothing under the unknown ground (fog of war) is announced. What lies there is met on the way.
- **Text always on top.** On every map and view, text is drawn after all symbols and lines, never hidden under them; where texts overlap, the latest one drawn is on top.

* **Simple first.** A topographic map already carries a lot of information, so every overlay is as simple as it can be: few shapes, muted colours, no decoration.
* **Marks are icons of the thing.** Each mark is a small filled icon of what it stands for (berries, a leaf, a mushroom, a root, a nut, seaweed, a shell, tracks, droppings, an animal, the player's flag), with no border or outline. Colours differ by kind but stay muted and dark, so the map never looks like a rainbow. A "?" stays for what is detected but not identified; a toxic or medicinal species gets a tiny cross or plus beside its icon.
* **Names on hover.** A mark's name and details show only when the pointer is over it; what must always be read (place names, the grid, the front's arrival) stays visible.
* **Two fonts in the game.** The interface font (IBM Plex Mono) for data, grid, labels and tooltips; the journal font (EB Garamond) for everything else, including place names on the map. No italics on the map. Changes the earlier map type rule (Space Grotesk, IBM Plex Serif italic, a handwriting face for aliases): aliases are the journal font in orange.
* **Herds as one soft shape.** A herd is a single soft oval in a muted family colour, stretched along the way it is moving, with the animal's icon at its centre; no dots, since individual animals are not targets on the map. The outline still needs Tracking. Changes the dot stipple of the herd patch rule.
* **Land animals keep to land.** Herds of land animals never move across large water or the sea, like the player; birds and marine animals may.

**Herds, marks and the weather front (user, decided 29 Nov).** From the third pass of the map overlays, drawn on a real Atlas sheet (35, ria coast). Changes the two items above on marks and herds.

- **Overlays are reviewed on Atlas sheets.** Render passes for the map use sheets generated by the Atlas, close to the final look, not a stand-in terrain.
- **Fewer kinds of marks.** Marks come in a few kinds only, one icon each: plants (berries, greens, mushrooms, roots and nuts included), animal signs, camps, the player's own marks; more kinds only when needed. The colour of the icon gives the sub-kind (berries, roots, shore food; tracks, droppings; my camp, old camp), muted, and every colour is listed in the legend.
- **Herds (rules set by the user).** A herd is a rounded zone (a round shape with noise) that hosts a cluster of rounded groups (round shapes with noise), the smallest at the edge and the biggest in the centre. Fragmentation stays reasonable and can differ by species. The groups' noise changes with time. The herd zone is deformed toward its direction of movement (stretched, not rotated). The herd zone is never displayed; the groups are drawn as hatching. Each group is discovered on its own, by sight; Tracking and hunting skills let the character see groups farther away, but a group hidden behind terrain, in the unknown or in fog stays hidden. A right-click on a group opens the herd's interactions (IX3: Look, Observe, Follow the trail, Stalk, Hunt, Set a snare). Land herds never cross large water.
- **The weather front.** The front is drawn as the classic map front: a line with triangles pointing the way it moves, with its expected arrival. It appears only after the character analyses the sky with Weather 70 or more (changes WE 70's "band"), and it ages like any other information.

**Herds: points to complete the user's rules (user, decided 29 Nov).** Checked against the herd patch rules and IX3–IX5: the model fits them (a herd is still a few numbers: species, centre, size, shape seed, head count, state; groups are derived from the seed and the clock, so nothing more is stored). Points to settle:

- **HG1 Last seen.** A group out of sight stays drawn where it was last seen, paler, and fades out over about 12 game hours (knowledge ages, IX4); its hover text says how long ago.
- **HG2 Far zoom.** Beyond about 20 m per pixel, seen groups merge into one soft tint of the family colour (mark budget, IX5).
- **HG3 Tracking.** Tracking 40 raises the sight range for groups from about 1.5 km to about 2.5 km; it replaces the old "outline when well known" rule, since the herd zone is never drawn.
- **HG4 Groups by species.** Herd animals 5 to 9 groups (deer, wild cattle), packs 1 or 2 (wolves), flocks and colonies 8 to 12 small groups (geese), shore colonies 2 to 4 (seals); each group has its head count, shown on hover.
- **HG5 Menu conditions.** Options needing gear stay in the menu, greyed with the reason (Hunt: a bow or a spear; Set a snare: snare wire), as in every right-click menu.

**Herds and camps: further rules (user, decided 29 Nov).**

- **Camps in the player's colour.** Camp icons use the cadmium orange of the player's cross (an old or lost team camp in a darker shade of it).
- **Groups as a dot matrix.** Herd groups are drawn as a dot matrix in the family colour instead of hatching; the dots of all groups of a herd sit on one grid anchored to the map, so overlapping groups merge cleanly.
- **Worked out only when seen.** The herd's centre and state run on the cheap world clock everywhere; its groups (shapes, noise, sight checks) are worked out only when the herd is within sight range of at least one player, to spare the server.
- **Trails from the herd centre.** Superseded 29 Nov by the fixed trail network (AT1–AT4 below).

**Herd movement by terrain (proposal, 29 Nov).** Answers the user's question: not difficult, and cheap. Built in the Map Overlays page.

- **HM1 Same idea as the player, simplified.** A herd centre moves on the coarse height grid (about 30 m cells) with a path search: each step costs its length times (1 + slope penalty), very steep steps cost far more, water and the sea are closed to land animals; the path is smoothed so it never looks like a ruler line.
- **HM2 A day plan.** The herd walks between spots picked from the seed within its home range (grazing in the open, resting in shelter), at its species' pace (deer about 0.6 km/h, wolves about 2.5 km/h), and stays a few hours at each (HG and the daily and seasonal plans of the herd patch rules).
- **HM3 Cost.** One path search per leg, a few per game day per herd, run on the world clock with the herd's centre; the groups follow the centre only when a player can see them.
- **HM4 Trail.** Superseded 29 Nov by the fixed trail network (AT1–AT4 below): herds walk the fixed trails, they no longer lay their own.

**Animal trails, camp icon and fishing from a boat (user, decided 29 Nov). Map overlays render pass validated the same day (Map Overlays v6); catalog pages render (CT1–CT7) validated; glacier detail map render (G1–G8) reworked on the user's review: same layout, legend and style as the big map, built on an Atlas glacier sheet; seracs drawn with the cliff symbol and the crumbled ice field with the rock-field symbol, both in ice blue; a stop (crevasse rescue, turn back) keeps the remaining MS and OP and the route restarts where the character stands.**

- **AT1 Fixed network.** Animal trails are a fixed network made once at world generation, like rivers and rapids. They depend on the terrain (they follow low slopes, link water, passes and grazing ground, never cross open water) and on the biome (dense in forest and grassland, few on bare rock and ice). They do not change with time, so they never flicker.
- **AT2 Revealed by skill.** A trail stretch is unknown until found. Without Tracking it shows only within about 150 m and in sight; with Tracking it shows out to the sight range (2.5 km at Tracking 40, HG3). Hidden ground (behind terrain, in fog) keeps it hidden. Once found, a stretch stays on the map as a dotted line; hover names it, right-click gives Follow the trail. Trails are drawn like the player's paths and trail (rounded corners, small sub-grid wobble, visual only). Few long trails rather than many short links: the network chains its links through simple junctions; found pieces join across short gaps of ground already seen (about 130 m), and pieces under about 60 m are not drawn (user, 29 Nov).
- **AT3 Herds use them.** Herd movement (HM1–HM3) prefers trail cells: a step on a trail costs less, so herd routes run along the trails where they lead the right way.
- **AT4 Saved data.** The network is part of the world data (one flag per terrain cell); the save keeps only the found stretches.
- **AT built (slice 5 part 1, 19 to 20 Dec; user: about 1 km of trail per km² in open country, less in forest and mountains, steeper trails where herds live on rock and scree; trails gather along water, valley floors and passes, and run through the passes to the grass beyond; the rest Proposed, `data/game/sites/trails.json`).** On a 100 m grid of the finished land: nodes one per 1.2 km cell where drinking water, valley floors, gentle ground and, in herd mountains, high gentle grass score best, plus every col; each node linked to its nearest three within 2.5 km, water links first; each col linked first to the nearest node on each side, outside the density budget. Links are walked by the cheapest route (16 directions; grades up to 0.6, 1.0 in herd mountains; steeper costs more; forest ×1.3, mountain ×1.2, bare rock ×3; ×0.7 by fresh water, on valley floors and near passes, ×1.3 on open slopes; trails already laid ×0.4, so they merge; a ford costs up to 0.6 km of walking, rivers over 30 m wide are not crossed), until each 5 km block holds its share (km per km²: open 1.0, forest 0.5, mountain 0.4, bare rock 0.1). Links chain into long trails through junctions; lines are smoothed; pieces under 60 m dropped. Index places of kind "animal trail" (km, herd); the sandbox shows them all (in play they stay hidden until found, AT2).
- **Camp icon.** Camps are drawn as a tent, a little larger than the other marks, in the player orange (old camps darker).
- **FI5 Fishing from a boat.** Fish (fishing kit) is allowed from a kayak or a canoe on the boat's water cell: lakes, rivers, the sea coast and the open sea, with that water's fish density, so marine species can be caught away from the shore. The fight is the same reflex check (RX6).

**Look, Observe, Analyse, decided 22 Nov.** Today the doc has three overlapping verbs: Observe by hover or right-click on one target (Game UI), an Observe action of a few game minutes that scans around (animals, river banks, the demo's button), and Analysis in caves plus "study actions" on glaciers and ridges. Proposal: three clear tiers, the same everywhere.

- **OA1 Look (instant, free).** Hover or right-click > Look on one thing: shows what the character already knows about it at the current clarity (light × distance × Observation). Takes no time and finds nothing new. Replaces today's hover/right-click "Observe".
- **OA2 Observe (short action, area or target).** The action-bar button scans everything in sight range; right-click > Observe on a target does the same focused on it, more precise. Takes a few game minutes. Finds new things: animals, forage, signs, the reading of a river crossing, a face route at the foot of a cliff, ice on a lake at a glance. Precision from the Observation skill and light.
- **OA3 Analyse (long action, fixed results).** A deep study of the place or one feature: cave analysis (floor contours, hidden leads, true lengths, flood marks), glacier and ridge study (bridge strength, hidden crevasses, cornice line), lake ice thickness, a canyon's catchment, a crossing's exact depth. Takes longer, costs light, cold and food, and gives results fixed per skill (repeating finds nothing new, decided for caves). The skill used is the one of the place: Caving, Mountaineering, Canyoning, Water; Observation on the big map. The word "study action" in the skill sections means Analyse.
- **OA4 In detail maps.** Where the view already follows the light or the line of sight (caves, meanders, canyons), Observe is not needed: the view updates itself, and the action bar offers Analyse in its place (as the cave design already does). Look still works on any target.
- **OA5 Study at camp** stays a separate camp action: it turns notes into names, links and plans (encyclopedia, cave survey, next push), with no new finds in the field.

**Look and Observe texts (decided 26 Nov, with the user's style change).** The second text library (NA10). Builds on OA1-OA5, the clarity levels (well seen, roughly seen, seen far away), the name ladder (E3: ???? > ???? · group > name > Latin), OB1-OB4 (Observation steps, wrong IDs and "?" from step 60), JN1 (the Log is the game's voice and always true), the fauna and flora DB and the writing standard.

- **LO1 Whose voice.** Look and Observe are the field unit's voice (PDA), not the character's: plain and neutral, present tense, no "I". Thoughts carry the feeling, Look and Observe carry the facts. Style (user, 26 Nov): never choppy; full natural sentences in the manner of Fallout observations ("It's a...", "Seems like a...", "Looks like...", "They're...", "The ... is..."). Example: "It's a scree slope, loose and steep. Walking on it will be slow."
- **LO2 Look = one line per target, by clarity.** Far: shape and size only ("Large animal, dark, moving slowly."). Rough: kind or group ("Deer, a small herd."). Well seen: name at the character's naming level plus one useful fact ("Moss deer, about twelve. Grazing, calm."). A wrong ID at low Observation reads as sure (OB rules) until step 60, where it gets a "?".
- **LO3 Target types.** Terrain features (cliff, scree, river, lake, glacier, snowfield, forest kinds, bog, dunes, cave mouth, hot spring...), species (from the DB), signs (tracks, droppings, claw marks, carcass, feathers), weather and sky, made things (cairn, path, lore place, crate, rig, computer, death monument).
- **LO4 Observe = up to three statements** (as decided), each picked from the same library with an Observe tag, ranked by what is new and useful: a find (forage, sign, crossing hint), a state (water level, snow, animal behaviour) and, with skill, a reading (Weather: sky trend; Tracking: track age; Water: crossing hint direction). Nothing found is a statement too ("Nothing new in sight.").
- **LO5 Analyse = fixed facts.** Short templates with numbers allowed, since Analyse gives exact results ("Ice about 14 cm. It holds a person.", "Pitch about 22 m. Spit needed at the head.").
- **LO6 Species lines from the DB.** Each of the 540 species gets three lines (far, rough, well seen) built from its DB fields (size, colour, group, behaviour, season look) plus one written fact line per species; lookalikes share their far and rough lines on purpose. About 1,600 species lines, the rest (features, signs, weather, made things, Analyse templates) about 400.
- **LO7 Style.** Same style check as thoughts: "then", "than" and "as if" very rare (writing standard), no self-orders ("Watch your step" is refused; "Loose rock underfoot" is fine), no one-word sentences except the target name in a list; Look 16 words at most, an Observe or Analyse statement 20 at most. Coloured keywords (Game UI) mark danger and water words.
- **LO8 Order.** Samples first (20 features, 20 species, 10 signs, 10 weather, 10 Analyse), then bulk by type. Done 26 Nov (samples accepted, bulk as draft): Text Library sheets "Look" (307 lines: features, made things, signs, weather, Observe statements, Analyse templates) and "Look species" (1,426 lines for all 540 species: far for animals, trees and shrubs, rough and well seen for all, lookalikes sharing a generic rough line).

**U1 · Layout.** Left edge: the orientation group (north arrow, wind arrow, scale bar, height and position) at the top, the badge column (status, then movement, then gear) below it. Right edge: the time and weather group (sun-and-moon dial with the clock, temperature with felt temperature, weather and its trend, sight tier, sound). Bottom right: the play buttons (Move, Observe, Actions, Note, Map). Bottom left: the character buttons (Stats, Bags, Rig, Wear, Hands). Legend button in the bottom-left corner. The centre of the screen stays free for the map. Accepted, then revised by the user's layout below (16 Nov, second pass).

**U2 · Added readouts.** The sun-and-moon dial (decided in NL9) carries the clock; the sight tier from the night table as a small chip (Day, Dusk, Full moon…); the weather now and its trend (an arrow: better, same, worse); felt temperature beside the air temperature; height and slope under the cursor. Decided.

**U3 · Added buttons.** Journal, Encyclopedia and Collections (decided systems that need a door), grouped as a small Book button with three entries; Settings; Centre on the character; zoom in and out. Decided.

**U5 · Move preview.** While planning a move, a small label at the cursor gives the time and exertion it will cost, and the arrival hour (the move preview already in the backlog). Decided.

**U6 · Event log.** A short collapsible list of the last events and status changes (the pop-ups that faded), so nothing is missed; it opens the journal on click. Decided as a small discreet Log button instead of a visible list.

**U7 · Keyboard.** Every button has a key, shown in its tooltip (for example M Move, O Observe, A Actions, N Note, Tab Map, B Bags, R Rig, Space centre on the character, Esc closes). Decided.

**U8 · Badge reading.** Each badge is a small icon with a coloured ring (red, orange, yellow, green); hovering gives the state, the number and its breakdown (the decided hover breakdown). A badge only shows while it matters: a need at its best and a buff that is off are hidden, so the column stays short. Decided.

**Revised layout and style (user, 16 Nov, second pass).**

- Rejected U4 (rig arrow at the map edge): the rig is marked on the global map, and on the game map when it is in view.
- The player is drawn as a cross, not a point.
- A real cartographic legend, listing only the symbols of the terrain discovered and in view.
- Environment readouts grouped in the top-left corner (north, wind, clock, temperature, weather, sight, sounds, scale).
- Afflictions, gear status and boosts in one row along the top border, justified to the right.
- The needs (food, water, heat, exertion, exhaustion, Mind) as gauges on the right side.
- Badges have no dark background: only the coloured symbol.
- Look: a field PDA or scientific console, not a phone app or a shopping site.
- The buttons (bags, actions and the rest) packed in one row along the bottom.
- Several style proposals to compare.

**Layout and style, third pass (user, 16 Nov, decided).**

- Look: PDA; the interface colour is a player setting (Amber by default, Green, Cyan, White, Red). Status colours (red to green) do not change with it.
- Statuses (afflictions, boosts, gear) sit top centre on a rectangular semi-opaque strip.
- Environment block top-left is square and compact.
- Actions (Move, Observe, Actions, Note, Map) sit bottom centre.
- Bottom right: one block of one width, condition gauges on top, then the character buttons in two columns, groups split by a line, 3 rows per group: Stats, Rig / Wear, Hands / Bags (full width) — then Book (full width) / Log, Settings / Centre, Zoom.
- Log and Settings pop out to the left of that block.

## Game menu (21 Nov)

**The user's spec (decided).**

- **Tutorial.** A series of separate sessions, each presenting one game mechanic, from the most essential to the optional and from the simplest to the most complex. The engine can be tweaked for it (time stopped, stats changed, unlimited gear, etc.). Parts of the screen can be highlighted or obscured, and markers placed, to help understanding.
- **Single player.** A solo adventure under the rules being built. World generation: classic (pseudo-random), random, or advanced (every parameter, down to the deepest, can be set). Pause method chosen at world creation: real pause, slowed time (default) or no pause (Pause, 25 Nov). Permadeath option, checked by default (Saving, 25 Nov).
- **Multiplayer.** As written by the user, the same as single player: an adventure under the same rules, with the same three world generation choices. No pause in multiplayer (Pause, 25 Nov).
- **Settings.** Visual, sound, graphics, etc.
- **Sandbox.** A fixed 3 × 3 tile map with a fixed start place and conditions, for admins to test features. Features, stats and weather can be changed live.

**Proposals GM1–GM7, all accepted (user, 21 Nov), with the changes below.**

- **GM1 Multiplayer differences.** The same adventure and generation choices, plus: join a world by its code; the world lives on a shared server; asynchronous traces first (MP5), live meetings later. Decided as the global idea (user, 21 Nov), to discuss further. Players must above all be able to host games themselves (self-hosted servers).
- **GM2 Continue and load.** A Continue entry at the top once a game exists, and a list of saved worlds and characters (one character per world at a time, dead ones kept as a record). Decided (user): saving is manual, automatic (on separate slots) and offered on exit.
- **GM3 World codes.** Every world, classic or random, gets a short code (built on the Atlas sheet code) that can be shared to replay or join the same world; advanced worlds carry all their settings in the code. Decided (user: the most reliable and simple solution): a world code is the generator version plus the seed, for classic and random worlds; an advanced world adds its changed settings, compressed into the same text code. The version in the code means an old code always rebuilds the same world, even after generator updates. Decided 4 Dec (user, TRANSMISSION 230): every world code carries all its world settings, for classic and random worlds too: generator version, size, relief, temperature, rain, coast, seed, setting and diversity, in the Atlas notation with the version in front, for example `G2_S100_R3_T10_P900_C1_W1_Acollision_D0.85`. A code with no G is version 1 (the Atlas port).
- **GM8 World modes and parameters (user, decided 4 Dec, TRANSMISSION 232).** The player creates a **Generic**, **Custom** or **Advanced** world, each giving more parameters to set. Every world parameter is a setting in the world code, like biome diversity (D) or the maximum height (R): age diversity (Y, from generator v2) is one of them, from all ranges sharing one age to young, sharp ranges beside old, worn ones. Generic mode (built later) sets biome diversity to Varied and draws height, rock ages and environment (temperature, rain) at random. Working baseline for generator tuning: maximum height 3,000 m (R3), biome diversity Varied (on the scale Few to Mosaic; D0.6), age diversity to be set from the results (Y0.5 for now), a temperate region (T10, P900): `G2_S100_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5`.
- **GM4 Advanced generation, in layers.** Simple presets first (size, relief, climate, water, rarity of special places and ridges), then expert panels opening deeper (terrain pipeline, hydrology, landforms, biomes, event rates), with a reset to classic. Decided.
- **GM5 Tutorial order.** 1 the map and moving, 2 needs, camp and rest, 3 observe and actions, 4 weather, light and night, 5 the rig, 6 river crossings, 7 climbing, 8 caves, 9 canyons, 10 ridges, 11 glaciers, 12 encounters and the journal; each session is short and can be replayed. Decided (user), adding: hunting, fishing and foraging; geological and climatic changes (seasons, events); the land's acceptance. They can go in the existing sessions or have their own. Order refined 27 Nov in the Tutorial plan (TU2: 15 sessions in three groups).
- **GM6 Sandbox access.** Hidden behind an admin or developer setting, so players never stumble on it; its live panel offers features, stats, weather, time, season, light and spawning encounters, plus save and load of a test state. Decided (user): the way in can be a discreet button at the bottom right of the menu.
- **GM6a First development and the sandbox (user, decided 3 Dec).** The first key development contains the game menu (for accessibility) and the sandbox (for testing, beside the automated code checks and tests). The sandbox content (map, detail maps, weather and the rest) is the same at every game launch, so tests are reliable and nothing is lost to randomisation. The sandbox also shows variables, data and IDs to help debugging; none of this is shown in the normal game.
- **GM6c Sandbox tabs (user, 21 Dec, TRANSMISSION 463).** The sandbox has two tabs. **Map library**: the worlds, as before (consult maps, draw 20 m zones, details), plus copying a world's code, deleting a world made there and the disk space left. **Map generation** makes new worlds, in three tabs: **Random** (one Generate button, every setting left to chance), **Custom** (each setting can also be left to chance) and **From code** (paste a world code). Custom shows the world preview inside a square whose sides are clicked for sea or land (at most three), with a ring of wind directions around it where wind arrows are placed, each with season labels switched on and off (several seasons allowed, none is all year; user, 21 Dec, TRANSMISSION 464) and the several-winds rule; a thermometer slider for temperature, a vial slider for rain, an input for the relief, a dropdown for tectonics and sliders for diversity and the age mix (the mix of young and old ranges; a true age slider would need a new code setting). Settings that are hard to picture (diversity, age mix, temperature, rain, relief) show three examples on hover, made from the user's other settings. While a world is made, each step shows what it made (counts, pictures) as it comes; generation runs in the background, can be cancelled, and the window asks before closing during one. Worlds up to 130 km until the bake works region by region (a 100 km bake peaks at 7.3 GB of memory). Proposed: the ranges of Random (size 100 km six times in ten, else 50 to 150; temperature −8 to 28 °C; rain 150 to 3500 mm, even on a log scale; relief 800 to 4500 m; tectonics left to the seed four times in ten; 0 to 3 sea sides, one most often; 0 to 3 winds).
- **GM6d Test map tab (user, 23 Dec, TRANSMISSION 492, changed 503, 506, 509 to 511).** The fixed test map (GM6a) is its own tab in the sandbox, beside Map library and Map generation. It holds at least one glacier, cave, geothermal area, canyon, gorge, rapid, portage, climbing way, ridge, and lake or sea (user, 509). Chosen (user, 510): 10 × 10 km of the world Falls, `G8_S100_R3_T8_P1800_C1_W1_Acollision_D0.6_Y0.5`, from x 72, y 76 (km), 480 to 3,460 m high. No 6 km square in the worlds searched held all ten. The explorer starts by the small lake at x 77.19, y 84.71 on 15 July at 08:00 in clear weather; the live panel sets the weather (clear, rain, fog, storm, snow), which changes the light and the sight range until M3 draws it live (user, 511). The live panel (part 2, TRANSMISSION 513, 514) sets the date, the hour and the weather, moves the explorer, and saves and loads test states; the map shows the snow cover, lake and river ice, sun shadows and night of that moment. Proposed (Claude): the world's latitude read from its warmth (Falls: 55°), the snow and ice values in `data/source/sky/sky_rules.csv`, the sight range and veil of each weather in `weather.csv`, and trees shortening the sight on the big map only at night. The compass at the top left carries the sun's arrow and the wind's arrow around it, the wind's red when exposed and green when sheltered (user, 24 Dec, TRANSMISSION 524). The debug layer (part 3, TRANSMISSION 525) shows the IDs, the values and the rows of game data under the pointer; generator, seed and frame time are always visible, and a button copies a text's ID. Proposed (Claude): it is off at the start and opens with D.
- **GM6e Live view (user, 24 Dec, TRANSMISSION 554, 555).** From the Map library, the 10 km around any point of a generated world opens in the Test map tab and works like the test map (sun, snow, sight, walking), with its own saved states. The fixed test map stays the default and is one key away (B).
- **GM6b Build Roadmap (3 Dec).** The production plan lives in its own doc, Build Roadmap (archived Claude artifact): milestones M0 to M9, each passed in the sandbox before the next begins, with running tracks for tests, biome personality (TS6a), art and sound, mods and docs. Hold type effects (climbing) are assigned in M6. Open before M0: licence, repository name and owner, CI.
- **GM7 Settings content.** Display (interface colour, scale, pop-ups, fonts), sound and music, controls (right-click or hover observe, keys), accessibility (contrast, colour-blind status colours, reduced motion), game options (rest reminders, units), language. Decided.

**Tutorial note (user, 22 Nov).** When it is relevant, the tutorial shows that an observation can be wrong or overconfident (a novice's dim reading, a forecast that claims too much, a lookalike species), so the player learns to weigh clarity and confidence.

**Tutorial philosophy (user, decided 24 Nov).** The tutorial insists that the game is slow-paced: it values taking time to think and prepare; turning back is fine and often right; some places force certain choices on you; and some places will never be reached, whatever the gear or progression (user, 27 Nov: never a summit, every peak can be reached; it is a passage too narrow to pass, such as a cave squeeze). This is part of the game's philosophy of being humble before nature (user, corrected 24 Nov).

**Tutorial plan (decided with changes, user, 27 Nov).** Builds on the Tutorial rule, GM5 (order and additions), the tutorial note on wrong observations and the tutorial philosophy.

- **TU1 Where it lives.** A "Tutorial" entry in the main menu, apart from solo play, built on the sandbox engine (build order: sandbox, then tutorial). Each session is a small fixed map from a set seed in a real Atlas biome, lasting about 5 to 15 real minutes. Sessions can be replayed and are ticked when done. No EP, nothing in the catalog or the leaderboards, and nothing carries over to a character (E6).
- **TU2 Sessions, in three groups.** Essentials: 1 the map and moving; 2 needs, camp and rest (water, boiling and the filter, fire, sleep); 3 Look, Observe, Analyse and actions (with the wait screen, FW); 4 weather, light, night and the tide clock; 5 limits and turning back (the core lessons of exploration, TU5). Field: 6 the rig, bags and the Wear and Hands screens, gear wear and repair; 7 hunting, fishing, foraging and cooking risks; 8 river crossings; 9 encounters, the journal and the Mind rituals (MR); 10 seasons, events and the land's acceptance. Sites: 11 climbing; 12 caves (rigging, a depot, an optional dive); 13 canyons (and the kayak or canoe); 14 ridges; 15 glaciers. Groups 2 and 3 open after group 1 is done, in any order.
- **TU3 Shape of a session.** A briefing card (one screen, keyword colours, KW), guided steps using the tutorial tools (highlight, obscure, markers), a free part where the player tries alone, and a short closing card naming one lesson. Failing a step returns to the step's start; there is no death and no permadeath in the tutorial.
- **TU4 Engine tweaks per session.** Time stops while a card is open; stats are set for the lesson (cold in session 4, hungry in session 2); unlimited gear where gear is not the point; reflex checks slowed (RX) in their first try. Mature content stays off (MT2).
- **TU5 Where the philosophy is taught.** These are core exploration lessons, so they sit at the centre, in the Essentials (user, 27 Nov). Session 5 "Limits and turning back" is one small valley with a short cave: weather builds while the player walks out, and the session ends well only if they turn back in time; a short rappel with the rope pulled down after it (rappel ring, CG-003) closes the way back, so the player must choose before going down; the cave ends in a squeeze too narrow for anyone (squeezes, "passes squeezes" in the Item DB), and the closing card says some passages will never be passed. Taking time is shown in session 1 (a slow, read route beats a straight line); wrong observations in sessions 3 and 4 (a lookalike species, a forecast that claims too much). The site sessions repeat each lesson in place: turning back on a ridge (14), a committed descent in a canyon (13), a squeeze in a cave (12). No summit is ever unreachable: every peak can be climbed with the right gear, skill and weather (user, 27 Nov).
- **TU6 Voice.** Instruction cards are plain and short, and may tell the player what to press; the character's own passing thoughts keep the decided style (no self-orders). Tutorial texts are written at build with the other libraries (NA10).
- **TU7 First launch.** The first game start offers the Essentials (1–5) before the first expedition, with a clear skip. In solo, the first time a mechanic appears, the log gives one line pointing to its session; a setting turns this off.
- **TU8 Multiplayer.** Sessions are solo only. A host can see whether joiners have done the Essentials, nothing more.
- **TU9 Build and mods.** Each session is a data file: the seed and map, the starting stats and gear, and a list of steps (what to highlight, the condition to pass, the text ids). Modders can add sessions the same way (moddable, MD4).

# Part VII · Planning

## To-do list (refreshed 27 Nov)

Regenerated 24 Nov, refreshed 27 Nov. Only what is still open; everything else is decided in the sections above.

### Design still open

**Tutorial**

- [ ] Tutorial sessions: plan TU1–TU9 decided 27 Nov (under Tutorial philosophy); nothing left to design. The tutorial texts are written at build, with the other libraries.

**Living world**

- [ ] Geothermal water: limits for cooking and bathing (decided 28 Nov, GW1–GW8, with the drying step after a bath; nothing left to design).

**Multiplayer (later)**

- [ ] Multiplayer details: decided 28 Nov (MS1–MS10, world frozen while the server is off, player limit free); nothing left to design. FS stays parked.

### Before code

- [ ] Tech stack: decided 28 Nov, option A (Rust core, TypeScript and WebGL client, Electron shell; map test passed). Next: the map display test (TS8). Browser version built 28 Nov: artifact "Map Display Test" ((archived Claude artifact); copy in project docs claude/map\_test/), raw WebGL2, the same GPU path PixiJS and three.js use; first results (Firefox, Windows, GTX 980): every target met at 60 fps in 2D and 3D. User concerns: scale hard to read, aliasing, performance depending on the browser (answered: Electron ships one fixed engine; Tauri does not). Reopened (user, 28 Nov): try Godot. A Godot 4.6 version of the same test was built (project docs claude/godot\_map\_test/: same flight and metrics; height tiles in 32-bit float on disk, colour, hill shading and anti-aliased contours drawn by the GPU; MSAA on), to compare before choosing between A and B. Then (user, 28 Nov) an Electron version with the same features plus a scale bar: browser test v2 (height tiles 130 x 130 with a shared border, shaded by the GPU with smooth contours, edge smoothing, mipmaps, scale bar with contour interval, grid square and screen ratio), packaged as an Electron app with real tile files (project docs claude/electron\_map\_test/); the Godot test got the same seamless shading and scale bar. Electron result (user, 28 Nov; Windows, RTX 4060, Electron 43.8, Chromium 150): 2D 60 fps cold and warm with no slow frame, tiles ready p95 17 ms (baked) and 34 ms (read from disk), tile read 1.6 ms, bake 6 ms per tile in JavaScript, 6 to 7% blurry frames; 3D 60 fps, chunks ready p95 2 ms. Every target met. Decided (user, 28 Nov): Electron is the shell (one bundled Chromium for every player, no browser differences); option A stands: Rust core, TypeScript and WebGL client in Electron. The map is drawn from height tiles shaded by the GPU, as in test v2. Nothing left to decide for the stack.
- [ ] Render passes for what has no render method yet (RENDER\_INDEX sections 12–13: text renders, species drawings, remaining screens). Done 29 Nov: text renders, map overlays, catalog pages, glacier map (second pass); ridge mode and the ridge traverse (balance), canyon, geothermal, vegetation colours, and the camp map (CS10, 29 Nov); left: none. Glacier map close zoom (G11): moved to production on 29 Nov, as engine code rather than a render (RENDER\_INDEX, Production notes).
- [ ] "Prepare the package" (Build Integration Guide, section 3), with the README and its modding guide.

### Text libraries (paused 27 Nov, resumed when design is done; NA10)

- [ ] Passing thoughts: 662 lines, target about 1,000 (resumed 30 Nov at the user's request: batch 4, 84 lines for the mechanics added since the pause, and trigger S16, night event at camp, accepted 30 Nov).
- [ ] Journal: 727 fragments with the grammar JG1–JG9, target 700 to 800 reached (batch J2 accepted 30 Nov; batch J3, 240 drafts across every part and trait, to review).
- [ ] Look and Observe: 307 lines and 1,426 species lines, species lines to review.
- [ ] Accepted 30 Nov (user), quality review at the end: encounter library 1 (EN-001–070), personal arcs (NA3, 70 beats), lost team stories (LP12, 14 teams, 56 pages), ticket serials (NA6, 49 tickets), end pages (NA9, 44 blocks), tutorial texts (TU, 125 texts for 15 sessions). Drafted 30 Nov: encounter library 2 (EN-071–138, biome cards for biomes 2–17), team hints with slots (LP7, 42), hint phrases (LP7a, 28 feature types), single remains notes (LP3, 32). Look species revised and a final style check run over all 13 libraries, 30 Nov: every library now passes; all texts ready for the user's quality review.

### World generation (code side)

- [ ] Ridge finder inside the Atlas (after relief and hydrology), replacing the cliff-pair ridges; tune its thresholds; ridge junctions (a shared node, each branch its own ridge with its own A/B).
- [ ] High-mountain readability (waits for reference screenshots).
- [ ] Brooks on wide floodplains still too straight; valley-first build for every mountainous biome.
- [ ] Star and linear dunes; sandstorms.
- [ ] Boulder fields placed automatically; scree and snow depth by season; sight from a ridge versus a forest floor.
- [ ] Seasonal colour: a noisier gradient, trees first, zones second.
- [ ] Animal herd patches on the map (decided, not built).
- [ ] Weather systems and natural events (M0–M5): designed, not prototyped.
- [ ] Generation speed (about 8 s for 11 sheets); public and secret seeds (after measuring loading time).
- [x] Beaver dams and ponds on small streams (biomes 2 and 3): test in world generation where dams form (GC7, user, 25 Nov). Built in slice 5 (20 Dec), see "Beaver dams at world creation" under GC7.

### Numbers to tune in play

- [ ] Action times, speeds, light ranges, rarity; corridor width, path thresholds, R, rig and terrain speeds, offline cap; skill gain pace (PG3, with its settings slider); EP prices and drop fees; healing and painkillers (HT); reflex timings (RX2, warning delay); altitude effort (MO7); music levels and cue cooldowns; filter cartridge litres (CO-037), dive air and refill time (DV), Mind gains from rituals (MR).

### Parked

- Hallucinations: details parked; now part of internal encounters (L6).

*Closed since 23 Nov:* tides and the tide clock (TD1–TD9); fauna and flora for all 17 biomes (FF1–FF8); passing thoughts (PT1–PT9) and the story frame (NA1–NA10); mature levels (MT5); filling the wait (FW1–FW7); secondary screens (SS1–SS10); Mind rituals (MR1–MR8); keyword colours (KW1–KW6); item numbers, the water filter with cartridges (CO-037), diving (DV1–DV6), depots (CD1–CD5) and more unlockable looks (UL1–UL5); character creation (situations, traits, blind questions), game stats and technicals, ridge mode, mountaineering with its mechanics, canyoning full play, the fossil dig (with prototype), reflex checks (with prototype), kayak and canoe, the catalog and leaderboards, art direction (with the validated generator), music and sound (with the validated engine), modding levels, balloon drops, the crystal and fossil lists, other site types (none, user); geothermal places (GT1–GT8); fauna and flora for every biome; interacting with nature (IX1–IX5); hidden biters (MP1, HB1–HB5); drop crate lifetime; acceptance in multiplayer; no harm between players; accidents from a low Mind and the end by choice (SA1–SA4, LM1–LM6, capsule CO-036); pause (solo option, none in multiplayer); saving and the permadeath option; no guns and no explosives (lore); the encounter skeleton and details (EC1–EC12), the writing standard and background in the narration; lore places and logbook chains (LP1–LP12); place names (PN1–PN9) and the map grid; the passport and the passport book (PP1–PP8); the tech stack (Electron, TS1-TS8); multiplayer details (MS1-MS10); the tutorial plan (TU1-TU9); geothermal water (GW1-GW8); the ridge traverse (RM14) wired into Ridge mode; the canyon review and the Escaper (GM-073); seasonal colours with forest stands; the detail map renders (glacier, ridge, canyon, geothermal).

## Build (decided 3 Dec)

- **Title.** The game is called **The Inner Continent** (user, 3 Dec).
- **Licence and repository.** MIT. Public repository Ozellius/The-Inner-Continent on GitHub; CI on GitHub Actions builds and tests every change on Windows and Linux, and `main` only takes changes whose checks pass (user, 3 Dec).
- **Where the truth lives.** The repository is the single source of truth (user, 3 Dec). This design reference is `docs/design/design_reference.md`; the roadmap is `docs/design/build_roadmap.md`; game texts and data (Text Library, Item Database, fauna and flora, crystals and fossils) are CSV files in `data/source/`, one per table, checked by the data export on every change. The claude.ai Docs and Sheets are archived as they were on 3 Dec.
- **Division of work.** The user directs the game and its writing; Claude builds it and runs the technical side (user, 3 Dec).

# Appendix · Atlas and prototype build log

The version-by-version notes of the Atlas sheets and the movement prototype, moved here on 21 Nov so the design reads cleanly. Rules and decisions found along the way that still apply were kept in their sections; some decisions taken during the movement prototype (v69, v70) are still recorded only here.

## Atlas sheets (V2 to v58)

**Gorges (V22, from Verdon, Daluis, Tarn and Allier).** Two sheets: **30 · Limestone gorge** (rim cliffs, forested middle slopes, a cliff band at the water, a side canyon, dolines on the causses; its second rock persona gives red rock for a Daluis look) and **31 · Wooded plateau gorge** (tight incised meanders with interlocking spurs, forested slopes, fields and streams on the plateau). New rules: incised meanders come from a sine-generated curve (heading swings around a base direction, so loops can turn back on themselves), and the gorge floor falls along the river's own length, then is filled so it holds no ponds.

**Alluvium (V23, from Valensole, Isère, Durance and Romanche).** Two sheets: **32 · Dissected gravel plateau** (a tilted sheet of old river gravel cut by parallel valleys that converge downslope; flat farmed tops with lavender parcels, wooded valley sides, a reservoir where valleys meet; 1 px = 12 m) and **33 · Braided valley floor** (a flat glacial floor filled with gravel: a wide bare braidplain crossed by threads that split and rejoin, alluvial fans from short side combes, a lake held back by a fan). Not done yet: a wide farmed valley plain against a mountain wall (Isère), and a delta building into a lake (Romanche).

**Coasts (V24, from Bages-Sigean, Cap Corse, the Breton abers and the Médoc).** Two sheets: **34 · Lagoon coast** (limestone hills falling to a wide shallow lagoon with rocky islands and a hooked peninsula, salt marsh on the low inner shore, a thin sand barrier with one inlet to the open sea) and **35 · Ria coast** (a low granite plateau whose valleys were cut first and then drowned by the sea: a branching inlet, wooded valley sides, heath on top, a jagged shore with islets and reefs). The long straight sand coast with dunes and pine forest (Médoc) is already covered by sheets 12 and 13.

**Adjust pass (V25).** Fixes from review: the limestone face now has bays, varying steepness, couloirs and thicker beds; the plateau has packed hollows and low rock steps. Lakes get a natural shoreline (bays and points) instead of an ellipse. The jagged core has a ragged outline and crests at two scales. Streams on the sierra and the dissected plateau branch instead of running side by side; the plateau gorge has ravines because the plateau leans toward it. Braids follow the valley axis. Small coastal valleys on the ria coast now drown into inlets. Lesson: drowned valleys and lakes are carved after erosion, because erosion fills hollows. Speed: the limestone gorge (6.5 s to 2 s) and the karst massif (3.5 s to 0.8 s) now cache values they used to recompute at every cell.

**Braids V2 (replaces repeated routing for side channels).** The main channel is still routed down the gravel bed and cut in. Side channels are arched lenses built off the drawn main river: one shape family (a smooth lens that leaves and rejoins tangentially, with a slight skew), at many sizes and random spacing. Lens length follows the room in the bed (2 to 5.5 times the free width, 250 m to 1.8 km). Each lens stays inside the bed and its swing is capped by the room on its side. Lenses grow in three ways: a smaller lens nested between the main channel and the first one; outer lenses built on a lens, further across the bed (up to three levels); and they never cross, by construction. Side channels are much thinner than a wide main channel. **Drawing:** every channel's border is drawn first, then every channel's water on top, so channels that overlap merge into one water body with a single outline. **Review panel:** one random braided zone and one random fan zone, each with a seed; a sample is regenerated until it actually shows the landform.

**Fix pass (water and jungle).** (1) The gravel bed is drawn only along the river that is finally drawn. (2) A river that becomes wide stays wide downstream, and the wide channel starts at the width of the line it continues. (3) Lake shores are drawn with the river banks and all water on top, so lakes and wide rivers form one water body. (4) Rainforest: hot (above about 20 °C at that height) and wet (above about 1,500 mm) ground gets a closed dark canopy with dense crowns on hills and mountains alike. In the wet tropics only true cliffs stay bare, and swamps stay forested. Steep valleys there rarely braid, because hot wet rivers carry fine sediment. Root cause of the bare jungle: a sign error that made all ground far from water bare in the hot, wet tropics.

**Fix pass (hollows, cold, dry, coasts).** **Hollows:** erosion no longer fills every hollow to its spill height, which used to leave flat, contourless plates. A hollow is drained by cutting a V notch through its rim (up to 150 m deep). Hollows smaller than about 0.1 km² are filled. Deeper, larger basins stay as lakes, typically trough lakes in glacial valleys. **Summits:** only on land, and only where they stand at least 25 m above the ground 150 m around. **Dry country flow:** water soaks into the bed along the way (a fixed loss per km in dry climates) and seasonal lakes hold what reaches them. Two intermittent streams can join and stay intermittent, and a lake's outflow is intermittent unless enough water arrives. **Oases:** a permanent river in dry country gets a green strip with gallery trees on flat ground; brooks get a meadow ribbon; dry streams get none. **Estuary:** the tide floods only low ground in the funnel (up to 3 m above the river far upstream, 15 m at the mouth), and the river's own channel is always opened. **High mountains:** cold high ground (summit temperature near or below 0 °C) gets frost-sharpened crests, horns and sharp summits on any hard rock. Snow line about −4.5 to −9.5 °C mean annual depending on snowfall, lower in hollows. Glaciers flow as tongues down the valleys, longer when more ice feeds them, and are built before the streams: no stream is drawn on ice, and water appears at the snout. On cold ground without ice only larger catchments show streams. Lakes below about −2.5 °C are drawn frozen.

**Fix pass (river courses, gorges, glaciers).** **Rivers from the world map:** the sheet edge stays closed for up to 1.1 km beyond a river's entry, and the traced course is pushed away from the edges, except near its known exit. Just before streams are traced, the course is made the lowest, always-falling line of its corridor (at most 4 m below the ground, opened into a V), so later landforms cannot divert it. Pits this leaves are filled. **Dolines** swallow only local rain: never on a stream already draining about 1 km², never near a world river. **Gorges** need a river big enough to have cut them: the chance grows with the river's catchment (likely above about 100 km², rare below 40 km²). **Glaciers:** the colder it is below the snow line, the steeper the slopes ice clings to; a basin mostly under ice, or entirely above the snow line, is glacier, not a lake. Open: high-mountain readability (inner valleys, glacial troughs and bowls, plateaux, big kilometre-scale walls) waits for reference screenshots.

**Fix pass (gorges, stream shape).** Valleys (gorge, trough, floodplain) are shaped along the traced course of each river from the world map, the same line the river is later held to. A computed flow path of that river that strays from the course is not used for the valley. Hollow outlet cuts follow a grid path bent sideways with its ends pinned, so streams wind instead of running along the grid. Erosion leaves deep pits alone. Check (grid-aligned stream segments): 5–9% in V19, 10–17% in V21, 8–12% now; flat ground under streams stays at 1–2%.

**Deserts (from Saharan, Arabian, Taklamakan and Namib reference maps).** The dune type follows sand supply and wind regime. Little sand with one wind gives barchans: lone crescents on a gravel plain (reg), with dark hamada patches and salt flats between. Little sand with varied winds gives dome dunes. Plenty of sand with one wind gives transverse, crescent-curved crests across the wind. Two winds give linear (seif) ridges along the wind that wander and join in Y, with small dunes in the corridors. A huge sand sea gives megadunes (draa) with small dunes riding on them. Many winds give star dunes, a network of sharp crest arms meeting at peaks. Slip faces are on the lee side (both sides for linear and star, none for domes). A sand sea buries tablelands; corridors between dunes are sand and gravel, not salt; painted ground bands are not drawn on dunes. **Rivers:** meanders only where the ground along the course is flat (local fall under about 0.4%). The traced course and all drawn streams are smoothed hard to lose the 8-direction grid, each point held where the ground would rise. A gorge floor holds no lake. **Review panel:** one window, a structure picker (six dune types, braided river, fans, meanders, gorge, canyon, mesas, salt pan, glaciers, tower karst, volcano, delta, estuary, lagoon), new random sample with seed.

**Badlands (v28).** From Bardenas Reales, Dakota Badlands, Bryce, Talampaya, Ischigualasto references. On dry soft-rock sheets: a hard bed caps a gentle vegetated upland at a set level; below its scalloped rim the clays are cut by three passes of gully carving along every small flow path (routing on lightly noised ground so gullies wander, not grid-straight), deeper downstream, knife-edge ridges between, flat-floored washes for larger ones; big rivers are left to the valley styles. Drawing: bare clay fill, coloured beds as bands following the levels on steep slopes, fine rills in concave gullies only, no cliff ticks or rock hatching inside the badlands (only the rim gets a cliff), fewer contours on steep walls. Palette by climate: pink/white with hoodoos under the rim (cool, wetter: Bryce), red (hot: Talampaya), grey or cream (Dakota, Bardenas). Viewer sample: *Badlands under a rim*. Not yet: tilted beds and hogback ridges (Valle Fértil, Ischigualasto), escarpment over a bajada (Talampaya), grassed sod tables.

**Wetlands (v30).** From Camargue, Volga delta ilmens, Tisza, Everglades, Delaware Bay, Big Cypress, boreal mire references. Drawing-only layer (ground and river network untouched, to avoid breaking hydrology): a wetness field from flatness × climate × (lowness, hollows, nearness to sea/river/lake), stronger on low-relief sheets. One kind per sheet: *lagoon marsh* (near the sea: marsh islands among shallow lagoons, flooded salt flats, branching tidal creeks), *floodplain marsh*, *peat mire* (cold: strings of pools across the slope between forest strips), *swamp with tree islands* (hot and wet: tree islands drawn out along the flow), *long lakes between ridges* (Volga-delta ilmens, all aligned, dry ridges between). Ponds join the shared water passes so they merge with rivers, lakes and sea; kept clear of the main river. Marsh = tint + rows of short blue dashes; seasonal flats = pale fill, blue hatching, dashed shore. Forest kept off open marsh. Five viewer samples added.

**Mid-mountains, first piece: folded limestone (v33).** From Vercors, Chartreuse, Bauges, Forêt de Saou, Céüse, Dévoluy, Taillefer, Ariège references. On limestone sheets of medium height (about 1000–2500 m, moderate relief, not high-alpine, not dry mesa): one thick hard bed folded into long waves along the range; where cut, its edge stands as a long cliff band over soft marl combes (marl then counts as soft rock, so it gets forest and gentler slopes); where intact, forested dip slopes and plateaus; perched synclines appear as cliff-ringed basins. Big rivers that drained the ground before folding keep their course and cut cluses through the bands. Replaces most of the older high-limestone stair-stepping on those sheets. Viewer sample: *Folded limestone mid-mountains*. Decision: mid-mountain is a set of sheet rules keyed on rock + height + relief, not a separate world terrain; the world map already mixes rock provinces in one region. Still to do from the batch: crystalline mid-mountain (Taillefer, Ariège: high pastures, rounded summits, tarns, rock only on the steepest faces) and clearer treeline/pasture belts.

**Fold cliffs read the right way (v45).** Checked: the cliff symbol itself was correct (line on the top edge, teeth downhill in 99% of cases). The misreading came from the cap: its top still followed the fold, so behind each rim the ground fell away steeply and got a grey rock band with ledge lines, making the line look like the foot of a rock face. The cap top now follows the fold at 22% only and the remaining original relief at 30%, so a near-flat forested plateau lies behind each rim. Cluses: cut only where a river crosses a raised band of at most \~500 m; long straight trenches across caps (with lakes in them) are gone; cluse walls slightly rougher.

**v46: karst lakes and world map diversity.** On limestone sheets (dolines, caves), hollows are filled because their water drains underground, and they stay dry ground with no marsh. Only one large hollow at the sheet's lowest point can keep a lake, like a flooded polje. The world generator now draws on IGN and OpenTopoMap references through three structures. They use their own random stream, so the rest of each world keeps its layout:

- **Broad plains:** small-scale noise calms far from the massifs, like prairies or the Siberian lowlands.
- **Foreland fold belt:** about two thirds of collision worlds get a band of parallel, plunging limestone ridges between the main range and the foreland basin, like the Jura or the Prealps.
- **Tepuis:** on old shields, flat-topped table mountains with ragged rims, sometimes in pairs.

Sheet terrain codes stay valid, but the surrounding world relief changes a little.

**v47: permafrost lowland, first pass (no references yet).** Cold lowland sheets used to come out as bare rock or dry steppe with no lakes, because low rainfall was read as desert and the thaw lakes were drained away by the hollow-cutting pass. Now:

- **Climate:** on cold, low-relief ground little rain counts as wet (almost nothing evaporates over frozen ground), so the land is tundra with streams and lakes. Glaciers and the snow line still use the true snowfall, and continental lowlands get no ice caps.
- **Thaw lakes:** elongated lakes all aligned on one axis per sheet, sometimes merged.
- **Drained basins and pingos:** about 40% of the lakes are drained: a flat pale marshy floor, some with a pingo (a real 10–35 m mound with contours and a hachure symbol).
- **Ice-wedge polygons:** a fine net of cracks on the flattest ground and in drained basins.
- **Tundra relief (review D7, user maps 13 Dec; values Proposed):** gentle permafrost slopes (about 0.4 to 8 %) are cut by dense branching gullies about 8 m deep at spacings of about 600, 250 and 100 m, so the contours run crenulated; ice-scoured crystalline ground carries low streamlined ridges all one way, 0.6 to 1.5 km long and up to about 14 m high; the gentlest permafrost ground has 5 m contours. Never under or beside the ice. Lake country: in some regions of about 9 km, many more small lakes, from ponds to mid-sized, in clumps and gaps of about 1.5 km. Late snow (ground type snow) lies on in short pieces of the narrow gullies where the yearly mean is below about -4 °C, longer on north-facing ground, drawn white with a crisp edge. Pale sand blowouts on the shoulders by the gully heads, in some regions of soft ground.
- **Beaded streams:** small round pools strung along brooks.

Not done yet: solifluction lobes, thaw slumps, taiga on permafrost, large arctic rivers.

**v48: permafrost from references, terrain review, clean-up.** From the Yamal, Gydan, Lena delta, Canadian shield and Nunavut references, thaw lakes now come in three looks, one per sheet:

- **Lobed** (commonest): rounded lakes with scalloped shores, often merged in clusters.
- **Oriented:** long ovals all on one axis.
- **Shield:** fewer, elongated lakes along the rock grain on crystalline ground.

Lowland lakes are drawn blue (they thaw in summer) and drained basins are drawn only, so they no longer refill. The structure viewer has three new permafrost entries.

The review of all terrain generation fixed two artifacts: a straight water-filled slot cut by the lake cap through high ground, and oxbow lakes placed on slopes. Ten dead variables were removed from the tile engine. The full list of remaining weak spots is in the project file `claude/REVIEW.md`; the handover guide is `claude/DEV_GUIDE.md`.

**v49: permafrost from references, part two.**

- **Shield lakes:** on crystalline cold ground the lakes are now ragged, branched and dotted with rocky islands, like the Canadian shield and Nunavut references. Each lake is a scoured patch dug below the lowest point of its rim, with gentle banks.
- **Tundra meanders:** small streams on flat frozen ground wind in smooth tight loops (Yamal reference).
- **Arctic big river:** a big river on a permafrost lowland splits into channels around long low islands of tundra with ponds (Lena reference).
- **Drained basins** are levelled to their spill height so they stay dry; pingos no longer end up as islands in a lake.
- **Bug fixed:** below about -2 °C a big river could vanish mid-sheet, because cold ground suppressed streams using a drainage measure taken before the lakes and fills moved the rivers.

**v50: straight lines.**

- **Canyons** now wind and their junctions curve. They used to follow the grid paths of the streams, in straight legs with 45° and 90° turns.
- **The lagoon sand bar** swings in and out along the coast and is drawn as a smooth curve, instead of a ruler-straight strip with stepped edges.
- **Karst:** straight-sided lakes no longer appear on limestone. Refilled dolines and outlet cuts left trenches that flooded after the karst fill, so that fill now runs a second time just before the rivers are traced.

**v51: volcanoes** (from Pelée, Kerinci, Agung, Villarrica, Sajama, Chao, Atitlán, Mt Kenya). Radial ravines on stratovolcano flanks, deeper on old and wet volcanoes; cinder cones with bowl craters, half breached in a horseshoe; flank collapses with an amphitheatre scar and hummocks; lava flows that wander in lobes; an extra volcanic province possible over subductions and rifts (existing worlds keep theirs).

**v52: calderas and geothermal fields.** A caldera is the collapsed top of a broad volcano: long gentle outer flanks, a ragged rim, a steep inner wall, a lake on the floor with young cones as islands. Geothermal fields appear on world sheets (geothermal areas of the world map, calderas, young vents).

**v53: more volcanic landforms.** Geothermal zones are placed before the rivers are traced, on dry gentle ground, gathered in one basin joined by bleached ground with dead trees; sometimes a travertine terrace. Maars (explosion craters with tuff rims and lakes), lava domes and coulées, lahar valleys (grey sandy floors below young volcanoes), ash and pumice flats round active vents.

**v54: movement prototype** (engine functions, not yet in the interface): least-effort walk inside a corridor, traffic counted per 20 m cell, paths drawn when worn.

**v55–v56: geothermal fixed.** Zones only on flat ground with no scarp nearby, ground eased at most 3 m, masks stop where the slope steepens. Decided: volcanic and geothermal ground covers are drawn under the contours and the hillshade, translucent, so contours run across them and the ground they formed on shows through; zone edges blend.

**v56–v58: movement rules revised** with the user (see Movement rules, November revision): least curvature first, straight if blocked; couloirs followed straight; round hills; merging within 2 cells with junctions; only impassable ground avoided; effort score; test terrain proving that a player's chain of segments beats both the straight line and the local pathfinding.

## Movement prototype (v60 to v71, 13–14 Nov)

**v60 (13 Nov): ground and vegetation as coded zones, movement with real vision.**

- **Ground zones** have a fixed, uniform mobility weight per type: soil 1, salt crust 0.95, rock slabs and geothermal crust 0.85, river gravel and badland clay 0.75, volcanic sand 0.65, snow 0.6, scree 0.55, marsh and loose sand 0.5, boulder chaos 0.38, rough lava 0.35. Speed is multiplied by the weight and effort divided by it.
- **Vegetation zones** (grass, dry grass, tundra, scrub, forest, rainforest, reeds) each have a density that varies inside the zone (noise between the type's bounds), a movement factor (×(1 + move × density)), a canopy height and a sight-dimming rate.
  - Forest density is the same value that places the tree symbols on the map. Scrub now shows shrub dots spaced by its density.
  - The weights follow load-carriage terrain coefficients (brush 1.2–1.5, swamp 1.8, loose sand 2.1).
- **Routing** still avoids only impassable or very difficult ground: cliffs, water, steps over the walkable slope, and now boulder chaos and rough lava. Forest, scrub and fords stay the player's choice. A path cancels most of the ground and vegetation penalty.
- **Real vision:** a viewshed from eye height (1.7 m; 2 m since 24 Dec, TRANSMISSION 532). Relief hides what lies behind it. Below the canopy, vegetation dims the line of sight, giving about 50 m of view in dense forest and 130 m in open forest. Seen from above, the treetops of a forest are visible. The line of sight is an angle: it runs from the eye to each place, so with the eye just over the treetops one sees the tops, and the ground behind only from (distance of the far edge) × (tree height) ÷ (eye height over the treetops) past the wood. **Tree heights (user, 24 Dec, TRANSMISSION 538):** each stand has its own height, the average of its trees. Values Proposed (Claude): the usual heights of each tree, from and to (`data/source/sky/tree_heights.csv`), whose middle is weighed by the species mix: crawling pine 2 m, mangrove 10, evergreen oak 12, cloud forest 15, birch and aspen 18, pine 24, oak 28, beech, maple and rainforest 30, spruce and birch 34, flooded forest 36, spruce and fir 37; lower where trees are sparse. Also lower on a bog (35 % of the usual height) and towards the tree line (from full height 3 °C above it down to 40 % at the line; user, 24 Dec, TRANSMISSION 541, values Proposed).
- **The walker plans with what it knows.** Unknown ground counts as average ground (the mean cost of the known ground), so it is neither a shortcut nor a wall. The walker looks again every 100 m. It keeps its plan unless the plan becomes unwalkable or a new one is more than 15% cheaper, and walking back over its own track costs double.
- **Couloir fix:** a couloir now needs rock walls standing **above** its floor on both sides. Gorge walls and uneven cliff bands no longer count.
- **Test terrain 2** (rounded hills, chaotic relief, a river gorge, a crooked scarp, three boulder chaoses, forest of varying density with steppe and scrub patches), effort in easy-metres:
  - straight line: 6 326, stopped at the gorge cliff after 2.5 km and cancelled;
  - local pathfinding with full vision: 15 059 (7.3 km, 2.5 h, along the gorge floor, 2 crossings);
  - local pathfinding with real vision, clear day: 19 061 (9.4 km, 3.1 h, 26 plan changes);
  - local pathfinding with real vision, fog: 19 197 (sight in forest is short anyway);
  - the player's chain of 6 segments: 12 665 with full vision, 13 196 with real vision (1 crossing above the gorge).
  - Finding: knowledge is worth about 25% of the effort on a long blind segment in forest; short segments placed by the player lose almost nothing.
- **Open:** placing boulder chaos automatically (granite, rockfall foot); scree and snow depth by season; seeing from a ridge versus from a forest floor in the UI; night and dusk ranges.

**v61 (13 Nov): gorges, forest sight as a zone, boulder chaos.**

- **Decided: no bank under a cliff.** A river bank needs one clear 20 m cell between the water and the foot of a rock wall. Otherwise the bank and the water beside it are impassable. A narrow river-filled gorge is a **canyoning zone** (a mode for later), and its walls are future climbing zones. In v60 this was the big bias: the walker went along a "floor" under the gorge walls.
- **Decided: tree symbols are decoration that shows density.** For sight, the forest is a continuous zone: canopy height and dimming are smoothed over about 60 m, and the seen area is a soft field drawn with soft edges (fog of war without grain; the final engine can antialias it further).
- The walker checks each step the same way the planner does (fixing a false stop), and goes straight where no walkable route is known, stopping at uncrossable ground.
- Boulder chaos is now placed by the generator: 55% of wet granite sheets (rain above 500 mm, relief under 700 m) get 1–3 fields on gentle slopes, mostly by streams.
- **Test terrain 2 again:** the long segment now finds no crossing of the gorge inside its corridor and stops at the cliff (2.5 km, full vision). With real vision it explores the rim first (4.3 km) before stopping. The player's chain crosses above the gorge head: 14 253 with full vision, and 16 020 with real vision (it met a boulder field it saw too late).

**v62 (13 Nov): organic boulder fields; movement, density and sight parameters for every cover.**

- Boulder chaos is drawn as tongues of blocks spilling down the slope and along valley floors, with fingers, clearings, patches of thicker and thinner blocks, and stray blocks beyond the edge. The round fields are gone.
- **Every ground and vegetation cover the generator draws now has parameters.**
  - New ground types: glacier ice, icefall (seracs, impassable in practice), moraine rubble, desert pavement, beach sand, dry lake bed, peat bog, ice-wedge polygons, alluvial fan. Snow is reserved for the seasonal snow layer.
  - New vegetation types: heath, **treeline thicket** (krummholz: the last \~100 m below the tree line, a very slow tangle), swamp forest.
  - Boulders and seracs also block sight (taller than the eye).
- **Ground weights** (speed ×w): soil 1, salt and desert pavement 0.95, rock slabs, crust, dry lake bed and fan 0.85, beach 0.8, gravel, badland clay and polygons 0.75, ash 0.65, seasonal snow 0.6, glacier ice and scree 0.55, marsh, dunes and moraine 0.5, bog 0.45, boulders 0.38, rough lava 0.35, icefall 0.15. The router avoids weights under 0.45.
- **Vegetation** (density range, movement ×(1 + move·density), canopy, sight): grass 0.1–0.35 / 0.25 / 0.4 m / none; dry grass 0.05–0.3 / 0.2; tundra 0.2–0.6 / 0.5; heath 0.3–0.8 / 0.8; reeds 0.4–0.95 / 0.9 / 2.2 m / 1/30; scrub 0.3–0.95 / 1.4 / 1.8 m / 1/70; forest 0.15–1 / 1.1 / 20 m / 1/22; swamp forest 0.5–0.95 / 1.6 / 20 m / 1/18; rainforest 0.7–1 / 1.8 / 32 m / 1/12; treeline thicket 0.6–1 / 2.2 / 2.5 m / 1/25.
- Slope steepness is a big subject for later; the present slope rules are base specs for movement.

**v63 (13 Nov): fog of war on the map; climbing ways.**

- **Decided: fog of war look.** The fog is 100% opaque, paper cream, textured with a darker dot matrix that blends into it, so it is never mistaken for a pale zone of the map. Isolated pockets of fog of 4 cells or fewer (50 cells since 23 Dec, TRANSMISSION 522) are cleared (for the eye and for play). The fog covers the names of unseen places.
- **Decided: climbing ways (CW), base rules.**
  - Any cliff or very steep rock segment can host climbing ways, each stored in one 20 m cell: none, one or several per segment, never more than its cells.
  - A cliff 1 cell wide gives a **Classic** climb (one pitch, from the foot of the cliff to the ground above). A cliff 2 or more cells wide gives a **Long Climb**: one pitch per cell, each rated on its own and summed up, and finishing a pitch counts as a rest before the next.
  - **Grades:** with less than 100 m of height difference 3 to 9, 100–200 m 4 to 9, 200–300 m 5 to 9, and so on.
  - Ways are found by contact. Climbing skill unlocks grades from 3 upwards; a way above the skill is forbidden.
  - On the map, ways are coloured by grade; too-hard ones are crossed in red.
  - One rope per pitch length, reused for every pitch of a long climb. Rappelling needs half the skill (skill 3 can rappel a 6) and the right rope length.
  - Climbing mechanics: to come.
- **Prototype:**
  - About one way per 400–600 m of good wall, more on limestone and granite than on soft rock. Steeper walls grade harder; most pitches land in the middle grades.
  - A cliffy limestone test sheet holds 164 ways: 21 classic, 143 long, grades 3 to 9 peaking at 6.
  - The map symbol is a disc for a classic climb and a rounded square with the pitch count for a long climb. A line runs from the foot to the top; a too-hard way gets a red cross over it with the grade still readable, and a small chevron when it can still be rappelled.
- **Resolved later (clean-up 15 Nov):** rappel with a doubled or a single rope (single rope riskier, see Descending a way); a long climb's grade is its hardest part; the skill-to-grade conversion is set in the climbing skill steps.

**v64 (14 Nov): climbing ways revised.**

- **Decided: parts of 100 m.** A climbing way under 100 m in total is a **Classic**, whatever its length. From 100 m it is a **Long Climb**: one part per wall cell, and a cell over 100 m is cut into 100 m parts plus the rest (250 m gives 100 + 100 + 50). Each part is graded on its own (3 to 9); the way's grade is its hardest part.
- **Decided: rappel rope.** The player chooses a doubled rope (twice the length, the safe technique) or a single rope (the length, a riskier technique). One rope serves every part of a long climb.
- **Decided: skill to grade.** Climbing skill 0–100 in steps of ten: 0–10 allows grade 3, 10–20 grade 4, and so on up to 90–100 for grade 9. The 50–60 and 70–80 steps bring other climbing competences but no new grade.&#32;
- Three times fewer climbing ways. Ways above the player's grade are greyed with a thin red cross, the grade still readable.
- **Fog of war colour:** candidates far from every terrain colour, lilac, slate and plum, next to the paper cream. Choice pending.

**v65 (14 Nov): the player's map by knowledge; long-climb unlocks; fog colour.**

- **Decided: climbing skill steps.** Steps 40, 50 and 60 unlock **Long Climbs**: up to 3 parts at 40, up to 6 at 50, no limit at 60. Every other step unlocks a grade: 0–10 grade 3, 10–20 grade 4, 20–30 grade 5, 30–40 grade 6, 70–80 grade 7, 80–90 grade 8, 90–100 grade 9. *Assumed:* rappelling a long climb needs the same parts limit. Replaced (16 Nov): rappelling needs only the total rope length (one rope or several) and 2 anchors of any type per 100 m part. A Classic (under 100 m) needs only the rope.
- **Decided: fog of war colour.** Slate with cadmium orange dots. *Replaced (23 Dec, TRANSMISSION 520): blank paper.* What was never seen is the cream of the paper (`#EFE6D2`), without dots, darker at night. *Changed (user, 24 Dec, TRANSMISSION 531, 537):* the known ground ends without a line, and fine diagonal hachures replace the grain of the paper: close together, in a tone only slightly darker than the paper (user, 24 Dec, TRANSMISSION 540). *Changed again (user, 24 Dec, TRANSMISSION 543):* plain paper, no pattern. Settings let the player choose the colour, a pattern and the pattern's colour. The choices offered are Proposed (Claude): colours Paper, White, Sand, Grey, Blue-grey, Slate or a free one; patterns None, Hachures, Crossed, Dots, Grain; pattern colours Dark paper, White, Brown, Grey, Blue, Orange, Graphite or a free one.
- **Proposed display rules for knowledge** (from the cell states unknown / remembered / visible and the clarity levels above):
  - **Well seen**, visible now within 15% of the sight range (480 m on a clear day): the full map, every symbol (single trees, stones, pools, small falls) and every name.
  - **Roughly seen**, within 45% of the range (1.4 km): no point symbols; forest and rock masses, contours, streams and textures.
  - **Seen far away**, up to the range (3.2 km): large features only (water, forest and rock masses, cliffs, glaciers, shaded relief), no contours, no small streams, no names; drawn faint.
  - Anything seen through vegetation drops one level; the Observation skill widens or narrows the bands.
  - **Remembered** (seen before, out of sight now): drawn at the best level it was ever seen, as it was last seen, desaturated and veiled; nothing live is shown there.
  - **Unknown:** plain blank paper, or the colour and pattern chosen in Settings (user, 24 Dec, TRANSMISSION 543).
  - Per cell the map stores the best level reached, the current level and the time last seen. *Still to come:* memories that fade with age, and changes in the world since a cell was last seen.

**v66 (14 Nov): knowledge never fades; blended view zones; view state changes.**

- **Decided: no fading with time and no change notices.** What the character has seen stays on the map as it was best seen, for the cartographic and exploration feel.
- **Decided: zones blend** (on the map, replaced on 24 Dec by the user, TRANSMISSION 527: three clean drawings, big shapes, map detail and every symbol, with a sharp edge between them; since TRANSMISSION 531 the unknown has no line and all these edges fray like the glaciers'; night, fog and the livelier colours of the ground in view still fade softly). Clarity is a continuous value, falling off smoothly with distance (10–20% and 35–55% of the sight range) along a noise-stretched distance, so the zones never form circles. Vegetation lowers it by up to one level. The map adds detail in layers faded in by clarity, and the veil of memory fades in and out with visibility.
- **View state changes** of a cell (states: unknown; known at clarity far, rough or well; each either live or remembered):
  1. **Discovered:** unknown → known, at the clarity of that first sight (distance, light, vegetation, Observation skill).
  2. **Refined:** seen again with better clarity (closer, better light, a gap in the trees) → more detail. Never the other way: detail is the best clarity ever reached.
  3. **Out of sight:** live → remembered when it leaves the line of sight (relief, vegetation, beyond the range): the veil comes on, the detail stays.
  4. **Back in sight:** remembered → live; the veil lifts, at the best of the new and the old clarity.
  5. **Light changes** (dusk, night, fog, low sun, snowfall): the live area shrinks and the rest becomes remembered; nothing is lost.
  6. **Cleared pocket:** a fog pocket of 50 cells (2 ha) or fewer becomes known, as clearly as the ground around it (user, 23 and 24 Dec, TRANSMISSION 522, 523; 4 cells at far clarity before). The edge of the known ground is a smooth line. In weather fog, ground already seen stays readable, paler (user, 23 Dec).
  7. **Found by contact:** climbing ways (and later other features) appear in full when walked next to, and stay.
  8. *Not decided:* knowledge from found maps (lower precision), and what a new character inherits after a death.

**v67 (14 Nov): test of 10 m cells (question open).** The user wondered whether 20 m cells keep the player too far from the action. A test generated the same ground at 10 m cells with the same display size: a 2.6 × 1.4 km window shown as large as a normal sheet, so everything is twice as large on screen and the sight range covers more than the window.

- **What changes:** cliffs, passages and walls are drawn finer, and the walker reacts to obstacles of 10 m. The scale feels closer.
- **What it costs:** four times the cells per km². That means 2 720 sheets for a 100 km world instead of 680, four times the storage, and four times the work per look and per route search. Generation time per sheet stays the same.
- **What would need rework:** the generator's own details (cliff bands, small relief, symbols, dolines) are sized in pixels, so at 10 m they come out at half their real size. Climbing-way density and the walker's re-planning step are counted in cells and would need to be expressed in metres.
- **Options:** keep 20 m; switch to 10 m everywhere; or a hybrid, with 20 m for the world, movement and traffic plus a finer close-up rendering around the player. *Decision pending.*

**v68 (14 Nov): hybrid scale; memory keeps its colours.**

- **Decided: hybrid scale.** The world, movement, paths and knowledge stay on 20 m cells. The close-up view shows the **same terrain zoomed ×2 with 10 m-scale elements**: areas, relief, cliffs and water are enlarged with their lines kept thin, while trees, shrubs, stones, scree, tufts and rock hatching are drawn again twice as densely at their usual size, so each stands for a 10 m piece of ground. 10 m everywhere was tested and is not needed. The close-up costs one more build of the sheet's symbols.
- **Decided: remembered ground is not grey.** The map is cartographic knowledge: the explorer records zones, relief, water, rock and names, and those stay in full colour at the best clarity reached. Single elements (each tree, stone, pool) are not recorded: they show only where the ground is in view now, at its current clarity. Ground seen only from far keeps a light paper wash.

**v69 (14 Nov): seen once, on the map forever.** *Decided (replaces the remembered state of v65–v68):*

- What has been seen stays on the map **forever, with all its detail**, at the best clarity ever reached, including single trees and stones where the view was close enough. There is no remembered state, no fading and no greying.
- If a place changes, the map keeps its old look until the place is seen again; then it updates, with no notice.
- The ground in view now is drawn a little more vivid, to tell what is seen now from what was seen before.
- The 20 m view is the normal map; the close-up with 10 m-scale elements is a zoom the player triggers.

**v70 (14 Nov): the standard view; contour numbers.** *Decided:*

- The **standard map view** is the close-up with 10 m-scale elements, on the 20 m world. The **20 m view** is the zoomed-out view, triggered by the player (corrects the v69 note).
- **Contours in the standard view:** every 10 m, index every 50 m, with **altitude numbers** written along the index lines, sparse, IGN 1:25 000 style. The top of the figures faces uphill, so some read upside down, as on IGN maps. Numbers show only on ground that was well or roughly seen. The zoomed-out 20 m view keeps 20 m contours in high mountains.
- The end of the detailed sight range fades over an extra \~100 m (on a clear day from about 320 m to 740 m), so there is no visible edge.

**v71 (14 Nov):** the contour altitude numbers are drawn on every Biome Atlas sheet (world sheets, the structure viewer, the test sheets), sparse and clear of the summit and fall names. Next: the user defines the remaining mechanics.

**The 20 m map (user, 25 Dec, TRANSMISSION 561)**, the test map and the live view, carries the altitudes too, in the same style: every 100 m on the index contours first, on an ordinary 20 m contour only where no index one is near. They take the ink of their contour, the light, the snow and the night of the map, and on the explorer's map they show only on ground known at map detail. Proposed (Claude): the distances of the paper map; none over water or cliffs; over trees only where no open ground is near.

**The big paper map (user, 25 Dec, TRANSMISSION 558)** carries the altitudes inline on its contours, in the same style: sparse, the figures' top uphill. They are text laid on the map by the viewer, the same size at every zoom; closer views keep the numbers of the farther ones and add more. Proposed (Claude): 150 screen pixels between two numbers at least; on the index contours first (every 250 m, or 50 m where the contours are finer), on an ordinary contour only where no index one is near; brown on ground, grey on rock, blue on ice; none on cliffs, bends or crowded slopes.
