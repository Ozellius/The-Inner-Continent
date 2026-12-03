const { chromium } = require('playwright'); const fs = require('fs');
// hybrid scale: the 20 m world zoomed x2 with 10 m-scale elements. env SH, SEED, X0, Y0 (window corner, 20 m sheet px), WP (walk, 20 m sheet px). -> hyb_*.png
(async () => { const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1100, height: 760 }, deviceScaleFactor: 2 }); const ce = []; p.on('pageerror', e => ce.push(String(e)));
  await p.setContent('<!doctype html><meta charset="utf-8"><body style="margin:0;background:#fff">' + fs.readFileSync(process.env.HF || 'biomes.html', 'utf8') + '<div id="wk" style="width:1040px"></div></body>'); await p.waitForTimeout(800);
  const syn = fs.readFileSync('syn.js', 'utf8'); const SH = process.env.SH || 'limehigh'; const def = syn.match(new RegExp(SH + ": \\{[^}]*\\}"))[0];
  const X0 = +(process.env.X0 || 260), Y0 = +(process.env.Y0 || 140);
  const out = await p.evaluate(([def, SH, seed, X0, Y0, WP]) => {
    const S = eval('({' + def + '})')[SH]; const fb = new Function('x', 'y', 'return ' + S.base), fs2 = S.sea ? new Function('x', 'y', 'return ' + S.sea) : () => -1;
    const o20 = { seed: seed, base: fb, Tb: () => S.T, Pr: () => S.P, sea: fs2, lith: () => S.lith, relief: S.relief, trend: 0.4, inflow: S.inflow || [], vol: S.vol || [] };
    const t0 = performance.now(), p20 = T.run('tile', o20), t1 = performance.now(), V = { x0: X0, y0: Y0, k: 2 }, pv = T.run('tile', Object.assign({}, o20, { view: V })), t2 = performance.now(); V.sym = pv;
    const r = T.walkSim(p20, WP[0], WP[1], { range: 3200 }), found = T.walkClimbFind(p20, r.cells), N = p20.F.length;
    const full = { know: new Uint8Array(N).fill(1), cl: new Float32Array(N).fill(3), clNow: new Float32Array(N).fill(3), visNow: new Float32Array(N).fill(1), lv: new Uint8Array(N).fill(3), now: new Uint8Array(N).fill(3) };
    const e = r.path[r.path.length - 1], ev = T.ptView(e, V), dot = (q) => '<circle cx="' + q[0].toFixed(1) + '" cy="' + q[1].toFixed(1) + '" r="4" fill="#E8632B" stroke="#F7F2E6" stroke-width="1.4"/>';
    const cap = (t) => '<div style="font:12px IBM Plex Mono,monospace;padding:6px 8px;background:#1E2126;color:#F2EDE2;line-height:1.5">' + t + '</div>';
    window.__shots = {
      zoom: T.svgOf(p20, 'z').replace('viewBox="0 0 1040 560"', 'viewBox="' + X0 + ' ' + Y0 + ' 520 280"') + cap('before · the 20 m sheet simply zoomed ×2: everything doubles, symbols and lines included'),
      hyb: T.walkMapSvg(p20, full, { id: 'h0', view: V }) + cap('hybrid · the same 20 m terrain zoomed ×2, with 10 m-scale elements: areas, contours, cliffs and water scaled, lines kept thin; trees, shrubs, stones and dots resampled 2× denser at their usual size'),
      know: T.walkMapSvg(p20, r, { id: 'h1', over: T.walkSvg(r, { w: 2.4, seed: 4 }) + T.walkClimbSvg(p20, { found: found, skill: 45 }) + dot(e) }) + cap('zoomed out by the player: the 20 m view of the same moment · everything ever seen stays, at the best detail reached · in view now: a little more vivid'),
      knowz: T.walkMapSvg(p20, r, { id: 'h2', view: V, over: T.walkSvg(T.routeToView(r, V), { w: 2.4, seed: 4 }) + T.walkClimbSvg(T.climbsToView(p20, V), { found: found, skill: 45 }) + dot(ev) }) + cap('the standard view (10 m-scale elements on the 20 m world, 10 m contours, index every 50 m with altitude numbers where well or roughly seen) · in view now: a little more vivid')
    };
    return JSON.stringify({ ms20: Math.round(t1 - t0), msView: Math.round(t2 - t1), walk: [Math.round(r.dist), r.stuck || '', r.stopped ? r.stopped.why : ''], end: e.map(Math.round), symLayers: p20.layers.filter((l, i) => l.d && pv.layers[i] && pv.layers[i].d !== l.d).map(l => l.k).join(' ') });
  }, [def, SH, +(process.env.SEED || 7), X0, Y0, JSON.parse(process.env.WP || '[[300,380],[740,170]]')]);
  console.log(out);
  for (const k of ['zoom', 'hyb', 'know', 'knowz']) { await p.evaluate(k => { document.getElementById('wk').innerHTML = window.__shots[k]; }, k); await p.waitForTimeout(250); await (await p.$('#wk')).screenshot({ path: 'hyb_' + k + '.png' }); }
  console.log(ce); await b.close(); })();
