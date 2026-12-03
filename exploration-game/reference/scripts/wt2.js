const { chromium } = require('playwright'); const fs = require('fs');
// movement test 2: rounded hills + chaotic relief, the tile's own vegetation (density) and ground (mobility). Full vision vs real vision (viewshed, re-planning). -> wt2_<name>.png
(async () => { const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1100, height: 760 }, deviceScaleFactor: 2 }); const ce = []; p.on('pageerror', e => ce.push(String(e)));
  await p.setContent('<!doctype html><meta charset="utf-8"><body style="margin:0;background:#fff">' + fs.readFileSync(process.env.HF || 'biomes.html', 'utf8') + '<div id="wk" style="width:1040px"></div></body>'); await p.waitForTimeout(1000);
  const WP = JSON.parse(process.env.WP || '[[60,480],[980,120]]'); const MODE = process.env.MODE || 'all';
  const out = await p.evaluate(([WP, MODE]) => {
    function hs(i, j, s) { var h = Math.sin(i * 127.1 + j * 311.7 + s * 74.7) * 43758.5453; return h - Math.floor(h); }
    function vn(x, y, s) { var i = Math.floor(x), j = Math.floor(y), fx = x - i, fy = y - j; fx = fx * fx * (3 - 2 * fx); fy = fy * fy * (3 - 2 * fy); var a = hs(i, j, s), b2 = hs(i + 1, j, s), c = hs(i, j + 1, s), d = hs(i + 1, j + 1, s); return a + (b2 - a) * fx + (c - a) * fy + (a - b2 - c + d) * fx * fy; }
    function fb(x, y, s, o) { var t = 0, a = 1, n = 0; for (var k = 0; k < o; k++) { t += a * vn(x, y, s + k * 13); n += a; a *= 0.5; x *= 2.03; y *= 2.03; } return t / n; }
    function sm(a, b2, x) { var t = Math.max(0, Math.min(1, (x - a) / (b2 - a))); return t * t * (3 - 2 * t); }
    function xv(y) { return 600 + 55 * Math.sin(y / 70) + 25 * Math.sin(y / 29 + 1); }
    var hills = [[230, 160, 105, 85], [430, 430, 150, 125], [760, 230, 130, 100], [930, 440, 95, 120], [140, 420, 90, 70], [360, 250, 70, 50]];
    var base = function (x, y) { var h = 470 + 0.04 * (1040 - x);
      hills.forEach(function (H) { h += H[3] * Math.exp(-Math.pow(Math.hypot(x - H[0], y - H[1]) / H[2], 2)); });           // rounded hills
      h += 60 * (fb(x / 85, y / 85, 3, 4) - 0.5) + 22 * (Math.abs(fb(x / 30, y / 30, 9, 3) - 0.5) * 2 - 0.5);             // chaotic relief: knobs, hollows, small ridges at every scale
      h -= 40 * Math.exp(-Math.pow((x - xv(y)) / 70, 2));                                                                  // the river valley
      var ys = 330 + 45 * Math.sin(x / 110) + 18 * fb(x / 40, 0, 21, 2) * 2; h += 55 * sm(ys + 6, ys - 6, y) * sm(650, 720, x) * sm(1040, 960, x) * (0.7 + 0.6 * fb(x / 60, 5, 22, 2)); // a natural scarp: a crooked rock step
      return h; };
    var o = { seed: 47, base: base, Tb: function () { return 9; }, Pr: function (x, y) { return 260 + 1000 * fb(x / 220, y / 220, 31, 3); }, sea: function () { return -1; }, lith: function () { return 0; }, relief: 160, trend: 0, inflow: [[xv(0), 0, 600]], vol: [], chaos: [[300, 330, 34], [690, 400, 40], [520, 150, 26]] };
    var pr = T.run('tile', o); window.__pr = pr;
    var gc = {}, vc = {}; for (var q = 0; q < pr.ground.length; q++) { var g = T.GRDT[pr.ground[q]].k, v = T.VEGT[pr.vegT[q]].k; gc[g] = (gc[g] || 0) + 1; vc[v] = (vc[v] || 0) + 1; }
    window.__info = { gc: gc, vc: vc };
    var A = WP[0], B = WP[WP.length - 1], t0 = Date.now();
    function sum(rs) { var t = { effort: 0, dist: 0, crossings: 0, bigCrossings: 0, forest: 0, modes: {}, hours: 0, stopped: '', g: {}, v: {}, replans: 0 }; rs.forEach(function (r) { t.hours += r.hours; if (r.stopped) t.stopped = r.stopped.why; if (r.stuck) t.stuck = r.stuck; t.effort += r.effort; t.dist += r.dist; t.crossings += r.crossings; t.bigCrossings += r.bigCrossings; t.forest += r.forest; t.replans += r.replans || 0; t.switches = (t.switches || 0) + (r.switches || 0);
      r.steps.forEach(function (st) { var d = Math.hypot(st.b[0] - st.a[0], st.b[1] - st.a[1]) * pr.mpp; t.modes[st.mode] = (t.modes[st.mode] || 0) + d; }); Object.keys(r.byGround || {}).forEach(function (k) { t.g[k] = (t.g[k] || 0) + r.byGround[k]; }); Object.keys(r.byVeg || {}).forEach(function (k) { t.v[k] = (t.v[k] || 0) + r.byVeg[k]; }); }); return t; }
    var R = { A: A, B: B };
    R.rS = T.walkPlan(pr, A, B, { optimize: false }); R.rP = T.walkPlan(pr, A, B, {}); R.chain = []; for (var i = 1; i < WP.length; i++) R.chain.push(T.walkPlan(pr, WP[i - 1], WP[i], {}));
    var tF = Date.now();
    if (MODE !== 'full') { R.vP = T.walkSim(pr, A, B, { range: 3200 }); var K = new Uint8Array(pr.F.length), VS = new Float32Array(pr.F.length); R.vC = []; for (i = 1; i < WP.length; i++) R.vC.push(T.walkSim(pr, WP[i - 1], WP[i], { range: 3200, know: K, vis: VS })); R.vCK = K; R.vCV = VS; R.fP = T.walkSim(pr, A, B, { range: 350 }); }
    R.S = sum([R.rS]); R.P = sum([R.rP]); R.C = sum(R.chain); if (R.vP) { R.VP = sum([R.vP]); R.VC = sum(R.vC); R.FP = sum([R.fP]); }
    window.__res = R; window.__WP = WP;
    function line(t) { return Math.round(t.effort) + ' ' + Math.round(t.dist) + 'm ' + t.hours.toFixed(2) + 'h x' + t.crossings + ' rp' + t.replans + '/' + t.switches + ' ' + (t.stopped || '') + (t.stuck || '') + ' G' + JSON.stringify(t.g, function (k, v) { return typeof v === 'number' ? Math.round(v) : v; }) + ' V' + JSON.stringify(t.v, function (k, v) { return typeof v === 'number' ? Math.round(v) : v; }); }
    return JSON.stringify(window.__info) + '\nfull ' + (tF - t0) + 'ms vis ' + (Date.now() - tF) + 'ms\nS ' + line(R.S) + '\nP ' + line(R.P) + '\nC ' + line(R.C) + (R.VP ? '\nVP ' + line(R.VP) + '\nVC ' + line(R.VC) + '\nFP ' + line(R.FP) : '');
  }, [WP, MODE]);
  console.log(out);
  await p.evaluate(() => {
    var pr = window.__pr, R = window.__res, WP = window.__WP, NX = 261, NY = 141, G = 4;
    function fmt(n, t) { var gs = Object.keys(t.g).filter(function (k) { return k !== 'soil' && t.g[k] > 15; }).map(function (k) { return k + ' ' + Math.round(t.g[k]) + ' m'; }).join(', '), dv = Math.round((t.v['forest+'] || 0) + (t.v['scrub+'] || 0) + (t.v['reeds+'] || 0));
      return n + ': effort <b>' + Math.round(t.effort) + '</b> · ' + Math.round(t.dist) + ' m · ' + t.hours.toFixed(2) + ' h · ' + t.crossings + ' crossing' + (t.crossings === 1 ? '' : 's') + ' · dense vegetation ' + dv + ' m' + (gs ? ' · ' + gs : '') + (t.modes.steep ? ' · steep ' + Math.round(t.modes.steep) + ' m' : '') + (t.modes.climb ? ' · climbing ' + Math.round(t.modes.climb) + ' m' : '') + (t.replans ? ' · ' + t.switches + ' change' + (t.switches === 1 ? '' : 's') + ' of plan' : '') + (t.stopped ? ' · <span style="color:#F05070">STOPPED at ' + t.stopped + ', segment cancelled</span>' : t.stuck ? ' · <span style="color:#E8B04B">went straight where no walkable route (' + t.stuck + ')</span>' : ''); }
    function seg(a, b2) { return '<path d="M' + a[0] + ' ' + a[1] + 'L' + b2[0] + ' ' + b2[1] + '" stroke="#23262B" stroke-width="1" stroke-dasharray="6 4" fill="none" opacity="0.75"/>'; }
    function lens(a, b2) { var ab = Math.hypot(b2[0] - a[0], b2[1] - a[1]), ux = (b2[0] - a[0]) / ab, uy = (b2[1] - a[1]) / ab, l = '', r2 = ''; for (var t = 0; t <= 1.001; t += 0.05) { var hw = 0.1 * ab * Math.sqrt(Math.max(0, 4 * t * (1 - t))), cx = a[0] + (b2[0] - a[0]) * t, cy = a[1] + (b2[1] - a[1]) * t; l += (t ? 'L' : 'M') + (cx - uy * hw).toFixed(1) + ' ' + (cy + ux * hw).toFixed(1); r2 = 'L' + (cx + uy * hw).toFixed(1) + ' ' + (cy - ux * hw).toFixed(1) + r2; } return '<path d="' + l + r2 + 'Z" fill="none" stroke="#23262B" stroke-width="0.7" stroke-dasharray="2 3" opacity="0.5"/>'; }
    function cross(a) { return '<path d="M' + (a[0] - 5) + ' ' + a[1] + 'h10M' + a[0] + ' ' + (a[1] - 5) + 'v10" stroke="#E0662A" stroke-width="2"/>'; }
    function stopX(r) { if (!r.stopped) return ''; var a = r.stopped.at; return '<path d="M' + (a[0] - 6) + ' ' + (a[1] - 6) + 'l12 12m0 -12l-12 12" stroke="#D02030" stroke-width="2.6"/>'; }
    function fogSoft(V) { var cv = document.createElement('canvas'); cv.width = NX; cv.height = NY; var cx = cv.getContext('2d'), im = cx.createImageData(NX, NY); for (var q = 0; q < NX * NY; q++) { var a = Math.max(0, Math.min(1, 1 - V[q] * 1.6)); im.data[q * 4] = 28; im.data[q * 4 + 1] = 30; im.data[q * 4 + 2] = 34; im.data[q * 4 + 3] = Math.round(140 * a); } cx.putImageData(im, 0, 0);
      return '<image href="' + cv.toDataURL() + '" x="-2" y="-2" width="' + (NX * G) + '" height="' + (NY * G) + '" preserveAspectRatio="none" style="image-rendering:auto"/>'; }
    function fog(K) { var d = ''; for (var j = 0; j < NY; j++) { var run = -1; for (var i = 0; i <= NX; i++) { var un = i < NX && !K[j * NX + i]; if (un && run < 0) run = i; if (!un && run >= 0) { d += 'M' + (run * G - 2) + ' ' + (j * G - 2) + 'h' + ((i - run) * G) + 'v' + G + 'h' + (-(i - run) * G) + 'z'; run = -1; } } } return '<path d="' + d + '" fill="#1C1E22" opacity="0.5"/>'; }
    function views(r) { return (r.views || []).map(function (v) { return '<circle cx="' + v[0].toFixed(1) + '" cy="' + v[1].toFixed(1) + '" r="1.6" fill="#F2EDE2" stroke="#23262B" stroke-width="0.5"/>'; }).join(''); }
    function firstPlan(r) { if (!r.plans || !r.plans.length) return ''; var pl = r.plans[0]; return '<path d="M' + pl.map(function (q) { return q[0].toFixed(1) + ' ' + q[1].toFixed(1); }).join('L') + '" stroke="#2F7DF6" stroke-width="1.3" stroke-dasharray="4 3" fill="none" opacity="0.9"/>'; }
    window.__draw = function (which) { var svg = T.svgOf(pr, 'wt2'), ov = '', lines = [];
      if (which === 'map') { } 
      if (which.indexOf('S') >= 0) { ov += seg(R.A, R.B) + T.walkSvg(R.rS, { fade: false, w: 1.6, seed: 3 }) + stopX(R.rS); lines.push(fmt('① straight line', R.S)); }
      if (which.indexOf('P') >= 0) { ov += seg(R.A, R.B) + lens(R.A, R.B) + T.walkSvg(R.rP, { fade: false, w: 2.2, seed: 5 }) + stopX(R.rP); lines.push(fmt('② local pathfinding, one long segment', R.P)); }
      if (which.indexOf('C') >= 0) { for (var i = 1; i < WP.length; i++) ov += seg(WP[i - 1], WP[i]) + '<circle cx="' + WP[i][0] + '" cy="' + WP[i][1] + '" r="3.5" fill="#F2EDE2" stroke="#23262B" stroke-width="1"/>'; R.chain.forEach(function (r, i) { ov += T.walkSvg(r, { fade: false, w: 2.4, seed: 7 + i }) + stopX(r); }); lines.push(fmt('③ player\'s chain of ' + R.chain.length + ' segments', R.C)); }
      if (which === 'VP') { ov += fogSoft(R.vP.vis) + seg(R.A, R.B) + lens(R.A, R.B) + firstPlan(R.vP) + T.walkSvg(R.vP, { fade: false, w: 2.4, seed: 5 }) + views(R.vP) + stopX(R.vP); lines.push(fmt('②v local pathfinding, real vision (clear day, 3.2 km)', R.VP)); lines.push(fmt('&nbsp;&nbsp;&nbsp;same segment, full vision', R.P)); }
      if (which === 'VC') { ov += fogSoft(R.vCV); for (var i2 = 1; i2 < WP.length; i2++) ov += seg(WP[i2 - 1], WP[i2]) + '<circle cx="' + WP[i2][0] + '" cy="' + WP[i2][1] + '" r="3.5" fill="#F2EDE2" stroke="#23262B" stroke-width="1"/>'; R.vC.forEach(function (r, i) { ov += T.walkSvg(r, { fade: false, w: 2.4, seed: 7 + i }) + views(r) + stopX(r); }); lines.push(fmt('③v chain, real vision (clear day, 3.2 km)', R.VC)); lines.push(fmt('&nbsp;&nbsp;&nbsp;same chain, full vision', R.C)); }
      if (which === 'FP') { ov += fogSoft(R.fP.vis) + seg(R.A, R.B) + lens(R.A, R.B) + firstPlan(R.fP) + T.walkSvg(R.fP, { fade: false, w: 2.4, seed: 5 }) + views(R.fP) + stopX(R.fP); lines.push(fmt('②f local pathfinding in fog (350 m)', R.FP)); lines.push(fmt('&nbsp;&nbsp;&nbsp;same segment, clear day', R.VP)); }
      if (which !== 'map') ov += cross(R.A) + '<circle cx="' + R.B[0] + '" cy="' + R.B[1] + '" r="5" fill="none" stroke="#23262B" stroke-width="1.4"/>';
      svg = svg.replace('</svg>', ov + '</svg>');
      var leg = /V|F/.test(which) ? '<br>dark: never seen at the end of the walk (soft: seen dimly through the trees) · dots: where the walker looked again · blue dashes: the first plan, made from the start with what was visible there' : '';
      document.getElementById('wk').innerHTML = svg + (which === 'map' ? '' : '<div style="font:12px IBM Plex Mono,monospace;padding:6px 8px;background:#1E2126;color:#F2EDE2;line-height:1.5">' + lines.join('<br>') + '<br><span style="color:#E0662A">■ walk</span> <span style="color:#6F9BF0">■ steep slope</span> <span style="color:#B07AE8">■ couloir</span> <span style="color:#F05070">■ climbing</span> · effort = metres of easy walking equivalent' + leg + '</div>'); };
  });
  for (const w of (process.env.SHOTS || 'map,S,P,C,SPC' + (MODE !== 'full' ? ',VP,VC,FP' : '')).split(',')) { await p.evaluate(w => window.__draw(w), w); await p.waitForTimeout(150); await (await p.$('#wk')).screenshot({ path: 'wt2_' + w + '.png' }); }
  // debug: the gorge mask (no bank under a cliff, gorge water)
  await p.evaluate(() => { var pr = window.__pr, o = {}; T.walkPlan(pr, [100, 100], [110, 100], o); var s = ''; for (var q = 0; q < o._gorge.length; q++) if (o._gorge[q]) s += '<rect x="' + ((q % 261) * 4 - 2) + '" y="' + (((q / 261) | 0) * 4 - 2) + '" width="4" height="4" fill="' + (o._gorge[q] === 2 ? '#7A3FC0' : '#D02030') + '" opacity="0.8"/>'; document.getElementById('wk').innerHTML = T.svgOf(pr, 'g').replace('</svg>', s + '</svg>'); });
  await (await p.$('#wk')).screenshot({ path: 'wt2_gorge.png' });
  // debug: ground and vegetation fields
  await p.evaluate(() => { var pr = window.__pr, NX = 261, G = 4, s = ''; var gcol = { soil: null, rock: '#8a8178', scree: '#b0a090', boulders: '#5a4a3a', gravel: '#c0a070', marsh: '#5f93b8', sand: '#e8c070', water: '#4f8fc0' };
    for (var q = 0; q < pr.ground.length; q++) { var x = (q % NX) * G, y = ((q / NX) | 0) * G, vt = pr.vegT[q], vd = pr.veg[q], gk = T.GRDT[pr.ground[q]].k;
      var col = gcol[gk] || (vt === 5 ? 'rgb(' + Math.round(200 - 150 * vd) + ',' + Math.round(225 - 100 * vd) + ',' + Math.round(170 - 130 * vd) + ')' : vt === 4 ? '#c8b060' : vt === 1 ? '#e6efcf' : vt === 2 ? '#efe6c0' : '#f2eee3');
      s += '<rect x="' + (x - 2) + '" y="' + (y - 2) + '" width="4.2" height="4.2" fill="' + col + '"/>'; }
    document.getElementById('wk').innerHTML = '<svg viewBox="0 0 1040 560">' + s + '</svg>'; });
  await (await p.$('#wk')).screenshot({ path: 'wt2_fields.png' });
  console.log(ce); await b.close(); })();
