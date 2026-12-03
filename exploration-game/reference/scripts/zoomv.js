const { chromium } = require('playwright');
(async () => { const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1300, height: 1000 }, deviceScaleFactor: 3 });
  await p.setContent('<!doctype html><meta charset="utf-8"><body>' + require('fs').readFileSync(process.env.HF||'biomes.html','utf8') + '</body>'); await p.waitForTimeout(500);
  await p.selectOption('#structSel', process.argv[2]); await p.waitForFunction(() => document.querySelector('#braids svg'), null, { timeout: 90000 });
  await p.evaluate((s) => { document.getElementById('braids').innerHTML = ''; window.__braids([+s]); }, process.argv[3]); await p.waitForFunction(() => document.querySelector('#braids svg'), null, { timeout: 90000 });
  const [x0,y0,w,h] = process.argv.slice(4).map(Number);
  await p.evaluate(([x0,y0,w,h]) => { const s = document.querySelector('#braids svg'); s.setAttribute('viewBox', x0+' '+y0+' '+w+' '+h); s.style.width='1000px'; s.style.height=(1000*h/w)+'px'; }, [x0,y0,w,h]);
  await (await p.$('#braids svg')).screenshot({ path: process.env.OUT||'zv.png' }); await b.close(); })();
