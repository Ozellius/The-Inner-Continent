# End review of M1 step 2c

Everything seen and left while building the land (user, TRANSMISSION 246 to 251). By the end of this review, before step 4 (baking), each item is fixed, dropped, or moved to a later milestone with a reason. Add items as they are found; never remove one without recording what happened to it.

Grouped on 11 Dec (TRANSMISSION 312). One group is one mechanic: its items share code and can be fixed and reviewed together. The old numbers (W1 to W75) stay as references; their full first wording is in the git history of this file, before 11 Dec.

## Work order

Large scale first, because a change to the relief redoes everything that lies on it. Drawing comes last.

| Step | Group | Scale | Terrain | Items |
|---|---|---|---|---|
| 0 | Quick checks | all | all | done |
| 0b | Q. Quick-review image set (after the landscape units) | all | all | done (open items moved to D and E) |
| 1 | A. Where things go, and how regions meet | region (10 to 100 km) | all | 1 |
| 2 | B. Lakes | valley (1 to 10 km) | folded limestone, tundra, crystalline massif | 5 |
| 3 | C. Rivers and valley floors | valley | lowland, dry land, gorges, gravel floors | 11 |
| 4 | D. Glaciers and frozen ground | valley | high and cold mountains, permafrost, tundra | 10 |
| 5 | E. Cliffs and rock | place (20 m to 1 km) | mountains, mesas, karst, badlands, tropical hills, wet gorges | 13 |
| 6 | F. Ground cover and seasons | place | pastures, mires, coasts, badlands, dunes | 6 |
| 7 | G. Map drawing | drawing only | all | 8 |
| — | R. Reference images wanted (for the user to gather) | all | all | 13 |

For each group: one set of before and after pictures, then one commit. Windows marked * were noted before later changes to the relief: find the place again if nothing shows there.

**Test worlds.** Short names used below (the code to quote is in the second column):

| Name | Code |
|---|---|
| Temperate | `G3_S100_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5_FW70+S30w` (rain fronts, from 11 Dec: TRANSMISSION 320) |
| Temperate 0 | `G3_S100_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5` (the same world before rain fronts; the items found on it keep its windows) |
| Temperate 0 2 | `G3_S100_R3_T12_P1100_C1_W2_Acollision_D0.6_Y0.5` |
| Cold | `G3_S100_R3_T0_P700_C1_W1_Acollision_D0.6_Y0.5` |
| Cold G2 | `G2_S100_R3_T-2_P600_C1_W1_Acollision_D0.6_Y0.5` |
| Warm G2 | `G2_S100_R3_T20_P900_C1_W1_Acollision_D0.6_Y0.5` |
| Desert G2 | `G2_S100_R3_T25_P200_C1_W3_Acollision_D0.6_Y0.5` |
| Karst G2 | `G2_S100_R3_T28_P1800_C1_W1_Acollision_D0.6_Y0.5` |
| Savanna G2 | `G2_S108_R3_T28_P1100_C1_W1_Astable_D0.6_Y0.5` |
| Volcano G2 | `G2_S100_R3_T20_P900_C1_W3_Arift_D0.6_Y0.5` |
| Mangrove G2 | `G2_S105_R3_T27_P2000_C1_W2_Astable_D0.6_Y0.5` |
| Falls G2 | `G2_S100_R3_T8_P1800_C1_W1_Acollision_D0.6_Y0.5` |
| Flat cold | `G3_S100_R1_T2_P700_C1_W1_Astable_D0.6_Y0.5` |
| Flat temperate | `G3_S100_R1_T10_P900_C1_W1_Astable_D0.6_Y0.5` |
| Flat temperate 2 | `G3_S100_R1_T12_P700_C1_W6_Astable_D0.6_Y0.5` |
| Flat tropical | `G3_S100_R1_T25_P2400_C1_W6_Astable_D0.6_Y0.5` |
| Cool flat | `G3_S100_R1_T7_P900_C1_W1_Astable_D0.6_Y0.5` |

## 0. Quick checks (done 11 Dec)

Checked by Claude on one picture each; the user has not reviewed the pictures.

| # | Checked | Result | Was |
|---|---|---|---|
| 0.1 | Ice caps with domes and nunataks, hanging glaciers | Fixed, closed | W10 |
| 0.2 | Stream lines across glaciers | Fixed, closed: one point on ice out of about 8000 on five places | W13 |
| 0.3 | Bumps through the ice; stepped ice edges | Edges fixed (W25 closed); bumps remain: D5 | W14, W25 |
| 0.4 | High walls without gullies | Not fixed: E8 | W19 |
| 0.5 | Notched banks on mesas | Fixed, closed | W33 |
| 0.6 | 20 m blocks at close zoom | Better; lake shores and forest edges still show steps: G8 | W34 |
| 0.7 | Badlands in a wetter world | Look right, closed | W38 |
| 0.8 | Lagoon marsh, lagoons by sea cliffs | Fixed where checked, closed | W69 |
| 0.9 | Ice share of the -2 °C world | About 35% of the land (16 sample places), not 13%: D6 | W9 |

