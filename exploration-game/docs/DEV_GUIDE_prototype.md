# Biome Atlas: developer guide (handover)

State at **v71** (13 Nov 2026). Read `claude/TRANSMISSION.md` first (design decisions, open points), then this file before touching the code. Any model or session can pick up from here.

## Where things live
- **Game:** one self-contained HTML file, `biomes.html` (~4400 lines, ~650 KB). A copy is in this Project at `claude/biomes.html`.
  - Session workspace path: `/tmp/claude-0/-home-claude/6512e4ae-6080-5dc2-99de-02c59872592a/scratchpad/biomes/`. It may not exist in a new session. If it doesn't, restore the folder from the Project copy or from `Artifact read` on the published artifact.
- **Published artifact:** https://claude.ai/artifact/SpqfcRTtDj9qfGtBM3UZVN (v71). Always republish to this same URL. From a new session, read it first, then publish with `url`.
- **Design doc (Claude Docs):** container `{"kind":"project","id":"c567941c-863a-4268-abfd-fa96e250051d"}`, node `f5086813-9e5a`.
  - Append one note per version with `mcp__Claude_Docs__update`, engine `prose`.
  - Payload: `{"ops":[{"op":"insert","target":{"kind":"blocks","ids":[<last block id>]},"side":"after","source":{"as":"markdown","from":{"kind":"inline","content":"..."}}}]}`.
  - The last block id is given at the end of this guide ("Handover state"). Each update returns the new ids; if the id is stale, read the doc first.
- **Backups:** `biomes_vNN_backup.html`, one per published version. The latest is `biomes_v71_backup.html`.
- **Test scripts:** Node + Playwright, run from the `biomes/` folder. Key ones are copied to the Project under `claude/scripts/`.

## Working routine (what the user expects)
1. The user sends reference screenshots (IGN 1:25000, OpenTopoMap, satellite) or bug reports, often with a seed or a sheet code.
2. Fix or add. Back up first (`cp biomes.html biomes_vNN_backup.html`).
3. **Run the regression** (below). Every check must pass.
4. Publish to the same artifact, with a version label of 60 characters or fewer.
5. Add a short doc note: what changed and why.
6. Reply concisely: what changed, what is known to be imperfect, and what comes next.

## Standing user instructions
- A pristine world: **no human elements** (no roads, villages, fields, buildings).
- The UI must be usable on a phone.
- **Be careful not to break things.** Prefer additive changes guarded by conditions. Keep the regression green.
- Any terrain can have exceptional structures.
- The structure viewer is one window, with a "New sample" button that shows the seed.
- Sheet codes are the debug currency. The user quotes them; reproduce from them.

## Regression (must pass before publishing)
```
node syn.js braided,meander,trough,dunes,badlands,mesa,tower,lava,lagoon,cliff,thermo,delta,estuary,steppe,ponds,patagonia,kazakh,canyonland,hillriver,dunelag,alpine,limehigh,junglehill,cloud,highcold,highgran,edgeriver,saltpan | grep -cE '"nan":0,"uphill":0'   # must print 28
node wq.js biomes.html '[[0.3,0.3],[0.5,0.5],[0.7,0.4],[0.2,0.7],[0.8,0.7]]'   # water quality per sheet; no new dry/broken rivers
node climbe.js biomes.html     # must end with []   (no rivers climbing uphill)
node ph.js                     # must print 400     (no horizontal scroll at phone width)
```
The full set takes over 2 minutes, so run it in the background. `syn.js` builds synthetic sheets (base relief, temperature T, rain P, lithology, inflows) and checks for NaN heights and uphill river steps.

