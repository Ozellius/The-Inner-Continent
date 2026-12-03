const { chromium } = require('playwright'); const fs = require('fs'), zlib = require('zlib');
(async () => { const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1300, height: 1000 } });
  await p.setContent('<!doctype html><meta charset="utf-8"><body>' + fs.readFileSync('biomes.html','utf8') + '</body>'); await p.waitForTimeout(1500);
  await p.evaluate(() => { const o = T.run; T.run = function () { const r = o.apply(this, arguments); window.__last = r; return r; }; });
  for (const c of process.argv.slice(2)) { await p.evaluate(c => { window.__last = null; document.getElementById('tile').innerHTML = ''; window.__loadCode(c); }, c);
    await p.waitForFunction(() => window.__last && document.querySelector('#tile svg'), null, { timeout: 90000 }); await p.waitForTimeout(300);
    const r = await p.evaluate(() => { const pr = window.__last, svg = document.querySelector('#tile svg').outerHTML; return { svg, F: Array.from(pr.F), ms: pr.build ? pr.build.ms : 0, nl: pr.layers.length }; });
    const Fb = Buffer.from(new Float32Array(r.F).buffer), I16 = Buffer.from(new Int16Array(r.F.map(v => Math.round(v * 2))).buffer);
    console.log(c.split('_D')[0], 'cells', r.F.length, 'layers', r.nl, 'ms', r.ms, '| svg', (r.svg.length/1024).toFixed(0) + 'KB gz', (zlib.gzipSync(r.svg).length/1024).toFixed(0) + 'KB br', (zlib.brotliCompressSync(r.svg).length/1024).toFixed(0) + 'KB | F32', (Fb.length/1024).toFixed(0) + 'KB, int16 gz', (zlib.gzipSync(I16).length/1024).toFixed(0) + 'KB'); }
  await b.close(); })();
