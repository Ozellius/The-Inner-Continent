# Weak spots to review at the end of M1

The user asked for this list on 4 Dec (TRANSMISSION 246, corrected to M1 in 247). M1 builds the world's geographic features, so this list holds what was seen and left while building them. Each item says where it shows and what is missing. At the end of M1, every item is fixed, dropped, or moved to a later milestone with a reason.

Add items as they are found. Do not remove an item without recording what happened to it.

## World generation (M1 step 2)

| # | Weak spot | Where it shows | Left because |
|---|---|---|---|
| W1 | Alpine ground lacks grass: no alpine pasture above the tree line | alpine windows of any temperate world | User, 244: to look at later |
| W2 | No rock look by province: no cliff hatching or rock textures | rock and cliff areas | Comes with the rock drawing |
| W3 | Alluvial fans are thin: they raise the ground about 12 m | fans under forest are hard to see, e.g. `G2_S100_R3_T10_P900_C1_W1_Acollision_D0.6_Y0.5` tile 32 34 | Bigger fans risk blocking side streams; needs a look with markers on |
| W4 | Gorge walls keep notches where side streams enter | gorge window, same world, tile 53 49 | The fade keeps side streams flowing; a cleaner wall needs a side-stream cut |
| W5 | The gravel stipple looks slightly brownish | braided beds, `G2_S100_R3_T-2_P600_C1_W1_Acollision_D0.6_Y0.5` tile 89 20 | Drawing colour only |
| W6 | The floodplain floor barely changes ground that was already flat | floodplain window, temperate world, tile 87 24 | Low value; oxbows carry the look |
| W7 | Valley style thresholds and sizes are Claude's proposals, accepted on one review (TRANSMISSION 246) | style km per world (`worldgen landforms`) | Check across more worlds and climates |
| W8 | The Atlas drawing tone (tints and tree symbols) is set halfway by eye | every detail picture | Recheck once map markers are drawn on top |

## Process

| # | Weak spot | Left because |
|---|---|---|
| P1 | Picture reviews use 3 to 5 km windows picked by hand from a few worlds | A wider automatic scan (like the Atlas `review.js`) is not ported yet |
