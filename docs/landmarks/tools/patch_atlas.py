"""Make a patched copy of the Atlas that exposes the structure viewer's data.

Usage: python3 tools/patch_atlas.py reference/prototypes/biomes.html tools/atlas_patched.html
The copy sets window.__lastStruct after each viewer build: kind, seed, inputs sampled at the
sheet centre, and the generator's tile report. The original file is never modified.
"""
import sys
src = open(sys.argv[1], encoding='utf-8').read()
anchor = "        var info = rp.blocks.filter(function (b) { return b[1] > 0.3; }).sort(function (a, b) { return b[1] - a[1]; }).slice(0, 3).map(function (b) { return b[2]; }).join(' · ');\n"
assert src.count(anchor) == 1, 'anchor not found: the Atlas changed'
patch = anchor + """        try { var smp=function(f){ try { return typeof f==='function'? +f(520,280).toFixed(1) : f; } catch(e){ return null; } };
          window.__lastStruct = { kind: kind, seed: bs, tries: z, sheetSeed: opt.seed, cap: cap, info: info, ok: ok,
            input: { baseCentre: smp(opt.base), T: smp(opt.Tb), P: smp(opt.Pr), lith: smp(opt.lith), seaCentre: smp(opt.sea), relief: opt.relief, trend: opt.trend, inflow: opt.inflow, vol: opt.vol, duneType: opt.duneType||null, forceStyle: opt.forceStyle||null, wetKind: opt.wetKind||null, rockDesert: opt.rockDesert||null, jgDrown: !!opt.jgDrown, geoForce: opt.geoForce||null, badKind: opt.badKind||null },
            report: { blocks: rp.blocks, cover: rp.cover, Tmean: rp.Tmean, P: rp.P, style: rp.style, coast: rp.coast, holes: rp.holes, fans: rp.fans } }; } catch(e) { window.__lastStruct = { err: String(e) }; }
"""
open(sys.argv[2], 'w', encoding='utf-8').write(src.replace(anchor, patch))
print('wrote', sys.argv[2])
