const { chromium } = require('playwright');
(async () => {
  const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 400, height: 1400 } });
  await p.setContent('<!doctype html><meta charset="utf-8"><body>' + require('fs').readFileSync('biomes.html','utf8') + '</body>');
  await p.waitForTimeout(800); console.log(await p.evaluate(()=>document.documentElement.scrollWidth)); await p.screenshot({ path: 'ph.png' }); await b.close();
})();