## Q. Quick-review image set (13 Dec)

Asked by the user with the landscape-unit rework (TRANSMISSION 345): one picture per landmark, landscape unit and biome, plus random windows, each with a title, a scale bar, the units and vegetation present and a locator map. Catalogue: `tools/parity/review_set.tsv` (written by `tools/parity/review_find.py`, fixed windows in its `FIXED` list); pictures: `py tools/parity/review_set.py tools/parity/review_set.tsv <out dir> --random=6 --seed=13`. Findings from the first full set:

| # | To fix | Terrain | Where | Was |
|---|---|---|---|---|
| Q1 | Done (TRANSMISSION 350): a wetland with ruler-straight edges (west and north sides). Cause: the marsh's relief limit read the 100 m relief, measured over square windows. | savanna plain | Savanna G2 72 58 (6 km) | done |
| Q2 | Moved to D8 | | | |
| Q3 | Moved to D9 | | | |
| Q4 | Done: the catalogue's "big river with islands" and "alluvial fan" windows lay where neither showed; both are now fixed windows (Hot wet 60 0, 12 km, the 348 m river with its islands; Temperate 0 57 32, 3 km, the fan under forest). | rivers | review_find.py, review_set.tsv | done |
| Q5 | Moved to E13 | | | |
| Q6 | Done: Desert G2's canyon country had no canyon; wide canyon floors had square-stepped contours (TRANSMISSION 349). | canyon country | Desert G2 56 46 (8 km), 56 48 (3 km) | done |
| Q7 | Done (TRANSMISSION 362): a marsh edge ran ruler-straight east to west. Two causes on a dead-flat plain: the border between plain and rainforest-dome country followed a straight drainage divide, and the marsh's relief limit followed the square windows of the 100 m relief over 10 km. Unit borders now sway by up to about 3 km on flat land, and the relief is read through a wider warp. | wetlands | Mangrove G2 70 15 (6 km), 64 10 (12 km) | done |
| Q8 | Moved to D10 and E12 | | | |

## A. Where things go, and how regions meet

Region scale. Mechanic: the rules that place a landform, and the line where two regions meet.

| # | To fix | Terrain | Where | Was |
|---|---|---|---|---|
| A10 | **Hard to soft terrain** (user, 13 Dec, TRANSMISSION 356), mostly in dry climates. Inspiration (user maps, local only): a hard, deeply cut range whose spurs end sharply on a smooth piedmont combed by fine parallel gullies; tilted beds as long parallel hogbacks with combed flanks rising straight out of a flat basin; a crystalline block with a straight, fault-like front, fans and dry washes at its foot; a smooth high plateau meeting rugged peaks. The contrast should come from rock hardness, not a blend: check today's mountain fronts in dry worlds against this and change only what differs. | dry mountain fronts | Desert G2, Warm G2, Temperate 0 east | built 15 Dec (405), accepted: Desert G2 26 51 (8 km), 21 43 (7 km) |

## B. Lakes

Valley scale. Mechanic: which hollows hold water, and the shape of the shore.

| # | To fix | Terrain | Where | Was |
|---|---|---|---|---|
| B1 | **Lakes against folds and earth ridges: smaller, with smoother shores** (user, 11 Dec). Now long and wide, filling the whole strip between two ridges. Also check how many there are: about 150 km² on each temperate world, while the lowland kind is rare | folded limestone, tundra, lowland | Cold 70 30 (5 km); Temperate 0 39 88 (6 km); Flat temperate 2 64 43 (4 km) | W63, W71, new; no strip lakes left in these windows since the 11 Dec fix (lakes only in deep hollows). On the 100 m pass Temperate 0 has 184 km² of lake and Temperate 207 km², mostly two world-sheet lakes (75 to 90 km² and 42 to 60 km²); about 1 km² below 300 m; Flat temperate 2 has 58 km², 12.8 km² below 300 m. Kept as is, for the user's look (330) |
| B2 | **A small lake inside a bigger one**, its bank showing as a ring | tundra | Cold 70 30 (5 km) | new; no ring left in the window, for the user's look (330) |
| B3 | Thaw lakes are plain ellipses: the Atlas has three looks (lobed, aligned, ragged) | permafrost | Cold G2 85 15 * | W11; fixed, Proposed (330): oriented (Cold G2 84 14), lobed with merged clusters (Cold G2 83 21), ragged on crystalline (Cold G2 43 8) |
| B4 | Streams fan into a few round lakes at valley heads | low crystalline massif | Temperate 0 2 82 64 (10 km) | W75; the round blue marks are waterfall symbols, not lakes; the valley-head lakes read well; for the user's look (330) |
| B5 | Oxbow lakes overlap other lakes instead of joining them | lowland | Flat temperate 93 72 (4 km) | W65; fixed, Proposed (329) |
| B6 | **Seasonal lakes** (user, 14 Dec): the Atlas had them (lagunas: shallow closed hollows on dry plains, 130 to 700 mm of rain, shore on a contour, no channel across); port them, drawn as hatched zones in the OSM style | dry land | Desert G2, Savanna G2, steppe worlds | built 15 Dec (401): steppe world G3_S100_R1_T14_P400_C1_W1_Astable 46 46 (8 km), 43 48 (4 km), 51 48 (2 km) |

