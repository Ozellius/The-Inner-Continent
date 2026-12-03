const { chromium } = require('playwright');
(async () => { const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1100, height: 700 } });
  const ce=[]; p.on('pageerror',e=>ce.push(String(e)));
  await p.setContent('<!doctype html><meta charset="utf-8"><body>' + require('fs').readFileSync(process.env.HF||'biomes.html','utf8') + '<div id="syn"></div></body>'); await p.waitForTimeout(800);
  for (const a of process.argv.slice(2)) { const [seed, T0, P, rel, lith, infl] = a.split(',').map(Number);
    const r = await p.evaluate(([seed, T0, P, rel, lith, infl]) => { const opt = { seed, base: (x,y)=>60+0.012*x+0.01*y, pfKind: "lobed", Tb: () => T0, Pr: () => P, sea: ()=>-1, lith: () => lith, relief: rel, trend: 0.4, inflow: infl ? [[1040,280,infl]] : [], vol: [] };
      const pr = T.run('tile', opt); document.getElementById('syn').innerHTML = T.svgOf(pr, 'pf'); return pr.tileReport.blocks.map(b => b[0] + ' ' + Math.round(b[1]*100) + ' ' + (b[0]==='Thaw lakes'?b[2]:'')).join(', ') + JSON.stringify(pr.build); }, [seed, T0, P, rel, lith, infl]);
    await (await p.$('#syn svg')).screenshot({ path: `pf_${a.replace(/,/g,'_')}.png` }); console.log(a, r); }
  console.log(ce); await b.close(); })();
