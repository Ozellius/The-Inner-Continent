---
paths:
  - "core/src/worldgen/**"
  - "core/tests/worldgen/**"
  - "reference/prototypes/biomes.html"
---

# World generation rules

- The reference is the Biome Atlas prototype, `reference/prototypes/biomes.html` (v71). Its guide is `docs/DEV_GUIDE_prototype.md`. Read the relevant part of the guide before porting a step.
- Landmarks (glaciers, gorges, horns, dunes...): read their entry in `docs/landmarks/LANDMARKS.md` and the Atlas build lines it cites before writing one, and put the render beside `docs/landmarks/renders/` (or `regression/`) before showing it. Since 12 Dec (user, TRANSMISSION 327) the Atlas is no longer the golden reference: stay at least as good, but improve on it where the user's maps or real places show better.
- M1 ports first, improves after. Steps 1 to 4 must match the prototype on fixed seeds (heights, masks, placements within tolerance, same picture). Generator v2 comes only after parity, behind a version bump.
- Never add a draw to an existing random stream: it shifts every later value and changes all existing worlds. In the prototype this means no new `rnd()` calls in `genWorld` (use `rnd2()` or `fbm` with a new seed offset). In Rust, give each subsystem its own seeded stream.
- Sheet codes (`S_R_B_T_P_C_W_A_D_X_Y`) and world codes are the debug currency. Every test failure prints the code that reproduces it.
- Pristine world: no human elements.
- Generator v2 is frozen (4 Dec, TRANSMISSION 233, snapshot hashes in core/tests/worldgen_snapshot.rs): any change to its output is a new version (G3) behind its own branches, like v2 over v1.
- Changes made only for speed (TRANSMISSION 575) must give the same worlds byte for byte, proven on every kept world and on the older versions, then listed in `core/same_output.txt` (`docs/DEV_GUIDE.md`, "A faster generator"). Floating-point sums keep their order: a sum split between cores or added in another order is another world.
- Known issue fixed in v2 (user, 3 Dec): relief has a strong directivity. Break it with variation, random or following the regional tectonics and slope direction.
- The 100 m global pass and the 20 m tiles are the official method (user, 4 Dec, TRANSMISSION 237). They are not frozen yet: they freeze with snapshot hashes at the M1 gate. Until then, any change to their output is shown to the user as before/after pictures (`global.mjs --before=`, `tiles.mjs --compare`).
- Tile and border seams (user, 3 Dec): earlier versions lost rivers at tile edges and showed seams at tile and map borders. Rivers and other networks are traced once on the whole world sheet; tiles only draw them, never decide them. Anything a tile computes from neighbours uses an overlap margin. A seam test checks that heights and rivers agree across every tile edge.
- Prototype regression (parity work): `syn.js` must print 28, `climbe.js` must end with `[]`, `ph.js` must print 400. Scripts are in `reference/scripts/`.
