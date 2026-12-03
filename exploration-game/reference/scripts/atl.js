const { chromium } = require('playwright'); const fs = require('fs');
// Atlas check: a world sheet and the structure viewer with contour numbers -> atl_world.png, atl_viewer.png
(async () => { const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1200, height: 1000 }, deviceScaleFactor: 2 }); const ce = []; p.on('pageerror', e => ce.push(String(e)));
  await p.goto('file://' + process.cwd() + '/biomes.html'); await p.waitForTimeout(2500);
  await p.evaluate(() => window.__loadCode && window.__loadCode('S300_R3_B0_T10_P900_C1_W2_Acollision_D0.85_X50_Y50')); await p.waitForTimeout(6000);
  const h = await p.evaluateHandle(() => { var t = document.querySelector('text[font-size="6.6"][transform*="rotate"]'); return t ? t.closest('svg') : null; }); if (h && h.asElement()) { await h.asElement().scrollIntoViewIfNeeded(); await h.asElement().screenshot({ path: 'atl_world.png' }); }
  const n = await p.evaluate(() => document.querySelectorAll('text[font-size="6.6"][transform*="rotate"]').length); console.log('numbers on page', n, ce);
  await b.close(); })();
