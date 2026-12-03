const { chromium } = require('playwright');
(async () => {
  const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1100, height: 700 } });
  const ce=[]; p.on('pageerror',e=>ce.push(String(e)));
  await p.setContent('<!doctype html><meta charset="utf-8"><body>' + require('fs').readFileSync('biomes.html','utf8') + '<div id="syn"></div></body>');
  await p.waitForTimeout(800);
  const which = process.argv[2].split(',');
  for (const w of which) {
    const r = await p.evaluate((w) => {
      const S = {
        braided: { base:'900 + 0.9*Math.abs(y-280) + 0.15*x', T:4, P:900, lith:0, relief:900, inflow:[[1040,280,250]] },
        meander: { base:'40 + 0.01*x + 0.05*Math.abs(y-280)', T:12, P:900, lith:2, relief:50, inflow:[[1040,300,600]] },
        trough: { base:'1300 + 1.6*Math.abs(y-280) + 0.2*x', T:3, P:1200, lith:0, relief:1300, inflow:[[1040,280,120]] },
        dunes: { base:'300 + 0.02*x', T:24, P:70, lith:2, relief:60 },
        badlands: { base:'800 + 0.15*x', T:14, P:380, lith:2, relief:300, inflow:[[1040,200,40]] },
        mesa: { base:'1400 + 0.2*x', T:13, P:330, lith:1, relief:350, inflow:[[1040,330,60]] },
        tower: { base:'60', T:25, P:2400, lith:1, relief:200 },
        lava: { base:'600 + 0.1*x', T:12, P:900, lith:3, relief:200, vol:[{x:700,y:250,r:90,h:180,k:'cone',a:0},{x:450,y:330,r:60,h:120,k:'cone',a:1}] },
        lagoon: { base:'(x-300)*0.04', sea:'(250 - x)/60', T:17, P:600, lith:2, relief:40 },
        cliff: { base:'80 + (x-250)*0.2', sea:'(250 - x - 30*Math.sin(y/60))/60', T:11, P:1000, lith:0, relief:200 },
        thermo: { base:'120 + 0.01*x', T:-7, P:350, lith:2, relief:40 },
        delta: { base:'25 - 0.03*x + 0.02*Math.abs(y-280)', sea:'(x - 780 - 40*Math.sin(y/90))/60', T:16, P:1100, lith:2, relief:30, inflow:[[0,280,600]] },
        estuary: { base:'40 - 0.04*x + 0.04*Math.abs(y-280)', sea:'(x - 760 - 40*Math.sin(y/90))/60', T:11, P:1000, lith:0, relief:60, inflow:[[0,250,400]] },
        steppe: { base:'500 + 0.05*x', T:10, P:380, lith:2, relief:120 },
        ponds: { base:'200 + 0.01*x', T:6, P:900, lith:2, relief:25 },
        patagonia: { base:'700 + 0.04*x', T:7, P:230, lith:3, relief:90, inflow:[[1040,420,60]] },
        kazakh: { base:'400 + 0.03*x', T:4, P:420, lith:2, relief:70, inflow:[[0,120,150]] },
        canyonland: { base:'1600 + 0.08*x', T:12, P:300, lith:1, relief:400 },
        hillriver: { base:'250 + 0.25*Math.abs(y-280) + 45*Math.sin(x/110+1)*Math.cos(y/80) + 0.06*x', T:11, P:800, lith:2, relief:220, inflow:[[1040,280,300]] },
        dunelag: { base:'400 + 0.03*x + 15*Math.sin(x/150)*Math.sin(y/120)', T:12, P:200, lith:2, relief:80 },
        alpine: { base:'1900 + 0.6*Math.abs(y-300) + 0.25*x + 200*Math.sin(x/170)*Math.cos(y/130)', T:4, P:1300, lith:0, relief:1300, inflow:[[1040,300,40]] },
        limehigh: { base:'1500 + 0.5*Math.abs(y-280) + 0.15*x + 150*Math.sin(x/200+1)*Math.cos(y/150)', T:8, P:1200, lith:1, relief:1000 },
        junglehill: { base:'300 + 0.4*Math.abs(y-300) + 160*Math.sin(x/120)*Math.cos(y/90) + 0.1*x', T:26, P:2600, lith:0, relief:600, inflow:[[1040,300,200]] },
        cloud: { base:'1800 + 0.7*Math.abs(y-300) + 0.2*x + 220*Math.sin(x/130)*Math.cos(y/100)', T:16, P:3200, lith:0, relief:1100, inflow:[[1040,300,60]] },
        highcold: { base:'2600 + 0.5*Math.abs(y-300) + 0.2*x + 250*Math.sin(x/150)*Math.cos(y/110)', T:-2, P:1400, lith:1, relief:1100 },
        highgran: { base:'2600 + 0.5*Math.abs(y-300) + 0.2*x + 250*Math.sin(x/150)*Math.cos(y/110)', T:-3, P:1400, lith:0, relief:1200 },
        edgeriver: { base:'900 - 0.35*x - 0.25*y + 60*Math.sin(x/90)*Math.cos(y/70)', T:9, P:1100, lith:1, relief:500, inflow:[[1000,0,120]], exit:[700,560] },
        dLin: { base:'300 + 0.02*x', T:24, P:40, lith:2, relief:60, dt:'linear' },
        dTra: { base:'300 + 0.02*x', T:24, P:40, lith:2, relief:60, dt:'transverse' },
        dDra: { base:'300 + 0.02*x', T:24, P:40, lith:2, relief:60, dt:'draa' },
        dSta: { base:'300 + 0.02*x', T:24, P:40, lith:2, relief:60, dt:'star' },
        dDom: { base:'300 + 0.02*x', T:24, P:40, lith:2, relief:60, dt:'dome' },
        dBar: { base:'300 + 0.02*x', T:24, P:40, lith:0, relief:60, dt:'barchan' },
        saltpan: { base:'400 + 0.0006*((x-520)*(x-520)+ (y-280)*(y-280))', T:20, P:140, lith:2, relief:120 }
      }[w];
      const fb = new Function('x','y','return '+S.base), fs = S.sea ? new Function('x','y','return '+S.sea) : () => -1;
      const opt = { seed: 7, base: fb, Tb: () => S.T, Pr: () => S.P, sea: fs, lith: () => S.lith, relief: S.relief, trend: 0.4, inflow: S.inflow || [], exit: S.exit || null, duneType: S.dt || null, vol: S.vol || [] };
      const t0 = performance.now(); const pr = T.run('tile', opt); const ms = performance.now() - t0;
      document.getElementById('syn').innerHTML = T.svgOf(pr, w);
      return { ms: Math.round(ms), style: pr.tileReport.style, coast: pr.tileReport.coast, blocks: pr.tileReport.blocks.map(b => b[0] + ' ' + Math.round(b[1]*100) + (/lagunas/.test(b[2]) ? ' (' + b[2] + ')' : '')).join(', '), build: pr.build, gv: (function () { var g = {}, v = {}; for (var q = 0; q < pr.ground.length; q++) { var a = T.GRDT[pr.ground[q]].k, b2 = T.VEGT[pr.vegT[q]].k; g[a] = (g[a] || 0) + 1; v[b2] = (v[b2] || 0) + 1; } return { g: g, v: v }; })() };
    }, w);
    
    console.log(w, JSON.stringify(r.gv));
  }
  console.log(ce); await b.close();
})();
