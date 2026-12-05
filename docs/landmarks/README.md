# Landmark reference

Ground truth for the 42 landmarks the world generator must build, taken from the Biome Atlas prototype v71 (`reference/prototypes/biomes.html`). Use it when porting world generation (M1) and whenever a generated landmark looks wrong.

The full description of each landmark (where it appears, how it is built, what the map shows, the checks a port must pass) is in `LANDMARKS.md`, an export of the Claude Doc "Landmark Reference" (https://claude.ai/artifact/KR4NcNp3V5ZXawQKQpZDrk). The Claude Doc is the source of truth: re-export it after changes.

## Files

| Path | What it is |
| --- | --- |
| `LANDMARKS.md` | The reference text, one section per landmark family. |
| `landmarks.json` | Machine-readable data per landmark: kind, label, family, viewer seed, render path, matching regression sheet, inputs at the sheet centre, and the generator's full tile report (blocks with strengths, cover shares, valley style, coast style, fans). |
| `renders/NN_kind.png` | The Atlas render of each landmark, 1040 × 560 px sheet (5 m per px), from the structure viewer with its viewer seed. 256-colour PNG; exact colours are in the palette (`C`, biomes.html line 177). |
| `regression/syn_*.png` | The 34 fixed regression sheets of the Atlas (`reference/scripts/syn.js`, seed 7). Fully specified inputs: the best parity targets for automated tests. |
| `regression/regression_reports.json` | The tile report of each regression sheet, including the build counters (`nan`, `uphill`, `mouths`...). |
| `tools/patch_atlas.py` | Makes a patched copy of the Atlas that exposes the viewer's inputs and report (the original is never modified). |
| `tools/render_landmarks.js` | Rebuilds the 42 renders from the patched Atlas and checks each report against `landmarks.json` (MATCH / DIFF). |
| `tools/el_render.js` | The same renders with Electron instead of Playwright (the way they were rebuilt on 5 Dec, because the pack arrived without them). |
| `tools/render_regression.js` | Renders the regression sheets (same as `syn.js`, reading the Atlas from `reference/prototypes/`). |

## Reproduce the ground truth

From the repository root (Node with Playwright):

```
python3 docs/landmarks/tools/patch_atlas.py reference/prototypes/biomes.html docs/landmarks/tools/atlas_patched.html
node docs/landmarks/tools/render_landmarks.js            # all 42, or: braided,glacier,delta
node docs/landmarks/tools/render_regression.js braided,meander,delta
```

On Windows call Python as `py`. Without Playwright, rebuild the renders with Electron: `node_modules/.bin/electron docs/landmarks/tools/el_render.js` (all 42, or a list of kinds). The patched Atlas and the `out/` folder are generated and not kept in git.

Viewer renders rebuild pixel for pixel from their seed. Regression sheet pictures can differ slightly between runs (small colour shifts on about a tenth of the pixels) while their reports stay identical, so compare regression reports exactly and their pictures by eye.

## How to use it when a landmark looks wrong

1. Find the landmark in `landmarks.json` and open its render.
2. Read its entry in `LANDMARKS.md`: the activation formula, the build steps with their line numbers in biomes.html, and the "Must hold" checks.
3. Check the shared rules first (section "Rules every landmark keeps"): most differences come from build order, water rules or contour rules, not from the landmark itself.
4. Feed the port the same inputs (`input_at_centre`, or the full recipe in `structOpt`, biomes.html ~4766, or the regression sheet's inputs in `reference/scripts/syn.js`) and compare its tile report with the stored one, block by block.

## Known limits of the reference

- The braided-river viewer render is weak (few side channels): use `regression/syn_braided.png` as the target.
- In the floodplain and long-lake renders some oxbow loops are drawn with straight segments. That is a prototype defect, not a target.
- The dune renders also show rocky-desert ridges, because the viewer's dry recipe triggers that block too.
