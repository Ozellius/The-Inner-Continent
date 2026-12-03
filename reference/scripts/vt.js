const { chromium } = require('playwright');
// volcano test sheet: args seed,T(base),P,kind,r,h,age[,cx,cy]  -> vt_<args>.png
(async () => { const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1100, height: 700 } }); const ce = []; p.on('pageerror', e => ce.push(String(e)));
  await p.setContent('<!doctype html><meta charset="utf-8"><body>' + require('fs').readFileSync(process.env.HF||'biomes.html','utf8') + '<div id="syn"></div></body>'); await p.waitForTimeout(800);
  for (const a of process.argv.slice(2)) { const [seed, T0, P, kind, r, h, age, cx, cy] = a.split(',');
    const res = await p.evaluate(([seed, T0, P, kind, r, h, age, cx, cy]) => { const v = { x: +(cx||520), y: +(cy||280), r: +r, h: +h, k: kind, a: +age }; if (kind === 'ldome') { v.an = 0.6; v.el = 1.7; }
      const opt = { seed: +seed, base: () => 300, Tb: (x, y) => +T0 - 6.5 * (kind === 'strato' ? +h * Math.pow(Math.max(0, 1 - Math.hypot(x - v.x, y - v.y) / v.r), 1.7) : 0) / 1000, Pr: () => +P, sea: () => -1, lith: () => 3, relief: 80, trend: 0, inflow: [], vol: [v] };
      const pr = T.run('tile', opt); document.getElementById('syn').innerHTML = T.svgOf(pr, 'vt'); return pr.tileReport.style + ' | ' + pr.tileReport.blocks.map(b => b[0]).join(', ') + ' ' + JSON.stringify(pr.build); }, [seed, T0, P, kind, r, h, age, cx, cy]);
    await (await p.$('#syn svg')).screenshot({ path: 'vt_' + a.replace(/,/g, '_') + '.png' }); console.log(a, res); }
  console.log(ce); await b.close(); })();
