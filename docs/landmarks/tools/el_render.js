// Electron version of render_landmarks.js: rebuilds the Atlas landmark renders into renders/
// (no Playwright needed; Electron comes with the shell's packages).
// Setup (once): py docs/landmarks/tools/patch_atlas.py reference/prototypes/biomes.html docs/landmarks/tools/atlas_patched.html
// Run from the repository root: node_modules/.bin/electron docs/landmarks/tools/el_render.js [kind,kind]
const { app, BrowserWindow } = require('electron');
const fs = require('fs'), path = require('path');
const here = __dirname, root = path.resolve(here, '..');
const ref = JSON.parse(fs.readFileSync(path.join(root, 'landmarks.json'), 'utf8'));
const arg = process.argv.find(a => /^[a-z,]+$/i.test(a) && a.includes(',') || ref.landmarks.some(L => L.kind === a));
const only = arg ? arg.split(',') : null;
const outDir = path.join(root, 'renders'); fs.mkdirSync(outDir, { recursive: true });
const sleep = ms => new Promise(r => setTimeout(r, ms));
app.whenReady().then(async () => {
  const w = new BrowserWindow({ width: 1200, height: 900, show: false, webPreferences: { offscreen: false, backgroundThrottling: false } });
  await w.loadFile(path.join(here, 'atlas_patched.html'));
  await sleep(2500);
  for (const L of ref.landmarks) {
    if (only && !only.includes(L.kind)) continue;
    await w.webContents.executeJavaScript(`window.__lastStruct=null;document.getElementById('structSel').value=${JSON.stringify(L.kind)};window.__braids([${L.viewer_seed}]);1`);
    const t0 = Date.now();
    while (!(await w.webContents.executeJavaScript(`!!(window.__lastStruct && document.querySelector('#braids figure'))`))) {
      if (Date.now() - t0 > 180000) break; await sleep(300);
    }
    const durl = await w.webContents.executeJavaScript(`(async()=>{const s=document.querySelector('#braids .tilefig svg');const W=+s.getAttribute('width')||s.viewBox.baseVal.width,H=+s.getAttribute('height')||s.viewBox.baseVal.height;const x=new XMLSerializer().serializeToString(s);const im=new Image();im.src='data:image/svg+xml;charset=utf-8,'+encodeURIComponent(x);await im.decode();const c=document.createElement('canvas');c.width=W;c.height=H;const g=c.getContext('2d');g.fillStyle='#F2EEE3';g.fillRect(0,0,W,H);g.drawImage(im,0,0,W,H);return c.toDataURL('image/png');})()`);
    const file = path.join(outDir, `${String(L.n).padStart(2, '0')}_${L.kind}.png`);
    fs.writeFileSync(file, Buffer.from(durl.split(',')[1], 'base64'));
    const r = { width: 0, height: 0 };
    console.log('done', L.n, L.kind, r.width + 'x' + r.height, ((Date.now() - t0) / 1000).toFixed(1) + 's');
  }
  app.quit();
});
