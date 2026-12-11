# Weak spots to review at the end of M1 step 2c

The user asked for this list on 4 Dec (TRANSMISSION 246, corrected to M1 in 247). M1 builds the world's geographic features, so this list holds what was seen and left while building them. Each item says where it shows and what is missing. At the end of M1 step 2c (landforms and vegetation; user, 6 Dec, TRANSMISSION 273, was step 2), before step 4 (user, 5 Dec, TRANSMISSION 251), every item is fixed, dropped, or moved to a later milestone with a reason.

Add items as they are found. Do not remove an item without recording what happened to it.

## World generation (M1 step 2)

| # | Weak spot | Where it shows | Left because |
|---|---|---|---|
| W1 | Alpine ground lacks grass: no alpine pasture above the tree line | alpine windows of any temperate world | User, 244: to look at later |
| W2 | No rock look by province: the ink does not change with the rock (design: near-black on granite, brown on limestone and schist) | rock and cliff areas | Partly done 5 Dec (2c-4a, high mountains): the final Atlas rock drawing is in (brown hatching on high-mountain rock, near-black hatching on steep faces, cliff lines with teeth, grey rock contours); since 5 Dec the steep-face ink follows the rock (near-black on crystalline and volcanic, brown on limestone and soft rock). Left: schist is not told apart from granite (both crystalline), and the rock fills and textures of the design's terrain personality (granite dots, limestone beds) are not drawn; the Atlas applies them to biome sheets, not to its detail sheet. Steep limestone is rare on the test worlds; gentle bare limestone (e.g. T20 window 73 64) gets no hatching at all (W23) **Done 6 Dec** (TRANSMISSION 266, 267): an ink and a pattern per rock (granite blocks, limestone ledges, soft-bed bedding and flutes, volcanic columns), validated by the user; schist is still drawn as crystalline |
| W3 | Alluvial fans are thin: they raise the ground about 12 m | fans under forest are hard to see, e.g. `G2_S100_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5` tile 32 34 | Bigger fans risk blocking side streams; needs a look with markers on |
| W4 | Gorge walls keep notches where side streams enter | gorge window, same world, tile 53 49 | The fade keeps side streams flowing; a cleaner wall needs a side-stream cut |
| W5 | The gravel stipple looks slightly brownish | braided beds, `G2_S100_R3_T-2_P600_C1_W1_Acollision_D0.6_Y0.5` tile 89 20 | Drawing colour only |
| W6 | The floodplain floor barely changes ground that was already flat | floodplain window, temperate world, tile 87 24 | Low value; oxbows carry the look |
| W7 | Valley style thresholds and sizes are Claude's proposals, accepted on one review (TRANSMISSION 246) | style km per world (`worldgen landforms`) | Check across more worlds and climates |
| W8 | The Atlas drawing tone (tints and tree symbols) is set halfway by eye | every detail picture | Recheck once map markers are drawn on top |
| W9 | The cold test world (`G2_S100_R3_T-2_P600_C1_W1_Acollision_D0.6_Y0.5`) has about 13% of its land under ice, mountains nearly all white | `worldgen landforms` cold counts; window 44 86 | Plausible for a -2 °C world with high relief; check against references |
| W10 | No ice caps with domes and nunataks, no hanging glaciers; lakes the 100 m pass found stay water beside or under ice | high cold windows | The prototype's dome, firn drape and lake-under-ice steps are not ported yet |
| W11 | Thaw lakes are plain ellipses; the prototype has three looks (lobed clusters, oriented, ragged shield lakes) | permafrost window, cold world tile 85 15 | First pass; one look for all worlds |
| W12 | Drained basins and pingos are hard to see; a small grey shard shows on the ice in the snout window | `G2_S100_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5` tile 48 47 | Drawing detail; pingo hachures not drawn |
| W13 | A stream line is drawn across a glacier tongue | `G2_S100_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5` window 50 82 | Drawing draws the network line where ice now covers it |
| W14 | Small knobs show on the ice surface near a trunk junction | same world, window 53 49 | Ground bumps poke through thin ice; minor |
| W15 | Crevasse strokes on steep ice do not show | any glacier window | Fixed 5 Dec: the drawing read heights at fractional pixels (NaN), which also hid every slope-oriented symbol; crevasses now follow the Atlas (bows across the flow, ~40 m spacing) |
| W16 | No debris-covered lower tongues (grey rubble on the ice, as on the Miage glacier) | big glaciers with heavy load | Not built (user reference screenshots, 5 Dec) |
| W17 | No crevasse fields at icefalls | steep ice steps | Not built (user reference screenshots, 5 Dec). Since 5 Dec crevasses grow denser with the ice slope, but icefalls have no seracs (design: seracs drawn with the cliff symbol in ice blue) |
| W18 | Medial moraines are turned off (dotted bands read as noise) | big glacier junctions | User, 5 Dec; return only with a cleaner look |
| W19 | Rugged walls are smoother than the Atlas's: its sheets run an erosion pass that cuts gullies and leaves spurs everywhere; the detail map only adds couloirs on steep walls | high mountain windows, e.g. `G2_S100_R3_T20_P900_C1_W1_Acollision_D0.6_Y0.5` window 40 71 | The 100 m pass is validated and not re-eroded; a detail-scale erosion step would be new work |
| W20 | Some sharpened summits read as rounded bumps, not sharp pyramids; horns under firn barely show | same window; `worldgen landforms` lists horns | Sharpening works on the 100 m curvature, which is round at the top |
| W21 | No hard-bed cliff bands (Atlas `strata`: hard layers outcrop along one level, so their cliff runs along the slopes) | high crystalline and limestone mountains | Not built; cliffs now come only from slope, so they are short and patchy |
| W22 | Short cliff runs with teeth read as small dark marks ("bugs") | rugged windows | Runs under 60 m are dropped; longer runs need the bands of W21 |
| W23 | Rock-hatching and cliff slope thresholds are absolute (measured on two mountain windows); the Atlas uses each sheet's slope quantiles | every rock area | Tiles must stay seamless; check on gentler worlds (hills, mid-mountains) |
| W24 | Worn crystalline mid-mountains (Atlas `midK`: domes, shoulders, tarns) are not built; rugged strength only goes down with age | mid-mountain windows | Not built |
| W25 | Ice edges show 20 m steps around nunataks and bare-rock patches in firn | icy windows, e.g. `G2_S100_R3_T14_P900_C1_W1_Acollision_D0.6_Y0.5` window 40 71 | Firn holds per cell; needs a smoother firn edge |
| W26 | Dune sand has one tone: the Atlas shades dune bodies in a darker sand and shows pale bare ground between domes; the barchan plain is steppe, not the Atlas's gravel plain with hamada patches and reg dots | dry windows, `G2_S100_R3_T25_P200_C1_W3_Acollision_D0.6_Y0.5` windows 36 18, 58 88 | Drawing detail |
| W27 | 20 m contours show low dunes poorly (the Atlas draws 10 m contours where the relief is under 250 m) | dune windows | The contour interval is a map-wide choice |
| W28 | The wind turns by region in 7.5° steps; where it crosses a step, two crest patterns blend over a narrow band | large dune seas | Needed so crests stay regular across 100 km |
| W29 | Washes in nearly rainless sand still sit in shallow troughs where the dunes thin out; they should follow the relief between dunes. A trial that drowned the dunes near washes was worse (user, TRANSMISSION 254) | dune windows, `G2_S100_R3_T25_P200_C1_W3_Acollision_D0.6_Y0.5` windows 80 30, 60 55 | Needs another approach |
| W30 | Long rivers on flat floors are too regular: meanders and oxbows should come more randomly, in different sizes and orientations (user, 5 Dec) | floodplain windows | Not started |
| W31 | Cliffs are too rare, especially in mountains; scree, rubble and bare rock slopes should agree with where the cliffs are, the terrain type and the slope (user, 5 Dec) | mountain windows | Done 5 Dec (TRANSMISSION 261, drawing side): lower face thresholds, faces over several cells, rock size and density by face size, scree dots below faces, stones on scree and gentle rock |
| W32 | Mesa cliff bands are long and regular where the 100 m slope is even (stepped benches more than tables); the Atlas's erosion slowed on caps, which isolates buttes, is not ported | mesa windows, `G2_S100_R3_T25_P200_C1_W3_Acollision_D0.6_Y0.5` windows 62 36, 30 62 | First pass |
| W33 | Washes crossing mesa steps show bright notched banks | same windows | Stream banks cut the stair; minor. Detail pass (TRANSMISSION 257): washes are routed on the eroded ground, no banks are cut; to confirm |
| W34 | Edges, colours and relief show the 20 m cells as blocks at close zoom (ground colour squares, stepped glacier and water edges, blocky shading) | 1 km windows, e.g. `G2_S100_R3_T20_P900_C1_W1_Acollision_D0.6_Y0.5` window 41 72 | User, 261: to address later in step 2. Drawing side done 6 Dec (TRANSMISSION 262: smooth heights and borders, vector-like water); real data steps (W25) remain |
| W35 | Tilted badland beds: the colour strips stop abruptly where a tilted region meets another kind | `G2_S100_R3_T25_P200_C1_W3_Acollision_D0.6_Y0.5` window 27 69 | Regions blend their relief, but the bed coordinate is taken from one region only (TRANSMISSION 268) |
| W36 | Badland ridge tops above the rim show as narrow light rock bands, heavier than the Atlas's thin rim cliff | same world, windows 27 69, 52 82 | The flattened cap stays steep on narrow crests; kept as the rim cliff for now |
| W37 | Badland details of the Atlas not built: darker solid washes (v36), hoodoos under pink rims, turf and pines on badland flats where rain allows | badland windows | Next badland pass |
| W38 | Badlands not yet seen on the wetter test world (T20 W1, about 570 km² of badland country near window 52 96) | `G2_S100_R3_T20_P900_C1_W1_Acollision_D0.6_Y0.5` | Needs a rebake (4 min) |
| W39 | A ring structure closes a basin: its centre fills flat and becomes a salt pan | `G2_S100_R3_T25_P200_C1_W3_Acollision_D0.6_Y0.5` window 64 7 | Resolved 6 Dec (TRANSMISSION 270): every ring keeps a breach, the centre drains |
| W40 | A ring near the coast is cut by the sea (only its centre is checked for land) | same world, window 30 3 | Placement checks one point |
| W41 | On W3 most rocky-desert regions are hilly or mesa country, so ridges stand on slopes and among mesa cliffs; the Atlas's rocky desert is a plain | same world | Placement follows the Atlas's rain and rock rule only |
| W42 | Tower cliff rings are drawn on one side of most towers only (the slope rule), not all around as on the Atlas | `G2_S100_R3_T28_P1800_C1_W1_Acollision_D0.6_Y0.5` window 6 55 | Cliffs come from the slope thresholds |
| W43 | Dolines are single 20 m pits (20 to 50 m radius on 20 m cells): their relief barely shows; the outline symbol carries them | W1 T20 window 19 58 | Cell size |
| W44 | Karst still missing after the second pass (272): springs and resurgences at the foot of limestone slopes (design hydrology), shafts (chourums), polygonal karst on bare plateaus, dry combes carved into the relief (dry valleys exist only below blind valleys and where seasonal brooks stop) | limestone windows | Springs, shafts and caves belong to 2d sites |
| W45 | Resolved (272): limestone hollows filled dry are marked and carry no marsh | | |
| W46 | Blind valley dug into an existing gorge: the walls fill with dense rock contours and hatching, busy to read | W1 T20 window 49 87 (count 2) | Cliffs from the slope rule |
| W47 | Karst pavement joints keep their Atlas size on screen, so at 1 m per pixel they are packed every 5 m | W1 T20 window 49 54 (count 1) | Screen symbols |
| W48 | A blind valley swallow hole is drawn only where a routed stream ends at it; a hole whose brook is pruned shows no symbol (how many is not counted yet) | W1 bake | Stream pruning |
| W49 | Cones the world map put on steep slopes or in deep valleys read only as bulges; their craters open downhill and streams cross them | `G2_S100_R3_T20_P900_C1_W3_Arift_D0.6_Y0.5` windows 76 54 and 51 45 (count 4) | World-map vent placement (frozen v2) |
| W50 | Knickpoint ledges added by the waterfalls step barely show at 8 km per sheet | `G2_S100_R3_T8_P1800_C1_W1_Acollision_D0.6_Y0.5` window 30 30 (count 8) | Waterfalls |
| W51 | Plunge pools are drawn as plain blobs | Same, zoom on any fall | Waterfalls drawing |
| W52 | Cold worlds with seasonal rivers get few falls (only perennial streams build knickpoints) | Cold seasonal worlds | Waterfalls |
| W53 | Wet glacial country gets about 50 falls per 64 km², dense next to other worlds | Wet glacial worlds | Waterfalls (density kept by the user, 288) |
| W54 | Fall height labels need the client hover; the review renders show them only with `--labels` | Any falls render | Client (M2+) |
| W55 | Thorn trees are tiny at 8 km per sheet | `G2_S108_R3_T28_P1100_C1_W1_Astable_D0.6_Y0.5` window 84 36 (count 8) | Screen symbols |
| W56 | Sand rivers are rare where rivers rise in wet highlands: flow only grows downstream, so those stay perennial through the savanna | Savanna worlds next to wet uplands | Savanna |
| W57 | Mangrove belt edge follows an fbm and creeks look regular | `G2_S105_R3_T27_P2000_C1_W2_Astable_D0.6_Y0.5` window 14 46 (count 8) | Coasts |
| W58 | The 100 m global view does not show seasonal rivers | Any savanna world, global.mjs | Global drawing |
| W59 | Few waterholes (about 6 per 8 km sheet; about half of the candidates fall too near other water) | `G2_S108_R3_T28_P1100_C1_W1_Astable_D0.6_Y0.5` window 84 36 (count 8) | Savanna |
| W60 | Gallery breaches and flood widening come from noise, not from bank height or meander bends | `G2_S108_R3_T28_P1100_C1_W1_Astable_D0.6_Y0.5` windows 90 41 (count 2) and 84 36 (count 8) | Savanna |
| W61 | On very flat cold plains the peat mire covers nearly all the ground (83%), with twice the Atlas share of open water; the Atlas mire sheet has more relief | `G3_S100_R1_T2_P700_C1_W1_Astable_D0.6_Y0.5` window 93 72 (count 4) | Wetlands |
| W62 | (Part 2 built 10 Dec: tidal creeks, coastal swamp.) The coastal swamp with hill islands almost never appears: hot coasts have tidal mud and mangrove on the low strip and domes just behind it, with little ground under the 8 m cap | `G3_S100_R1_T10_P900_C1_W1_Astable_D0.6_Y0.5` window 8 95 (count 4) | Wetlands part 2 |
| W63 | Long lakes between ridges need a river of 30 m or more in country under 750 mm: rare on 100 km worlds (a through river helps) | `G3_S100_R1_T12_P700_C1_W6_Astable_D0.6_Y0.5` window 64 43 (count 4), `WET_KIND=ilmen` | Wetlands |
| W64 | Wetland kinds change along a sharp line where the climate crosses a threshold (the Atlas has one kind per sheet) | Worlds with a cold or hot gradient across wet lowland | Wetlands |
| W65 | Oxbow lakes overlap other lakes and ponds instead of merging with them (user, 7 Dec) | `G3_S100_R1_T10_P900_C1_W1_Astable_D0.6_Y0.5` window 93 72 (count 4) | Oxbows |
| W66 | Oxbow arcs are always about two thirds of a circle: the arc length should vary (user, 7 Dec) | Same | Oxbows |
| W67 | Big oxbows should keep their old banks (scroll bars, the old channel's edges) (user, 7 Dec) | `G3_S100_R1_T12_P700_C1_W6_Astable_D0.6_Y0.5` window 64 43 (count 4) | Oxbows |
| W68 | Oxbow lakes are as wide as the river that cut them; a cut-off loop silts up, so it should be narrower (user, 7 Dec) | Same | Oxbows |
| W69 | Lagoon marsh must keep to low ground (care with height), and lagoons beside sea cliffs look wrong (user, 7 Dec; tidal creeks and the coastal swamp may fix part of it) | `G3_S100_R1_T10_P900_C1_W1_Astable_D0.6_Y0.5` window 8 95 (count 4) | Wetlands part 2 |
| W70 | On very flat hot plains the rainforest domes stand apart as round knolls ringed by rock hatching (cliff rims), not packed half-oranges (2c-4g, seen 10 Dec, before the wetlands) | `G3_S100_R1_T25_P2400_C1_W6_Astable_D0.6_Y0.5` window 37 50 (count 4) | Humid tropics |
| W71 | Folded limestone: valleys now drain, but for long lakes between the outer ridges (189 and 83 km² of lake on the two test worlds, 194 and 105 before 2c-4i); check there are enough (2c-4i) | `G3_S100_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5` tiles 39 88 (6) | Drained 10 Dec (TRANSMISSION 303) |
| W72 | Tarns are dug where the 20 m ground has a hollow with a rim close to its floor; few qualify on current worlds, most cold tops lie near today's glaciers; 12 cirque tarns on each test world (2c-4i) | `G3_S100_R3_T12_P1100_C1_W2_Acollision_D0.6_Y0.5` tiles 15 55 (5): 2 tarns | Closed: tarns dropped for glacial lakes (user, 11 Dec, TRANSMISSION 305) |
| W73 | Cirque tarns made smaller, in chains of one to three (2c-4i): check their size and number | `G3_S100_R3_T12_P1100_C1_W2_Acollision_D0.6_Y0.5` tiles 2 47 (3) | Closed: tarns dropped for glacial lakes (user, 11 Dec, TRANSMISSION 305) |
| W74 | A short grey icefall stays where a big glacier comes down on a smaller one, since the valley floor itself drops there (2c-4i) | `G3_S100_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5` tiles 52 76 (4) | Kept for the end review (user, 11 Dec) |
| W75 | Streams still fan into a few round lakes at valley heads of the lower crystalline massif (2c-4i) | `G3_S100_R3_T12_P1100_C1_W2_Acollision_D0.6_Y0.5` window 82 64, 10 km | Kept for the end review (user, 11 Dec) |

## Process

| # | Weak spot | Left because |
|---|---|---|
| P1 | Picture reviews use 3 to 5 km windows picked by hand from a few worlds | A wider automatic scan (like the Atlas `review.js`) is not ported yet |
