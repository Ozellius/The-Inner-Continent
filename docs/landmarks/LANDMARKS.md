# Landmark Reference

Exported 5 Dec 2026 from the Claude Doc https://claude.ai/artifact/KR4NcNp3V5ZXawQKQpZDrk (source of truth).

## How to use this reference

The ground truth for every landmark is the Biome Atlas prototype v71 (`reference/prototypes/biomes.html`). Each entry gives its render from the Atlas on a fixed seed, the conditions that switch it on, how the generator builds it, what the map must show, and the checks a port must pass. A port matches when it rebuilds the same picture from the same inputs.

**Sheet scale.** One detail sheet is 1040 × 560 px at 5 m per px, so 5.2 × 2.8 km. The generator works on a grid of 4 px cells (20 m), 261 × 141 cells. Heights are in metres.

**Inputs.** The tile generator `P.tile(opt)` (biomes.html, from line \~2838) takes: `base(x, y)` ground height from the world map, `Tb(x, y)` mean temperature at that height (°C), `Pr(x, y)` rain (mm a year), `lith(x, y)` rock (0 crystalline, 1 limestone, 2 soft sediments, 3 volcanic), `sea(x, y)` (above 0 = sea), `relief` (local relief of the world map, m), `trend` (structural grain, radians), `inflow` (rivers entering: x, y, upstream km²), `vol` (volcanoes: x, y, radius, height, kind, age) and `seed`. Every landform is a block with a strength from 0 to 1 computed from these inputs; several blocks can act on one sheet.

**The structure viewer.** The Atlas has a viewer that builds one landmark at a time on made-up ground (`structOpt(kind, r)`, line \~4766). Each entry below gives the viewer seed of its render. To rebuild it: open biomes.html, pick the structure in the viewer list, and run `window.__braids([seed])` in the console. The pack in the last section has a script that does this for all 42 and saves the generator's report beside each picture.

**Reading the renders.** Paper `#F2EEE3`; contours `#C49A70` (index `#A5764A`), every 10 m (20 m where the relief is above 250 m; 5 m on low rainforest hills), with every fifth line an index line (every fourth at 5 m); water `#A9D0E0` with outline `#4F8FC0`, rivers `#3F86C2`, dry streams dashed `#7FA7C4`; rock `#E4DFD8` with cliffs `#3F3A35`; sand `#F3E4BE`, dune crests `#8A5A2E`; ice `#EAF4F8` with crevasses `#4F8FC0`; forest `#C6DEAA` with tree marks `#4F7E40`. The scale bar is 500 m. The full palette is the `C` object at line 177.

**What counts as a landmark here.** These are the 42 structures of the Atlas viewer, the landforms the generator builds as wholes. Smaller landforms placed by the same blocks (tors, inselbergs, dikes, hogbacks, erratics, cirques, boulder chaos) appear inside these renders and are described where they occur.

## Rules every landmark keeps

Most differences between a port and the Atlas come from breaking one of these rules, not from the landmark's own shape. Check them first.

**Build order.** The generator runs in eight stages and a landmark only looks right if it is built at its stage: (1) ground and rock texture, volcanoes; (2) blocks before erosion: limestone beds, mesas, badlands, tower karst, cirques, tablelands, horns, worn mountains, folds; (3) erosion; glacial sculpting; river courses from the world map; (4) river valleys, one style per sheet: gorge, trough, braided, meander or plain valley; canyon networks; fans; (5) hard-rock and ice landforms; (6) lava, rock ridges, dunes, permafrost lakes, dolines; (7) coast, estuary or delta; (8) water: lakes, outlets, salt pans, ice; then cover from climate, wetlands and symbols.

**Water.**

- Rivers never run uphill. A river from the world map keeps its traced course: it crosses the sheet, never slides along an edge, and later blocks cannot dam it.
- Courses are traced on the grid, then resampled and smoothed hard, so no river shows 45° and 90° legs.
- Hollows under 40 cells (about 0.1 km²) are filled to their rim. Larger ones become lakes.
- Shallow hollows drain through an outlet cut, as a stream would: at most about 70 m deep, opened into a V with walls of about 40°. A cut that would be long and deep is refused and the lake keeps its level.
- Mountain lakes stay mountain-sized: an oversized hollow is drained down through a notch in its rim.
- No lake on limestone (it drains underground), except one at the lowest point of the sheet, as a flooded polje. No lake on a gorge floor. No lake under ice. No stream drawn on ice: water appears at the snout.
- Dry climates fill every hollow (salt pans); wet ones keep their lakes.

**Relief and symbols.**

- Summits are marked only on land, and only where they stand at least 25 m above the ground 150 m around.
- Contours never cross a river channel or an island of a big river.
- The world is pristine: no roads, fields, buildings or other human marks.
- Any terrain can hold exceptional structures (rocks, passages, cracks).

**The Atlas regression** must stay green on the port: no NaN heights and no uphill river step on the 28 synthetic sheets (`syn.js` prints 28), no river climbing (`climbe.js` ends with `[]`), and no new dry or broken river (`wq.js`). The scripts are in `reference/scripts/`.

## Dunes

All six dune fields come from one block (biomes.html \~3495, field builder `duneField2` \~340). It switches on in dry country on loose rock: `duneK = smooth(260, 110, P) × (soft + 0.4 limestone + 0.2 crystalline)` above 0.15. The type follows sand supply (`sandAmt`, from duneK and rain) and how many wind directions blow (a seeded draw), unless `o.duneType` forces it. Dunes are added to the ground after erosion, so contours run over them.

| Type | Crest spacing (m) | Height (m) | Chosen when | Ground mask |
| --- | --- | --- | --- | --- |
| Linear (seif) | 700–1100 | 32–58 | supply ≥ 0.35, winds 0.30–0.62 | slope < 0.12 |
| Transverse | 200–350 | 10–18 | supply ≥ 0.35, winds < 0.30 (or 0.62–0.82 with supply ≤ 0.7) | slope < 0.12 |
| Megadunes (draa) | 1100–1700 | 63–117 | winds 0.62–0.82 and supply > 0.7 | slope < 0.12 |
| Star | 500–750 | 77–143 | winds ≥ 0.82 and supply > 0.55 | slope < 0.12 |
| Dome | 350–550 | 8–16 | supply < 0.35 with winds ≥ 0.6, or winds ≥ 0.82 and supply ≤ 0.55 | slope < 0.12 |
| Barchan | 400–600 (lone dunes) | 17–31 | supply < 0.35, winds < 0.6 | slope < 0.35, any rock |

Spacing and height are the generator's ranges (`dLam` × 5 m per px, `dH` × 0.7–1.3). Sand covers crystalline rock only for barchans or when supply is above 0.5. In the viewer renders the rocky-desert block also fired (rain below 250 mm), so each shows two or three long rock ridges; they belong to the rocky desert entry, not to the dunes.

### Linear dunes (seif)

Render `01_linear.png`, viewer seed 1000.

