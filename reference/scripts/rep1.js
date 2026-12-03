const { chromium } = require('playwright'); const fs = require('fs');
(async () => { const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1300, height: 1000 } });
  await p.setContent('<!doctype html><meta charset="utf-8"><body>' + fs.readFileSync(process.env.HF || 'biomes.html','utf8') + '</body>'); await p.waitForTimeout(1500);
  await p.evaluate(() => { const o = T.run; T.run = function () { const r = o.apply(this, arguments); window.__last = r; window.__opt = arguments[1]; return r; }; });
  await p.evaluate(c => window.__loadCode(c), process.argv[2]); await p.waitForFunction(() => window.__last, null, { timeout: 90000 });
  console.log(await p.evaluate(() => { const pr = window.__last; return JSON.stringify({ blocks: pr.tileReport.blocks.map(b => b[0] + ' ' + Math.round(b[1]*100) + ': ' + b[2]), lakes: pr.net.lakes.length, T: window.__opt.Tb(500,280), P: window.__opt.Pr(500,280), rel: window.__opt.relief }, null, 1); }));
  await b.close(); })();