## C. Rivers and valley floors

Valley scale. Mechanic: the course of rivers, and the ground they shape.

| # | To fix | Terrain | Where | Was |
|---|---|---|---|---|
| C1 | **Meanders and oxbows too regular.** Vary their size and direction; vary the length of oxbow arcs (always two thirds of a circle); make oxbows narrower than their river; show old banks on the big ones. Inspiration (user screenshots of 12 Dec, French Guiana (local only, not in the repo: map copyright), inspiration, not to copy): small forest rivers wind in tight, uneven serpentines, 30 to 60 m wide, with swamp bands along their floors | lowland | Flat temperate 93 72, Flat temperate 2 64 43 (4 km) | W30, W66, W67, W68; in part, Proposed (331): oxbows vary in size and arc and are narrower than their river; bends carry on across junctions; old banks not yet (tried, left out) 344: oxbows on every river now follow the big temperate river's (user model): crescents with lobed bays, drawn as lakes; waiting for the user. |
| C2 | Washes in sand should follow the relief between dunes, not a trough. Drowning the dunes was tried and was worse (254). 336: dunes no longer run over 20 m scarps (they leave ground steeper than 8 to 14°); to review: Desert G2 63 33 (2 km), 62 33 (6 km) | dunes | Desert G2 80 30, 60 55 | W29 |
| C3 | Gallery forest gaps and flood widening come from noise: use the height of the banks and the bends. 337: done (bank height above the water, inside/outside of bends); to review: Savanna G2 80 32 (8 km), 81 36 (2 km) | savanna | Savanna G2 90 41 (2 km), 84 36 (8 km) | W60 |
| C4 | Gorge walls have notches where side streams enter. 338: checked, no change: on today's gorges no faded notch shows (the plateau is no longer raised beside gorges, 6 Dec); small side streams fall over the wall as hanging valleys and larger ones arrive in their own 100 m valleys; to review: Karst G2 68 54 (2 km), 59 47 (1 km) | gorges | Temperate 0 53 49 * | W4 |
| C5 | Alluvial fans are thin and hard to see under forest; bigger ones may block side streams. 338: forest on fans opened (half density), stronger gravel stipple; side streams run along a fan's edge, which is natural; to review: Temperate 0 57 32 (1 km), 36 97 (2 km) | valley sides | Temperate 0 32 34 * | W3 |
| C6 | Floodplains barely change ground that was already flat (low value). 339: checked, no change yet: on flat ground the floodplain shows only through its oxbows and pale band; proposed: backswamp marsh in the low parts and scroll bars inside bends (with the C1 old banks), waiting for the user. 343: backswamps built (user, 12 Dec): floodplain wetlands on alluvium by big rivers down to 250 mm of rain; to review: Temperate 0 85 22 (4 km) | lowland | Temperate 0 87 24 * | W6 |
| C8 | A straight rim and wall about 400 m long, and a round hill ringed by a cliff (a limestone summit). 339: checked, no change: the straight rim is the fold's cliff band along an even, straight valley side (its contours are straight too); the cliff-ringed round hill is a perched limestone outlier, kept as an oddity (TRANSMISSION 335); to review: Temperate 0 52 88 (3 km) | folded limestone | Temperate 0 60.9 85.8 (3 km); 53.7 89.9 (12 km) | new |
| C9 | The biggest lowland rivers lost some bends when bends were varied: check against C1 | lowland | Flat temperate 2 64 44 (4 km) | new; fixed, Proposed (331): big rivers no longer straighten at every junction; see Flat temperate 2 58 38 (12 km) |
| C10 | **Braided rivers** (user, 12 Dec): the Atlas render (`07_braided.png`) is a floor only. Inspiration (user screenshots of 12 Dec, French Guiana (local only, not in the repo: map copyright), inspiration, not to copy): a pale gravel and sand ribbon 50 to 150 m wide wandering through forest, its threads splitting round bars; and at the large end a belt several km wide of dark channels splitting and joining round long, lens-shaped, vegetated islands. Check floor width, threads, bars, at 4 and 12 km | gravel floors below mountains; big lowland rivers | find with the valley-style report | new; gravel ribbons fixed, Proposed (332): Temperate 51 10, Temperate W2 39 40 (4 km); the km-wide belts wait on C11; bed ends taper instead of a round cap, Proposed (333) |
| C11 | **Large rivers** (user, 12 Dec; see TRANSMISSION 294, width): big lowland and jungle rivers 300 m to over 1 km wide, gentle bends, long lens-shaped islands 1 to 3 km long (forested, or swamp on a swampy plain) with side channels round them, forest or swamp to the water's edge. Inspiration (user screenshots of 12 Dec, French Guiana (local only, not in the repo: map copyright), inspiration, not to copy) | lowland, rainforest, savanna | Mangrove G2, Karst G2, Savanna G2 trunks (12 km) | wider inflow rivers (rare, 150 to 600 m) and lens islands with two arms on rivers from 40 m, Proposed (333); long islands past junctions, random spacing and series, banked arms, no edge rim, ragged dome country, Proposed (334): Hot wet G3_S108_R1_T27_P2400_C1_W3_Astable 78 12 (12 km), 83 17 (4 km), 60 0 (12 km) |
| C12 | **Straight streams on even slopes.** Small streams run ruler-straight for 2 to 3 km, several side by side, across glacier forelands and even forested slopes (and one 3 km river below a glacier). Cause: they are routed on the 20 m ground and smoothed, and each line is held to its own carved cells, so on an even slope nothing bends them; a larger sway alone barely moves them (tried 13 Dec). Needs the routing to wander (gentle slope relief of a few hundred metres, or a wandering route). | slopes, forelands | Temperate 0 28 62 (5 km), 52 76 (4 km), 53 76 (6 km) | new Dropped 15 Dec (user, TRANSMISSION 400). |