![Linear dunes (seif), Atlas v71, viewer seed 1000](renders/01_linear.png)

- **Seen as:** long, straight sand ridges running with the wind, several kilometres long, joining in Y; small dunes in the corridors between them.
- **Map look:** sand `#F3E4BE` with darker sand `#E2C68F` on the ridges, crest line `#8A5A2E`, contours following each ridge. Ridges are parallel across the whole sheet, all at one angle.
- **Must hold:** one wind angle for the field; ridges much longer than wide; corridors flat, sand or gravel (never salt: salt pans only away from dunes); no stream crosses a dune.
- **In play:** featureless ground for drift (HK2a); ridges are walkable lines along the wind, slow to cross.

### Transverse dunes

Render `02_transverse.png`, viewer seed 1000.

![Transverse dunes, Atlas v71, viewer seed 1000](renders/02_transverse.png)

- **Seen as:** tight rows of crescent-curved crests across the wind, like a ribbed sea of sand.
- **Map look:** dense parallel crest lines `#8A5A2E` at 200–350 m spacing, each crest a little wavy; slip faces on the downwind side (steep, darker).
- **Must hold:** crests perpendicular to the wind; crest spacing regular; gentle windward slope, steep slip face (profile cut at 0.78 of the wavelength).
- **In play:** the slowest sand to cross against the grain; every crest blocks the view.

### Megadunes with small dunes on them (draa)

Render `03_draa.png`, viewer seed 1000.

![Megadunes with small dunes on them, Atlas v71, viewer seed 1000](renders/03_draa.png)

- **Seen as:** giant sand ridges over a kilometre apart and up to \~120 m high, with small dunes riding on their flanks.
- **Map look:** broad dark-sand bands with short secondary crests on them; contours dense on the big ridges.
- **Must hold:** two scales of dune visible at once; the big ridges still parallel.
- **In play:** the high crests are lookouts over the sand sea.

### Star dunes

Render `04_star.png`, viewer seed 1000.

![Star dunes, Atlas v71, viewer seed 1000](renders/04_star.png)

- **Seen as:** a network of sharp crest arms meeting at high peaks, the tallest dunes (up to \~140 m).
- **Map look:** branching crest lines meeting at points that carry summit marks; irregular dark-sand patches; no single wind direction.
- **Must hold:** arms radiate from peaks in several directions; peaks get summit marks only if 25 m above their surroundings.
- **In play:** landmarks in the sand (HK2b): the peaks are seen from far.

### Dome dunes

Render `05_dome.png`, viewer seed 1000.

![Dome dunes, Atlas v71, viewer seed 1000](renders/05_dome.png)

- **Seen as:** low rounded sand mounds without slip faces, scattered over a sand sheet with bare patches.
- **Map look:** soft rounded contours, few crest lines, pale bare ground `#FBFAF6` showing between mounds.
- **Must hold:** no slip faces, no crest lines; heights stay low (8–16 m).
- **In play:** easy sand, still featureless for drift.

### Barchans on a gravel plain

Render `06_barchan.png`, viewer seed 1000.

![Barchans on a gravel plain, Atlas v71, viewer seed 1000](renders/06_barchan.png)

- **Seen as:** lone crescent dunes, horns pointing downwind, crossing a stony plain.
- **Map look:** separate sand crescents (sand fill, crest arc `#8A5A2E`) on gravel and bare rock; grey crystalline ground and tors around them.
- **Must hold:** each barchan stands alone (no two closer than 2.2 radii); all horns point the same way; the plain between is gravel, not sand.
- **In play:** each crescent is a small landmark and a wind shelter on its lee side.

## Rivers

A sheet has one valley style, chosen once from its main rivers (biomes.html \~3404): `forceStyle` if given, else **gorge** if `gorgeK > 0.3`, else **trough** if `glacK = smooth(5, 1, T) × smooth(400, 900, relief) > 0.35`, else **braided** if `braidK > 0.3`, else **meander** if the fall is under 0.4% and relief under 400 m, else a plain **valley**. Only rivers draining at least 3 km² (and at least 20–45% of the biggest one) shape the valleys. Valleys follow the river's traced course from the world map, never a computed flow path that strays from it.

### Braided river

Render `07_braided.png`, viewer seed 32878. The Atlas viewer rarely produces a clear braid (4 of 5 seeds tried failed its own braid check); the regression sheet `syn_braided.png` (seed 7) is the better target.

![Braided river, Atlas v71, viewer seed 32878](renders/07_braided.png)

- **Where:** steep, loaded rivers in cold or dry country. `braidK = smooth(250, 600, relief) × max(smooth(10, 5, T), dryness, steep fall)`, damped in hot wet lowlands.
- **Built by:** on the gravel bed the river is routed several times between the same entry and exit over differently roughened beds (\~3625). The straightest route becomes the main channel and is cut as a shallow trench, always falling. Side channels are arched lenses that leave the main river and rejoin it tangentially, at many sizes, nested up to two levels (\~4136).
- **Map look:** a pale gravel floor `#A8987C` dotted, wider than the river; one main blue ribbon with thinner threads splitting and rejoining across the floor.
- **Must hold:** every side channel stays on the gravel floor, no point more than 2.5 m above the main channel beside it; arcs on one side never cross; a side stream reaching the bed stops at the first thread; the gravel bed is drawn only along the river finally drawn; routes are simplified and rounded (no grid legs).
- **In play:** wide, shallow crossings (RC1) with several fords; open ground with long views.

### Alluvial fans

Render `08_fans.png`, viewer seed 26858 (two fans: 614 and 344 px long).

![Alluvial fans, Atlas v71, viewer seed 26858](renders/08_fans.png)

- **Where:** only where a steep feeder (rock wall, gully, steep side valley) comes out onto much flatter ground.
- **Built by:** a cone surface from an apex set up in the gully at the height the fan's top reaches, spreading only over ground lower than itself (\~3440). Size follows the drop above the mouth and the catchment. The feeder crosses its fan in a shallow channel from the apex, wandering a little, always falling.
- **Map look:** a fan-shaped pale patch with contours bowed outward in concentric arcs at the valley mouth; one stream down its middle.
- **Must hold:** the fan continues the gully floor and never dams it; nothing is laid behind the apex; it fills its own valley and stops against walls.
- **In play:** gentle, open ground below rough country; good camp sites, poor water (streams sink into the gravel).

### Meanders and oxbows

Render `09_meander.png`, viewer seed 1000.

![Meanders and oxbows, Atlas v71, viewer seed 1000](renders/09_meander.png)

- **Where:** slow rivers on flat floors: fall under 0.4% (none above 1.2%), relief under 400 m.
- **Built by:** a lateral swing of the traced course, larger for bigger rivers, changing gently along the course (no kinks, no loops). The swing may go only as far as the world ground stays within 8 m of the course (\~3269–3277).
- **Map look:** a looping blue river on a wide floodplain, oxbow lakes cut off beside it, marsh symbols and small ponds on the flats.
- **Must hold:** oxbows only along rivers that run all year, clear of the river, streams and lakes; the river keeps to its own valley floor.
- **In play:** long walks along the bank; wet ground and insects; fishing.

