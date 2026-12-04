# World generator: architecture review (accepted, 4 Dec)

Status: **accepted** by the user (4 Dec, TRANSMISSION 232) and built in `core/src/worldgen/v2.rs`, glaciers and sea moderation added the same day (TRANSMISSION 233); lowland lakes (oxbows, kettles) left for later. Applies to generator v2 (`core/src/worldgen/world.rs`). v1 (the Atlas port) stays as it is.

## How the generator works today (v1, and v2 so far)

1. Tectonic frame: plate setting, main axis, trends.
2. Volcanoes.
3. Belts, massifs, singular landforms, fold belt, tepuis.
4. Ground height, cell by cell: one formula adds everything up.
5. Coast: the sea is cut from that height.
6. Erosion: rivers cut valleys, with **the same rain everywhere** and **the same rock everywhere**.
7. Rain and temperature, from the eroded relief.
8. Rivers, then estuaries.
9. Rock provinces: **random areas**, drawn after the relief. Only three links to the tectonics: high mountain cores are crystalline, volcanoes are volcanic, and the fold belt is limestone.
10. Biomes, from temperature, rain, height, rock, distance to the sea, rivers and volcanoes.

## What is wrong with that order

- **Rock comes last, but in nature it comes first.** Hard rock stands up as ridges and cliffs, soft rock wears down to valleys and basins, and limestone makes karst plateaus and gorges. Today rock cannot shape the relief, and the karst, gorge and canyon biomes fall on random patches.
- **Erosion runs before the rain exists.** A wet windward slope should be cut deeper than a dry lee side, which is how the Himalayan front differs from Tibet. Today both erode alike.
- **Erosion drains in 8 directions only.** It carves parallel gullies at fixed 45° angles: the diagonal streaks on every map.
- **No time.** Every range is equally young. Real ranges differ by age: young ones are high and sharp, old ones low and rounded, like the Alps beside the Appalachians. This is the "force timing" the user pointed at.
- **No lakes.** Hollows are filled and drained, so lakes never form. Rift lakes currently borrow the sea flag.
- **Temperature** has no valley cold pools and no sea moderation.

## Proposed order (v2)

1. **Frame.** Setting, map-wide bend, axis segments. *(done)*
2. **Structures, each with an age.** Belts and massifs are young, mature or old; plus plateaus, rifts and volcanoes. Age sets height, sharpness and how far erosion has gone. *(plateaus done; ages new)*
3. **Geological map.** Rock units that follow the structures:
   - crystalline cores in belts and shields;
   - limestone platforms and fold belts;
   - soft fill in foreland basins and rift floors;
   - volcanic rock along arcs;
   - random variety only within these units.

   Each rock gets a hardness.
4. **Uplift, then the coast.** The uplift gives the first relief. *(done: aprons, regional swells)*
5. **Rain, first pass.** Moisture carried by the wind. *(done)*
6. **Erosion.** Cutting depends on water × rain × rock softness. Flow directions get a small random spread to remove the 45° gullies. Glaciers carve U-valleys and lakes in cold worlds.
7. **Water.** Rivers; lakes in closed hollows (salt lakes in dry climates), rift lakes; estuaries.
8. **Climate, final pass, on the final relief.** Rain; temperature from latitude, height and sun exposure, plus valley cold pools and sea moderation.
9. **Biomes.** From climate, rock, position in the relief (valley or ridge, *done*) and water.

## Cost and risk

- Steps 3, 6 and 7 are the larger pieces, each about one working session.
- v1 is unaffected: parity CI guards it.
- v2 worlds keep changing until the user approves the look. After that, snapshot hashes freeze v2.