## D. Glaciers and frozen ground

Valley scale. Mechanic: ice, and what it leaves.

| # | To fix | Terrain | Where | Was |
|---|---|---|---|---|
| D1 | Done (TRANSMISSION 364): seracs drawn as Atlas-style ice blocks in bands across the flow, on icefalls and on steep glacier ice; the glacier edge has no outline and is finely frayed (TRANSMISSION 365). | glaciers | Temperate 0 52 76 (4 km) | W17, W74 |
| D2 | Closed (13 Dec, no change): the old arcs are there (120 on Temperate 0, 5 to 28 m high) and read as ridges across open valleys (Temperate 0 42 83, 3 km); under forest they show by shading only. | glacial valleys | Temperate 0 28 62 (5 km), 53 76 (6 km) | new |
| D3 | Done (TRANSMISSION 363): a glacier carrying much rubble ends in a grey rubble-covered tongue, patchy at first and closed towards the snout, up to about 2.7 km long, with a hummocky surface (a few metres). | big glaciers | any big loaded glacier | W16 |
| D4 | Shard closed (no longer shows). Drained basins and pingos wait for the user's permafrost references (R3). | permafrost | Cold G2 | W12 |
| D5 | Closed (13 Dec, no change): no bumps or dents on the ice; streams meeting the ice edge are meltwater leaving it. | glaciers | Temperate 0 53 49 (5 km); Warm G2 41 72 (1 km) | W14, new |
| D6 | Closed: kept by the user (TRANSMISSION 364). | glaciers | Cold G2 44 86 (8 km) | W9 |
| D7 | **Tundra relief** (user, 13 Dec, TRANSMISSION 358). Inspiration (user maps, local only): a very low tundra plain whose contours run in rounded lobes and low steps; an ice-scoured upland with low ridges all one way, one large lake with arms, peninsulas and islands, and scattered small round lakes; a flat shield with many-armed ragged lakes and a river that is a string of lakes and islands. Check today's cold plains and change only what differs. | tundra, cold plains | Cold G2, Cold, Flat cold | done (TRANSMISSION 366 and 367): gullies on gentle frozen slopes, streamlined ridges on scoured crystalline ground, 5 m contours, lake country, late snow in gullies, sand blowouts; lakes joined by streams not built |
| D8 | Moved to C12 (the same cause: straight courses on even ground). | cold glacial plain | Cold 83 29 (4 km), 85 30 (2 km) | Q2 |
| D9 | Closed (13 Dec, no change): the unit map shows the style of the ground under the ice; no landform uses it while ice covers it, so the land is right. Only the unit map and diversity counts read it. | glaciers | Cold G2 40 82 (8 km) | Q3 |
| D10 | Knobs done (TRANSMISSION 363): two to three times longer than wide along the old ice flow, 10 to 26 m high, steep down-ice, ragged outline; under forest they still read mostly as pale rock. Cirque closed: it reads as an old forested cirque, a curved head wall. | glacial | Temperate 0 96 39 (2 km), Temperate 0 63 11 (3 km) | Q8 |

