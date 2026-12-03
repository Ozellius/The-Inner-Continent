const { chromium } = require('playwright'); const fs = require('fs');
(async () => { const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1300, height: 1000 } }); const ce=[]; p.on('pageerror',e=>ce.push(String(e)));
  await p.setContent('<!doctype html><meta charset="utf-8"><body>' + fs.readFileSync(process.env.HF || 'biomes.html','utf8') + '</body>'); await p.waitForTimeout(1500);
  if (process.argv[2] === 'click') { const el = await p.$('#ov'); await el.scrollIntoViewIfNeeded(); const bx = await el.boundingBox(); await p.mouse.click(bx.x + bx.width * +process.argv[3], bx.y + bx.height * +process.argv[4]); }
  else await p.evaluate(c => window.__loadCode(c), process.argv[2]);
  await p.waitForFunction(() => document.querySelector('#tile svg'), null, { timeout: 90000 }); await p.waitForTimeout(500);
  console.log(await p.evaluate(() => document.getElementById('tcode').value), ce.join(' '));
  await (await p.$('#tile svg')).screenshot({ path: process.env.OUT || 'code.png' }); await b.close(); })();
