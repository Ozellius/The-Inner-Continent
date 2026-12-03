const { chromium } = require('playwright'); const fs = require('fs');
(async () => { const b = await chromium.launch(); for (const file of process.argv[2].split(',')) { const p = await b.newPage({ viewport: { width: 1300, height: 1000 } });
  await p.setContent('<!doctype html><meta charset="utf-8"><body>' + fs.readFileSync(file,'utf8') + '</body>'); await p.waitForTimeout(1500);
  await p.evaluate(() => { const o = T.run; T.run = function (a, opt) { const r = o.apply(this, arguments); window.__last = r; window.__opt = opt; return r; }; });
  const res = [];
  for (const [fx, fy] of JSON.parse(process.argv[3])) { await p.evaluate(() => { document.getElementById('tile').innerHTML = ''; });
    const el = await p.$('#ov'); await el.scrollIntoViewIfNeeded(); const bx = await el.boundingBox(); await p.mouse.click(bx.x + bx.width * fx, bx.y + bx.height * fy);
    try { await p.waitForFunction(() => document.querySelector('#tile svg'), null, { timeout: 60000 }); } catch (e) { res.push('x'); continue; }
    res.push(await p.evaluate(() => { const pr = window.__last, opt = window.__opt; const fl = (pr.net.fallLabels || []).map(l => (l.t || l.text || '').replace(/\s/g, '')).filter(Boolean);
      // dry course: share of each traced course farther than 15 px from any drawn river line
      const lines = pr.net.lines.map(l => l.line); let far = 0, tot = 0; (pr.tileReport.courses || []).forEach(c => c.forEach(pt => { tot++; let d = 1e9; lines.forEach(L => L.forEach(q => { const v = Math.hypot(q[0] - pt[0], q[1] - pt[1]); if (v < d) d = v; })); if (d > 15) far++; }));
      return pr.tileReport.style + ' in' + opt.inflow.length + ' dry' + far + '/' + tot + ' falls[' + fl.join(',') + ']'; })); }
  console.log(file + '\n  ' + res.join('\n  ')); await p.close(); } await b.close(); })();