## E. Cliffs and rock

Place scale. Mechanic: one rule turns steep ground into cliffs and bare rock everywhere, so E1 and E2 should be decided first; they may settle the others.

| # | To fix | Terrain | Where | Was |
|---|---|---|---|---|
| E1 | **The slope rule gives wrong cliffs.** Tropical hills ringed by rock; towers with a cliff on one side only; dense rock lines in blind valleys; heavy rock bands on badland ridges; slope limits measured on two mountain places only. **Apply the user's cliff rule (13 Dec, TRANSMISSION 353):** over 68° (one cell or a mean over several) a cliff; 45° to 68° solid or semi-solid ground (rock faces; alpine grass counts as semi-solid), not always a cliff; 10° to 45° any ground but water. Tried 13 Dec with a hidden-wall reading of the 20 m cells and rejected by the user (TRANSMISSION 368): the old cliff rule stays for now | tropics, karst, badlands, hills | Flat tropical 37 50 (4 km); Karst G2 6 55; Warm G2 49 87 (2 km); Desert G2 27 69, 52 82 | W23, W36, W42, W46, W70 |
| E2 | Done (TRANSMISSION 369): rock beds dropped as too heavy (user); rock and cliff faces now follow convex ground (crests, spurs, rims, valley lips) and break into ribs and couloirs down the fall line | high mountains | Warm G2 40 71 | W21, W22 |
| E3 | Mesas show long even steps rather than tables and lone buttes | mesas | Desert G2 62 36, 30 62 | W32. **Built, waiting for the user's look (TRANSMISSION 370-371):** bed steps only on high ground, lone tables with bays and buttes, rocky dry tops; tepuis (jungle mesas) added. |
| E4 | Some sharp summits read as rounded bumps; horns under snow barely show. Built, waiting for the user's look (TRANSMISSION 374): taller, more frequent horns | high mountains | Warm G2 40 71 | W20 |
| E5 | Schist is drawn as granite. Built, waiting for the user's look (TRANSMISSION 376): schist regions with slate foliation along the strike | mountains | any crystalline massif | W2 (rest) |
| E5b | Built, waiting for the user's look (TRANSMISSION 378). **Schist relief** (user, 14 Dec, next after E5): schist and gneiss should also shape the ground, not only the drawing: blocky steps and loose bands on ridges, smoother pastures on gentler slopes (design: Jagged massif, ridges by geology), read from geology::schist | mountains | Warm G2 38 61 | - |
| E6 | Dolines are single 20 m pits that barely show in the relief | karst | Warm G2 19 58 | W43. Done, accepted by the user (TRANSMISSION 380): bowls 8 to 45 m deep, sizes and density by climate |
| E7 | Karst shapes still missing: pitted bare plateaus (polygonal karst), dry valleys cut into the relief | karst | limestone windows | W44 (part). Closed without change (user, TRANSMISSION 382): pitted plateaus come later from the cave distribution at marker level; plateaus with dolines are enough |
| E8 | High walls are too smooth: few gullies and spurs | high mountains | Warm G2 40 71 (5 km) | W19; closed 14 Dec without change: E2 ribs and couloirs cover it (T383) |
| E9 | Scree cones: rounded rather than fan-shaped; none under the biggest walls, whose foot is too steep | cliffs | Temperate 0 60 81 (2 km); Temperate 0 2 70 60 (8 km) | new; done 14 Dec, fan cones under big walls (T383), awaiting look |
| E10 | **Crystalline jungle mountains** (user, 13 Dec, TRANSMISSION 355). Inspiration (user maps, local only): hot wet mountains on crystalline rock, 500 to 2,000 m, are packed knife-edge ridges and deep V ravines with no flat ground, branching spurs and a fine gully comb on every slope; and a mountain front (yungas to Amazon) where steep forested spurs end abruptly on a flat plain with meandering streams, swamps and lakes. Check today's hot wet crystalline mountains against this; change only what differs. | tropical mountains | Mangrove G2 36 60 (4 km), 36 61 (2 km); Warm G2 28 46 (4 km) | new; built 14 Dec for all non-glacial, unworn crystalline and old volcanic mountains (T386); jungle accepted, wider spacing elsewhere (T387); accepted 14 Dec |
| E11 | **Desert rock structures** (user, 13 Dec, TRANSMISSION 357). Inspiration (user maps, local only): a hard bed in folded country making one continuous curved escarpment round the nose of a plunging fold, its soft core hollowed out; a sandstone plateau ending in one long escarpment, with a deep branching canyon network behind it and wadis braiding across the plain below; a soft (loess-like) plateau cut by dense, steep-walled branching gullies with narrow flat-topped remnants. Goes with E2 (cliffs along rock beds) and E3 (mesas); check today's dry worlds and change only what differs. | dry country | Desert G2, Warm G2 | closed, covered (user); fixes for badland edge, mesa tops and borders, desert pans, dikes, Proposed (389) |
| E12 | Hogbacks barely read at their window | ridges | Temperate 0 2 68 33 (4 km); 73 76 (6 km) | Q8; done 14 Dec: only in the folded belt along massif fronts, larger, in series (T388), awaiting look |
| E13 | Wet canyons and gorges (the user's barranca and tropical-gorge maps): a wet canyon-country style was tried and dropped (TRANSMISSION 348); deep forested gorges should come from the river gorges instead. Tried 13 Dec: regional "incised country" (gorges on lower relief, longer stretches) adds little (Temperate 0: 3.1 to 3.8 km); letting gorges onto smaller, steeper streams (from 2 m wide) gave 9.9 km but one gorge filled with a lake (Temperate 0 22 32): the river-lowering step does not lower small streams enough, so their gorge floors become hollows. Fix that first, then widen gorges. **406: done 15 Dec, approved**: short forested ravines at the jungle's margin and ragged, gradual stream forest (Savanna G2 41 56, 4 km; 40 54, 7 km); mountain gorges are covered by E10. Inspiration from the user's maps (13 Dec, local only): a forested plateau cut by a dense branching net of steep valleys 50 to 100 m deep; an open plateau edge broken into short ravines with round amphitheatre heads; forested escarpments and cuestas 300 to 500 m high with gully-combed faces. | wet uplands | any wet world with raised plateaus | Q5 |
| E14 | **Fewer mesas and buttes** (user, 14 Dec): Desert G2 lists about 790 buttes and 85 mesas; mesas and buttes must stay rare. Reduce their number (leftover, after group F) | dry land | `worldgen landforms` mesa/butte lines; Desert G2 | to do (394) Done 15 Dec (TRANSMISSION 398): regional clustering, Desert G2 144 buttes and 27 mesas. |
| E15 | **Falls from nowhere** (user, 15 Dec): seasonal streams carrying wet falls, falls near a stream's source. Done 15 Dec (TRANSMISSION 398): falls settle on their stream, seasonal ones become dry falls | falls | Falls G2 30 36, 34 34 (2 km) |
| E16 | **Resurgences** (user, 15 Dec, for later caving). Built 15 Dec (TRANSMISSION 399): permanent streams coming out of limestone hillsides, more likely below dolines | karst | Karst G2 28 75, 30 79 (2 km), 33 80 (1 km) |

## F. Ground cover and seasons

Place scale. Mechanic: what grows where.

| # | To fix | Terrain | Where | Was |
|---|---|---|---|---|
| F1 | No grass above the tree line (alpine pasture) | high mountains | any temperate mountain | W1 396: built (alpine pasture belt about 3 °C above the tree line, grass to 45° slopes, dwarf shrubs near the trees), Proposed, awaiting look |
| F2 | Peat mire covers nearly all flat cold plains (83%), with twice the Atlas's open water | mire | Flat cold 93 72 (4 km) | W61 396: closed without change, the mire now mixes with forest ridges and lakes (Flat cold 93 72, 15 Dec) |
| F3 | The mangrove's edge and creeks look regular | hot coast | Mangrove G2 14 46 (8 km) | W57 396: closed without change, the mangrove coast reads well (Mangrove G2 14 46, 15 Dec); parallel creek combs remain in places |
| F4 | Badland details not built: dark solid washes, hoodoos, turf and pines on wetter flats. A straight dark band about 150 m wide runs 1.5 km down to the south-east. 341: pines and shrubs in gully bottoms built (user, 12 Dec); to review: Temperate 0 52 93 (3 km) | badlands | Desert G2 27 69; the band at 27.4 69.6 (2 km) | W37 396: the band no longer shows at its window; hoodoos and dark washes wait for the badland references (R13). 402-403 (15 Dec): hoodoos built as pinnacle valleys (Temperate 0 2 18 54, 2 km), validated by the user; dark solid washes tried and dropped (404: the pale dashes looked better). Closed |
| F5 | Marsh on a slope above sea cliffs | coast | Flat temperate 10 97 (2 km) | new 396: closed, no coast at its window any more since the G3 changes (Flat temperate 10 96, 15 Dec) |
| F6 | **Dunes follow the relief** (user, 13 Dec, TRANSMISSION 352). Today dunes are laid over the ground wherever it is gentle, whatever stands in the wind's way. Sand moved by the wind should stop and gather against relief: keep the plain overlay on flat ground, and where relief stands in the way, pile sand at the foot of upwind cliffs (echo dunes, with a gap before the wall), climb gentle slopes as sand ramps, spill over crests as falling dunes, leave a bare shadow in the lee of ridges, and fill valleys and hollows that trap sand. Dunes then bend and line up along the relief. Values to propose. | dunes | Desert G2 (ergs against mesas and canyon rims) | done, Proposed, awaiting look (392) |

## G. Map drawing

Drawing only: the world does not change. Last, since the groups above change what is drawn.

| # | To fix | Terrain | Where | Was |
|---|---|---|---|---|
| G1 | **Marks that do not suit the zoom.** Karst joints packed every 5 m close up; thorn trees and waterfall ledges too small far out | karst, savanna, falls | Warm G2 49 54 (1 km); Savanna G2 84 36 (8 km); Falls G2 30 30 (8 km) | W47, W50, W55 397: karst joints spaced about 9 px and longer (built); thorn trees and falls read well far out, no change |
| G2 | **Dunes.** One sand tone only (the Atlas has dark dunes on pale ground); 20 m contours miss low dunes | dunes | Desert G2 36 18, 58 88 | W26, W27 397: dune sand darkens with height (built), low dunes show without contours; Proposed, awaiting look |
| G3 | Swallow holes show only where a stream still ends in one | karst | limestone windows | W48 397: closed, dolines and swallow holes read at Warm G2 19 58 |
| G4 | Plunge pools are plain blobs | waterfalls | Falls G2 30 30, close up | W51 397: closed, plunge pools already drawn as outlined ellipses (dashed rock pools below dry falls) |
| G5 | Gravel dots look brownish | gravel beds | Cold G2 89 20 * | W5 397: closed, gravel dots already grey; the brown dots at that window are an alluvial fan |
| G6 | The world overview does not show seasonal rivers | all | world overview of Savanna G2 | W58 397: built, seasonal streams dashed and paler on the overview (`global.mjs`, `flow.f32` in the global dump) |
| G7 | Pictures are picked by hand from a few worlds: an automatic scan would find odd places sooner | tool | none | P1 397: closed, covered by the review set, the landform and area listing, `compare.py` and the diversity maps |
| G8 | Lake shores and forest edges show 20 m steps close up | all | Warm G2 41 72 (1 km) | W34 397: closed, no stepped lake shores or forest edges at Warm G2 41 72 (1 km) |

## R. Reference images wanted (13 Dec)

Terrain types the generator handles weakly, for the user to gather topo maps and satellite views (inspiration, never committed). Built from the review so far and the 20 m diversity scores of Temperate 0 (TRANSMISSION 361): Permafrost lowland, Barrens and salt basin, Canyon country and Tundra had the least varied 20 m map per area. The scores come from one world, so the order is a guess. Highest need first.

| # | Terrain | Weak point | What to capture | Items | Have |
|---|---|---|---|---|---|
| R1 | Dunes meeting relief | Dunes lie over the ground as an overlay; one sand tone | echo dunes at cliff feet, climbing and falling dunes, sand ramps, sand filling valleys, dune fields stopped by ranges, dark dunes on pale ground | F6, G2 | none |
| R2 | Glaciers | No icefalls, seracs, debris-covered tongues; broken moraine arcs | icefalls, crevasse fields, rubble-covered snouts, moraine loops, ice caps with nunataks | D1 to D3 | none |
| R3 | Permafrost lowland | Very uniform at 20 m | pingos, ice-wedge polygons, drained lake basins, patterned ground | D4 | tundra plains and shield lakes (D7) |
| R4 | Barrens and salt basins | Very uniform at 20 m | playa edges, wadis dying in pans, gravel plains (reg), salt crusts | — | desert rock (E11) |
| R5 | Alpine zone above the tree line | No alpine pasture; summits too round | cirques with tarns, arêtes, sharp summits, scree cones, pasture benches | E4, E8, E9, F1 | none |
| R6 | Steppe and temperate forest hills | The commonest land, little to find at 20 m | steppe ravines, forest/grass mosaics, clearings, small valley features | — | none |
| R7 | Wetlands | Peat mire covers most cold plains | raised bogs, string bogs, floodplain backswamps, swamp with tree islands | F2, C6 | coastal swamp (Guiana maps) |
| R8 | Coasts | Mangrove edges too regular; marsh over sea cliffs | sea cliffs and rocky shores, rias, barrier lagoons, deltas, estuaries, mangrove fringes | F3, F5 | none |
| R9 | Limestone uplands (not tropical) | Dolines and dry valleys weak; missing karst shapes | doline fields, uvalas, poljes, dry valleys, limestone pavements | E6, E7, G3 | tower and cone karst (Guiana) |
| R10 | Mesas, buttes and summits on soft beds | Mesas are long even steps | mesa groups, buttes, isolated pinnacles, cuestas, hard beds as cliff bands | E2, E3 | Tassili plateau (canyons) |
| R11 | Volcanic country | Never compared with real maps | stratovolcano ravines, calderas, cinder fields, lava flows, geothermal fields | — | none |
| R12 | Savanna, Mediterranean hills, sand plain and heath | Never compared with real maps | kopjes, sand rivers, waterholes, maquis hills, heath plains | — | none |
| R13 | Badlands | Five kinds and pinnacle valleys, built and validated 15 Dec (402-403) | more badland kinds (satellite and topo) | F4 | four topo shots (12 Dec) |

Already well covered by the user's screenshots: meanders, braided and large rivers (C1, C10, C11); tower karst, cone karst and dome country; dry canyons and tropical gorges; wet canyons (Q5); crystalline jungle mountains and the yungas front (E10); dry hard-to-soft fronts (A10); desert rock structures (E11); tundra relief (D7).

## Moved to a later step

| What | To | Was |
|---|---|---|
| Springs and resurgences, shafts | 2d (sites) | W44 (part) |
| Waterfall height labels on hover | M2 and later (client) | W54 |
| Tint strength, set by eye: look again once map markers are drawn on top (user, 11 Dec) | M3 | W8 |
| Snow is not drawn, so winter shows only bare trees and pale grass (user, 11 Dec) | M5 (weather and seasons) | new |

## Closed

| Was | What happened |
|---|---|
| W2 | An ink and a pattern per rock, validated (267); schist is now E5 |
| W15 | Crevasses drawn (5 Dec) |
| W18 | Moraine bands on the ice stay off (user, 5 Dec): they read as noise |
| W24 | Worn crystalline mid-mountains built (300) |
| W31 | Cliffs, scree and rock reworked (261) |
| W39 | Rings keep a breach, so their centre drains (270) |
| W45 | Dry limestone hollows carry no marsh (272) |
| W53 | Waterfall density kept (user, 288) |
| W72, W73 | Tarns dropped for glacial lakes (user, 305) |
| A0 | Flat rock plates against massifs and in the cold: built 11 Dec, accepted by the user (323) |
| A1 | Sharp lines between regions: badland colour sets, wetland kinds, dune crests at the wind's steps, a sand tail edge (Temperate 0 61.4 81.3): built 11 Dec (318), accepted by the user (323). Kept: two dune types still mix their heights over a narrow band, because the relief must not jump |
| A2 | Landforms on ground that does not suit them (desert ridges at the sea, on mesas and over each other and over cones; rings cut by the sea; small volcanic cones on steep slopes or sunk in valleys): built 11 Dec (321), accepted by the user (323) |
| A3 | Valley styles checked on 16 worlds (11 Dec, 322): floodplains lead everywhere; troughs only in cold and high worlds (152 km on Temperate); gorges 0 to 8 km per world, none on desert worlds. Gorges stay rare because of the rule that they need a valley already 15 m deep on the 100 m pass (263): question to the user. Crystalline rock now holds gorges a little more often |
| A3b | Gorges need rims 8 m over the water on the 100 m pass, was 15 m (user, 12 Dec): about twice the gorge length (Karst G2 6 to 11 km, Temperate 1.6 to 2.8 km): built 12 Dec (324), accepted by the user (325) |
| A4 | Coastal swamp with hill islands: its level now follows the local ground, so it fills the hollows between the rainforest's domes, which stand as islands (Mangrove G2 22 36, 3 km; 20 28, 12 km): built 12 Dec (324), accepted by the user (325); near the coast the mangrove takes the low ground the swamp would, 250 to 450 m into it (user, 12 Dec, 325) |
| A5, A6 | More waterholes and sand rivers: a seasonal stream from 0.6 m wide (was 1 m) gets a sand bed, so waterholes follow (Savanna G2 84 36: about 6 to 10): built 11 Dec (322), accepted by the user (323) |
| A7 | More waterfalls in the cold: streams in country under 2 °C, and those entering a glacial trough, wear ledges even when seasonal (four Cold windows: 8 to 16): built 11 Dec (322), accepted by the user (323) |
| A8 | Mountains of hot lands (22 °C or more at sea level) no longer take deciduous stands of cool lands (beech, oak, chestnut, alder); evergreen oak and pines take their place (Karst G2 62 53): built 11 Dec (322), accepted by the user (323) |
| A9 | The straight dune face was the steep side of a linear dune, whose crest wandered only over kilometres: crests now also wander over a few hundred metres (Desert G2 65 36): built 11 Dec (322), accepted by the user (323) |
| C7 | Rivers with sharp corners and dead regular bends; straight valleys and rims; flat stepped canyon floors: built 11 Dec (316), waits for the user to see it |
| W10, W13, W25, W33, W38, W69 | Fixed by later work: see the quick checks above |