### Gorge

Render `10_gorge.png`, viewer seed 1000.

![Gorge, Atlas v71, viewer seed 1000](renders/10_gorge.png)

- **Where:** a big enough river crossing limestone or soft rock on high ground. `gorgeK` rises with the share of limestone and soft rock along the river, the height of the plateau and the river's size; folded ranges cut it to a fifth.
- **Built by:** the gorge is cut along the traced course, always clearly deeper than the valleys around it (at least \~180 m, more on a high plateau). A smaller stream's gorge never shallows the bigger one at a confluence. Side valleys hang above the gorge floor and reach it through a step at the rim (\~3400–3420).
- **Map look:** two facing cliff bands `#3F3A35` with grey rock between, a narrow river at the bottom, contours crowded on the walls; hanging side valleys notched into the rim.
- **Must hold:** no lake on the gorge floor; where two river systems' gorges would meet, a rock ridge is left between them; no river bank under a cliff (a bank needs one clear cell between water and wall foot).
- **In play:** canyoning ground (detail map); the rim is a barrier with few ways down (passages).

## Dry country

Dry landmarks share one trigger: little rain. Below 280 mm a year every hollow is filled (salt pans, `fillAll`); below 250 mm the rocky-desert ridges may appear; dune fields start under 260 mm. Several of them often act on one sheet, as the renders show.

### Canyon network

Render `11_canyon.png`, viewer seed 1000.

![Canyon network, Atlas v71, viewer seed 1000](renders/11_canyon.png)

- **Where:** a raised, dry plateau of flat-lying beds. `canyK = smooth(520, 320, P) × (limestone + soft + 0.35 crystalline) × smooth(800, 1400, height) × (1 − gorgeK)` above 0.15 (\~3427).
- **Built by:** every stream draining more than 0.12 km² cuts a narrow canyon. Depth `D0 = clamp(relief × 0.5 + 80, 80, 260) × canyK`, deeper downstream with the log of the catchment; width 8 + 9 × log10(1 + A/0.12) px. The streams' grid paths are laid along a gently warped copy (a smooth displacement of \~14 px), so each canyon winds and its junctions curve.
- **Map look:** a dendritic net of narrow canyons with stepped walls, dark cliff hachures `#4A2A16` on both rims, dry plateau `#E9D3A6` with sparse steppe between.
- **Must hold:** canyons stay apart and connected; no straight 45° or 90° legs; deeper downstream; each canyon has a floor.
- **In play:** canyoning detail maps; the plateau between canyons is open, fast ground, but crossing a canyon needs a way down.

### Mesas and buttes

Render `12_mesa.png`, viewer seed 1000 (the canyon block fired too).

![Mesas and buttes, Atlas v71, viewer seed 1000](renders/12_mesa.png)

- **Where:** dry, flat-lying soft rock or limestone with relief: `mesaK = (soft + limestone) × smooth(600, 300, P) × smooth(80, 250, relief)` above 0.08 (\~3195).
- **Built by:** strata stepped at a spacing of relief/4 (25–90 m), so thick hard caps make stepped tables; crystalline and volcanic rock keep their ground. Erosion is slowed on caps.
- **Map look:** flat tops `#E7CFA0` ringed by cliff bands, steep slopes below, isolated buttes cut off from the main table.
- **Must hold:** tops flat (contours rare on them), cliffs at the cap edge only, slopes below gentler than the cap edge.
- **In play:** natural lookouts and wind shelter; the cap edge is found by contact for climbing ways.

### Badlands under a rim

Render `13_badlands.png`, viewer seed 1000 (tilted kind).

![Badlands under a rim, Atlas v71, viewer seed 1000](renders/13_badlands.png)

- **Where:** soft rock, dry, some relief: `badK = soft × smooth(700, 350, P) × smooth(40, 200, relief)`; the full badland build runs above 0.12 (\~3292).
- **Built by:** a hard bed caps a gentle upland at a wandering rim level; below the rim the soft clays are cut into gullies with sharp ridges between, joining into flat-floored dry washes. Four kinds, one per sheet: dense (fine gullies everywhere), open (fewer, wider valleys, grassy sod tables left standing), tilted (hard beds dip and stand as parallel ridges), scarp (a tall wall over a smooth debris apron).
- **Map look:** bare clay `#E6D7C2` with coloured bands following the levels, fine rills only where the ground is hollowed, pale washes; where rain allows, turf on wash floors and scattered pines on gentler slopes. Seasonal streams on clay are drawn darker and solid so they can be followed.
- **Must hold:** gullies wander (water routed over roughened ground at two scales); wash floors keep a little roughness; no rills across smooth slopes.
- **In play:** slow, confusing ground; flash floods after storms; fossils and coloured beds (fossil digs).

### Salt pan

Render `14_saltpan.png`, viewer seed 1000.

![Salt pan, Atlas v71, viewer seed 1000](renders/14_saltpan.png)

- **Where:** a closed hollow in country below 280 mm of rain.
- **Built by:** in dry climates every hollow is filled flat (\~3538). The pan mask `panM` (\~3902) needs fill-all, no dunes, no water, slope under 0.012 and ground near the lowest 12% of the sheet.
- **Map look:** a flat white floor `#FBFAF6` with a ragged shore, no contours inside, often with dunes or rock ridges around it.
- **Must hold:** the floor is dead flat; no salt in the corridors between dunes (pans only away from them).
- **In play:** featureless for drift; fast walking; no drinkable water.

### Rocky desert: rock ridges and sand tails

Render `33_rockdesert.png`, viewer seed 1000.

![Rocky desert: rock ridges and sand tails, Atlas v71, viewer seed 1000](renders/33_rockdesert.png)

- **Where:** country below about 250 mm (on 45% of such sheets, by a seeded draw), less on soft rock (\~3488).
- **Built by:** 2 to 5 long narrow ridges of tilted hard beds along the structural grain: each 400–1000 px long (2–5 km), 20–65 m high, 6–14 px wide, gently bent, broken into segments. Sand gathers in a tail downwind of each ridge, tapering over a few hundred metres.
- **Map look:** thin grey rock ridges with cliff ticks standing over sand and gravel; pale sand tails on their lee side.
- **Must hold:** ridges much longer than wide, all near one direction; tails on the downwind side only.
- **In play:** navigation landmarks and wind shelter in open desert.

### Eroded ring structure

Render `34_ring.png`, viewer seed 1000.

![Eroded ring structure, Atlas v71, viewer seed 1000](renders/34_ring.png)

- **Where:** on half of the rocky-desert sheets (forced with `rockDesert: 'ring'`).
- **Built by:** an old dome worn into concentric ridges: radius 120–220 px (1.2–2.2 km across), ridge height `35 × rings^2.5` from a cosine of the distance, a little squashed (y × 1.15) and roughened.
- **Map look:** two or three concentric rings of grey rock ridges, like a target seen from above.
- **Must hold:** rings concentric and closed; a flat centre.
- **In play:** a rare landmark seen from far; strong hint target (LP7a).