## Architecture map (line numbers approximate)
- **~178–480, shared helpers:** `hash, vn, fbm, ridged, clamp, smooth, field, blurF, quant, S (bilinear sample), grad, slope, chaikin, iso/area/contours, cliffs, forest, marsh, nearest/distTo, peaks, strata, bands, route, evolve`.
- **~483, `hydroNet(F, o)`:** the river network from a height field. It returns `net` (parts.lines, isLakeAt, distBig, mainW…).
- **~728–2830, hand-made biome sheets:** `P.temperate`, `P.desert`, … `P.permafrost`. These are older, fixed sheets.
- **~2838, `P.tile(o)`:** the main procedural engine used for world sheets. It is the largest part, about 1100 lines.
  - Grid: `G=4` px per cell, `NX=261`, `NY=141`, `mpp=5` m per px, so one cell is 20 m.
  - Pipeline: base relief from the world, then lithology `LT` (0 crystalline, 1 limestone, 2 soft; `shares[]` holds each rock's share of the sheet), then terrain styles. Each style is guarded by a strength factor: glaciers, badlands (`BADA`), folded limestone (`foldOn`), gorges (`style==='gorge'`), rainforest (`jgK`), mid-mountains (`midK`).
  - Then hollow handling: lake cap, small hollows filled, **karst pass** (v46), then `hydroNet`, wetlands (`WPF/WSF/WMF/WTF`, `wetKind`), climate cover, and layers.
  - Water is drawn in the shared passes `xCas/xFil`. `SEAF` is a **signed** sea field: land is `SEAF[q] <= 0`.
- **~3975, `erode()`, and ~3993, `genWorld()`:** the world map.
  - The setting is one of stable / collision / subduction / rift. Each world has `belts`, massifs `M`, singular structures `sing` (inselberg, scarp), volcanoes `ED`, erosion, rain with rain shadow, temperature, rivers, and estuaries.
  - Rock provinces give `lith`, then each cell gets biome weights `W`.
  - v46 added `rnd2` (a separate random stream), the plains mask `plainK`, the foreland fold belt `fold`/`FOLD` (forces limestone), and tepuis `tep`.
  - **Do not add calls to `rnd()` in genWorld**: that shifts every later random value and changes all existing worlds. Use `rnd2()` or `fbm` with a new seed offset.
- **~4221, `STRUCTS`:** the structure viewer list. `structOpt(kind, r)` passes options through to tiles: `o.badKind, o.wetKind, o.jgDrown, o.forceStyle`.
- **Debug hooks:**
  - `window.__loadCode(code)` and `window.__sheetCode()`.
  - Sheet code format: `S_R_B_T_P_C_W_A_D_X_Y`, e.g. `S300_R3_B0_T10_P900_C1_W2_Acollision_D0.85_X50_Y50`.
  - `window.__braids([seed])` is for the viewer.

## Known traps (learned the hard way)
- **Sentinel values:**
  - `SEAF` is signed: test land with `<= 0`, not `=== 0`.
  - `bigRiv` returns `-9.25` outside its radius; skip that value. Treating it as a height made step cliffs.
- **Random numbers:**
  - Don't call `rnd()` inside per-cell closures in the tile (it hung once). Use `hash(i, j, sd)`.
  - `rnd(n, k)` in the tile is keyed and deterministic.
- **Viewer code** sits outside the tile scope: use `smoothc`, not `smooth`.
- **Lake cap:** deep carving made slots. Cuts are capped at 70 m with V-shaped walls, and long deep trenches are refused.
- **Gorges:** fill the floor when `DG < 180`, including after the course fix. Undo small-catchment notches. Cliff "wrong way" reports were about cap geometry; the cliff symbol itself was right.
- **Folded limestone:** cluses only cut through raised runs of 25 points or fewer. The cap formula is in the code comments.
- Patch attempts tried and reverted: an inward-cliff mask (Mk), and lowering marl combes.
- **Rainforest big rivers:** use the field-based river with braided-style islands. Polygon islands were full of artifacts.
- After any change to how hollows are filled, re-run `climbe.js`. Uphill steps show up there first.
- **Comments in one-line code:** many lines hold several statements. A `// comment` inserted mid-line silently comments out the rest of the line (v51: it removed the lake-cap's `Lt` declaration and crashed `syn.js trough`). Use `/* … */` for any comment that is not at the end of a line.
- **Volcano shape noise:** never scale height noise by the edifice height (the old ±10% gave 180 m humps on a 1800 m cone). It is capped at ±15 m.

## Diagnostic scripts (biomes/ folder)
- `code.js`: sheet code to a tile screenshot.
- `zoomv.js`: zoomed region of the viewer.
- `ovs.js` / `ovr.js`: world overview screenshots, in biome mode and relief mode. `HF=` picks another HTML file and `PFX=` sets the output prefix, which makes before/after comparisons easy.
- `prof.js`, `rprof.js`, `xs.js`: height profiles and cross-sections.
- `dang.js` / `dang2.js`: dangling stream ends.
- `cl.js`: cliff tick direction.
- `svs2.js <structure> <seed…>`: renders structure-viewer samples to `svs_*.png` and logs "BAD" lines. `inward.js`, `lk.js`, `who.js`, `jscan.js`: older one-off probes.
- `review.js "<world code> <world code> …"`: broad health scan (6 spots per world): flags NaN heights, uphill rivers, mouth errors, page errors, slow sheets. About 10 s per sheet.
- `pf.js seed,T,P,relief,lith,inflow`: a synthetic cold sheet to `pf_*.png`.
- Playwright and Chromium are preinstalled in the cloud container (`require('playwright')`). Do not reinstall them.

## Roadmap
- **Permafrost, still open:** palsa bogs, solifluction lobes on slopes, thaw slumps, taiga on permafrost (larch forest at -10 °C), sand bars on arctic rivers.
- **Later:** volcanic and salt terrains; coasts (island river convergence); small landforms.
- **World refinements:** a narrow Urals-like single range; an abrupt mountain front over a flat basin (Mendoza). Tepuis currently erode into rounded mesas at world scale.
- See `claude/REVIEW.md` for the terrain-by-terrain review and the list of known weak spots.

## Version notes
### v46: karst lakes, world diversity
- **Karst:** limestone hollows are filled and kept dry (`KDRY`, no marsh). Only one large hollow, the lowest on the sheet, keeps a lake (a polje). Skipped when `thermK > 0.2`.
- **World:** broad plains (`plainK`); a Jura-like foreland fold belt in about 65% of collision worlds (`fold`/`FOLD`, forces limestone); tepuis on stable worlds (`tep`). All on the separate random stream `rnd2`.

### v47–v48: permafrost lowland
- **Cold lowland climate (`pfLow`, top of `P.tile`):** on cold, low-relief sheets `o.Pr` is wrapped so little rain counts as wet (up to 900 mm). `PrReal` keeps the true snowfall for the snow line and glaciers. `eLxy` is lowered by `14 * pfLow` (no glaciers or old glacial troughs on continental lowlands). The bare-rock threshold in `rockM` and the frozen-lake threshold `frozM` are lowered by `12 * pfLow` (tundra and blue summer lakes instead of rock and white ice).
- **Thaw lakes (`PFlakes`, right after the "small lakes" block):** dug after the hollow-draining passes (the old early carve was drained away by the cut pass and is gone). One look per sheet, `pfKind` (option `o.pfKind` forces it):
  - `lobed` (commonest): rounded lakes with scalloped shores, often merged in clusters (Yamal / Gydan references);
  - `oriented`: long ovals all on one axis `pfAx` (Alaska North Slope);
  - `shield`: fewer, ragged lakes along the structural grain on crystalline ground (Canadian shield, Nunavut). Chosen when `shares[0] > 0.5`.
- **Drained basins (`PFD` field):** drawn only (pale floor, marsh marks). Do not level their ground: that made closed hollows which refilled as lakes. Some carry a pingo (a real 10–35 m mound added to `F`, list `pingos`).
- **Drawn-only marks:** ice-wedge polygon net (`polyM`, Voronoi cracks, cell 9 px), pingo hachures, beaded pools along brooks (`beadedStream` in `xCas/xFil`).
- **Viewer:** three new structures, `pflobed`, `pforient`, `pfshield`.

### v48: review fixes and clean-up
- **Lake cap:** a long deep outlet cut is refused (more than 40 cells cut deeper than 25 m). It used to carve a straight water-filled slot with cliffs across jungle and mountain sheets (visible in `syn.js junglehill`). Such a lake now keeps its level.
- **Oxbows:** only on the flat floor beside the river (slope under 0.05, within 5 m of river level). One used to sit on a hillside (`syn.js edgeriver`).
- **Dead code removed** from the tile: `Bl2, Fc, Fpre0, cutSid, seenSid, fanDist, nb0, nThermo, lk0, Pq`.

### v49: permafrost from references, river cutoff fix
- **Shield lakes (`pfKind === 'shield'`, block before the oval thaw lakes):** a stretched noise field along the grain, low ground favoured; top ~14% patches on gentle ground (slope < 0.14, away from the river course) are dug below the lowest point of their rim; noise bumps inside are kept as low rocky islands; banks within 4 cells are eased to ~1 in 4 so the shore is not a cliff. Gives ragged, branched, island-dotted lakes.
- **Tundra meanders:** `hydroNet` takes `wanderK` > 1 on flat permafrost (`1 + 3 * thermK` on slope < 0.02) and `wanderRise: 3`. Inside `hydroNet`, the short wobble terms are divided by `wanderK`, so a stronger wander grows smooth bends, not zigzags; `bigShift` uses `min(1, wanderK)`.
- **Arctic big river:** the rainforest big-river build (`bigRiv`, side-channel arcs, mid islands) also runs when `arcticRiv` (thermK > 0.2, not tropical). Islands pale tundra with pond dots (`islandPond`), report "Tundra river islands".
- **Drained basins:** a route fill (`RpD`) levels any hollow on a drained basin floor to its spill height, then the pingo is raised. Pingos no longer end up as islands in a lake.
- **Thaw lakes keep clear of the river course:** `DG >= 25 + 1.3 * a`.
- **Bug fix, all cold sheets:** `coldNoChan` used `Rg`, a drainage measured before lakes and fills moved the rivers, so a big river could vanish mid-sheet below about -2 °C. It now uses `RgN`, measured just before `hydroNet`, and frozen lowlands (`pfLow`) are exempt.
- `dbgr.js` (env `TT` temperature, `HF` file): lists river lines by class and sid for a synthetic cold sheet with a big inflow; useful to find where a river stops.

### v50: straight lines
- **Canyons:** the canyon distance field `DC` (and drainage `AC`) is read through a smooth domain warp (amplitude 14 px, scales 70 and 22 px) right after the chamfer pass. Canyons wind and their junctions curve instead of following grid legs. The warp is continuous, so canyons stay connected and apart; the route fill after carving levels any bump on the floor.
- **Lagoon sand bar:** its offset from the shore `bk` swings by up to ±50 px along the coast (scale 240 px), and `SEAF` is graded on both sides of the bar, so its outline is drawn as a smooth curve, not grid steps.
- **Karst fill runs twice:** `karstFill()` is now a named function, called after the small-hollow fill and again just before `hydroNet`. The doline refill and lake-cap cuts between them could leave trenches that flooded into straight-sided lakes on limestone. The report line is added once (`karstRep`).
- `rep1.js <sheet code>`: prints a world sheet's report blocks, lake count, and its temperature, rain and relief.
- Main river courses were left as they are: on world sheets they are already smoothed and wandering; the straight legs seen in `syn.js braided` / `trough` come from the synthetic V-shaped base.

### v51: volcanoes from references (Pelée, Kerinci, Agung, Villarrica, Sajama, Chao, Atitlán, Mt Kenya)
- **Edifice build (tile, "volcanoes from the world map"):** `vList` = world volcanoes plus post-caldera cones. Per volcano:
  - cinder cones: truncated top with a bowl crater; ~45% breached on one side (horseshoe);
  - stratovolcano: small summit crater; ragged outline (angular noise on `u`);
  - **radial ravines:** two sets of ray-aligned ridged-noise grooves (`NA` and `2·NA` rays), the second taking over down the flanks so ravines branch; depth `Dm = (5 + 45·ageK)·vWet·min(1, h/700)` (old and wet volcanoes are deeper); cones and shields 0.35–0.4×; a soft warp so rays are not straight. Report "Volcanic ravines".
  - **flank collapse** (35% of old/dormant stratos): an amphitheatre scar near the top opening downslope, and 50–100 hummocks (Gaussian mounds) at the foot in that direction. Report "Debris avalanche".
  - **caldera:** ragged outline (±20%), `CALD` mask; 1–3 tall young cones on the floor (islands); the lake cap skips hollows that are mostly caldera; just before the cap, the rim band (u 0.84–0.96) is raised to 55% of the floor→rim height so streams cannot drain it. Only works when the caldera fits inside the sheet; world calderas (5–12 km) are larger than a sheet.
- **Lava flows:** paths wander (±1.1 rad) and are thinner (3.5 m) so they read as lobes, not straight ramps.
- **World volcanism boost:** `addProv(R)` builds one province from a random stream; the original loop uses `rnd`, and one extra province may be added from a separate stream `rnd3` (subduction 55%, rift 45%, collision 10%, stable 3%, scaled by area). Existing worlds keep their volcanoes. Over 16 seeds each: subduction 17→24 provinces, rift 17→24, collision 3→5, stable 0→1.
- **Viewer:** `vstrato`, `vcaldera`, `vcones`.
- Scripts: `vt.js seed,T,P,kind,r,h,age[,x,y]` renders one volcano on a flat sheet; `vw.js` counts volcanic provinces per plate setting; `size.js <codes>` measures sheet SVG and height-grid sizes.

### v52: progressive calderas, geothermal fields on world sheets
- **Caldera profile (`v.k === 'caldera'` in the tile):** a broad volcano whose top collapsed. The caldera radius is `CRC = 0.38` of the edifice radius. Outside it, gentle flanks `h·((1−u)/(1−CRC))^1.35` up to the rim; inside, a steep wall down to a flat floor at 0.42·h (slightly dished). The rim is ragged (±16% on `u`), the outer foot nearly round (±6%). Ravines are allowed on the outer flank (u > 1.25·CRC, 0.6× depth). Post-caldera cones sit inside the caldera (radius `ru·CRC·r`, height 0.4–0.65·h) so they stand out of the lake. The rim-closure band and the `CALD` mask follow `CRC`.
  - The old profile was a narrow ring 250 m high on flat ground (user report, viewer "Volcanic cones and lava" seed 6739).
  - Viewer `volcano` calderas are now 2.8× wider and 1.1× higher than its cones; `vcaldera` edifice radius 560–700 px.
- **Geothermal fields (tile, `GEOF`, computed just before the forest):** strength `gk` from the world's geothermal biome weight (`o.geo`, passed from `buildTile`), raised on calderas (0.85), young vents (0.55) and dormant stratovolcanoes (0.3); `o.geoForce` forces it. Skipped on permafrost. 1–4 fields on flat ground (slope < 0.1), preferring stream or lake sides, caldera floors and young vents; at least 180 px apart; radius 22–56 px.
  - Each field: sinter crust (drawn after all vegetation; `forM` also excludes it), hot pools (`ellipsePools`), geysers, fumaroles, mud pots, small explosion craters (hachured ring around a pool); streams within ~30 m of the crust drawn orange (`warmStream`). Symbols go in `xFil`, over the water.
- **Viewer:** `vgeo` (geothermal field on a high plateau with a river).

### v53: geothermal zones fitted to the ground; maars, lava domes, lahar valleys
- **Geothermal placement moved before `hydroNet`** (block "geothermal zone", just before the second `karstFill()`), using a route `Rq` instead of `net`:
  - a site's disk must be dry (no lake `Rq.h − F > 0.3`, sea, ice, or river over 4 km²), gentle (relief over the disk < 0.09 of its width) and not crossed by many streams; a stream within 50 px scores higher, as do caldera floors and young vents;
  - fields gather in one **zone** (geyser basin) of radius `160 + 200·gk` px around the best site; up to `1 + 8·gk` fields;
  - each field's ground is pulled 85% towards a fitted plane with half its tilt (a gentle terrace), then route-filled within 1.5 r so no lake forms on the crust;
  - sometimes (45%) one **travertine terrace** on a 0.08–0.3 slope in the zone: ground stepped into 2.5 m ledges, drawn white with orange rim lines (iso-lines every 2.5 m inside the mask) and small pools.
- **Drawing (just before the forest):** `GEOF.crustM`, `travM`, `altM`. `altM` is **altered ground**: pale bare halo around each field and along links between fields closer than r1 + r2 + 140 px, so a basin reads as one zone; a few dead-tree dots. `forM` excludes `altM` and `lahM`. All crust layers skip water and channels (`dryC` with `offChan`). Feature symbols skip lakes, sea and channels.
- **Maars and lava domes:** small non-post-caldera cones become a maar (13%, hash-chosen) or, if young or dormant, a lava dome/coulée (13%). Maar: low tuff ring and a crater dug below the ground (lake, protected by `CALD`). Dome: elongated (`v.el` 1.3–1.9, axis `v.an`), steep-sided, flat-topped, with arcuate ridges. No ravines on either. Reports "Maars", "Lava domes".
- **Lahar valleys (`lahM`, `LAG2`):** for young and dormant stratovolcanoes, calderas and shields, every channel cell with more than 0.3 km² of drainage between 0.3 and 2.2 radii stamps a grey sandy floor 60–180 m wide (wider downstream and on young volcanoes); around an active vent, flat ground at 0.55–1.7 radii lies under ash and pumice. Drawn grey with gravel dots; no trees. Report "Lahar valleys".
- `vt.js` accepts kind `ldome`.

### v54: movement engine prototype (not wired to the UI yet)
- Functions just before `svgOf`, exported on `T`: `walkPlan(p, A, B, o)`, `walkTraffic(traffic, route)`, `walkPaths(traffic)`, `walkSvg(route, o)`, `WALK`.
- **`walkPlan`:** A* over (cell, heading) on the 20 m grid, 16 directions (knight moves too, no jumping lake corners), inside a corridor of ±`o.half` m (default 150) around the Movement Segment A→B.
  - Step effort `walkEffort(|s|) = 1 + 8s²`, + `30(s − 0.27)` above `sMax`, + `120(s − 0.62) + 4` above `sSteep` (absolute slope: down costs like up, so it zigzags both ways). Fords ×2.5; lakes and sea blocked. Turn cost per 22.5° (6 / cell length) keeps legs long, so switchbacks reach the corridor edge. A ±12% per-cell roughness (`hash`) makes routes on even ground wander.
  - Path cells (`traffic ≥ pathThr = 3`) cost ×0.6 while the step heads within 45° of the segment, so the walker follows a path, then leaves it.
  - No route in the corridor: retried with a corridor 2.5× wider; still none: straight line, `blocked`. `o.optimize === false`: straight line, every slope paid.
  - Result: `path`, `cells`, `steps` (each with slope, `mode`, `ford`, effort), `effort`, `dist`. Modes: `walk`, `steep` (above sMax), `couloir` (steep and the walkable strip across the step is 4 cells or fewer), `climb` (above sSteep).
- **`walkTraffic`:** +1 per cell per walk; a cell not yet a path gives its pass to an adjacent path cell (judged on the traffic before this walk), so tracks 20 m apart merge.
- **`walkPaths`:** path cells chained (8-neighbour and knight links) and smoothed. `walkSvg`: real movement line, fading towards the start, coloured by mode.
- `wk.js` renders the six demo screenshots (`wk_*.png`), copies in `claude/walk/`.
- Open questions for the user: corridor width rule, slope thresholds, couloir width, what alpinism mode requires (gear, skill), path threshold and decay over time.

### v55: geothermal zones kept to flat ground
- User report: viewer `vcones` 86559 and `vgeo` 66690. Fields cut terraces with cliffs into a cone flank, travertine stepping drew a mess of orange lines, and the pale altered ground ran over scarps.
- `siteScore`: relief over the disk < 0.07 (flat fields) or 0.08–0.2 (travertine); and no slope above 0.16 (0.28 for travertine) anywhere within r + 30 px.
- Flattening is a gentle easing capped at ±3 m per cell (it could cut terraces). Travertine no longer steps the ground; its rim lines follow the contours every 4 m.
- Masks fade with slope: crust stops above slope 0.14, travertine 0.24, altered ground 0.2. Links between fields only where the ground between them stays under 0.16.

### v56: geothermal covers under the contours; movement rules per the user
- **Ground covers under contours:** the lahar floor, altered ground, sinter crust and travertine layers are now drawn just before the hillshade and contours (not after them), with opacity 0.55–0.82, so contours run across them and the ground they formed on shows through; the sinter edge band is translucent too, so the zone blends at its border.
- **Movement rules (user):**
  - The route is the **least-curvature** route that never takes a step steeper than `sMax` (0.27, about 15°; slope absolute, up or down) inside the corridor. Step cost = length·(1 + 2s²) + `0.3·td²` per turn (td in 22.5° steps), so sharp turns cost far more than gentle ones. On slopes too steep to go straight this gives long diagonals turning at the corridor edge.
  - **If no such route exists, the walker goes straight** (`blocked`), paying the full slope effort. The old corridor-widening retry is gone.
  - Modes: `climb` = crossing a cliff or vertical rock (slope above `sCliff` 1.0, about 45°); `couloir` = rock (slope above `sRock` 0.7 and steeper than the step) on both sides within 3 cells across the step, i.e. a narrow passage; `steep` = slope above sMax; else `walk`.
  - **Path merging within 2 cells** (`WALK.merge = 2`, 40 m): a track joins the nearest existing path cell in a 5×5 window.
  - Straight-line routes also return `cells`, so they count for traffic.
- The user will send hiking-trail references to tune the movement model.

### v57: movement fixes (user review of the v56 screenshots)
- **Couloirs go straight:** a couloir mask `COUL` (cached in `o._coul`) marks cells of slope 0.12–0.7 with rock (slope above 0.7 and 1.5× steeper) on both sides within 4 cells along the contour. Between two couloir cells, steps up to `sSteep` (0.62) are allowed and the turn penalty is ×4, so the walker follows the couloir line instead of zigzagging inside it.
- **Round hills, not over them:** each step also costs `8·dh` (up) or `3·dh` (down) metres of walking per metre of height (hiker's rule of thumb), divided by the cell length. Routes contour round a hill on the side the corridor allows (`wk_6_around_hill.png`).
- **Merge junctions:** `walkTraffic(traffic, route, thr, p)` records a link where a track passes from its own cells to a path it joined (or back); `traffic.links` is drawn by `walkPaths` when both ends are path cells. No link across a cliff (slope > sCliff) or a lake when `p` is passed.

### v58: movement, routing vs effort, test terrain (user review after hiking-trail references)
- **Design rule (user):** local pathfinding only avoids very difficult or impassable ground (cliffs, lakes, sea, steps steeper than sMax). Hard-but-passable ground (dense forest, fords, long slopes) is **not** avoided by the router: choosing to avoid it by chaining segments is the player's game. The fords ×2.5 routing factor was removed.
- **Effort score** (`steps()`, what the walk costs): `d·walkEffort(s)·(1 + 2·forest)·(1.5 if wading)·(0.6 on a path) + (8 up / 3 down)·|dh|`, plus 80 per river crossing (400 for the big river, `distBig < mainW/2`). `o.cover(x, y)` gives dense-forest density 0–1 (no tile field yet; the test supplies one). Results also carry `crossings`, `bigCrossings`, `forest` (m in dense forest).
- **Drawing only:** `walkLook(path, seed)` rounds corners, adds a sub-grid wobble (±1.1 px, about 5 m) along the track, rounds again. `walkSvg` uses it (`o.seed`).
- `sCliff` 0.8 (about 39°), `sRock` 0.65.
- **Test terrain `wt.js`:** river valley with an inflow, cliff band dying out westward into a ramp, lake hollow, a hill, a dense-forest patch (test cover). Long segment: ① straight line (effort 10142, 3 crossings, 1.4 km in forest), ② local pathfinding (9076, 1 crossing, 1.3 km in forest, goes round the cliff end), ③ a player's chain of 5 segments round the forest with one crossing (7210, no forest). Waypoints settable with env `WP`. Images `wt_S/P/C/SPC.png`.
- Hiking-trail references (IGN, 7 screenshots) received: switchbacks under rock bands, traverses along contour lines, trails following ridges and valley floors, couloir lines straight, paths avoiding forest interiors and keeping to one crossing.

### v59: movement per the user's decisions (see TRANSMISSION §5)
- `WALK`: `corr 0.2` (lens corridor: half-width `0.1·L·√(4t(1−t))`, min 1.6 cells; `o.half` still forces a fixed band for comparisons), `tooLong 3`, `season 92`, `levels [4,10,25,60]`, `minTrip 400` m.
- `walkPlan`: no fallback widening; if no walkable route, or the found route is longer than 3× the segment → `straight()`, which walks the line and **stops at the first cliff (slope > sCliff) or lake/sea**: `stopped {at, why}`, `cancelled`, `stuck` (reason). `o.day` and `o.traffic` give path levels; path factor by level ×0.85…0.55 in effort, ×1.05…1.2 in speed.
- Time: `hours` via Tobler `6/5.036 · 6·exp(−3.5·|s+0.05|)` km/h, ÷(1+forest), ×0.5 wading, 0.15 km/h climbing, +5/15 min per small/big crossing.
- Traffic: `walkNewTraffic()` (counts plus `.last` day plus `.links`). `walkTraffic(T, route, p, {day})`: purposeful trips only (≥ minTrip, route ≤ 1.8× straight, not cancelled), once per trip and per day per cell; merge within 2 cells to cells of effective level ≥ 1; a decayed cell restarts from the threshold of the level it still has. `walkLevelAt(T, c, day)`: level minus one per full season idle. `walkPaths(T, day, minLv)`.
- Scripts `wk.js` and `wt.js` updated (lens corridor drawn, stop cross, hours).

### v60: ground and vegetation as coded zones; real vision; test terrain 2
- **Registries (next to `WALK`, exported `T.GRDT`, `T.VEGT`):**
  - `GRDT`: ground types with a **fixed, uniform mobility weight** `w`: soil 1, rock 0.85, scree 0.55, boulders 0.38, gravel 0.75, marsh 0.5, sand 0.5, snow 0.6, lava 0.35, badlands 0.75, salt 0.95, ash 0.65, crust 0.85, water 0.
  - `VEGT`: vegetation types with a density range `d`, `move` (movement ×(1 + move·density)), `canopy` height in m, `sight` (dimming per m at density 1). Types: none, grass, steppe, tundra, scrub, forest, rainforest, reeds.
  - The weights follow load-carriage terrain coefficients (brush 1.2–1.5, swamp 1.8, loose sand 2.1).
- **Tile fields (end of `P.tile`, returned as `p.ground`, `p.vegT`, `p.veg`, one value per 20 m cell):**
  - Ground is picked in priority order from the cover masks: ice, lava, chaos, rock, badlands, salt pan, gravel bed, sinter, lahar, marsh (only where the map shows marsh: `marshM > 0.3` and no forest), beach/dunes, then scree (`rockM > −0.8`, slope `s50`–`s85`, cold or limestone), else soil.
  - Forest density is the **same value that places the tree symbols**: `forD0 · (0.45 + 0.55·smooth(0, 2.5, forM))`. `forD0` is now a named function passed to `forest()`.
  - Other zones use `vegD(type, x, y)`: noise (scale 40 px) between the type's `d` bounds, so density is never uniform inside a zone.
  - Scrub gets shrub dots (`shrubs` layer) spaced by its density, like the trees.
- **Boulder chaos (`o.chaos: [[x, y, r], …]`):** a pale field of heaped block symbols (`chaos`, `chaosBlocks`), ground `boulders`, report "Boulder chaos". It is a tile option only; there is no automatic placement yet.
- **`walkPlan` costs:**
  - Effort and Tobler time use the vegetation factor `vF = 1 + move·density` and the ground weight `gw` (effort ×vF/gw, speed ÷vF·gw). A path takes most of both away (keep 1 / 0.6 / 0.4 / 0.25 / 0.15 by level). `o.cover` (the old test patch) still overrides vegetation.
  - The router avoids only **very difficult ground** (`w < 0.45`: boulders, lava): step cost ÷w. Forest, scrub and fords are not avoided.
  - Results carry `byGround` and `byVeg` (metres; a `+` suffix marks density > 0.6). Each step carries `g`, `v`, `vd`.
- **Refactor:** the A* move is now a function `edge(c, dir, dd, first)`. `o.costCells` returns the planner cost of a given cell chain (−1 if a move is no longer allowed). `o.evalPath` scores a walked line as it is. `r.gCost` holds the A* cost.
- **Couloir fix:** a couloir now needs both rock walls **above** its floor (more than 6 m). Uneven cliff bands and gorge walls were flagged as couloirs.
- **Knowledge-limited planning:**
  - `o.know` (Uint8Array): unknown cells are assumed walkable at an average cost `UNK = 1 + 2·E[s²] + 5.5·E|s|`, measured on the known cells. Their slope, water and couloir status are ignored.
  - `o.lens = [A0, B0]` keeps the corridor of the original segment when re-planning from part-way along it.
  - `o.walked`: cells already walked cost ×2, so the walker turns back only when nothing better is known.
- **`walkView(p, at, {range, eye, know})`:** viewshed from eye height (1.7 m).
  - Rays are cast all round, about 2πR·1.2 of them, at a 0.5-cell step.
  - Relief hides what lies behind it, using the ground horizon. Below the canopy height, vegetation dims the line (Beer–Lambert: density·sight per m). A cell's surface (its treetops if wooded) counts as seen while the summed dimming is ≤ 2.3.
  - The 2-cell disk at the walker's feet is always known.
- **`walkSim(p, A, B, {range, every, know, log})`:** a walk with real vision.
  - The walker plans on what it knows. It checks each next step against the truth and re-plans if that step is blocked. Every `every` (5) cells it looks again. When new cells come into view, it compares its current plan (re-costed) with a fresh one and switches only if the old one became invalid or the new one is more than 15% cheaper.
  - Returns the route plus `know`, `views`, `plans`, `replans`, `switches`, `keeps`, and `stuck`/`stopped`. `know` can be shared between the segments of a chain.
- **`wt2.js`:** test terrain 2. Rounded hills plus chaotic relief at several scales, a meandering river (the tile carves a gorge), a crooked natural scarp, three boulder chaoses, and rain varying 260–1260 mm (forest of varying density, steppe and scrub patches).
  - Images `wt2_map`, `S`, `P`, `C`, `SPC`, `VP` (real vision, clear), `VC` (chain, real vision), `FP` (fog 350 m), and `wt2_fields.png` (debug of ground and vegetation). Env `WP` sets the waypoints, `MODE=full` skips vision, `SHOTS` picks the images.
  - Results with `WP=[[60,480],[340,420],[470,260],[600,140],[660,130],[800,110],[980,120]]`:

    | Walk | Effort | Distance | Time | Notes |
    |---|---|---|---|---|
    | Straight line | 6 326 | 2.5 km | 0.84 h | stopped at the gorge cliff, cancelled |
    | Local pathfinding, full vision | 15 059 | 7.3 km | 2.52 h | along the gorge floor, 2 crossings |
    | Chain, full vision | 12 665 | 5.6 km | 2.00 h | 1 crossing above the gorge |
    | Local pathfinding, real vision (clear) | 19 061 | 9.4 km | 3.10 h | 26 plan changes |
    | Chain, real vision (clear) | 13 196 | 5.7 km | 2.05 h | 12 plan changes |
    | Local pathfinding, fog | 19 197 | 9.3 km | 3.11 h | |

  - In forest, sight is about 50–130 m, so fog changes little there.
- `dbgsim.js <file>` runs a JS snippet against the wt2 terrain (e.g. logs of `walkSim` plan switches).

### v61: no bank under a cliff, forest seen as a zone, automatic boulder chaos (user review of v60)
- **Gorge rule (user):** a river bank needs one clear cell between the water and the foot of a rock wall.
  - `GORGE` mask in `walkPlan` (cached in `o._gorge`): value 1 marks a dry cell next to water with a rock wall (slope > `sRock`) on it or right beside it; value 2 marks the river water next to such a cell.
  - Both are impassable for the router, for the straight walk (stop reason `gorge`) and for `walkSim`'s step check.
  - These are the canyoning zones for a later mode. River-filled narrow gorges were the big bias in v60, where the walker went along the "floor" under the walls.
- **Forest seen as a zone (user):** tree symbols are decoration that shows density, not sight obstacles.
  - `walkView` reads canopy height and dimming from smoothed fields (`p._sight`, `blurF` ×3, about 60 m).
  - Each look builds a soft visibility field (1 − 0.6·dimming/2.3), blurred once. A cell becomes known above 0.3, which fills single missed cells and keeps lone hits.
  - `o.vis` (Float32Array) accumulates the soft field and is returned as `r.vis` by `walkSim`. `wt2.js` draws it as a smoothly scaled canvas image: soft fog of war, no grain.
- **`walkSim` fixes:**
  - The step check now measures between cell centres, as the planner does. Before, a step exactly at `sMax` from an off-grid start was refused, and the segment ended at once.
  - If the same step is refused twice, the walker goes straight on (the full-vision rule: pay, stop at uncrossable ground) instead of giving up.
- **Automatic boulder chaos:** on sheets with more than 30% granite, rain above 500 mm and relief under 700 m, 55% of sheets get 1–3 fields of radius 18–40 px. They sit on gentle granite slopes (0.03–0.3), mostly by streams, at least 120 px apart. Keyed `rnd(…, 4530–4533)`, so other random draws are not shifted. `o.chaos` places them by hand; `o.chaos === false` turns them off.
- **`wt2.js`:** draws `wt2_gorge.png` (debug of the mask). "Went straight" is shown in amber, while "stopped, cancelled" stays red.
  - With `WP=[[60,480],[340,420],[470,260],[600,70],[690,50],[800,110],[980,120]]`:

    | Walk | Effort | Distance | Result |
    |---|---|---|---|
    | Straight line | 6 326 | 2.5 km | stopped at the gorge cliff |
    | Local pathfinding, full vision | 6 326 | 2.5 km | no crossing in the corridor, so straight, then stopped |
    | Local pathfinding, real vision | 8 821 | 4.3 km | explores the rim, then stops |
    | Local pathfinding, fog | 12 003 | | |
    | Chain, full vision | 14 253 | 5.8 km | crosses above the gorge head, straight down steep banks |
    | Chain, real vision | 16 020 | | went through a boulder field it saw too late |

### v62: organic boulder chaos; every cover mapped to ground and vegetation parameters
- **Boulder chaos shape:** each field is a **tongue**, a chain of 4–7 lobes stepping downhill (gradient direction, with a sideways drift) and shrinking. In 35% of cases one or two fingers branch off. Lobes are spaced wider on gentle slopes, so the field spreads instead of piling up.
  - The outline is domain-warped at the field's own scale (amplitude 0.45 r), broken at 13 px, with clearings inside (fbm 20 px).
  - Drawing: a translucent pale fill (op 0.6); big blocks in patches of varying density (`chD`); small blocks too, with strays fading out up to 2.5 units beyond the edge.
- **Registries completed** (new types appended; existing indices unchanged): ground `ice`, `icefall`, `moraine`, `pavement`, `beach`, `clayflat`, `bog`, `polygons`, `fan`; vegetation `heath`, `krummholz`, `swampForest`. Ground types may carry `h` (obstacle height, m) and `sight` (dimming per m): boulders h 3 / 1/40, icefall h 10 / 1/20. `walkView` adds them to the smoothed sight fields.
- **Ground classification order** (end of `P.tile`):
  1. ice: icefall where `SER > 0.4`, else ice;
  2. lava, boulders, rock, moraine (`MOR > 0.5`), badlands, salt pan;
  3. gravel (gravel bed or outwash `OW > 0.4`), crust (sinter or altered ground), ash (lahar);
  4. clayflat (laguna `LAGb` or seasonal flat `WSF`), wetland (`wetW`: bog if `wetKind === 'bog'`, else marsh), jungle swamp `JSW` → marsh, drained thaw basin → marsh, `marshM > 0.3` without forest → marsh;
  5. beach, desert (sand on dunes `DUN.h > 0.5`, else pavement), fan, ice-wedge polygons, scree;
  6. otherwise soil.
- **Vegetation classification:**
  - no vegetation on ice, icefall, lava, rock, salt, crust, clayflat or beach;
  - forest → rainforest when tropical; → swamp forest on marsh or bog ground; → **krummholz** within 0.7 °C of the tree line (about 100 m) when relief > 250;
  - swamp forest also from `JSW` and wetland tree islands `WTF`; oasis and gallery woods → forest;
  - bog → heath; marsh → reeds (tundra on drained thaw basins); then scrub, tundra, steppe, grass.
- `synv.js` (from `syn.js`) prints the ground and vegetation histogram for each synthetic sheet. In the 28 synthetic sheets every type appears except boulders, ash, crust, bog and heath; a bog sheet and a caldera sheet test cover bog, heath, ash and lava. `shotchaos.js 47,5` renders the wt2 terrain (hand-placed chaos) and seed 5 (automatic chaos).
- `snow` is kept for **seasonal snow** (the snow-cover overlay, not yet joined to movement).

#### Movement and sight parameters (v62)
Ground (fixed, uniform per type; speed ×w, effort ÷w; the router avoids w < 0.45):

| Ground | w | Sight |
|---|---|---|
| soil and turf | 1.00 | |
| salt crust | 0.95 | |
| desert pavement | 0.95 | |
| rock slabs | 0.85 | |
| geothermal crust / altered ground | 0.85 | |
| dry lake bed / seasonal flat | 0.85 | |
| alluvial fan | 0.85 | |
| beach sand | 0.80 | |
| river gravel, outwash | 0.75 | |
| badland clay | 0.75 | |
| ice-wedge polygons | 0.75 | |
| volcanic sand / ash | 0.65 | |
| snow (seasonal, reserved) | 0.60 | |
| glacier ice and firn | 0.55 | |
| scree | 0.55 | |
| marsh | 0.50 | |
| loose sand (dunes) | 0.50 | |
| moraine rubble | 0.50 | |
| peat bog | 0.45 | |
| boulder chaos | 0.38 | blocks 3 m, 1/40 per m |
| rough young lava | 0.35 | |
| icefall, seracs | 0.15 | 10 m, 1/20 per m |
| water | lake and sea impassable; river ford ×1.5 effort, ×0.5 speed, +80 per crossing (+400 big river) | |
| gorge (no bank under a cliff) | impassable (canyoning later) | |
| cliff (slope > 0.8) | climbing, 0.15 km/h | |

Vegetation (density varies inside the zone; movement ×(1 + move·d); sight dimmed below the canopy by sight·d per m):

| Vegetation | Density range | Move | Canopy (m) | Sight per m at d = 1 |
|---|---|---|---|---|
| none | 0 | 0 | 0 | 0 |
| grass, meadow | 0.10–0.35 | 0.25 | 0.4 | 0 |
| dry grass (steppe) | 0.05–0.30 | 0.20 | 0.4 | 0 |
| tundra tussocks | 0.20–0.60 | 0.50 | 0.3 | 0 |
| heath, bog shrubs | 0.30–0.80 | 0.80 | 0.5 | 0 |
| reeds, sedge | 0.40–0.95 | 0.90 | 2.2 | 1/30 |
| scrub | 0.30–0.95 | 1.40 | 1.8 | 1/70 |
| forest | 0.15–1 (the tree-symbol density) | 1.10 | 20 | 1/22 |
| swamp forest | 0.50–0.95 | 1.60 | 20 | 1/18 |
| rainforest | 0.70–1 | 1.80 | 32 | 1/12 |
| krummholz | 0.60–1 | 2.20 | 2.5 | 1/25 |

### v63: fog of war as a map layer; climbing ways (CW)
- **Fog of war (user rules):**
  - `walkFogClean(K, maxN = 4)` clears isolated unknown pockets of 4 cells or fewer (8-connected flood fill).
  - `walkFogSvg(K, {id})` draws the fog fully opaque in paper cream `#EFE6D2`, with a darker dot matrix (pattern 3.6 px rotated 30°, `#A8977A` at 50% / 30%) and a soft edge stroke. The outline is the 0.5 iso-line of the blurred unknown field, so edges are smooth.
  - **Draw order:** fog goes over the map layers **and the labels** (names of unseen places stay hidden), under the scale bar, the trail and the found climbing ways.
- **Climbing ways (`p.climbs`, generated at the end of `P.tile`):**
  - A cliff cell has slope > `sCliff`, or > `sRock` on rock ground; water and ice are excluded. Cliff cells are grouped into 8-connected **segments**.
  - Ways per segment: `floor(n·dens + hash·(1.2 if n > 4, else 0.6))`, capped at n. `dens` is 0.045 on limestone, 0.035 on crystalline rock and 0.01 on soft rock. Anchors are at least 7 cells (140 m) apart.
  - Each way follows the fall line (gradient) through its anchor, down to the foot and up to the ground above (0.75 cell beyond the wall). Each cliff cell crossed is one **pitch** `{c, dh, len, r}`; steps under 8 m are dropped.
  - **Classic** = 1 pitch, **long** = 2 or more.
  - **Grade per pitch:** lowest grade `lo = 3 + floor(dh/100)` (so under 100 m: 3–9, 100–200 m: 4–9, …). Then `r = lo + round((9 − lo)·f^1.7)`, with `f = 0.4·smooth(0.8, 2.5, slope) + 0.6·hash`. A way's grade is its hardest pitch.
  - Fields: `id, anchor, kind, pitches, r, dh, base, top, baseC, topC, cx, cy, rope` (longest pitch length rounded up to 10 m; the same rope serves every pitch), `rappelRope` (2× rope, doubled for the rappel), `seg`. Report line "Climbing ways".
  - `climbOk(cw, skill)`: `{climb: skill ≥ r, rappel: 2·skill ≥ r}`. Skill is a grade (3 to 9); converting the character's 0–100 skill to a grade is still open.
  - `walkClimbFind(p, cells, found)`: a way is **found by contact** when a walked cell is within one cell of its foot, its top or any of its pitch cells.
  - `walkClimbSvg(p, {found, skill, lines})` draws each way:
    - a line from foot to top (dashed for long climbs);
    - a circle (classic) or rounded square (long), coloured by grade (`CWCOL`: 3 green, 4 olive, 5 blue, 6 amber, 7 rust, 8 purple, 9 graphite) with the grade number, and "Np" next to long climbs;
    - too hard: a red cross with a cream halo, the grade still readable; a small chevron when it can still be rappelled.
- `clv.js` (env `SH` syn sheet, default `limehigh`; `SEED`, `WP` walk A/B, `SKILL`, `ZOOM`) renders `clv_all.png` (all ways, debug), `clv_game.png` (game view: real-vision walk, cleaned fog, ways found by contact, skill limits) and `clv_zoom.png`.
  - On `limehigh` seed 7 there are 164 ways (21 classic, 143 long). Grades: 3 ×2, 4 ×27, 5 ×28, 6 ×42, 7 ×33, 8 ×21, 9 ×11.
  - The walk finds 9 ways along a cliff foot.

### v64: climbing ways per the user's review; fog colour candidates
- **Parts (replaces pitches per cell):**
  - A way under 100 m in total (the sum of its wall steps) is a **Classic**: one part, whatever its length (it can cross several cells; `cs` lists them).
  - From 100 m it is a **Long Climb**: one part per wall cell, a cell over 100 m cut into 100 m parts plus the rest (250 m → 100 + 100 + 50).
  - Every part is therefore at most 100 m and graded 3–9: `r = 3 + round(6·f^1.7)`, with `f = 0.4·smooth(0.8, 2.5, steepness) + 0.6·hash`. The way's grade is its hardest part.
- **Ropes:** `rope` = the longest part's length rounded up to 10 m, reused part after part. `rappel: {double: 2·rope, single: rope}`: the doubled rope is the safe technique, the single rope the riskier one (the risk is for the climbing mechanics to come).
- **Density ÷3:** `dens` is 0.015 on limestone, 0.012 on crystalline rock and 0.0035 on soft rock; the random extra is 0.9 on bands over 12 cells, 0.35 below. `limehigh` seed 7: 164 → 65 ways.
- **Skill → grade (user):** `CLIMB_LV = [3,4,5,6,7,7,8,8,8,9]` by tens of skill: 0–10 → 3, …, 40–50 → 7, 60–70 → 8, 90–100 → 9. The 50–60 and 70–80 bands bring other climbing competences (to define) and no new grade. 80–90 staying at 8 is my reading. `climbGrade(skill)`; `climbOk(cw, skill, {grade:true})` takes a grade directly.
- **Map symbols:**
  - A way too hard for the skill is **greyed** (`#BDB8AE`), with a thin red cross; its grade stays readable in dark grey.
  - The grade has a halo in the badge colour.
  - The part count of a long climb now sits at the top right in bold with a white halo (it used to sit on the badge edge and hide numbers).
  - The rappel chevron is kept.
- **Fog colours:** `walkFogSvg(K, {style})` with `FOWST`: `paper` (cream), `lilac` (#D9D0E3 with violet dots), `slate` (#3A3F4D with grey-blue dots), `plum` (#4A3446 with pink dots). Lilac, slate and plum are far from every terrain colour. `clv.js` renders `clv_fog_<style>.png`.

### v65: the player's map by knowledge; climbing skill unlocks; slate fog
- **Climbing skill (user):** the skill steps unlock grades, except 40, 50 and 60, which unlock **Long Climbs**: 40 allows at most 3 parts, 50 at most 6, 60 no limit.
  - `CLIMB_LV = [3,4,5,6,6,6,6,7,8,9]` and `CLIMB_LONG = [0,0,0,0,3,6,∞,∞,∞,∞]`, indexed by `floor(skill/10)`. So 0–10 → 3, 10–20 → 4, 20–30 → 5, 30–40 → 6, 70–80 → 7, 80–90 → 8, 90–100 → 9.
  - `climbOk(cw, skill)` returns `{grade, longParts, partsOk, climb, rappel}`. A long climb with too many parts is closed for climbing and, as I assumed, for rappelling too.
- **Fog:** `FOWST.slate` is now slate `#3A3F4D` with cadmium orange dots (`#E8632B`, r 0.72, opacity 0.8); it is the default for `walkMapSvg`. The old slate is kept as `slateGrey`.
- **Sight levels (`walkView`):** per cell and per look, 3 = well seen (≤ 15% of the range: 480 m on a clear day, 52 m in fog), 2 = roughly seen (≤ 45%: 1.4 km), 1 = seen far away (up to the range). Seen through vegetation (soft visibility < 0.7) loses one level, never below 1. `o.obs` scales the bands (observation skill).
  - Cells filled in by the soft field take their best neighbour's level.
  - `o.lv`: best level ever. `o.now`: this look. `o.tSeen`: time of the last look (`o.time`, hours).
  - `walkSim` carries `lv`, `now`, `tSeen` and `time` (hours walked at 5 km/h), takes a last look where the walker stands, and returns `r.lv`, `r.now`, `r.tSeen`, `r.time`.
- **`walkMapSvg(p, st, {fog, over, id})`** draws the map as the player knows it:
  - Each layer has a minimum level (`mapLevelOf(k)`):
    - level 1, large features (`MAP_LARGE`: unnamed base and shade layers, forest masses, rock, cliffs, water, glaciers, dunes, wetland fills, chaos, lava, gravel beds, moraine, salt pans, beaches);
    - level 3, point symbols (`MAP_FINE`: single trees, shrubs, stones, pools, small falls, scree, hatching, crevasses…);
    - level 2, everything else (contours, brooks, textures such as grass and marsh marks).
  - The map is rendered three times: large features only, without point symbols, and full. Each copy is masked by the cells at that level: soft canvas masks at cell resolution, smoothly scaled.
  - **Visible now:** at the current level. **Far:** a paper wash (38%). **Remembered:** the best level ever reached, under a desaturating filter plus a 10% slate veil.
  - Names show only where the level is at least 2. Fog comes on top, then `o.over` (trail, climbing ways, player), then the scale bar.
  - Pockets of fog of 4 cells or fewer that were cleared count as seen far away.
- `clv.js` adds `clv_know.png` (the player's map at the end of the walk, with counts per state). Env `SKILL` (0–100).

### v66: knowledge never fades; blended view zones
- **User decisions:** no fading with time and no change notices; the zones must blend (no clear circles).
- **`walkView`:**
  - continuous clarity per cell: `cl = 1 + (1 − smooth(0.35R, 0.55R, dn)) + (1 − smooth(0.10R, 0.20R, dn))`, where `dn` is the distance stretched by a slow noise (×0.75–1.25, fbm at 14 cells, seed 4561) and divided by `o.obs`;
  - vegetation lowers it by `smooth(0.85, 0.5, v)` (up to one level), with a floor of 1;
  - the clarity of each look is smoothed (`blurF`) and returned as `cl`. `o.cl` keeps the best ever, `o.clNow` the current look, `o.visNow` the soft visibility. The integer levels (`lv`, `now`) are derived from it as before. `walkSim` returns `r.cl`, `r.clNow`, `r.visNow`.
- **`walkMapSvg` rewritten:**
  - The detail shown is `D = max(best clarity, current clarity)`, blurred over 2 passes.
  - Layer weights: middle layers `smooth(1.25, 1.95, D)`, fine symbols `smooth(2.15, 2.8, D)`. The visibility weight is `smooth(0.2, 0.6, visNow)`, blurred.
  - Drawing order:
    1. a **memory stack** (desaturating filter) over all known ground: large layers, + middle layers by weight, + fine symbols by weight;
    2. the **live stack** on top, faded in by visibility;
    3. a paper wash on far ground, a slate veil on remembered ground;
    4. names (where `D ≥ 1.8`), then fog, then `o.over`, then the scale bar.
  - The masks are grey-level canvas images, so the transitions are gradients.
- `clv.js` legend updated (the NaN fixed).

### v67: 10 m cell test (user question: is 20 m too far from the action?)
- `P.tile` takes `o.mpp` (metres per pixel, default 5). With `G = 4` px per cell, `mpp 2.5` gives 10 m cells at the same display size. The scale bar now follows `mpp` (`sb: [500/mpp, '500 m']`).
- `res10.js` (env `SH`, `SEED`, `X0`/`Y0` window corner on the 20 m sheet, `WP` walk on the 10 m sheet) renders:
  - `res_full20` (the 20 m sheet with the 2.6 × 1.4 km window boxed);
  - `res_zoom20` (the window zoomed ×2);
  - `res_gen10` (the window generated at 10 m: world relief magnified ×2, `mpp` 2.5);
  - `res_know20` / `res_know10` (the player's map after the same walk).
- **Findings (`limehigh`, seed 7):**
  - The world relief scales correctly. Generator-made detail (cliff bands, noise relief, symbols, dolines, chaos) is defined in pixels, so at 10 m it comes out at half its size in metres and twice as dense. A real switch to 10 m would need the generator's scales expressed in metres.
  - Climbing ways: 122 in the 10 m window against 65 on the whole 20 m sheet (about 8× per km²), because density is counted per cell. They would need recalibrating per metre.
  - Movement and sight are scale-free (they use `p.mpp`), but the re-plan step `every` is counted in cells (5 = 50 m at 10 m), which gave a busier real-vision walk. It should be expressed in metres.
  - **Cost of 10 m everywhere:**
    - 4× cells per km²: 2 720 sheets for a 100 km world instead of 680;
    - storage ×4;
    - a viewshed has 4× the cells (a radius of 320 cells at 3.2 km);
    - A* searches 4× the cells per km.
    - Generation time per sheet is unchanged (~1.5–2 s here).

### v68: hybrid scale (20 m world, close-up with 10 m-scale elements); memory keeps its colours
- **User decisions (14 Nov):**
  - the close-up is a **zoomed version of the 20 m terrain with 10 m-scale elements**, not a different terrain;
  - **remembered ground is not grey**: the explorer keeps the cartographic data (zones, relief, water, rock, names), just not every tree.
- **Close-up build:**
  - `P.tile` is wrapped: `o.view = {x0, y0, k}` sets the global `VIEW` during the build (reset in `finally`). The terrain is identical; only the symbol helpers change.
  - `symGrid(step)`: without `VIEW` it returns the usual grid. With `VIEW` it samples only the window, `k` times denser (`step/k`).
  - It is used by `dots`, `boulders`, `forest` (tree symbols), `marsh`, `treeDots`, two hand-made sheets' loops, and the crevasse and serac loops of the tile.
  - Symbols are emitted at world positions with their usual relative shapes.
  - `pathToView(d, v)` moves the absolute points of a path into the view (×k from `x0, y0`) and keeps relative segments, so symbols keep their screen size. Each symbol then stands for a 10 m piece of ground: trees, shrubs, stones, scree and gravel dots, tufts, rock hatching.
- **Check:** with no view, `svgOf` output is byte-identical to v67 on `limehigh`, `alpine`, `meander` and `junglehill` (`svgsame.js`).
- **`walkMapSvg(p, st, {view: {x0, y0, k, sym}})`:**
  - A layer whose path differs between the normal build and the view build (`sym`) was sampled in the view. It is drawn from `sym`, moved by `pathToView`.
  - Every other layer (areas, contours, cliffs, water) is drawn from the sheet inside `<g transform="scale(k) translate(-x0 -y0)">` with `vector-effect="non-scaling-stroke"`, so lines stay thin.
  - Masks exist in world and screen versions (`maskImg(w, id, v)`). Labels are moved to the view at their usual size. The fog pattern is scaled by 1/k. The scale bar is ×k.
  - Helpers `ptView`, `routeToView`, `climbsToView` move overlays (routes, climbing ways) into the view.
- **Memory rule (`walkMapSvg`, with or without a view):** no desaturation and no veil.
  - Known ground shows the large layers, plus the middle layers by its best clarity, in full colour.
  - Fine symbols (single trees, stones, pools…) show **only where in view now**, weighted by current clarity × visibility.
  - Far ground keeps a paper wash.
- `hyb.js` (env `SH`, `SEED`, `X0`, `Y0`, `WP`) renders:
  - `hyb_zoom` (the plain ×2 zoom, for comparison);
  - `hyb_hyb` (the hybrid close-up, fully known);
  - `hyb_know` (the player's map at normal scale);
  - `hyb_knowz` (the same moment as a hybrid close-up).
  The view build costs one more tile build (~1.8 s here).

### v69: no 'remembered' state; seen now is more vivid
- **User decisions (14 Nov, final):**
  - What has been seen stays on the map **forever, with all its detail**, single trees and stones included where it was once seen well enough.
  - **No "remembered" state.**
  - A place that changes keeps its old look on the map until it is seen again (no notice).
  - The 20 m view is the normal map; the hybrid close-up is a zoom the player triggers.
  - To tell "seen now" from "seen before", the ground in view is drawn **a little more vivid**.
- **`walkMapSvg`:**
  - Fine symbols use the best clarity ever reached (`live3 = known · smooth(2.15, 2.8, D)`), no longer the current one.
  - In view now: the same stacks are drawn again under a `vivid` filter (saturation ×1.45, contrast ×1.08), masked by `known × visibility` (`viv`, and `vviv` in a close-up).
  - Far ground keeps its paper wash.
- `hyb.js` captions updated.

### v70: the 10 m-scale close-up is the standard view; altitude numbers on contours; softer edge of the detailed range
- **User decisions (14 Nov):**
  - The **standard map view is the close-up** with 10 m-scale elements (on the 20 m world). The 20 m view is the zoomed-out view, triggered by the player.
  - Contours: **10 m** in the standard view (target), with **altitude numbers inline, sparse, IGN 1:25 000 style**, on well and roughly seen ground.
  - More blending at the end of the detailed range.
- **Contours:**
  - In a view build (`VIEW` set) the interval is 10 m (index every 50 m; 5 m on low jungle sheets, as before).
  - Without a view the old rule holds: 20 m above 250 m of relief.
  - `contours()` pushes each index line (soil and rock classes, not ice) into the global sink `CIDX` (set by the `P.tile` wrapper).
- **`p.cLab`** (end of `P.tile`): label candidates `[x, y, angle°, altitude]`.
  - About every 240 screen px along index lines (240/k world px in a view), with a random start.
  - Only on fairly straight stretches (bend < 0.45 rad over ±4 points), not on water.
  - The angle follows the line, flipped so the **top of the figures faces uphill** (the IGN convention, so some numbers read upside down).
- **`walkMapSvg`** draws the candidates where `D ≥ 1.6` and known:
  - from `v.sym.cLab` in the standard view, from `p.cLab` in the 20 m view;
  - at least 95 screen px apart, IBM Plex Mono 6.6 px in `C.contourIdx`, with a light halo that cuts the line;
  - before the fog, so numbers of unseen ground stay hidden.
- **Blending:** the well-seen clarity now fades from 10% of the range to 20% + 100 m (scaled by range/3.2 km): 320 → 740 m on a clear day. Fine elements fade in over clarity 1.95–2.9.
- `hyb.js` captions: `hyb_knowz` = the standard view, `hyb_know` = the zoomed-out 20 m view.
- `svgsame.js` now compares against `biomes_v69_backup.html`: normal sheets are unchanged.

### v71: contour altitude numbers on every Atlas sheet
- `cLabSvg(list, labels, keep, toS)` is the shared helper. It places the altitude numbers at least 95 px apart, clear of the sheet's own names (peak heights, fall heights), and draws them IBM Plex Mono 6.6 px in `C.contourIdx` with a light halo cutting the line. `keep` filters by knowledge; `toS` moves to a close-up view.
- **`svgOf`** draws `p.cLab` after the layers and before the names. This covers every generated sheet: world sheets, the structure viewer and the synthetic tests. Hand-made sheets have no candidates.
- `p.noCLab` turns this off; `walkMapSvg` and `mapInner` set it on their sub-renders and draw the numbers themselves, filtered by knowledge.
- Normal sheets keep their contour interval (20 m above 250 m of relief, else 10 m); the 10 m contours are in the standard close-up view.
- `atl.js` loads a world sheet code in the Atlas and screenshots the sheet that carries the numbers (`atl_world.png`).
- `svgsame.js` now compares against `biomes_v71_backup.html` (normal sheet output changed on purpose in v71).

## Handover state (v71)
- Published artifact: v71. Workspace file equals `biomes_v71_backup.html` and the Project copy `claude/biomes.html`.
- Regression: syn 28/28, climbe [], ph 400, wt.js and wk.js clean, svs2 volcano 0 BAD.
- Design doc: v60–v71 notes follow the "Settled with the user (13 Nov)" list; the last block id is `m547npxwqky.182711`. The backlog of mechanics sits at the end of Open questions (`m547npxwqky.176258`).
- **Next (user): the user will define the remaining mechanics** (see the backlog).

## Cave exploration render (claude/cave_exploration.html, artifact "Cave Exploration Test")

Standalone validation page for the speleology design (rules: design doc "Speleology: consolidated rules (15 Nov, for engineering)"; history: TRANSMISSION §5k).
- **Generator** `generate(cls, seed)`: graph of nodes (x, y, z) and legs (element, hl, w, h, drop, depth, active, sump). `run()` builds sequences from element recipes; water coherence (streams only downhill). Pitches can split (passage in the middle: P2.ropeOf, window.mid) or get a passage across (window.over). `finish()` derives floor/roof, per-metre samples (seen/surv flags), rope obstacles (hole, handline, traverse, midtraverse) and contours per 10 m band.
- **Water** `water(G, f)`: own level per leg + back-up relaxation; `waterCheck()` validates coherence.
- **Exploration**: `light()` (walking distance ≤ light range, sumps block), `pathTo()` (Dijkstra by game time), `tick()` (movement, gates, progressive rigging clamp, onArrive), `gate()` (sump, rope, below, meander, climb, swim), `pickRope()`/`startProg()`/`progStep()`/`askAnchor()`/`placeAnchor()`/`goBackAnchor()` (hole = one action; horizontal = player-driven, spot by spot), `collectable()`/`collect()` (last in, first out: hole groups by depth, horizontal by placement), bags (`bagLoad`, `bagCap`, `trips`, `leaveBag`, `pickBags`), skill helpers (`skillSpeed`, `skillTime`, `skillStress`…).
- **Meander maze**: `mazeFor()` (seeded, size and layering from the meander, connected openings, carve fallback), `mzNb()` (true maze: hw ledges, vw walls), `mzSee()` (light in the maze, no spoilers), `drawMaze()` (organic rock), `floodStep()`.
- **Drawing**: world-coordinate SVG groups moved by one transform; `legOutline()`/`sidePoly()` with lvl 0 sketch (seen mask) and lvl 1 detail (survey mask); `sideClusters()` merges joined legs; `autoProjection()` picks south or east.
- **Tests** (scratchpad/cave/t7, t9, t11, t14, t15): walk-throughs to the end, maze solvability and layering stats, rope cases, progressive rigging and collecting; t16 (hole LIFO, bags, maze light), t17 (big bag at a crawl). Hooks on `window.__cave`.
- **Engine note**: generate a cave and run its checks at first discovery/opening, then keep it.


### Atlas scale bar (v72)
The scale bar has no background plate any more (it hid streams and other features in the bottom-left corner). The bar is drawn dark with a thin paper outline, the label with a paper halo (paint-order stroke). The zoom view slices the same `<g transform="translate(18 534)">` group, so keep that opening tag unchanged.

### Cave render v6: where it is behind the doc (15 Nov)
Not updated on purpose (the doc is the reference; update only when a new render is needed). The render still uses:
- holes rigged with 3 anchors only: the doc now adds rebelays every 10–20 m, deviations, natural anchors, rope ≈ 1.1–1.3 × drop;
- free climb limit 4 m: now 6 m (4–6 m harder);
- French-style labels: now English notation (P 44, St 7, Cl 20, Wf 10, S1 (length; depth));
- no draught cue, no entrance temperature gradient, none of the new elements (choke, slide, window, ledge traverse, low airspace, gours, potholes, wet pitch, moonmilk, rare digging), no pull-down rope rule, no camp spot score, no clay or rockfall hazards;
- a single cave layout style: the five archetypes are not generated.

### Sun and Season render (16 Nov)
File sun_and_season.html (standalone). Key functions: simulateYear() (snow per 100 m cell over a two-pass year, lake ice, zones by latitude shift), sunPos(doy, hour, lat) (declination + hour angle; azimuth from north), moonPos() (phase from day, transit 12 h + 24 h·phase, declination 0), lightAt() (sun light curve, moon, overcast ×0.4, canopy ×0.3 / ×0.7 bare, snow ×2.4 at night), tierOf() (Day ≥0.35, Dusk ≥0.12, Full moon ≥0.085, Half moon/snow ≥0.04, Starlight ≥0.015, else dark), stage() (phenology: greenup G + delay, leaf fall F − 0.6·delay). Latitude presets in LATS (Tm, amp, treeline shift, G, F). Drift: 3.84 game hours per real day.
