// The checks of the scenarios, the debug layer and a graphics card that restarts.
import { app, type BrowserWindow } from "electron";
import { pressKey } from "./common";

// --shot-test-scenes (with --shot-test): the scenarios in the sandbox's column: a click opens the
// situation, all of them replay as expected, and a click on a step goes to its moment.
export async function checkScenes(win: BrowserWindow): Promise<number> {
  const js = (s: string): Promise<unknown> => win.webContents.executeJavaScript(s);
  const pause = (ms: number) => new Promise((r) => setTimeout(r, ms));
  let bad = 0;
  const check = (what: string, ok: boolean, more = "") => {
    if (!ok) bad++;
    console.log(`${ok ? "ok    " : "FAILED"} ${what}${more ? ` (${more})` : ""}`);
  };
  const text = async (s: string) => String(await js(`document.querySelector('${s}')?.textContent ?? ''`));
  const date = () => text(".live .live-value");
  const free = async () => {
    // (a busy computer takes longer)
    for (let i = 0; i < 1200 && (await js("document.querySelector('.scenes').ariaBusy")) === "true"; i++) await pause(100);
  };
  const all = Number(await js("document.querySelectorAll('[data-scene]').length"));
  check("the scenarios are listed", all >= 5, String(all));
  await js(pressKey("A"));
  const over = () => js("(() => { const s = document.querySelector('.test-map').parentElement.querySelector('.side'); return s.scrollHeight - s.clientHeight; })()");
  check("a key shows them, and the column fits", (await js("document.querySelector('.scenes').offsetHeight > 50")) === true && Number(await over()) <= 0, String(await over()));
  await js("document.querySelector('[data-scene=lost_night]').click()");
  const hour = async () => String(await js("document.querySelectorAll('.live .live-value')[1].textContent"));
  for (let i = 0; i < 100 && (await hour()) !== "23:00"; i++) await pause(100);
  const night = await hour();
  check("a click opens the situation", night === "23:00" && (await js("document.querySelector('#hiking').value")) === "0", night);
  await js("document.querySelector('[data-replay=\"\"]').click()");
  await pause(300);
  await free();
  const right = Number(await js("document.querySelectorAll('.scene .scene-mark.right').length"));
  check("all of them replay as expected", right === all, await text(".scenes > .count"));
  await js("document.querySelector('[data-replay=winter_lake]').click()");
  await pause(300);
  await free();
  const steps = Number(await js("document.querySelectorAll('.scene-step').length"));
  const last = await date();
  await js("document.querySelector('.scene-step').click()");
  await pause(500);
  check("a click on a step goes to its moment", steps > 5 && last.startsWith("20 January") && (await date()).startsWith("15 July"), `${steps} steps, ${last}, ${await date()}`);
  check("a long list scrolls in itself", Number(await over()) <= 0, String(await over()));
  await js("[...document.querySelectorAll('.scene-steps button')].at(-1).click()");
  check("the list closes", (await js("document.querySelector('.scene-steps').hidden")) === true);
  console.log(bad ? `scenarios check: FAILED, ${bad}` : "scenarios check: all passed");
  return bad ? 1 : 0;
}

