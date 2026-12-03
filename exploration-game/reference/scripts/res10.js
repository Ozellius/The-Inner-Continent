const { chromium } = require('playwright'); const fs = require('fs');
// 20 m vs 10 m cells at the same display size. env SH (syn sheet), SEED, X0,Y0 (window corner in 20 m sheet px), WP (walk in 10 m sheet px). -> res_*.png
(async () => { const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1100, height: 760 }, deviceScaleFactor: 2 }); const ce = []; p.on('pageerror', e => ce.push(String(e)));
  await p.setContent('<!doctype html><meta charset="utf-8"><body style="margin:0;background:#fff">' + fs.readFileSync('biomes.html', 'utf8') + '<div id="wk" style="width:1040px"></div></body>'); await p.waitForTimeout(800);
  const syn = fs.readFileSync('syn.js', 'utf8'); const SH = process.env.SH || 'limehigh'; const def = syn.match(new RegExp(SH + ": \\{[^}]*\\}"))[0];
  const out = await p.evaluate(([def, SH, seed, X0, Y0, WP]) => {
    const S = eval('({' + def + '})')[SH]; const fb = new Function('x', 'y', 'return ' + S.base), fs2 = S.sea ? new Function('x', 'y', 'return ' + S.sea) : () => -1;
    const o20 = { seed: seed, base: fb, Tb: () => S.T, Pr: () => S.P, sea: fs2, lith: () => S.lith, relief: S.relief, trend: 0.4, inflow: S.inflow || [], vol: S.vol || [] };
    const t0 = performance.now(); const p20 = T.run('tile', o20), t1 = performance.now();
    // the same ground at 10 m cells: the world relief magnified 2x over the window, 2.5 m per pixel
    const inflow10 = (S.inflow || []).map(f => [(f[0] - X0) * 2, (f[1] - Y0) * 2, f[2]]).filter(f => f[0] >= -40 && f[0] <= 1080 && f[1] >= -40 && f[1] <= 600);
    const o10 = Object.assign({}, o20, { mpp: 2.5, base: (x, y) => fb(X0 + x / 2, Y0 + y / 2), sea: (x, y) => fs2(X0 + x / 2, Y0 + y / 2), inflow: inflow10, relief: S.relief });
    const p10 = T.run('tile', o10), t2 = performance.now();
    window.__p = { p20, p10 };
    const A10 = WP[0], B10 = WP[1], A20 = [X0 + A10[0] / 2, Y0 + A10[1] / 2], B20 = [X0 + B10[0] / 2, Y0 + B10[1] / 2];
    const r20 = T.walkSim(p20, A20, B20, { range: 3200 }), r10 = T.walkSim(p10, A10, B10, { range: 3200 });
    window.__r = { r20, r10, A20, B20, A10, B10 };
    const cnt = (pr) => pr.climbs.length; 
    return JSON.stringify({ ms20: Math.round(t1 - t0), ms10: Math.round(t2 - t1), climbs: [cnt(p20), cnt(p10)], walk20: [Math.round(r20.dist), Math.round(r20.effort), r20.hours.toFixed(2), r20.stuck || '', r20.stopped ? r20.stopped.why : ''], walk10: [Math.round(r10.dist), Math.round(r10.effort), r10.hours.toFixed(2), r10.stuck || '', r10.stopped ? r10.stopped.why : ''], reports10: p10.report ? p10.report.map(x => x[0]).join(', ') : '' });
  }, [def, SH, +(process.env.SEED || 7), +(process.env.X0 || 260), +(process.env.Y0 || 140), JSON.parse(process.env.WP || '[[80,480],[960,60]]')]);
  console.log(out);
  const shots = {
    full20: `(() => { var P = window.__p, X0 = ${+(process.env.X0 || 260)}, Y0 = ${+(process.env.Y0 || 140)}; return T.svgOf(P.p20, 'a').replace('</svg>', '<rect x="' + X0 + '" y="' + Y0 + '" width="520" height="280" fill="none" stroke="#E8632B" stroke-width="2.5" stroke-dasharray="8 4"/></svg>'); })()`,
    zoom20: `(() => { var P = window.__p, X0 = ${+(process.env.X0 || 260)}, Y0 = ${+(process.env.Y0 || 140)}; return T.svgOf(P.p20, 'a').replace('viewBox="0 0 1040 560"', 'viewBox="' + X0 + ' ' + Y0 + ' 520 280"'); })()`,
    gen10: `T.svgOf(window.__p.p10, 'b')`,
    know20: `(() => { var P = window.__p, R = window.__r, X0 = ${+(process.env.X0 || 260)}, Y0 = ${+(process.env.Y0 || 140)}; var e = R.r20.path[R.r20.path.length - 1]; return T.walkMapSvg(P.p20, R.r20, { id: 'k20', over: T.walkSvg(R.r20, { w: 2.4, seed: 4 }) + T.walkClimbSvg(P.p20, { found: T.walkClimbFind(P.p20, R.r20.cells), skill: 45 }) + '<circle cx="' + e[0] + '" cy="' + e[1] + '" r="4" fill="#E8632B" stroke="#F7F2E6" stroke-width="1.4"/>' }).replace('viewBox="0 0 1040 560"', 'viewBox="' + X0 + ' ' + Y0 + ' 520 280"'); })()`,
    know10: `(() => { var P = window.__p, R = window.__r; var e = R.r10.path[R.r10.path.length - 1]; return T.walkMapSvg(P.p10, R.r10, { id: 'k10', over: T.walkSvg(R.r10, { w: 2.4, seed: 4 }) + T.walkClimbSvg(P.p10, { found: T.walkClimbFind(P.p10, R.r10.cells), skill: 45 }) + '<circle cx="' + e[0] + '" cy="' + e[1] + '" r="4" fill="#E8632B" stroke="#F7F2E6" stroke-width="1.4"/>' }); })()`
  };
  const cap = { full20: '20 m cells · the whole 5.2 × 2.8 km sheet · orange box: the window shown next', zoom20: '20 m cells · the window (2.6 × 1.4 km) simply zoomed ×2: same data, symbols enlarged', gen10: '10 m cells · the same window generated at 10 m (2.5 m per pixel): same display scale as a normal sheet, everything twice as large on screen', know20: '20 m cells · the player\'s map, same walk, window zoomed ×2', know10: '10 m cells · the player\'s map, same walk (sight 3.2 km, the window is 2.6 km wide)' };
  for (const k of Object.keys(shots)) { await p.evaluate(([f, c]) => { document.getElementById('wk').innerHTML = eval(f) + '<div style="font:12px IBM Plex Mono,monospace;padding:6px 8px;background:#1E2126;color:#F2EDE2">' + c + '</div>'; }, [shots[k], cap[k]]); await p.waitForTimeout(200); await (await p.$('#wk')).screenshot({ path: 'res_' + k + '.png' }); }
  console.log(ce); await b.close(); })();