## Cold

Ice and frozen ground come from temperature at the real height (`Tb` minus 6.5 °C per 1000 m above the world ground) and snowfall. A dry cold plain is tundra, not a glacier.

### Glaciers and horns

Render `15_glacier.png`, viewer seed 8919. Regression references: `syn_highgran.png`, `syn_highcold.png`, `syn_alpine.png`.

![Glaciers and horns, Atlas v71, viewer seed 8919](renders/15_glacier.png)

- **Where:** high, cold, snowy ground: cells above the snow line make ice; the line sits about 170 m lower on shaded north-facing slopes and swings broadly, so glaciers come in all sizes.
- **Built by (\~3240–3760):** (1) old glaciers with a snow line about 750 m lower carve U-shaped troughs, flat floors always falling downstream, tributaries hanging above their trunk; cirques with tarns under the peaks, open to the north. (2) Crystalline crests sharpen with height; 2–4 summits rise as horns with 3–4 radiating arêtes. (3) Today's ice flux runs down the valley tree, so tributaries join trunk glaciers; each glacier fills its trough with a smooth surface, slightly convex across, tapering at the snout. (4) Icefalls and seracs where ice pours over a steep step; firn basins drape the hollows with rock ribs and nunataks standing out. (5) Medial moraines below junctions, lateral moraines along the tongue, a terminal moraine arc beyond the snout, sometimes a meltwater lake behind it, an outwash plain below.
- **Map look:** ice `#EAF4F8` with blue ice contours `#8DBAD8`; crevasses as short blue strokes across the flow where the ice steepens, none on flat firn; serac blocks as broken squares; moraines as brown rubble `#8A6A4A`; grey rock and scree between; milky turquoise meltwater.
- **Must hold:** ice patches under \~0.03 km² removed and holes of that size filled; no lake under ice; no stream on ice (water appears at the snout); too cold for trees or turf within \~400 m of snow fields; only a tongue reaching below the snow line has grass and forest beside it.
- **In play:** mountaineering and glacier detail maps (rope teams, probing, crevasse rescue); horns and summits are major landmarks.

### Ice cap, outlet glaciers and nunataks

Render `16_icecap.png`, viewer seed 1000.

![Ice cap, outlet glaciers and nunataks, Atlas v71, viewer seed 1000](renders/16_icecap.png)

