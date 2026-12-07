// Rebuild the 42 landmark renders from the Atlas prototype and check them against landmarks.json.
//
// Setup (once):  python3 docs/landmarks/tools/patch_atlas.py reference/prototypes/biomes.html docs/landmarks/tools/atlas_patched.html
// Run:           node docs/landmarks/tools/render_landmarks.js [kind,kind,...]
//
// For each landmark it opens the Atlas structure viewer, builds it with its viewer seed
// (window.__braids([seed]) gives the same sheet every time), saves the picture to
// docs/landmarks/out/NN_kind.png and compares the generator's report with the stored one.
// MATCH means the prototype still builds exactly what the reference shows.
const { chromium } = require('playwright');
const fs = require('fs'), path = require('path');
const here = __dirname, root = path.resolve(here, '..');
const ref = JSON.parse(fs.readFileSync(path.join(root, 'landmarks.json'), 'utf8'));
const only = process.argv[2] ? process.argv[2].split(',') : null;
const outDir = path.join(root, 'out'); fs.mkdirSync(outDir, { recursive: true });

function sig(rep) { // the parts of the report that must not move
  return JSON.stringify({ style: rep.style, coast: rep.coast, blocks: rep.blocks.map(b => [b[0], +b[1].toFixed(3)]),
    cover: Object.fromEntries(Object.entries(rep.cover).map(([k, v]) => [k, +v.toFixed(3)])) });
}

(async () => {
  const b = await chromium.launch();
  const pg = await b.newPage({ viewport: { width: 1200, height: 900 }, deviceScaleFactor: 1 });
  pg.on('pageerror', e => console.error('PAGE ERROR', e.message));
  await pg.goto('file://' + path.join(here, 'atlas_patched.html'));
  await pg.waitForTimeout(2500);
  let bad = 0;
  for (const L of ref.landmarks) {
    if (only && !only.includes(L.kind)) continue;
    await pg.evaluate(([k, s]) => { window.__lastStruct = null; document.getElementById('structSel').value = k; window.__braids([s]); }, [L.kind, L.viewer_seed]);
    await pg.waitForFunction(() => window.__lastStruct && document.querySelector('#braids figure'), null, { timeout: 180000 });
    const ls = await pg.evaluate(() => window.__lastStruct);
    const file = path.join(outDir, `${String(L.n).padStart(2, '0')}_${L.kind}.png`);
    await (await pg.$('#braids .tilefig svg')).screenshot({ path: file });
    const same = ls.seed === L.viewer_seed && sig(ls.report) === sig(L.report);
    if (!same) bad++;
    console.log(same ? 'MATCH' : 'DIFF ', String(L.n).padStart(2, '0'), L.kind, same ? '' : `\n  stored: ${sig(L.report)}\n  now:    ${sig(ls.report)}`);
  }
  await b.close();
  process.exit(bad ? 1 : 0);
})();
