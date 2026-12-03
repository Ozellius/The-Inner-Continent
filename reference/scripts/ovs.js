const { chromium } = require('playwright'); const fs = require('fs');
(async () => { const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1300, height: 1000 } });
  await p.setContent('<!doctype html><meta charset="utf-8"><body>' + fs.readFileSync(process.env.HF || 'biomes.html','utf8') + '</body>'); await p.waitForTimeout(1500);
  for (const c of process.argv.slice(2)) { await p.evaluate(c => window.__loadCode(c), c); await p.waitForTimeout(4000);
    await (await p.$('#ov')).screenshot({ path: (process.env.PFX||'ov_') + c.split('_').filter(t=>/^[WATPR]/.test(t)).join('') + '.png' }); }
  await b.close(); })();
