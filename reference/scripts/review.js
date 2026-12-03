const { chromium } = require('playwright'); const fs = require('fs');
// broad health scan: many worlds x spots; reports NaN heights, uphill rivers, mouth errors, page errors, slow sheets
(async () => { const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1300, height: 1000 } }); let ce = []; p.on('pageerror', e => ce.push(String(e).slice(0, 200)));
  await p.setContent('<!doctype html><meta charset="utf-8"><body>' + fs.readFileSync(process.env.HF || 'biomes.html','utf8') + '</body>'); await p.waitForTimeout(1500);
  await p.evaluate(() => { const o = T.run; T.run = function () { const r = o.apply(this, arguments); window.__last = r; return r; }; });
  const worlds = (process.argv[2] || '').split(' ').filter(Boolean), spots = [[20,25],[45,40],[70,30],[30,70],[60,65],[85,80]]; let bad = 0, n = 0;
  for (const w of worlds) for (const [x, y] of spots) { const code = w + '_D0.85_X' + x + '_Y' + y; ce = [];
    await p.evaluate(c => { document.getElementById('tile').innerHTML = ''; window.__last = null; window.__loadCode(c); }, code);
    try { await p.waitForFunction(() => document.querySelector('#tile svg') && window.__last, null, { timeout: 60000 }); } catch (e) { console.log(code, 'NO SHEET', ce.join('|')); if (ce.length) bad++; continue; }
    const r = await p.evaluate(() => { const pr = window.__last, bd = pr.build || {}; return { st: pr.tileReport ? pr.tileReport.style : '?', nan: bd.nan, up: bd.uphill, me: bd.mouthErr, lb: bd.landBlock, ms: bd.ms, bl: pr.tileReport ? pr.tileReport.blocks.map(b => b[0]).join(',') : '' }; });
    n++; const flag = r.nan || r.up || r.me || ce.length || r.ms > 9000; if (flag) bad++;
    console.log((flag ? 'BAD ' : 'ok  ') + code, JSON.stringify(r), ce.join('|')); }
  console.log('sheets', n, 'bad', bad); await b.close(); })();
