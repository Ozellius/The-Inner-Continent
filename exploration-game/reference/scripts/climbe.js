const { chromium } = require('playwright'); const fs = require('fs');
(async () => {
  const b = await chromium.launch();
  for (const file of process.argv[2].split(',')) {
    const p = await b.newPage({ viewport: { width: 1300, height: 1000 } }); const ce = []; p.on('pageerror', e => ce.push(String(e)));
    await p.setContent('<!doctype html><meta charset="utf-8"><body>' + fs.readFileSync(file,'utf8') + '</body>'); await p.waitForTimeout(1500);
    await p.evaluate(() => { const o = T.run; T.run = function () { const r = o.apply(this, arguments); window.__last = r; return r; }; });
    const res = [];
    for (let fy = 0.15; fy < 0.9; fy += 0.18) for (let fx = 0.1; fx < 0.95; fx += 0.2) {
      await p.evaluate(() => { window.__last = null; document.getElementById('tile').innerHTML = ''; });
      const el = await p.$('#ov'); await el.scrollIntoViewIfNeeded(); const bx = await el.boundingBox(); await p.mouse.click(bx.x + bx.width * fx, bx.y + bx.height * fy);
      try { await p.waitForFunction(() => document.querySelector('#tile svg') || (document.querySelector('#tile .tilewait') && !/BUILDING/.test(document.querySelector('#tile').textContent)), null, { timeout: 60000 }); } catch (e) { continue; }
      const r = await p.evaluate(() => { const pr = window.__last; if (!pr) return null; const F = pr.F, NX = 261; function h(x, y) { x = Math.max(0, Math.min(1039.9, x)) / 4; y = Math.max(0, Math.min(559.9, y)) / 4; const i = Math.floor(x), j = Math.floor(y), fx = x - i, fy = y - j, a = F[j*NX+i], b2 = F[j*NX+Math.min(260,i+1)], c = F[Math.min(140,j+1)*NX+i], d = F[Math.min(140,j+1)*NX+Math.min(260,i+1)]; return a*(1-fx)*(1-fy)+b2*fx*(1-fy)+c*(1-fx)*fy+d*fx*fy; }
        let worst = 0, n5 = 0, wpt = null; (pr.net.lines || []).forEach(l => { if (!/river|brook/.test(l.c)) return; let lo = 1e9; l.line.forEach(pt => { if (pt[0] < 8 || pt[1] < 8 || pt[0] > 1032 || pt[1] > 552) return; const v = h(pt[0], pt[1]); if (v - lo > worst) { worst = v - lo; wpt = [Math.round(pt[0]), Math.round(pt[1]), l.c]; } if (v - lo > 5) n5++; lo = Math.min(lo, v); }); });
        return { worst: +worst.toFixed(1), n5, wpt, style: pr.tileReport.style }; });
      res.push([fx.toFixed(1), fy.toFixed(2), r && r.worst, r && r.n5, r && r.style, r && JSON.stringify(r.wpt)].join(' '));
    }
    console.log(file); console.log(res.join('\n')); console.log(ce.slice(0, 3)); await p.close(); }
  await b.close(); })();
