const { chromium } = require('playwright'); const fs = require('fs');
// counts volcanic provinces per plate setting over many world seeds (ov.data.volc)
(async () => { const b = await chromium.launch(); const p = await b.newPage({ viewport: { width: 1300, height: 1000 } });
  await p.setContent('<!doctype html><meta charset="utf-8"><body>' + fs.readFileSync(process.env.HF || 'biomes.html','utf8') + '</body>'); await p.waitForTimeout(1500);
  const out = {}; for (const set of ['subduction','rift','collision','stable']) { let n = 0, nv = 0, ed = 0; for (let w = 1; w <= 16; w++) { const c = 'S300_R3_B0_T14_P900_C1_W' + w + '_A' + set + '_D0.85_X50_Y50';
    await p.evaluate(c => window.__loadCode(c), c); await p.waitForTimeout(2500);
    const r = await p.evaluate(() => { const t = document.body.innerText; const m = t.match(/(volcanic arc|lone stratovolcano|high volcanic plateau|caldera|volcanic field with cones|basalt plateau \(traps\)|shield volcano)/g); return m ? m.length : 0; });
    n++; if (r) nv++; ed += r; } out[set] = nv + '/' + n + ' worlds, mentions ' + ed; }
  console.log(JSON.stringify(out)); await b.close(); })();
