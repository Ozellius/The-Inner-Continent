const { chromium } = require('playwright'); const fs = require('fs');
(async () => { const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1100, height: 700 }, deviceScaleFactor: 2 }); const ce=[]; p.on('pageerror', e => ce.push(String(e)));
  const src = fs.readFileSync('wt2.js', 'utf8'); const m = src.match(/var hills[\s\S]*?var pr = T.run\('tile', o\);/)[0]; const pre = src.match(/function hs[\s\S]*?function xv\(y\) \{[^\n]*\n/)[0];
  await p.setContent('<!doctype html><meta charset="utf-8"><body style="margin:0">' + fs.readFileSync('biomes.html', 'utf8') + '<div id="wk" style="width:1040px"></div></body>'); await p.waitForTimeout(800);
  for (const sd of (process.argv[2] || '47').split(',')) {
    await p.evaluate('(function(){' + pre + m.replace("chaos: [[300, 330, 34], [690, 400, 40], [520, 150, 26]]", sd === '47' ? "chaos: [[300, 330, 34], [690, 400, 40], [520, 150, 26]]" : "chaos: undefined").replace("seed: 47", "seed: " + sd) + "document.getElementById('wk').innerHTML = T.svgOf(pr,'c');})()");
    await (await p.$('#wk')).screenshot({ path: 'chaos_' + sd + '.png' }); }
  console.log(ce); await b.close(); })();
