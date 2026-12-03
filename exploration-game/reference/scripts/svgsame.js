const { chromium } = require('playwright'); const fs = require('fs');
// the symbol-helper change must not alter normal sheets: compare svgOf output of the old and new file on a few syn sheets
(async () => { const b = await chromium.launch(); const res = [];
  const syn = fs.readFileSync('syn.js', 'utf8');
  for (const hf of ['biomes_v71_backup.html', 'biomes.html']) { const p = await b.newPage(); await p.setContent('<!doctype html><meta charset="utf-8"><body>' + fs.readFileSync(hf, 'utf8') + '</body>'); await p.waitForTimeout(600); const out = [];
    for (const SH of ['limehigh', 'alpine', 'meander', 'junglehill']) { const def = syn.match(new RegExp(SH + ": \\{[^}]*\\}"))[0];
      out.push(await p.evaluate(([def, SH]) => { const S = eval('({' + def + '})')[SH]; const fb = new Function('x', 'y', 'return ' + S.base), fs2 = S.sea ? new Function('x', 'y', 'return ' + S.sea) : () => -1;
        const pr = T.run('tile', { seed: 7, base: fb, Tb: () => S.T, Pr: () => S.P, sea: fs2, lith: () => S.lith, relief: S.relief, trend: 0.4, inflow: S.inflow || [], vol: S.vol || [] }); const s = T.svgOf(pr, 'x'); var h = 0; for (var i = 0; i < s.length; i++) h = (h * 31 + s.charCodeAt(i)) | 0; return SH + ':' + s.length + ':' + h; }, [def, SH])); }
    res.push(out); await p.close(); }
  console.log(res[0].join(' ')); console.log(res[1].join(' ')); await b.close(); })();
