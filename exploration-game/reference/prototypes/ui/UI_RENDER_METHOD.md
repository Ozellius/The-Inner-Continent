# UI render method (reference, 27 Nov)

So that production reproduces what the user validated without redoing the design work.

## Wait icons (FW2, FW3)
- Source: `wait_icons.js` (42 families, validated set; KEYFRAMES + ICONS).
- 48×48 viewBox, no fill, stroke = interface colour (Settings; amber #E8A33B by default), details in the dim tone (#8a6224), width 2, round caps and joins.
- Animation: CSS keyframes on inner groups, loops 0.5–6 s. Variants = alternative entries per family; moment layers (night moon, rain drops, snow dots, wind lines) drawn on top by the game.
- Production: one SVG symbol per entry, interface colour substituted at runtime, icon set = mod slot (MD L2).

## Wear body view (SS5)
- Source: `wear_body.svg` (A-pose, ids per part and per ring).
- Layer 1: IN1 parts (head, torso, arm_l, arm_r, hand_l, hand_r, legs, feet), outline #5a4220 0.8, fill = state colour at 0.35 (fine #9bbf4a, wet #2F7DF6, cold #7fa8e0, injured #E8632B).
- Layer 2: equipment rings, dashed (3 2), one per worn GS6 item, offset outward per layer (base, mid, shell); interface colour, wet item in #2F7DF6.
- The game only sets fill colours and shows or hides rings; no geometry is generated at run time.

## Screens (SS1–SS10)
- PDA window over the live map, monospace UI type, interface colour, status colours red→green.
- Strict columns (label, gauge, value right-aligned, stage); 10-segment gauges.
- Function-key bar: boxed keys of equal width, evenly spread, key + label, greyed with reason.
