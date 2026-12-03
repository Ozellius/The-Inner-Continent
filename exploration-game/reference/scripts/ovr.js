const { chromium } = require('playwright'); const fs = require('fs');
(async () => { const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1300, height: 1000 } });
  p.on('console', m => { if (m.text().startsWith('WDBG')) console.log(m.text()); });
  await p.addInitScript(() => { window.__dbgW = 1; });
  await p.setContent('<!doctype html><meta charset="utf-8"><body>' + fs.readFileSync(process.env.HF || 'biomes.html','utf8') + '</body>'); await p.waitForTimeout(1500);
  for (const c of process.argv.slice(2)) { await p.evaluate(c => { window.__dbgW = 1; window.__loadCode(c); }, c); await p.waitForTimeout(4000);
    const rb = await p.$('#ovmode button[data-v="relief"]'); if (rb) { await rb.click(); await p.waitForTimeout(800); }
    await (await p.$('#ov')).screenshot({ path: (process.env.PFX||'ovr_') + c.split('_').filter(t=>/^[WATPR]/.test(t)).join('') + '.png' }); }
  await b.close(); })();
