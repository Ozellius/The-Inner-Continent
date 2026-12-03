const { chromium } = require('playwright'); const fs = require('fs');
// movement test terrain: dense forest, cliff band, lake, river, slopes. Straight line vs local pathfinding vs a player's chain of segments. -> wt_<name>.png
(async () => { const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1100, height: 700 }, deviceScaleFactor: 2 }); const ce = []; p.on('pageerror', e => ce.push(String(e)));
  await p.setContent('<!doctype html><meta charset="utf-8"><body style="margin:0;background:#fff">' + fs.readFileSync(process.env.HF || 'biomes.html', 'utf8') + '<div id="wk" style="width:1040px"></div></body>'); await p.waitForTimeout(1000);
  const WP = JSON.parse(process.env.WP || '[[70,525],[175,300],[470,250],[640,215],[675,110],[980,90]]');
  const out = await p.evaluate((WP) => {
    function sm(a, b2, x) { var t = Math.max(0, Math.min(1, (x - a) / (b2 - a))); return t * t * (3 - 2 * t); }
    function xv(y) { return 560 + 40 * Math.sin(y / 90); }
    var base = function (x, y) { var h = 520 + 0.06 * (1040 - x) + 0.1 * (560 - y) * 0;
      h -= 45 * Math.exp(-Math.pow((x - xv(y)) / 75, 2));                                 // the river valley
      h += 150 * Math.exp(-Math.pow(Math.hypot(x - 840, y - 390) / 120, 2));              // a hill
      h += 70 * sm(178, 168, y) * sm(640, 780, x);                                         // a cliff band, its foot to the south; at its west end it dies out into a walkable ramp
      h -= 16 * Math.exp(-Math.pow(Math.hypot(x - 235, y - 175) / 55, 2));                 // a hollow that holds a lake
      return h; };
    var fx = 330, fy = 395; function cover(x, y) { var d = Math.hypot((x - fx) / 165, (y - fy) / 95) * (1 + 0.15 * Math.sin(Math.atan2(y - fy, x - fx) * 5)); return d < 1 ? 1 : 0; }
    var o = { seed: 31, base: base, Tb: function () { return 9; }, Pr: function () { return 900; }, sea: function () { return -1; }, lith: function () { return 2; }, relief: 120, trend: 0, inflow: [[560, 0, 600]], vol: [] };
    var pr = T.run('tile', o); window.__pr = pr; window.__cover = cover;
    var A = WP[0], B = WP[WP.length - 1];
    var rS = T.walkPlan(pr, A, B, { optimize: false, cover: cover }), rP = T.walkPlan(pr, A, B, { cover: cover }), chain = [];
    for (var i = 1; i < WP.length; i++) chain.push(T.walkPlan(pr, WP[i - 1], WP[i], { cover: cover }));
    function sum(rs) { var t = { effort: 0, dist: 0, crossings: 0, bigCrossings: 0, forest: 0, modes: {}, hours: 0, stopped: '' }; rs.forEach(function (r) { t.hours += r.hours; if (r.stopped) t.stopped = r.stopped.why; t.effort += r.effort; t.dist += r.dist; t.crossings += r.crossings; t.bigCrossings += r.bigCrossings; t.forest += r.forest; r.steps.forEach(function (st) { t.modes[st.mode] = (t.modes[st.mode] || 0) + Math.hypot(st.b[0] - st.a[0], st.b[1] - st.a[1]) * pr.mpp; }); }); return t; }
    window.__res = { S: sum([rS]), P: sum([rP]), C: sum(chain), rS: rS, rP: rP, chain: chain, A: A, B: B };
    function fmt(n, t) { return n + ': effort <b>' + Math.round(t.effort) + '</b> · ' + Math.round(t.dist) + ' m · ' + t.crossings + ' river crossing' + (t.crossings === 1 ? '' : 's') + (t.bigCrossings ? ' (' + t.bigCrossings + ' big)' : '') + ' · ' + Math.round(t.forest) + ' m in dense forest · ' + Object.keys(t.modes).map(function (k) { return k + ' ' + Math.round(t.modes[k]) + ' m'; }).join(', ') + ' · ' + t.hours.toFixed(2) + ' h' + (t.stopped ? ' · STOPPED at ' + t.stopped : ''); }
    window.__draw = function (which) { var svg = T.svgOf(pr, 'wt'), ov = '', R = window.__res;
      // dense forest patch drawn over the map (the test's own cover)
      var fp = ''; for (var a = 0; a <= 64; a++) { var an = a / 64 * 6.2832, rr = 1 / (1 + 0.15 * Math.sin(an * 5)); fp += (a ? 'L' : 'M') + (fx + 165 * rr * Math.cos(an)).toFixed(1) + ' ' + (fy + 95 * rr * Math.sin(an)).toFixed(1); }
      ov += '<defs><pattern id="dfh" width="5" height="5" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><line x1="0" y1="0" x2="0" y2="5" stroke="#2E5A2A" stroke-width="1.6"/></pattern></defs><path d="' + fp + 'Z" fill="#3E7A38" opacity="0.55"/><path d="' + fp + 'Z" fill="url(#dfh)" opacity="0.5"/><text x="' + fx + '" y="' + (fy + 4) + '" font-family="monospace" font-size="12" text-anchor="middle" fill="#F2EDE2">dense forest</text>';
      function seg(a, b2) { return '<path d="M' + a[0] + ' ' + a[1] + 'L' + b2[0] + ' ' + b2[1] + '" stroke="#23262B" stroke-width="1" stroke-dasharray="6 4" fill="none" opacity="0.75"/>'; }
      function cross(a) { return '<path d="M' + (a[0] - 5) + ' ' + a[1] + 'h10M' + a[0] + ' ' + (a[1] - 5) + 'v10" stroke="#E0662A" stroke-width="2"/>'; }
      var lines = [];
      if (which.indexOf('S') >= 0) { ov += seg(R.A, R.B) + T.walkSvg(R.rS, { fade: false, w: 1.6, seed: 3 }); lines.push(fmt('① straight line (optimisation off)', R.S)); }
      if (which.indexOf('P') >= 0) { ov += seg(R.A, R.B) + T.walkSvg(R.rP, { fade: false, w: 2.2, seed: 5 }); lines.push(fmt('② local pathfinding on the same long segment', R.P)); }
      if (which.indexOf('C') >= 0) { for (var i = 1; i < WP.length; i++) ov += seg(WP[i - 1], WP[i]) + '<circle cx="' + WP[i][0] + '" cy="' + WP[i][1] + '" r="3.5" fill="#F2EDE2" stroke="#23262B" stroke-width="1"/>'; R.chain.forEach(function (r, i) { ov += T.walkSvg(r, { fade: false, w: 2.4, seed: 7 + i }); }); lines.push(fmt('③ player\'s chain of ' + R.chain.length + ' segments', R.C)); }
      ov += cross(R.A) + '<circle cx="' + R.B[0] + '" cy="' + R.B[1] + '" r="5" fill="none" stroke="#23262B" stroke-width="1.4"/>';
      svg = svg.replace('</svg>', ov + '</svg>');
      document.getElementById('wk').innerHTML = svg + '<div style="font:12px IBM Plex Mono,monospace;padding:6px 8px;background:#1E2126;color:#F2EDE2;line-height:1.5">' + lines.join('<br>') + '<br><span style="color:#E0662A">■ walk</span> <span style="color:#6F9BF0">■ steep slope</span> <span style="color:#B07AE8">■ couloir</span> <span style="color:#F05070">■ climbing (cliff)</span> · dashed: Movement Segments · effort = metres of easy walking equivalent</div>'; };
    var R = window.__res; return [R.S, R.P, R.C].map(function (t) { return Math.round(t.effort) + ' ' + Math.round(t.dist) + ' x' + t.crossings + ' f' + Math.round(t.forest) + ' ' + JSON.stringify(t.modes); });
  }, WP);
  console.log(out.join('\n'));
  for (const w of ['S', 'P', 'C', 'SPC']) { await p.evaluate(w => window.__draw(w), w); await p.waitForTimeout(150); await (await p.$('#wk')).screenshot({ path: 'wt_' + w + '.png' }); }
  console.log(ce); await b.close(); })();
