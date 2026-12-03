const { chromium } = require('playwright'); const fs = require('fs');
// movement screenshots: wk_<name>.png
(async () => { const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1100, height: 700 }, deviceScaleFactor: 2 }); const ce = []; p.on('pageerror', e => ce.push(String(e)));
  await p.setContent('<!doctype html><meta charset="utf-8"><body style="margin:0;background:#fff">' + fs.readFileSync(process.env.HF || 'biomes.html', 'utf8') + '<div id="wk" style="width:1040px"></div></body>'); await p.waitForTimeout(1000);
  await p.evaluate(() => {
    window.__wkDraw = function (pr, items, title, paths, paths2) { var svg = T.svgOf(pr, 'walk'), ov = '';
      items.forEach(function (it) { var A = it.A, B = it.B, L = Math.hypot(B[0] - A[0], B[1] - A[1]), ang = Math.atan2(B[1] - A[1], B[0] - A[0]), ux = Math.cos(ang), uy = Math.sin(ang), vx = -uy, vy = ux;
        if (it.corr !== false) { var pts = [], q; for (q = 0; q <= 40; q++) { var t = q / 40, h = it.half ? it.half / pr.mpp : Math.max(6.4, T.WALK.corr / 2 * L * Math.sqrt(4 * t * (1 - t))); pts.push([A[0] + ux * L * t + vx * h, A[1] + uy * L * t + vy * h]); } for (q = 40; q >= 0; q--) { var t2 = q / 40, h2 = it.half ? it.half / pr.mpp : Math.max(6.4, T.WALK.corr / 2 * L * Math.sqrt(4 * t2 * (1 - t2))); pts.push([A[0] + ux * L * t2 - vx * h2, A[1] + uy * L * t2 - vy * h2]); }
          ov += '<path d="M' + pts.map(function (pp) { return pp[0].toFixed(1) + ' ' + pp[1].toFixed(1); }).join('L') + 'Z" fill="#2F6FE0" opacity="0.07" stroke="#2F6FE0" stroke-opacity="0.35" stroke-width="0.6" stroke-dasharray="3 3"/>'; }
        if (it.r && it.r.stopped) ov += '<g stroke="#C0203A" stroke-width="2.4"><path d="M' + (it.r.stopped.at[0] - 6) + ' ' + (it.r.stopped.at[1] - 6) + 'l12 12M' + (it.r.stopped.at[0] + 6) + ' ' + (it.r.stopped.at[1] - 6) + 'l-12 12"/></g>';
        ov += '<path d="M' + A[0] + ' ' + A[1] + 'L' + B[0] + ' ' + B[1] + '" stroke="#23262B" stroke-width="1" stroke-dasharray="6 4" fill="none" opacity="0.7"/><circle cx="' + B[0] + '" cy="' + B[1] + '" r="4" fill="none" stroke="#23262B" stroke-width="1.2"/>';
        if (it.r) ov += T.walkSvg(it.r, { fade: it.fade, w: it.w }); ov += '<path d="M' + (A[0] - 5) + ' ' + A[1] + 'h10M' + A[0] + ' ' + (A[1] - 5) + 'v10" stroke="#E0662A" stroke-width="2"/>'; });
      if (paths2) ov += '<path d="' + paths2 + '" stroke="#5A3A1E" stroke-width="1.4" stroke-dasharray="2 3" fill="none" opacity="0.5" transform="translate(0 14)"/>';
      if (paths) ov += '<path d="' + paths + '" stroke="#F7F4EC" stroke-width="3.4" fill="none" opacity="0.9"/><path d="' + paths + '" stroke="#5A3A1E" stroke-width="1.8" stroke-dasharray="4 2.5" fill="none"/>';
      svg = svg.replace('</svg>', ov + '</svg>');
      var leg = '<div style="font:12px IBM Plex Mono,monospace;padding:6px 8px;background:#1E2126;color:#F2EDE2">' + title + '<br>' + items.filter(function (it) { return it.r; }).map(function (it) { var m = {}; it.r.steps.forEach(function (s) { m[s.mode] = (m[s.mode] || 0) + Math.hypot(s.b[0] - s.a[0], s.b[1] - s.a[1]) * pr.mpp; }); return (it.label || '') + ' effort ' + Math.round(it.r.effort) + ' · ' + Math.round(it.r.dist) + ' m walked (' + Object.keys(m).map(function (k) { return k + ' ' + Math.round(m[k]) + ' m'; }).join(', ') + ')' + ' · ' + it.r.hours.toFixed(2) + ' h' + (it.r.stuck ? ' · stuck (' + it.r.stuck + ')' : '') + (it.r.cancelled ? ' · STOPPED at ' + it.r.stopped.why + ', segment cancelled' : ''); }).join('<br>') +
        '<br><span style="color:#E0662A">■ walk</span> <span style="color:#6F9BF0">■ steep slope</span> <span style="color:#B07AE8">■ couloir (narrow passage between rock)</span> <span style="color:#F05070">■ climbing (cliff, vertical rock)</span> · dashed black: Movement Segment · blue band: corridor · brown dashes: path</div>';
      document.getElementById('wk').innerHTML = svg + leg; }; });
  async function shot(name) { await p.waitForTimeout(200); await (await p.$('#wk')).screenshot({ path: 'wk_' + name + '.png' }); console.log('shot', name); }
  const res = await p.evaluate(() => {
    var out = {};
    // 1 · uniform steep slope (about 24°): switchbacks inside the corridor, a narrower corridor, and optimisation off
    var o1 = { seed: 11, base: function (x, y) { return 300 + 2.25 * (560 - y); }, Tb: function () { return 9; }, Pr: function () { return 900; }, sea: function () { return -1; }, lith: function () { return 2; }, relief: 15, trend: 0, inflow: [], vol: [] };
    var p1 = T.run('tile', o1); window.__p1 = p1;
    out.p1 = 1; return out; });
  // scenario 1
  await p.evaluate(() => { var pr = window.__p1, A = [250, 520], B = [250, 60], A2 = [560, 520], B2 = [560, 60], A3 = [860, 520], B3 = [860, 60];
    var r1 = T.walkPlan(pr, A, B, {}), r2 = T.walkPlan(pr, A2, B2, { half: 60 }), r3 = T.walkPlan(pr, A3, B3, { optimize: false });
    __wkDraw(pr, [{ A: A, B: B, r: r1, label: 'left · corridor 20% of the length (lens):' }, { A: A2, B: B2, r: r2, half: 60, label: 'middle · narrow band ±60 m (comparison):' }, { A: A3, B: B3, r: r3, corr: false, label: 'right · optimisation off:' }], 'Uniform slope ~24°, 460 m climb. Least-curvature route that never steps above ~15°: long diagonals to the corridor edge, then a turn; the lens corridor is widest mid-way.'); });
  await shot('1_switchbacks');
  // 2 · same slope, diagonal segment, and a segment going down (slopes are absolute)
  await p.evaluate(() => { var pr = window.__p1, A = [120, 500], B = [700, 80], A2 = [980, 80], B2 = [760, 520];
    var r1 = T.walkPlan(pr, A, B, {}), r2 = T.walkPlan(pr, A2, B2, {});
    __wkDraw(pr, [{ A: A, B: B, r: r1, label: 'up, diagonal segment:' }, { A: A2, B: B2, r: r2, label: 'down:' }], 'Same slope: a diagonal segment needs fewer turns; going down zigzags too (slope effort is absolute).'); });
  await shot('2_diagonal_and_down');
  // 3 · a hilly sheet with valleys and spurs: a worn path, then a segment that starts on it and leaves it
  await p.evaluate(() => { var o3 = { seed: 5, base: function (x, y) { return 600 + 0.18 * x + 70 * Math.sin(x / 120) * Math.cos(y / 140) + 45 * Math.sin((x + 2 * y) / 170) + 0.25 * Math.abs(y - 300 - 60 * Math.sin(x / 200)); }, Tb: function () { return 10; }, Pr: function () { return 900; }, sea: function () { return -1; }, lith: function () { return 2; }, relief: 120, trend: 0, inflow: [], vol: [] };
    var pr = T.run('tile', o3); window.__p3 = pr; var TR = T.walkNewTraffic();
    var P0 = [60, 300], P1 = [990, 330]; var rp; for (var k = 0; k < 12; k++) { rp = T.walkPlan(pr, P0, P1, { traffic: TR, day: k }); T.walkTraffic(TR, rp, pr, { day: k }); }
    var mid = rp.path[Math.floor(rp.path.length * 0.25)], A = [mid[0], mid[1]], B = [Math.min(1000, mid[0] + 560), 520];
    var r1 = T.walkPlan(pr, A, B, { traffic: TR, day: 12 }), r0 = T.walkPlan(pr, A, B, {});
    __wkDraw(pr, [{ A: A, B: B, r: r1, label: 'with the path:' }], 'A path worn by 12 trips on 12 days along the valley (brown dashes, level 2 track). The walker uses it while it heads within 45° of the segment, then leaves it. Same segment with no path: effort ' + Math.round(r0.effort) + '.', T.walkPaths(TR, 12)); });
  await shot('3_path_following');
  // 3b · a ridge crossed through a narrow notch: the corridor holds the notch only; straight up the gully at higher effort (couloir), and a climb where there is no notch
  await p.evaluate(() => { var o4 = { seed: 9, base: function (x, y) { var ridge = 420 * Math.exp(-Math.pow((y - 280) / 90, 2)), notch = 330 * Math.exp(-Math.pow((x - 330) / 26, 2)) * Math.exp(-Math.pow((y - 280) / 120, 2)); return 500 + ridge - notch + 10 * Math.sin(x / 60); }, Tb: function () { return 6; }, Pr: function () { return 900; }, sea: function () { return -1; }, lith: function () { return 0; }, relief: 300, trend: 0, inflow: [], vol: [] };
    var pr = T.run('tile', o4); window.__p4 = pr; var A = [330, 520], B = [330, 40], A2 = [760, 520], B2 = [760, 40];
    var r1 = T.walkPlan(pr, A, B, {}), r2 = T.walkPlan(pr, A2, B2, {});
    __wkDraw(pr, [{ A: A, B: B, r: r1, label: 'left · through the notch:' }, { A: A2, B: B2, r: r2, label: 'right · ridge with no notch:' }], 'A ridge with a narrow notch (left) and without (right), lens corridor. Left: a walkable line exists through the notch. Right: no walkable line in the corridor, so the walker goes straight and stops at the first cliff: the segment is cancelled (red cross).'); });
  await shot('3b_notch_couloir');
  // 4 · optimised vs straight across the mountain sheet
  await p.evaluate(() => { var pr = window.__p3, A = [80, 120], B = [960, 470];
    var r1 = T.walkPlan(pr, A, B, {}), r2 = T.walkPlan(pr, A, B, { optimize: false });
    __wkDraw(pr, [{ A: A, B: B, r: r1, label: 'optimised (lens corridor):' }, { A: A, B: B, r: r2, corr: false, label: 'optimisation off:', w: 1.6 }], 'Across the sheet: optimised route vs straight line.'); });
  await shot('4_optimised_vs_straight');
  // 6 · a hill in the way: the walker goes round it instead of over its shoulder
  await p.evaluate(() => { var o6 = { seed: 21, base: function (x, y) { var d = Math.hypot(x - 520, (y - 280) * 1.2); return 400 + 260 * Math.exp(-Math.pow(d / 170, 2)) + 0.03 * x; }, Tb: function () { return 10; }, Pr: function () { return 800; }, sea: function () { return -1; }, lith: function () { return 2; }, relief: 120, trend: 0, inflow: [], vol: [] };
    var pr = T.run('tile', o6), A = [120, 330], B = [920, 250], A2 = [120, 470], B2 = [920, 420];
    var r1 = T.walkPlan(pr, A, B, {}), r2 = T.walkPlan(pr, A, B, { optimize: false }), r3 = T.walkPlan(pr, A2, B2, {});
    __wkDraw(pr, [{ A: A, B: B, r: r1, label: 'segment over the summit:' }, { A: A, B: B, r: r2, corr: false, w: 1.4, label: 'same, optimisation off:' }, { A: A2, B: B2, r: r3, corr: false, label: 'segment past the foot:' }], 'A 260 m hill in the way. Climbing and descending cost effort on their own, so the walker goes round the hill on the side the segment allows instead of over it.'); });
  await shot('6_around_hill');
  // 5 · traffic: two segments 20 m apart walked alternately merge into one path; a third 120 m away stays separate
  await p.evaluate(() => { var pr = window.__p3, TR = T.walkNewTraffic(), A = [150, 300], B = [900, 330], d1 = 8, d2 = 24, list = [];
    for (var k = 0; k < 12; k++) { [[0, 0], [0, d1], [0, d2]].forEach(function (o, oi) { if (oi === 1 && k >= 6) return; var r = T.walkPlan(pr, [A[0] + o[0], A[1] + o[1]], [B[0] + o[0], B[1] + o[1]], { traffic: TR, day: k }); T.walkTraffic(TR, r, pr, { day: k }); if (k === 0) list.push({ A: [A[0], A[1] + o[1]], B: [B[0], B[1] + o[1]], r: null, corr: false }); }); }
    var p0 = T.walkPaths(TR, 12), p1 = T.walkPaths(TR, 12 + 92 + 10);
    __wkDraw(pr, list, 'Traffic per the design doc: 3 segments (0, 40 m and 120 m apart). Trips on separate days; levels at 4 / 10 / 25 / 60 crossings. The track 40 m away (6 trips) merges into the first path (12 trips + 6 = level 2); the far one (12 trips) stays its own. Pale dashes (drawn 70 m lower): the same paths after one season and 10 days unused: each one level lower (level 2 → 1).', p0, p1); });
  await p.evaluate(() => { var pr = window.__p3; });
  await shot('5_traffic_merge');
  console.log(ce); await b.close(); })();
