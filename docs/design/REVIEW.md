# Biome Atlas: terrain generation review (v48, 13 Nov 2026)

A pass over every terrain the tile engine makes: what was checked, what was fixed, and what is still weak. Written for whoever continues the work. Read with `claude/DEV_GUIDE.md`.

## How it was reviewed
- The 28 synthetic sheets of `syn.js`, looked at one by one as contact sheets.
- A world scan with `review.js`: 12 worlds across climates and plate settings, 6 sheets each (72 sheets, 0 flagged). It ran on the v47 code plus the permafrost changes, before the lake-cap and oxbow fixes; the full regression ran after them and passed (28/28, `climbe` `[]`, `ph` 400, 8 viewer structures with no BAD lines).
- Structure-viewer samples with `svs2.js` for the newer structures.
- A static pass over `P.tile` for variables that are assigned and never read.

## Fixed in this pass
| Problem | Where it showed | Fix |
|---|---|---|
| A straight, water-filled slot with cliffs and a 69 m fall, hundreds of metres long | `syn.js junglehill`; any sheet with a big lake behind high ground | The lake cap refuses a long deep outlet cut; the lake keeps its level |
| An oxbow lake sitting on a hillside | `syn.js edgeriver` | Oxbows need flat ground within 5 m of river level |
| Cold lowlands drawn as bare rock or dry steppe, with ice caps and glacial troughs on plains | every permafrost and cold tundra sheet | The cold-lowland climate (`pfLow`): see the guide |
| Thaw lakes never appeared | same | Dug after the draining passes |
| A drained basin refilled as a lake, with its pingo as an island | viewer `pforient` seed 11 | Drained basins are drawn only |
| Lowland lakes drawn white (frozen) | cold sheets | Frozen-lake threshold follows `pfLow` |
| Ten dead variables in the tile | code | Removed |

## Known weak spots, by terrain
These were seen and left, because a safe fix needs references or more time. None breaks a sheet.

- **Rivers in synthetic V-valleys** (`braided`, `trough`): the course is straight or bends at right angles. This comes from the synthetic base (`abs(y - 280)`), and world sheets are better, but the planned main course can still run in straight legs between waypoints.
- **Salt pan with a river** (`patagonia`): a permanent river crosses the white pan and the pan has straight edges where the floodplain flattening meets it.
- **Dune field over a pan** (`dunelag`, `saltpan`): dunes on the pan floor read as blobs; pan outline is fine.
- **Rainforest hills** (`junglehill`): with the slot gone, the main lake is large. If it looks too big on world sheets, lower the 40-cell limit rather than removing the test.
- **Permafrost on hilly ground**: few lakes and few polygons, because the ground is rarely flat enough. Plausible, but sparse.
- **Arctic big river**: it follows the drainage, not always the planned course from the world map; islands are narrow, so the pond dots are few.
- **Tepuis at world scale**: erosion rounds them into mesas.
- **Lake-cap side effect**: `wq.js` reports are unchanged, but any sheet that relied on a long outlet cut now keeps a bigger lake.

## Things that were tried before and reverted (do not retry blindly)
- An inward-cliff mask (`Mk`) for folded limestone, and lowering the marl combes.
- Polygon islands for big rainforest rivers (the field-based river replaced them).
- Levelling drained thaw basins to their rim.
- Deep lake-cap cuts without a depth cap (slots).

## Suggested order for the next sessions
1. Done in v49: tundra stream meanders, arctic river islands with ponds, ragged shield lakes. Remaining permafrost extras: palsas, solifluction lobes, thaw slumps, larch taiga.
2. Done in v50: canyons wind (warped distance field), the lagoon bar curves, straight-sided karst lakes removed. Main courses left as they are.
3. Volcanic: done in v51 (ravines, breached cones, flank collapse, caldera lakes, more volcanic provinces). v52: calderas rebuilt as broad truncated volcanoes; geothermal fields on world sheets. v53: geothermal zones fitted to the ground (flattened, dry, grouped, altered ground), travertine terraces, maars, lava domes, lahar valleys and ash plains. Open: the arcuate ridges on lava domes are faint; lahar floors leave a thin green strip next to the channel (offChan margin).
4. Salt terrains, then coasts.
