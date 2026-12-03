const { chromium } = require('playwright'); const fs = require('fs');
(async () => { const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1300, height: 1000 } });
  await p.setContent('<!doctype html><meta charset="utf-8"><body>' + fs.readFileSync(__dirname + '/biomes_hook.html','utf8') + '</body>'); await p.waitForTimeout(1500);
  for (const code of process.argv.slice(2)) {
    await p.evaluate(() => { window.__lastP = null; });
    await p.evaluate(c => window.__loadCode(c), code);
    await p.waitForFunction(() => document.querySelector('#tile svg') && window.__lastP, null, { timeout: 120000 }); await p.waitForTimeout(800);
    const d = await p.evaluate(() => { const q = window.__lastP, NX = 261, NY = 141, G = 4; const F = Array.from(q.F, v => Math.round(v * 10) / 10); const wat = [];
      for (let j = 0; j < NY; j++) for (let i = 0; i < NX; i++) { const x = i * G, y = j * G; let w = 0; try { w = q.net.waterAt(x, y) ? 1 : 0; } catch (e) {} try { if (typeof q.sea === 'function' && q.sea(x, y)) w = 2; } catch (e) {} wat.push(w); }
      return { F, wat, mpp: q.mpp, NX, NY, G, seaT: typeof q.sea, key: q.key, rep: (q.report||'').toString().slice(0, 300) }; });
    fs.writeFileSync(__dirname + '/' + code + '.json', JSON.stringify(d));
    await (await p.$('#tile svg')).screenshot({ path: __dirname + '/' + code + '.png' });
    console.log(code, d.mpp, d.seaT, Math.min(...d.F), Math.max(...d.F), d.wat.filter(v=>v).length);
  }
  await b.close(); })();
