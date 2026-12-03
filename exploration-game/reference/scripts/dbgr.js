const { chromium } = require('playwright');
(async () => { const b = await chromium.launch(); const p = await b.newPage();
  await p.setContent('<!doctype html><meta charset="utf-8"><body>' + require('fs').readFileSync(process.env.HF||'biomes.html','utf8') + '</body>'); await p.waitForTimeout(800);
  const r = await p.evaluate((TT) => { const opt = { seed: 7, base: (x,y)=>60+0.012*x+0.01*y, Tb: () => TT, Pr: () => 250, sea: ()=>-1, lith: () => 2, relief: 15, trend: 0.4, inflow: [[1040,280,60000]], pfKind: "lobed", vol: [] };
    const pr = T.run('tile', opt); return { style: pr.tileReport.style, lakes: (pr.net.lakes||[]).map(L => JSON.stringify(L).slice(0,80)), courses: pr.tileReport.courses, lines: pr.net.lines.filter(l => /river/.test(l.c)).map(l => l.c + ' w' + Math.round(l.w) + ' sid' + l.sid + ' x' + Math.round(l.line[0][0]) + '->' + Math.round(l.line[l.line.length-1][0])), blocks: pr.tileReport.blocks.map(b=>b[0]).join(',') }; }, +(process.env.TT||-12));
  console.log(JSON.stringify(r, null, 1)); await b.close(); })();