- **Where:** a broad high dome colder than the snow line over most of its area.
- **Built by:** the same ice build as above on a dome-shaped ground (the viewer's recipe: a lobed dome \~460 px across, 950 m high, with 2–4 rock knobs). The cap drapes the dome; outlet glaciers flow out through the valleys at its edge.
- **Map look:** a wide white dome with few contours, rock nunataks poking through, tongues of ice spreading out in every direction with crevasses at their edges.
- **Must hold:** the cap reads as one ice body; nunataks are rock with no ice on their steep sides; outlets taper and end in moraines.
- **In play:** featureless whiteout ground (HK2a); nunataks are the only landmarks.

### Permafrost: rounded thaw lakes and pingos

Render `21_pflobed.png`, viewer seed 1000. Regression reference: `syn_thermo.png`.

![Permafrost: rounded thaw lakes, pingos, Atlas v71, viewer seed 1000](renders/21_pflobed.png)

- **Where:** cold lowlands (`thermK > 0.2`, mean temperature well below 0 °C), low relief. Look chosen per sheet: shield when crystalline rock is above half, otherwise oriented on 35% of sheets, lobed on the rest (\~3574).
- **Built by:** 9–21 thaw lakes (× strength), rounded with scalloped shores (shape noise 0.3), often merged in clusters; about 35% are drained basins (alases): a flat marshy floor with a pingo raised on it, an ice-cored hill 10–35 m high. Lakes keep clear of the river's course and of slopes above 0.035.
- **Map look:** round blue lakes scattered on pale tundra; pale drained-basin floors; pingos as small hachured mounds with a summit mark; ice-wedge polygons on the flattest wet ground; beaded streams (a round pool at each ice-wedge crossing).
- **Must hold:** a drained basin stays dry (hollows on its floor filled to their spill height); lakes do not touch the river course.
- **In play:** wet, slow tundra; pingos are the only high points and serve as landmarks.

### Permafrost: oriented thaw lakes

Render `22_pforient.png`, viewer seed 1000.

![Permafrost: oriented thaw lakes, Atlas v71, viewer seed 1000](renders/22_pforient.png)

- **Where:** as above, the oriented look (35% of cold soft-rock lowland sheets).
- **Built by:** 14–36 lakes stretched along one axis by wind-driven currents: long ovals (length 12–42 px, a few 55–100 px), shape noise 0.12, fewer merges (12%).
- **Map look:** long blue ovals all pointing the same way.
- **Must hold:** one axis for every lake on the sheet.
- **In play:** the lakes give a reliable bearing, a natural handrail (HK3).

### Cold shield: lakes in rock basins

Render `23_pfshield.png`, viewer seed 1000.

![Cold shield: lakes in rock basins, Atlas v71, viewer seed 1000](renders/23_pfshield.png)

- **Where:** cold ground on crystalline rock (crystalline share above half).
- **Built by (\~3577–3590):** the ice sheet scoured the rock along its grain: a stretched noise field is dug a few metres where it is high and the ground low; each patch is dug below the lowest point of its rim, so the lake takes the ragged scoured shape; bumps inside stay as low rocky islands; banks eased to at most \~1 in 4.
- **Map look:** ragged, branched lakes full of islands, aligned with the structural grain; bare rock knobs, an inselberg or tors between.
- **Must hold:** lakes follow the grain (`trend`); shores are not cliffs.
- **In play:** a maze of water and rock; routes wind between lakes.

## Volcanic

Volcanoes come from the world map at their real size, as a list `vol` of `{x, y, r, h, k, a}`: kind `k` (strato, cone, shield, caldera, maar, ldome) and age `a` (0 young, 1 dormant, 2 old). They are stamped onto the ground at stage 1 (\~3147–3190), before erosion. Ravine depth `Dm = kind factor × (5 + 45 × age) × wetness × min(1, h/700)`, so old and wet volcanoes are the most cut. About 13% of small vents become maars and 13% of young ones lava domes. Regression reference: `syn_lava.png`.

### Stratovolcano flank: radial ravines

Render `17_vstrato.png`, viewer seed 1000.

![Stratovolcano flank: radial ravines, Atlas v71, viewer seed 1000](renders/17_vstrato.png)

- **Built by:** a cone of profile `h × (1 − u)^1.7` (u = distance / radius), a small summit crater, a slightly ragged outline. Radial ravines (barrancos) are two sets of ray-aligned grooves, the second twice as many and taking over down the flanks, so ravines branch as they descend; a soft warp keeps them from being ruler-straight. On 35% of dormant or old stratovolcanoes a flank has collapsed: a horseshoe amphitheatre near the top opening down the slope, and 50–100 hummocks at the foot (debris avalanche).
- **Map look:** concentric contours around the summit, cut into a sunburst by ravines; bare ash and pumice near a young summit; lahar valleys of grey sand and boulders down the bigger valleys; snow on the top when cold enough.
- **Must hold:** ravines are born below the summit and multiply down the flank; no ravine reaches the summit crater; the outline is near-round at the foot.
- **In play:** a dominant landmark seen from the whole region; the summit is a major climb.

### Caldera lake with young cones

Render `18_vcaldera.png`, viewer seed 1000.

![Caldera lake with young cones, Atlas v71, viewer seed 1000](renders/18_vcaldera.png)

- **Built by:** a broad volcano whose top collapsed: long gentle outer flanks to a rim at 0.38 of the radius, a steep inner wall, a flat floor at 0.42 of the height. One or two young cones grow on the floor or rim. The caldera keeps its lake: streams and erosion notch the rim, so the rim is closed again a little above the floor and the lake fills to that level (\~3763). Geothermal strength is raised to at least 0.85 on a caldera.
- **Map look:** a large round lake ringed by a cliff wall, cone islands with summit marks inside it, a single outlet notch through the rim, smooth radial contours outside.
- **Must hold:** the lake is not drained by the outlet rule; the rim is ragged, the outer foot near-round; ravines stay outside 1.25 × the rim radius.
- **In play:** a closed world inside the rim; few ways down the wall.

### Cinder cone field

Render `19_vcones.png`, viewer seed 1000.

![Cinder cone field, Atlas v71, viewer seed 1000](renders/19_vcones.png)

- **Built by:** 6–13 cones, each truncated with a bowl crater at 0.3 of its radius; 45% breached on one side (horseshoe). Young vents (age 0–1) send 2–3 lava flows down the slope, meandering and spreading in lobes rather than running straight. Some vents become maars (a wide crater below ground, a low tuff rim, a round lake).
- **Map look:** small round cones with crater rings, dark lava flows `#857E74`-grey with rough texture running downhill from them, a few round maar lakes; bare cinder ground.
- **Must hold:** flows follow the steepest descent with a wobble and stop at the sea or the sheet edge; breached cones open in one direction.
- **In play:** lava fields are slow, sharp ground; cones are small lookouts.

### Geothermal field: geysers, hot pools

Render `20_vgeo.png`, viewer seed 1000.

![Geothermal field: geysers, hot pools, Atlas v71, viewer seed 1000](renders/20_vgeo.png)

- **Where:** strength from the world map's geothermal area, raised on calderas and near young vents; none on permafrost or in fill-all dry country (\~3777).
- **Built by:** a few to a dozen fields within a few hundred metres (one basin), each on a dry, gentle disk with a stream close by, never in a lake, on ice or on a big river. Each field's ground is eased toward a gentle plane; hollows on it are filled so no lake forms on the crust. One field may be a travertine terrace on a slope, stepped into 2.5 m ledges.
- **Map look:** pale bleached ground around the fields; sinter crust over the vegetation; hot pools (blue with an orange rim), geysers (red star), fumaroles (steam strokes), mud pots (brown rings), explosion craters (hachured ring); warm streams leaving a field stained orange.
- **Must hold:** fields sit on gentle ground beside streams; nothing grows on the crust.
- **In play:** geothermal detail maps (GT1–GT8): warmth, bathing, dangers of scalding and gas.

### Volcanic cones and lava

Render `32_volcano.png`, viewer seed 1000.

![Volcanic cones and lava, Atlas v71, viewer seed 1000](renders/32_volcano.png)

- **Built by:** the general case: 1–3 volcanoes on a plain, 70% cones and 30% calderas, with their ravines, flows, lahar valleys and the geothermal zone they raise.
- **Map look:** in this render a caldera lake on a broad cone, a breached cinder cone with a flow, geothermal fields nearby.
- **Must hold:** everything above at once, each volcano with its own kind and age.
- **In play:** a volcanic region seen as a whole.

## Tropical

The humid tropical block switches on with heat, heavy rain and low relief: `jgK = smooth(19, 23, T) × smooth(1400, 2000, P) × smooth(700, 300, relief) × (1 − limestone) × (1 − 3 × mesaK)` above 0.3 (\~3366). Rainforest water is drawn teal-green; the canopy is closed and dark `#3F6E36` over hills and mountains alike, lighter on the low multi-convex country so its tight contours stay readable. Regression reference: `syn_junglehill.png`.

### Rainforest multi-convex hills

Render `24_jhills.png`, viewer seed 1000.

![Rainforest multi-convex hills, Atlas v71, viewer seed 1000](renders/24_jhills.png)

- **Built by:** deep weathering rounds the ground into countless small domes (half-oranges) packed side by side: two staggered grids of domes, spacing 13–20 cells (260–400 m), height `clamp(0.22 × relief, 14, 70) × jgK`, slightly stretched and warped. Creeks breach every hollow between domes; their floors then spread flat and wet (height above the nearest creek decides the floor).
- **Map look:** a dense pattern of small closed contour rings (5 m interval on low relief), a fine branching net of creeks between them on flat swampy floors, closed canopy.
- **Must hold:** domes touch each other with no flat plain between; every hollow drains; contour interval drops to 5 m when relief is under 160 m.
- **In play:** featureless forest for drift; every creek is a crossing; view limited to about 50 m under the canopy.

### Big rainforest river with islands

Render `25_jriver.png`, viewer seed 1000.

![Big rainforest river with islands, Atlas v71, viewer seed 1000](renders/25_jriver.png)

- **Built by:** like a braided river: one main channel, smoothed and of steady width, drawn as a water field; side channels peel off in arches and rejoin it; the land they cut off is an island (\~3852). The centre line is straightened over about one width; the width is smoothed over several widths and never shrinks downstream. The floodplain and islands are laid flat just above the water, then the land rises gently to the hills.
- **Map look:** a broad teal ribbon of constant width with thin arched side channels and long lens islands of swamp forest; multi-convex hills on both banks.
- **Must hold:** no contour runs through a channel or an island; side arches leave and rejoin the same bank.
- **In play:** a barrier that needs a boat or a long search for a crossing; easy travel by kayak or canoe.

### Many-channel rainforest river

Render `26_janast.png`, viewer seed 1000.

![Many-channel rainforest river, Atlas v71, viewer seed 1000](renders/26_janast.png)

- **Built by:** the same build with a very large inflow (400 000–800 000 km² upstream): very wide rivers also get mid-stream islands, narrow lenses well inside the banks. The same build serves big arctic rivers (many channels around long low islands of tundra dotted with ponds).
- **Map look:** a river filling most of the sheet's height, large arches along one bank, two or three long forested islands in mid-stream.
- **Must hold:** mid-stream islands stay well inside the banks; arches never cross each other.
- **In play:** effectively uncrossable on foot.

### Drowned rainforest valleys

Render `27_jdrown.png`, viewer seed 1000.

![Drowned rainforest valleys, Atlas v71, viewer seed 1000](renders/27_jdrown.png)

- **Where:** a big river (main width above 6 px) through low rainforest hills, on some sheets (or forced with `jgDrown`) (\~3883).
- **Built by:** the big river stands high, so the creek floors of the low hills are flooded far up their branches; the flood level is set from the land's height distribution.
- **Map look:** a black-water net of arms reaching up every side valley between forested spurs, ragged shorelines.
- **Must hold:** the flooding follows the creek floors (only ground within \~6 m of the creek level), not straight contours across hills.
- **In play:** a maze of water; walking routes follow the spurs.

### Coastal swamp with hill islands

Render `28_wpripri.png`, viewer seed 1000.

![Coastal swamp with hill islands, Atlas v71, viewer seed 1000](renders/28_wpripri.png)

- **Where:** hot, very wet, low coasts (T above 19 °C, rain above 1500 mm, relief under 120 m, a long wet coastal strip) (\~3826).
- **Built by:** every cell below a wavering level becomes swamp; the low hills above it stand as forested islands; tidal creeks branch in from the sea, meandering and wider toward it.
- **Map look:** pale marsh with blue dash rows, dark forested hill islands, branching tidal creeks, sea along one edge.
- **Must hold:** the swamp edge follows the ground level; creeks run from the sea inland, never the reverse.
- **In play:** wet, slow ground between dry islands; insects and fevers.

## Rock mountains

Three mid-mountain landmarks set by rock type and climate. Regression references: `syn_limehigh.png` and `syn_edgeriver.png` (folded limestone), `syn_tower.png` (tower karst).

### Folded limestone mid-mountains

Render `29_prealps.png`, viewer seed 1000.

![Folded limestone mid-mountains, Atlas v71, viewer seed 1000](renders/29_prealps.png)

- **Where:** limestone with 250–500 m relief or more, ground between about 500 and 3800 m: `preK = limestone × smooth(250, 500, relief) × smooth(500, 1000, top) × smooth(3800, 2800, top)`, reduced by mesas, tower karst and horns. Folds run when `preK > 0.25` and the sheet is not a forced gorge (\~3228–3338).
- **Built by:** a thick hard limestone bed folded into long waves along the range (axis near `trend`, wavelength 380–800 px, fold amplitude `clamp(0.5 × relief + 80, 150, 700)` m, bed thickness `clamp(0.25 × relief + 60, 90, 300)` m). Where erosion cut through the bed, its edge stands as a long cliff band over soft marl combes; where it still caps the ground it forms forested dip slopes and plateaus; a syncline left high is a perched, cliff-ringed basin. Old streams keep their way through the bands as short gorges (cluses, only where the river crosses a band up to \~500 m). Old glaciers carved U-shaped valleys with cirques.
- **Map look:** long parallel cliff bands `#3F3A35` following the folds, forested dip slopes, pale marl combes; on this render one large lake at the sheet's lowest point (a flooded polje, the one lake limestone may keep); swallow holes where streams vanish.
- **Must hold:** a sheet is either folded ranges or a gorge cut into a plateau, never both; cliff bands face down into the combes; at most one lake on limestone.
- **In play:** long barriers broken only at passages (steep grassy gullies) and cluses; climbing ways on the bands; caves.

### Worn crystalline mid-mountains

Render `30_midcrys.png`, viewer seed 1000.

![Worn crystalline mid-mountains, Atlas v71, viewer seed 1000](renders/30_midcrys.png)

- **Where:** crystalline rock with 300–650 m relief, summits between about 900 and 3100 m, not cold enough for frost sharpening: `midK = crystalline × smooth(300, 650, relief) × smooth(900, 1500, top) × smooth(3100, 2400, top) × (1 − coldK)` above 0.2 (\~3216–3226).
- **Built by:** high ground is pulled toward a heavily blurred copy of itself (75% of the difference, above the 55th height percentile), rounding old summits into domes and grassy shoulders. Rock stays only on the steepest faces and cirque walls; small tarns sit in the high hollows when the top is under 5 °C.
- **Map look:** rounded summits with grass, crests following the structural grain, cirques with tarns on the shaded side, U-shaped valleys, boulder chaos in valley bottoms.
- **Must hold:** no sharp crests or horns; rock only on steep faces; tarns only on crystalline rock.
- **In play:** open ridge walking with long views; tarns as water and landmarks.

### Tower karst

Render `31_tower.png`, viewer seed 1000.

![Tower karst, Atlas v71, viewer seed 1000](renders/31_tower.png)

- **Where:** limestone under hot, heavy rain: `towK = limestone × smooth(16, 21, T) × smooth(1100, 1700, P)` above 0.08 (\~3201).
- **Built by:** a grid of towers every 62 px (310 m), each jittered by up to ±25 px, radius 16–32 px (80–160 m), height (70–190 m) × towK, steep-sided over flat floors. Towers resist erosion.
- **Map look:** a field of round, steep, forested towers with cliff rings, flat green floors and winding streams between.
- **Must hold:** towers are separate, round and steep; floors are flat; spacing is regular but not a visible grid.
- **In play:** a maze of towers that hides the horizon; every tower is a climb; caves at the foot.

## Wetlands

Wetlands are drawn only: they change neither the ground nor the rivers (\~3814). Wet ground is flat (blurred slope under 0.035), low over its surroundings or near water, in a wet climate (400–800 mm, or 300–550 mm when the mean is under 4 °C), and not frozen solid. A sheet needs at least 500 wet cells. One kind per sheet decides the pattern of open water, seasonal flats, marsh and tree islands: **lagoon marsh** if more than 30% of the wet ground is within 60 cells of the sea, else **peat mire** if cold (under 4 °C), else **swamp** if above 15 °C and 1100 mm, else **long lakes** on 60% of sheets under 750 mm with a big river, else **floodplain marsh**. Ponds join the shared water passes, so they merge with rivers, lakes and sea. Regression reference: `syn_ponds.png`.

| Kind | Pattern scale along × across (px) | Threshold | Pattern |
| --- | --- | --- | --- |
| Lagoon marsh | 70 × 70 | 0.50, lower near the sea | open water grows toward the shore |
| Floodplain marsh | 45 × 45 | 0.64 | round ponds and wet flats |
| Peat mire | 10 × 34 | 0.62 | many small pools stretched across the slope |
| Swamp | 40 × 40 | 0.66 | ponds, marsh and forested tree islands |
| Long lakes | 110 × 16 | 0.60 | long narrow lakes between low ridges |

The pattern is a warped noise field oriented down the sheet's general slope (for long lakes, close to horizontal). Map look shared by all: marsh tint with rows of short blue dashes `#5F93B8`; bog paler; seasonal flats pale with blue hatching and a dashed shore; tree islands in forest green.

**Known Atlas defect:** in the floodplain and long-lake renders some oxbow loops are drawn with straight segments and sharp corners. That is a fault of the prototype, not a target: oxbows must be smooth curves.

### Lagoon marsh by the sea

Render `35_wcoast.png`, viewer seed 1000.

![Lagoon marsh by the sea, Atlas v71, viewer seed 1000](renders/35_wcoast.png)

- **Built by:** the coast pattern, with a sand barrier and lagoon on the low soft coast and tidal creeks branching in from the sea, meandering and wider toward it.
- **Map look:** a thin sand bar along the sea, a lagoon behind it, a wide marsh of irregular open water and salt marsh `#CFE0D2` inland.
- **Must hold:** open water increases toward the sea; creeks connect to the sea.
- **In play:** wet, slow ground; birds; brackish water needs treating.

### Floodplain marsh

Render `36_wflood.png`, viewer seed 1000.

![Floodplain marsh, Atlas v71, viewer seed 1000](renders/36_wflood.png)

- **Built by:** the flood pattern along a meandering river: ponds and wet flats on the floodplain, oxbows beside the river.
- **Map look:** scattered round ponds, marsh dashes, wooded strips along old channels, a meandering river.
- **Must hold:** ponds stay off the river channel (an offset from the main river); oxbows are smooth.
- **In play:** seasonal flooding (floods change the ground for a while).

### Peat mire

Render `37_wbog.png`, viewer seed 1000.

![Peat mire, Atlas v71, viewer seed 1000](renders/37_wbog.png)

- **Built by:** the bog pattern on cold, wet, flat ground: many small elongated pools across the slope, pale bog surface, scattered stunted trees.
- **Map look:** hundreds of small blue pools in rows, pale tint, sparse tree marks.
- **Must hold:** pools small and numerous; stretched across the slope, not along it.
- **In play:** very slow, wet ground; risk of soaking.

### Swamp with tree islands

Render `38_wswamp.png`, viewer seed 1000.

![Swamp with tree islands, Atlas v71, viewer seed 1000](renders/38_wswamp.png)

- **Built by:** the swamp pattern in hot wet lowland: marsh is swamp forest here, with denser tree islands rising out of it.
- **Map look:** dark green tree islands in lighter swamp, ponds between, a winding stream.
- **Must hold:** tree islands are higher, drier ground; water sits in the low parts.
- **In play:** shelter on the islands; slow wading between them.

### Long lakes between ridges

Render `39_wilmen.png`, viewer seed 1000.

![Long lakes between ridges, Atlas v71, viewer seed 1000](renders/39_wilmen.png)

- **Built by:** the long-lake pattern (very stretched noise, 110 × 16 px) near a big river in a drier climate: long narrow lakes between low parallel ridges (ilmens).
- **Map look:** many long, thin blue lakes in parallel bands, a meandering river crossing them.
- **Must hold:** lakes all parallel; ridges between them dry.
- **In play:** the ridges are the only walkable lines; a natural handrail.

## Coast

The coast style is set at stage 7 (\~3513) when the sea covers 4–90% of the sheet, from the mean height and rock of the land within 80 px of the sea: a **sand barrier and lagoon** if that land is under 18 m and less than half hard rock (on 70% of such sheets), **sea cliffs** if it is above 25 m or mostly hard rock, otherwise **beaches**. Each main river reaching the sea then gets a mouth (\~3523): a delta with chance `0.35 + 0.4 × soft rock` (never on a cliff coast, river at least 20 km²), otherwise an estuary. Regression references: `syn_delta.png`, `syn_estuary.png`, `syn_lagoon.png`, `syn_cliff.png`.

### Delta

Render `40_delta.png`, viewer seed 3000 (seed 1000 gave an estuary).

![Delta, Atlas v71, viewer seed 3000](renders/40_delta.png)

- **Built by:** a fan of new land from an apex set back inland by 0.45 R, where `R = 70 + 4√A` px (A = catchment, km²), pointing straight out to sea (down the blurred sea field's gradient). The fan spreads ±1.3 rad to a radius of 1.5 R, lobed at its front (2–4 lobes), crossing any barrier or lagoon there. Land rises from 0.5 m at the front to 3.5 m at the apex. 3–5 distributaries fan from the apex to the front, wobbling a little, smoothed.
- **Map look:** a lobed fan of low land pushing into the sea, split by several channels; marsh, ponds and lagoons on it; the old coast behind.
- **Must hold:** the fan points away from the coast, not along it; distributaries start at the apex and reach the sea; all water bodies merge where they touch.
- **In play:** a maze of channels and wet ground; channels are crossings.

### Estuary

Render `41_estuary.png`, viewer seed 1000.

![Estuary, Atlas v71, viewer seed 1000](renders/41_estuary.png)

- **Built by:** the tide widens the river mouth into a funnel over the last `220 + 8√A` px of the river, from 6 px wide upstream to `46 + 2.5√A` px at the mouth. The tide floods only low ground in the funnel: up to 3 m above the river far upstream and 15 m at the mouth; the river's own channel is always opened.
- **Map look:** a river widening steadily into a broad tidal funnel at the coast, mudflats along its sides; here with sea cliffs and an inselberg nearby.
- **Must hold:** the funnel follows the valley floor and never slices through hills or cliffs; width grows only toward the sea.
- **In play:** a wide barrier near the sea; tides change what can be crossed (tide clock).

### Sand barrier and lagoon

Render `42_lagoon.png`, viewer seed 1000.

![Sand barrier and lagoon, Atlas v71, viewer seed 1000](renders/42_lagoon.png)

- **Built by:** a sand bar 5–10 px wide at 35–65 px (175–325 m) off a low soft coast, swinging in and out along the shore, broken in places; a shallow lagoon lies behind it. The bar is graded on both sides so its outline is smooth.
- **Map look:** a thin pale sand strip `#F3E4BE` parallel to the shore with sea outside, a calm lagoon inside, beaches; here dry steppe inland with seasonal lakes (hatched, dashed shores).
- **Must hold:** the bar runs parallel to the coast and keeps a gap or two; its edges are smooth, not grid steps.
- **In play:** the bar is a walkable line along the coast; the lagoon is calm water for a kayak.

## Landforms in the design without a viewer render

Added 6 Dec 2026 (TRANSMISSION 264) after a check of the 42 viewer landmarks against the design reference (landform blocks, rock table, biome test sheets 14 to 21, collection biomes). The Atlas builds most of these, either inside a procedural block or as one of its hand-made biome test sheets. A hand-made sheet places its features by hand, so it is the reference for the look, not for where the feature occurs; those placement rules are **Proposed** until the user accepts them. Before a part starts, render each of its references from the Atlas and put it beside `renders/` (the viewer list does not hold them: open the sheet from the Atlas's sheet list).

### Sea cliffs and rocky shore

- **Atlas build:** coast stage, biomes.html ~3520: a coast higher than 25 m or mostly hard rock (crystalline, limestone, volcanic) is raised into cliffs within 150 m of the sea, `clamp(0.8 × coast height, 20, 90)` m high, noisy along the shore; otherwise a beach, or a sand barrier and lagoon (~3519).
- **Map look:** cliff hachures along the shore, a narrow rocky platform at the foot, coves with beaches between headlands (test sheet 17, Mediterranean limestone coast).
- **Must hold:** cliffs only on high or hard coasts; a river reaching a cliffed coast cuts a notch to the sea, never ends at the cliff top.
- **In play:** the shore is blocked at the cliff foot except in coves (no bank under a cliff).

### Fjord and hanging valleys

- **Atlas build:** hand-made test sheet "fjord", biomes.html ~1911: a drowned glacial trough between steep walls, hanging valleys whose streams fall into it, temperate rainforest below the rock.
- **Where (Proposed):** a glacial trough of the last cold age (valley style trough, 2c-3) that reaches a cold or temperate wet coast; its floor below sea level is flooded. A side trough ends high on the main wall, and its stream falls to the fjord in a waterfall.
- **Must hold:** the water follows the trough far inland; side valleys hang; walls are rock above forest.
- **In play:** the fjord blocks walking along the coast; waterfalls are landmarks.

### Mangrove coast and reef flat

- **Atlas build:** hand-made test sheet "mangrove coast", biomes.html ~1990: tidal creeks branching through mangrove, salt flats behind, coastal forest inland, mudflats and a fringing reef offshore.
- **Where (Proposed):** hot (above about 20 °C), wet, low and gentle coasts of soft ground, out of the waves' reach (behind a reef, in bays, around deltas).
- **Must hold:** creeks branch inland like a river network reversed; the reef runs parallel to the shore a few hundred metres out.
- **In play:** slow, wet ground; no camping on tidal mud or in mangrove.

### Savanna: kopjes, inselberg, sand river, waterholes

- **Atlas build:** hand-made test sheet "savanna", biomes.html ~1729 (a dry plain with a seasonal sand river, gallery forest, scattered trees, granite kopjes and waterholes); inselbergs and tors from the procedural `landforms()` block, ~369.
- **Where (Proposed):** hot lands with a dry season (roadmap 2c-4f). Kopjes and inselbergs on crystalline rock of low relief; the sand river is a wide seasonal bed on a gentle gradient; waterholes are ponds along it.
- **Must hold:** the sand river is dry most of the year (drawn seasonal); gallery forest follows it; trees are scattered, not in stands.
- **In play:** waterholes draw animals; no camping beside them.

### Tors, granite chaos and boulder fields

- **Atlas build:** `landforms()`, biomes.html ~369 (tor: a cluster of flat-topped rock stacks on an upland; inselberg: a bare dome rising alone from a plain); granite chaos in the mountain-diversity blocks, ~1117.
- **Where:** crystalline rock with low relief (tors), dry plains (inselbergs), crumbling granite faces (chaos, boulder fields).
- **Must hold:** stacks stand on uplands, not in valleys; boulders lie below the faces that shed them.
- **In play:** shelter, lookouts, slow ground in a chaos.

### Dikes and hogbacks

- **Atlas build:** `landforms()`, biomes.html ~379: a dike is a wall of hard rock along a line, broken into segments and cut by every stream that crosses it (water gaps); a hogback is a tilted hard bed with a gentle dip slope on one side and a steep scarp on the other.
- **Where (design):** by chance; hogbacks on limestone or soft rock with moderate relief.
- **Must hold:** water gaps where streams cross; the crest rises out of a broad swell, not standing on the slope.

### Ice-polished knobs and erratic boulders

- **Atlas build:** `landforms()`, biomes.html ~372 (roche: an ice-smoothed knob, gentle and polished up-ice, plucked and steep down-ice; erratic: a lone boulder left by ice); polished slabs in the granite cirques sheet, ~1195.
- **Where (design):** cold, glaciated relief, in the troughs and on the floors of the last cold age.
- **Must hold:** knobs all face the same way (the old ice flow).

### Limestone plateau with dolines and dry valleys

- **Atlas build:** limestone block `limK`, biomes.html ~3229 (beds, fold swell), dolines and shafts in the karst massif sheet ~1135 and on the plateau combes ~1152; test sheet 8 "cave zone" (karst plateau, dolines, a blind valley ending at a swallow hole, ~2166).
- **Where:** limestone with some relief, roadmap 2c-4c.
- **Must hold:** few surface streams; streams sink at swallow holes; dolines on flat ground, not on slopes.
- **In play:** water is scarce; caves and swallow holes (cave networks).

### Loess ravines and taiga lake chains

- **Atlas build:** hand-made test sheets "steppe", biomes.html ~1766 (a loess plateau cut by dry ravines, balkas; a river with a wooded floodplain; a salt lake in a closed hollow) and "taiga", ~1799 (ice-scoured lowland under unbroken conifer forest, muskeg bogs, lakes, a slow river, an old burn growing back in birch).
- **Where (Proposed):** loess ravines on soft ground in dry grassland (steppe); lake chains on ice-scoured crystalline lowland in the boreal forest.
- **Must hold:** ravines are steep-walled and dry, branching back into the plateau; taiga lakes are many, small and linked by the slow river.

### High cold desert and cloud forest

- **Atlas build:** hand-made test sheets "high cold desert", biomes.html ~2095 (a closed plateau basin at 4 300 m, salt flat and shallow lagoon, volcanic rim, wind-carved yardangs, spring-fed bogs) and "cloud forest", ~2123 (steep tropical mountains; lowland forest, a belt of mossy cloud forest where the fog sits, páramo grassland above, landslide scars).
- **Where (Proposed):** high, cold, dry closed basins (salar); tropical mountains in the fog belt (cloud forest, páramo).
- **Must hold:** the salar floor is dead flat (the salt pan rule); the cloud forest is a belt at the fog height, with páramo above it.

## Files for Claude Code

The pack `landmarks.zip` unzips to `docs/landmarks/` in the repository. Claude Code reads every file in it: Markdown and JSON as text, PNG as images.

| Path | Content |
| --- | --- |
| `README.md` | How to use the pack and reproduce the ground truth. |
| `LANDMARKS.md` | This doc exported as Markdown (export it from this doc after each change). |
| `landmarks.json` | Per landmark: kind, label, family, viewer seed, render path, matching regression sheet, inputs at the sheet centre, the generator's full tile report. |
| `renders/NN_kind.png` | The 42 renders shown in this doc. |
| `regression/syn_*.png` + `regression_reports.json` | The 34 fixed regression sheets of the Atlas (seed 7, fully specified inputs) and their reports: the best targets for automated parity tests. |
| `tools/` | `patch_atlas.py`, `render_landmarks.js` (rebuilds the 42 renders and reports MATCH or DIFF against the stored reports), `render_regression.js`. |

Checked on 5 Dec: the viewer renders rebuild pixel for pixel from their seeds (braided, glacier, caldera and delta tested). Regression pictures shift slightly between runs while their reports stay identical, so compare their reports exactly and their pictures by eye.
