const { chromium } = require('playwright');
(async () => { const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1300, height: 1000 } }); const ce = []; p.on('pageerror', e => ce.push(String(e))); p.on('console', m => { if (/BAD/.test(m.text())) console.log(m.text()); });
  await p.setContent('<!doctype html><meta charset="utf-8"><body>' + require('fs').readFileSync(process.env.HF||'biomes.html','utf8') + '</body>'); await p.waitForTimeout(500);
  const [k, ...seeds] = process.argv.slice(2); await p.selectOption('#structSel', k); await p.waitForFunction(() => document.querySelector('#braids svg'), null, { timeout: 90000 });
  for (const sd of seeds) { await p.evaluate((s) => { document.getElementById('braids').innerHTML = ''; window.__braids([+s]); }, sd); await p.waitForFunction(() => document.querySelector('#braids svg') || /Could not/.test(document.getElementById('braids').textContent), null, { timeout: 90000 }); await p.waitForTimeout(100);
    console.log(sd, JSON.stringify(await p.evaluate(() => window.__gl)), (await p.evaluate(() => document.querySelector('#braids').textContent)).slice(-200)); await (await p.$('#braids')).screenshot({ path: (process.env.HF?'old_':'')+'svs_' + k + '_' + sd + '.png' }); }
  console.log(ce.slice(0, 3)); await b.close(); })();
