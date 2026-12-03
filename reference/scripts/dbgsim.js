const { chromium } = require('playwright'); const fs = require('fs');
(async () => { const b = await chromium.launch(); const p = await b.newPage();
  const src = fs.readFileSync('wt2.js', 'utf8'); const m = src.match(/var hills[\s\S]*?var pr = T.run\('tile', o\);/)[0];
  const pre = src.match(/function hs[\s\S]*?function xv\(y\) \{[^\n]*\n/)[0];
  await p.setContent('<!doctype html><meta charset="utf-8"><body>' + fs.readFileSync('biomes.html', 'utf8') + '</body>'); await p.waitForTimeout(800);
  const r = await p.evaluate('(function(){' + pre + m + fs.readFileSync(process.argv[2], 'utf8') + '})()');
  console.log(r); await b.close(); })();