// --shot-test-debug (with --shot-test): the M2 gate, the debug layer names every object it shows:
// one place of each kind on the test map, and one cell of every ground, plant cover, forest,
// shrubs, water and cliff there, under the pointer.
export async function checkDebug(win: BrowserWindow): Promise<number> {
  const js = (s: string): Promise<unknown> => win.webContents.executeJavaScript(s);
  const pause = (ms: number) => new Promise((r) => setTimeout(r, ms));
  let bad = 0;
  const check = (what: string, ok: boolean, more = "") => {
    if (!ok) bad++;
    console.log(`${ok ? "ok    " : "FAILED"} ${what}${ok ? "" : ` ${more}`}`);
  };
  // what is there: the places by kind, and the first cell of each code
  const there = (await js(`(async () => {
    const [m, c] = [await game.testOpen(null), await game.testGround()];
    const kinds = {}, cells = {};
    for (const p of m.index.places) (kinds[p.kind] ??= []).push([p.id, p.x, p.y]);
    const add = (name, k) => { cells[name] ??= [(k % c.n + .5) / 50 + m.state.x0, (Math.floor(k / c.n) + .5) / 50 + m.state.y0]; };
    const id = (t, code) => m.debug[t][code]?.id;
    const water = (w) => m.legend.find((r) => r.finds === 'water' && r.value.split(';').map(Number).includes(w))?.id;
    for (let k = 0; k < c.n * c.n; k++) {
      add('ground_types / ' + id('ground_types', c.ground[k]), k);
      if (id('vegetation_types', c.veg[k]) !== 'none') add('vegetation_types / ' + id('vegetation_types', c.veg[k]), k);
      if (c.water[k]) add('legend / ' + water(c.water[k]), k);
      if (c.cliffs[k] >= 64) add('legend / cliff', k);
    }
    return { kinds, cells };
  })()`)) as { kinds: Record<string, [number, number, number][]>; cells: Record<string, [number, number]> };
  await js("document.querySelectorAll('.layers input').forEach((i) => { if (!i.checked) i.click(); })");
  await js(pressKey("D"));
  // the map moves so that the point is in the middle, then the pointer rests there
  const [x0, y0] = (await js("game.testOpen(null).then((m) => [m.state.x0, m.state.y0])")) as [number, number];
  // (or `right` px beside it, on the sign of another place of that spot)
  const hover = async (x: number, y: number, right = 0) => {
    const cell = right ? "cell " : `cell ${Math.floor((x - x0) * 50 + 1e-6)}, ${Math.floor((y - y0) * 50 + 1e-6)} `;
    await js(`document.querySelector('.test-port').dispatchEvent(new CustomEvent('look', { detail: [${x}, ${y}] }))`);
    await js(`(() => { const p = document.querySelector('.test-port'), r = p.getBoundingClientRect();
      p.dispatchEvent(new PointerEvent('pointermove', { clientX: r.left + p.clientLeft + p.clientWidth / 2 + ${right}, clientY: r.top + p.clientTop + p.clientHeight / 2, bubbles: true })); })()`);
    let text = "";
    // (the cell is read by the core)
    for (let i = 0; i < 100; i++) {
      await pause(50);
      const now = String(await js("(() => { const b = document.querySelector('.debug-hover'); return b.hidden ? '' : [...b.children].map((e) => [...e.children].map((d) => d.textContent).join(' | ')).join(' | '); })()"));
      if (now.includes(cell) && now === text) break;
      text = now;
    }
    return text;
  };
  const dull = /undefined|null|NaN|\[object/;
  const kinds = Object.entries(there.kinds);
  for (const [kind, list] of kinds) {
    // (two places may share a point, their signs side by side: any one of the first few under its
    // own mark)
    let said = "";
    let named = false;
    for (const [id, x, y] of list.slice(0, 4)) {
      for (const right of [0, 15, 30, 45]) {
        said = await hover(x, y, right);
        named = said.startsWith(`${kind} ${id}`) && said.includes("seed ") && !dull.test(said);
        if (named) break;
      }
      if (named) break;
    }
    check(`${kind}: named with its ID, its seed and its measures`, named, said.slice(0, 300));
  }
  const cells = Object.entries(there.cells);
  for (const [row, [x, y]] of cells) {
    const said = await hover(x, y);
    check(`${row}: named with its row of data`, said.includes(row) && !dull.test(said), said.slice(0, 300));
  }
  check("there was something to name", kinds.length >= 15 && cells.length >= 20, `${kinds.length} kinds, ${cells.length} rows`);
  await js("(() => { const l = document.querySelector('.live input[type=range]'); l.value = 20; l.dispatchEvent(new Event('input')); })()");
  await pause(2500);
  const [, x, y] = there.kinds.summit[0];
  check("in winter it says how deep the snow is", /snow \d+ cm/.test(await hover(x, y)));
  const facts = String(await js("document.querySelector('.about table').textContent"));
  check("the generator, the seed and the frame time are always there", /generator8, seed \d+/.test(facts) && /frame[\d.]+ ms/.test(facts), facts);
  console.log(bad ? `debug layer check: FAILED, ${bad}` : "debug layer check: all passed");
  return bad ? 1 : 0;
}

// --shot-test-gpu (with --shot-test): the graphics process is killed twice; each time the map must
// come back, the same picture.
export async function checkGpu(win: BrowserWindow): Promise<number> {
  const js = (s: string): Promise<unknown> => win.webContents.executeJavaScript(s);
  const pause = (ms: number) => new Promise((r) => setTimeout(r, ms));
  let bad = 0;
  const check = (what: string, ok: boolean, more = "") => {
    if (!ok) bad++;
    console.log(`${ok ? "ok    " : "FAILED"} ${what}${ok ? "" : ` ${more}`}`);
  };
  /** The map on a grid of 64 by 40 colours. */
  const look = async () =>
    (await js(`(() => { const c = document.createElement('canvas'); c.width = 64; c.height = 40; const g = c.getContext('2d', { willReadFrequently: true });
      g.drawImage(document.querySelector('.sky-map'), 0, 0, 64, 40); return [...g.getImageData(0, 0, 64, 40).data]; })()`)) as number[];
  const apart = (a: number[], b: number[]) => a.reduce((s, v, i) => s + Math.abs(v - b[i]), 0) / a.length;
  await js(pressKey("f"));
  await pause(2500);
  const first = await look();
  const spread = Math.max(...first.filter((_, i) => i % 4 === 0)) - Math.min(...first.filter((_, i) => i % 4 === 0));
  check("the map is there at first", spread > 30, String(spread));
  for (const n of [1, 2]) {
    const pid = app.getAppMetrics().find((p) => p.type === "GPU")?.pid;
    if (!pid) {
      check("the graphics process runs", false);
      break;
    }
    await js("window.wasLost = 0; document.querySelector('.sky-map').addEventListener('webglcontextlost', () => { window.wasLost++; })");
    process.kill(pid);
    let d = 999;
    const t = Date.now();
    while (Date.now() - t < 20000) {
      await pause(500);
      if ((await js("window.wasLost")) === 0) continue;
      d = apart(first, await look());
      if (d < 0.5 && (await js("document.querySelector('.paper-wait').hidden")) === true) break;
    }
    check(`reset ${n}: the map was lost and is the same again`, Number(await js("window.wasLost")) > 0 && d < 0.5, `${await js("window.wasLost")} lost, ${d.toFixed(2)} apart`);
  }
  await js(pressKey("k"));
  await pause(1000);
  check("the Legend still lists what is in view", Number(await js("document.querySelectorAll('.legend-row').length")) >= 6);
  console.log(bad ? `graphics card check: FAILED, ${bad}` : "graphics card check: all passed");
  return bad ? 1 : 0;
}
