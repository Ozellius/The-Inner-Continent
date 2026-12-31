// The checks of walking: the ways drawn, the live view of a world, the ground that follows.
import { type BrowserWindow, nativeImage } from "electron";
import * as fs from "node:fs";
import * as path from "node:path";
import { argValue, pressKey } from "./common";

// --shot-test-cross (with --shot-test and --shot-live): the ground follows the explorer. A walk
// goes on on the next square without a stop; the big paper map shows what was discovered on both;
// a game saved there opens from the start's square.
export async function checkCross(win: BrowserWindow): Promise<number> {
  const js = (s: string): Promise<unknown> => win.webContents.executeJavaScript(s);
  let bad = 0;
  const check = (what: string, ok: boolean, more = "") => {
    if (!ok) bad++;
    console.log(`${ok ? "ok    " : "FAILED"} ${what}${more ? ` (${more})` : ""}`);
  };
  const until = async (test: string, s = 30) => {
    for (let i = 0; i < 20 * s; i++) {
      if ((await js(test)) === true) return true;
      await new Promise((r) => setTimeout(r, 50));
    }
    return false;
  };
  const pause = (ms: number) => new Promise((r) => setTimeout(r, ms));
  const key = (k: string) => js(pressKey(k));
  const square = async () => String(await js("document.querySelector('.test-port').dataset.square"));
  const at = async () => String(await js("document.querySelector('.test-port .paper-grid').dataset.at")).split(" ").map(Number);
  const event = (name: string, p: number[]) => js(`document.querySelector('.test-port').dispatchEvent(new CustomEvent('${name}', { detail: [${p.join(", ")}] }))`);
  const live = (text: string) => js(`[...document.querySelectorAll('.live button')].find((e) => e.textContent.trim() === ${JSON.stringify(text)})?.click()`);
  const drawn = "document.querySelector('.test-port').dataset.drawn === 'yes'";
  const calm = "document.querySelectorAll('.test-port .sky-map').length === 1 && document.querySelector('.test-port .sky-map').style.visibility === ''";
  const walking = "document.querySelector('[data-button=Move]').getAttribute('aria-pressed') === 'true'";
  const route = () => js("document.querySelector('.gui-route').textContent") as Promise<string>;
  const picture = async (name: string) => fs.writeFileSync(path.join(path.dirname(argValue("shot") as string), `cross_${name}.png`), (await win.webContents.capturePage()).toPNG());

  check("the first square is drawn", await until(drawn, 90));
  await key("V");
  const first = await square();
  const [x0, y0] = first.split("_").map(Number);
  // a way from 1.05 km off the middle to 1.5 km, where nothing stops it
  let way: { to: number[]; next: string } | null = null;
  for (let turn = 0; turn < 24 && !way; turn++) {
    const [dx, dy] = [[1, 0], [0, 1], [-1, 0], [0, -1]][turn % 4];
    const off = [0, 0.3, -0.3, 0.6, -0.6, 0.9][Math.floor(turn / 4)];
    const p = (d: number) => [x0 + 5 + dx * d + dy * off, y0 + 5 + dy * d + dx * off];
    await event("put", p(1.05));
    await event("route", p(1.5));
    await pause(700);
    const said = await route();
    if (/length/.test(said) && !/in the way|km\/h/.test(said)) way = { to: p(1.5), next: `${x0 + 2 * dx}_${y0 + 2 * dy}` };
    else {
      await key("Escape");
      await key("Escape");
    }
  }
  check("a way leads towards the next square", way !== null, way?.next);
  if (!way) return 1;
  // the ground known, cell by cell of the world (20 m)
  const ground = async () => {
    await event("known", [0, 0]);
    const [key, cells] = String(await js("document.querySelector('.test-port').dataset.known")).split(" ");
    const [i, j] = key.split("_").map((v) => Number(v) * 50);
    const n = Math.sqrt(cells.length);
    const all = new Map<number, number>();
    for (let k = 0; k < cells.length; k++) if (cells[k] !== "A") all.set((j + Math.floor(k / n)) * 1e5 + i + (k % n), cells.charCodeAt(k) - 65);
    return { all, i, j, n };
  };
  await js("document.querySelector('[data-speed=\"10\"]').click()");
  await picture("before");
  const before = await ground();
  // the pace of the frames while the squares change
  await js(`window.gaps = []; (() => { let last = performance.now(); const f = (t) => { if (!window.gaps) return; window.gaps.push(t - last); last = t; requestAnimationFrame(f); }; requestAnimationFrame(f); })()`);
  await key("Enter");
  check("the walk begins", await until(walking, 5));
  let track = [await at()];
  let [held, jump] = [0, 0];
  const from = Date.now();
  while (Date.now() - from < 120_000 && (await js(walking)) === true) {
    const p = await at();
    const l = track[track.length - 1];
    jump = Math.max(jump, Math.hypot(p[0] - l[0], p[1] - l[1]) * 1000);
    track.push(p);
    if ((await js("[...document.querySelectorAll('.test-map > .paper-wait')].some((e) => !e.hidden && /ground ahead/.test(e.textContent))")) === true) held++;
    await pause(100);
  }
  const gaps = (await js("(() => { const g = window.gaps.slice(2).sort((a, b) => a - b); window.gaps = null; return [g[Math.floor(g.length / 2)], g[Math.floor(0.99 * g.length)], g[g.length - 1]]; })()")) as number[];
  const end = await at();
  check("it ends at its point", Math.hypot(end[0] - way.to[0], end[1] - way.to[1]) < 0.12, end.map((v) => v.toFixed(3)).join(", "));
  check("on the next square", (await until(`document.querySelector('.test-port').dataset.square === '${way.next}'`, 90)), `${first} to ${await square()}`);
  check("without a jump", jump < 60, `${jump.toFixed(0)} m at most between two looks, held ${held} times`);
  console.log(`       frames: median ${gaps[0].toFixed(0)} ms, 99 % ${gaps[1].toFixed(0)} ms, longest ${gaps[2].toFixed(0)} ms`);
  check("one map is left on the screen", await until(calm, 10));
  check("the next square is drawn", await until(drawn, 90));
  await pause(1500);
  await picture("after");
  const after = await ground();
  let [both, lost, dimmer] = [0, 0, 0];
  for (const [k, v] of before.all) {
    const [i, j] = [(k % 1e5) - after.i, Math.floor(k / 1e5) - after.j];
    if (i < 0 || j < 0 || i >= after.n || j >= after.n) continue;
    const now = after.all.get(k) ?? 0;
    both++;
    if (!now) lost++;
    else if (now < v) dimmer++;
  }
  check("the ground known stays known", both > 100 && !lost && !dimmer, `${both} cells on both squares, ${lost} lost, ${dimmer} less clear`);
  // the same place on the screen (that of the start) shows at least what it showed: its paper gets
  // no larger
  const papers: Set<number>[] = [];
  for (const name of ["before", "after"]) {
    const im = nativeImage.createFromPath(path.join(path.dirname(argValue("shot") as string), `cross_${name}.png`));
    const [z, b] = [im.getSize(), im.toBitmap()];
    const at = (x: number, y: number) => 4 * (y * z.width + x);
    const p = at(Math.round(z.width * 0.72), Math.round(z.height * 0.3));
    const blank = new Set<number>();
    for (let y = Math.round(z.height * 0.3); y < z.height * 0.65; y++) for (let x = Math.round(z.width * 0.45); x < z.width * 0.72; x++) if ([0, 1, 2].every((c) => Math.abs(b[at(x, y) + c] - b[p + c]) < 3)) blank.add(at(x, y));
    papers.push(blank);
  }
  const gone = [...papers[1]].filter((k) => !papers[0].has(k)).length;
  check("and shows with the same edge", gone < 50, `${gone} pixels blank again, ${papers[0].size} blank before`);

  // the big paper map
  const clock = () => js("document.querySelector('.gui-hour').textContent");
  await key("m");
  check("M opens the paper map", await until("document.querySelector('.world-map')?.hidden === false", 5));
  // (what is neither the blank paper, nor the grid's grey or the strip of its letters)
  const inked = `(() => { const c = document.querySelector('.world-map canvas'); const d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data; const p = [...d.slice(4 * (c.width * (c.height >> 1) + c.width - 40), 4 * (c.width * (c.height >> 1) + c.width - 40) + 3)]; let n = 0; for (let k = 0; k < d.length; k += 4) if (d[k + 3] && Math.abs(d[k] - p[0]) + Math.abs(d[k + 1] - p[1]) + Math.abs(d[k + 2] - p[2]) > 12) n++; return n > 3000; })()`;
  check("the discovered ground shows on it", await until(`document.querySelector('.world-map').dataset.drawn === 'yes' && ${inked}`, 100));
  await picture("paper");
  await js(`(() => { const p = document.querySelector('.world-map'); p.setPointerCapture = () => {}; for (const t of ['pointerdown', 'pointerup']) p.dispatchEvent(new PointerEvent(t, { bubbles: true, pointerId: 1, clientX: 500, clientY: 400 })); })()`);
  await pause(500);
  check("a click adds no point", !/length/.test(await route()));
  for (let i = 0; i < 5; i++) await key("-");
  await pause(700);
  await picture("paper_far");
  await key("Escape");
  check("Escape closes it", (await js("document.querySelector('.world-map').hidden")) === true);
  // back over the paper map: the time goes on
  await event("route", [way.to[0] + (x0 + 5 - way.to[0]) * 0.3, way.to[1] + (y0 + 5 - way.to[1]) * 0.3]);
  await pause(600);
  await key("m");
  const hour = await clock();
  await key("Enter");
  check("the time goes on under the paper map", await until(`document.querySelector('.gui-hour').textContent !== ${JSON.stringify(hour)}`, 20));
  await key("Enter");
  await key("m");

  // saved here, opened from the start
  await until(`!(${walking})`, 5);
  await js("document.querySelector('#test-state-name').value = 'Cross check'");
  await live("Save");
  const saved = [await at(), await square()];
  await until("[...document.querySelectorAll('.live button')].some((e) => e.textContent.trim() === 'Cross check')");
  await live("Back to the start");
  check("the start is on its own square", await until(`document.querySelector('.test-port').dataset.square === '${first}' && ${drawn}`, 90));
  await live("Cross check");
  check("the saved game opens on the other", await until(`document.querySelector('.test-port').dataset.square === '${String(saved[1])}' && ${drawn}`, 90));
  await pause(500);
  const again = await at();
  check("at the same place", Math.hypot(again[0] - (saved[0] as number[])[0], again[1] - (saved[0] as number[])[1]) < 0.001);
  check("with one map on the screen", await until(calm, 10));
  await live("Delete");
  await live("Really?");
  const left = (await js("[...document.querySelectorAll('.test-map > .paper-wait')].filter((e) => !e.hidden).map((e) => e.textContent).join(' | ')")) as string;
  check("no message is left over the map", left === "", left);
  console.log(bad ? `crossing check: FAILED, ${bad}` : "crossing check: all passed");
  return bad ? 1 : 0;
}

// --shot-test-live (with --shot-test and --shot-live): the live view of a square of a world, its
// own saved states, back to the test map, which must be the same as ever, and the square again.
export async function checkLive(win: BrowserWindow): Promise<number> {
  const js = (s: string): Promise<unknown> => win.webContents.executeJavaScript(s);
  let bad = 0;
  const check = (what: string, ok: boolean, more = "") => {
    if (!ok) bad++;
    console.log(`${ok ? "ok    " : "FAILED"} ${what}${more ? ` (${more})` : ""}`);
  };
  const until = async (test: string, s = 30) => {
    for (let i = 0; i < 10 * s; i++) {
      if ((await js(test)) === true) return true;
      await new Promise((r) => setTimeout(r, 100));
    }
    return false;
  };
  const key = (k: string) => js(pressKey(k));
  const title = "(document.querySelector('.test-box .side h2, .test-box .side .tape')?.textContent ?? '')";
  const hash = () => js("document.querySelector('[data-hash]')?.textContent") as Promise<string>;
  const press = (text: string) => js(`(() => { const b = [...document.querySelectorAll('.live button')].find((e) => e.textContent.trim() === ${JSON.stringify(text)}); b?.click(); return !!b; })()`);
  const has = (text: string) => `[...document.querySelectorAll('.live button')].some((e) => e.textContent.trim() === ${JSON.stringify(text)})`;
  const open = `/^[0-9a-f]{16}$/.test(document.querySelector('[data-hash]')?.textContent ?? '') && document.querySelector('.live tr') !== null`;
  check("the square is open and named", (await js(`${title}.includes('Live view') && document.querySelector('.test-box .about p').textContent.startsWith('Part of ')`)) === true);
  const first = await hash();
  await js("document.querySelector('#test-state-name').value = 'Square check'");
  await press("Save");
  check("it keeps states of its own", await until(has("Square check")));
  await key("B");
  check("B opens the test map again", await until(`${title}.includes('Test map') && ${open} && document.querySelector('.test-box .about p').textContent === 'The same world as at every launch.'`));
  check("without the states of the square", (await js(has("Square check"))) === false);
  await key("L");
  await key("V");
  // (left at once, then asked again: only the last map asked for may open)
  await key("B");
  await key("L");
  await key("V");
  check("the square opens again, the same", (await until(`${title}.includes('Live view') && ${open}`)) && (await hash()) === first, first);
  check("with its states", await until(has("Square check")));
  await press("Delete");
  await press("Really?");
  check("which can be deleted", await until(`!${has("Square check")}`));
  const calm = await until("[...document.querySelectorAll('.test-map > .paper-wait')].every((e) => e.hidden)", 60);
  check("no message is left over the map", calm, calm ? "" : String(await js("[...document.querySelectorAll('.test-map > .paper-wait')].map((e) => e.textContent).join(' | ')")));
  console.log(bad ? `live view check: FAILED, ${bad}` : "live view check: all passed");
  return bad ? 1 : 0;
}

// --shot-test-move (with --shot-test): draws ways with real clicks and walks them (about 40 s):
// points and Esc, the clock, the ground learnt, stopping, a cliff in the way, smooth frames.
export async function checkMove(win: BrowserWindow): Promise<number> {
  // (a script that fails says which one it was)
  const js = (s: string): Promise<unknown> =>
    win.webContents.executeJavaScript(s).catch((e: unknown) => {
      throw new Error(`${String(e)} ${s.slice(0, 200)}`);
    });
  const pause = (ms: number) => new Promise((r) => setTimeout(r, ms));
  let bad = 0;
  const check = (what: string, ok: boolean, more = "") => {
    if (!ok) bad++;
    console.log(`${ok ? "ok    " : "FAILED"} ${what}${more ? ` (${more})` : ""}`);
  };
  const until = async (test: string, s: number) => {
    for (let i = 0; i < 10 * s; i++) {
      if ((await js(test)) === true) return true;
      await pause(100);
    }
    return false;
  };
  // the game has worked out the way it was last asked for (a busy computer takes longer)
  const settled = () => until("document.querySelector('.gui-route').ariaBusy !== 'true'", 20);
  // (a capital letter: Shift and that letter)
  const key = async (keyCode: string) => {
    const modifiers = /^[A-Z]$/.test(keyCode) ? ["shift" as const] : [];
    win.webContents.sendInputEvent({ type: "keyDown", keyCode, modifiers });
    if (keyCode.length === 1) win.webContents.sendInputEvent({ type: "char", keyCode, modifiers });
    win.webContents.sendInputEvent({ type: "keyUp", keyCode, modifiers });
    await pause(250);
  };
  // a click so far from the middle of the map, where the explorer is after C
  const click = async (dx: number, dy: number, shift = false) => {
    const [x, y] = (await js("(() => { const r = document.querySelector('.test-port').getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()")) as [number, number];
    const p = { x: Math.round(x + dx), y: Math.round(y + dy), button: "left" as const, clickCount: 1, modifiers: shift ? ["shift" as const] : [] };
    win.webContents.sendInputEvent({ type: "mouseDown", ...p });
    win.webContents.sendInputEvent({ type: "mouseUp", ...p });
    await pause(700);
    await settled();
  };
  const press = (sel: string) => js(`document.querySelector(${JSON.stringify(sel)}).click()`);
  const fact = async (name: string) => String(await js(`[...document.querySelectorAll('.route-facts > div')].find((d) => d.firstChild.textContent === '${name}')?.lastChild.textContent ?? ''`));
  const box = "document.querySelector('.gui-route').hidden === false";
  const walking = "document.querySelector('[data-button=Move]').getAttribute('aria-pressed') === 'true'";
  const hour = () => js("(() => { const [h, m] = document.querySelector('.gui-hour').textContent.split(':').map(Number); return h + m / 60; })()") as Promise<number>;
  const note = () => js("document.querySelector('.route-note').textContent") as Promise<string>;
  const card = "[...document.querySelectorAll('.side .box')].some((b) => !b.hidden && /^(Point|summit)/.test(b.querySelector('h3')?.textContent ?? ''))";
  win.setContentSize(1600, 900);
  win.webContents.focus();
  await key("V");
  await key("f");
  await press("[data-button=Move]");
  await pause(200);
  check("Move without a way says what to do", /Click on the map/.test(await note()));
  await key("Escape");
  await click(120, -110);
  check("a click draws a way", (await js(box)) === true && (await fact("time")) !== "");
  const one = await fact("time");
  await click(230, -60);
  const two = await fact("time");
  check("a second click goes on from it", two !== "" && two !== one, `${one}, then ${two}`);
  await key("Escape");
  await pause(500);
  await settled();
  check("Esc takes the last point back", (await fact("time")) === one);
  await click(40, 60, true);
  check("Shift and a click say what is there, and add no point", (await js(card)) === true && (await fact("time")) === one);
  await key("Escape");
  const seen = () => js("[...document.querySelectorAll('.route-note')].map((e) => e.textContent).join()");
  check("ground never seen is told", /never seen/.test(String(await seen())));
  // the walk at 10 times the pace: the hour moves, the frames stay short
  await press("[data-speed='10']");
  const h0 = await hour();
  await key("Enter");
  check("Enter starts the walk", (await js(walking)) === true);
  const gaps = (await js("new Promise((done) => { const t = []; let a = performance.now(); const f = (b) => { t.push(b - a); a = b; if (t.length < 240) requestAnimationFrame(f); else done(t.sort((x, y) => x - y)); }; requestAnimationFrame(f); })")) as number[];
  check("the walk is smooth", gaps[Math.floor(0.95 * gaps.length)] < 40 && gaps[gaps.length - 1] < 250, `frames: half within ${gaps[120].toFixed(0)} ms, 95 % within ${gaps[228].toFixed(0)}, the longest ${gaps[239].toFixed(0)}`);
  await key("Enter");
  check("Enter stops it, the rest of the way stays", (await js(walking)) === false && (await until(`${box} && document.querySelectorAll('.route-facts > div').length > 0`, 3)));
  const h1 = await hour();
  check("the clock ran", h1 > h0, `${h0.toFixed(2)} to ${h1.toFixed(2)}`);
  await press("[data-speed='60']");
  await key("Enter");
  check("the explorer arrives, and the box closes", (await until(`!(${walking}) && !(${box})`, 25)) === true);
  const all = (await hour()) - h0;
  // (the way was drawn over ground mostly unknown: its time is an estimate)
  const told = /(?:(\d+) h )?(\d+)/.exec(one);
  const h = Number(told?.[1] ?? 0) + Number(told?.[2] ?? 0) / 60;
  check("in about the time told", all > 0.5 * h && all < 2.5 * h, `${(60 * all).toFixed(0)} min for ${one}`);
  // the whole map: to a cliff the map draws (only those stop the walk)
  await js("[...document.querySelectorAll('.live button')].find((b) => b.textContent.trim() === 'Back to the start').click()");
  await key("V");
  await pause(500);
  await js("document.querySelector('.test-port').dispatchEvent(new CustomEvent('route', { detail: [77.13, 85.85] }))");
  await pause(700);
  await settled();
  check("a cliff in the way is told before the walk", /cliff/.test(await note()), await note());
  await key("Enter");
  check("the walk ends at the cliff", (await until(`!(${walking})`, 25)) && /cliff/.test(await note()));
  await key("Escape");
  check("Esc closes the box", (await js(box)) === false);
  // the same way across a river at other moments: summer, a storm, deep winter, the night
  await js("[...document.querySelectorAll('.live button')].find((b) => b.textContent.trim() === 'Back to the start').click()");
  await js("document.querySelector('.test-port').dispatchEvent(new CustomEvent('route', { detail: [78.4, 85.0] }))");
  const at = async (day: number, h: number, weather: string) => {
    await js(`(() => { const [d, h] = document.querySelectorAll('.live input[type=range]');
      for (const [e, v] of [[d, ${day}], [h, ${h}]]) { e.value = v; e.dispatchEvent(new Event('input')); }
      document.querySelector('[data-weather=${weather}]').click(); })()`);
    await pause(1500);
    await settled();
    const m = /(?:(\d+) h )?(\d+)/.exec(await fact("time"));
    return { min: 60 * Number(m?.[1] ?? 0) + Number(m?.[2] ?? 0), fords: await fact("fords"), note: await note() };
  };
  const [summer, storm, winter] = [await at(196, 10, "clear"), await at(196, 10, "storm"), await at(15, 12, "clear")];
  check("a river and a stream are waded, and their time told", /^2 · \d+ min$/.test(summer.fords), summer.fords);
  check("in flood it stops the walk", /river/.test(storm.note), storm.note);
  check("in winter it is walked over, slowly in the snow", winter.fords === "" && !winter.note && winter.min > 1.4 * summer.min, `${winter.min} min for ${summer.min}`);
  const lit = await at(196, 23, "clear");
  await js("[...document.querySelectorAll('.live button')].find((b) => b.textContent === 'Lamp').click()");
  const dark = await at(196, 23, "clear");
  check("the night slows the walk, more without the lamp", lit.min > 1.2 * summer.min && dark.min > 1.2 * lit.min, `${lit.min} min, then ${dark.min}`);
  await key("Escape");
  // paths: the same walk 10 more times leaves a track, which makes it faster; it is saved with
  // the state, and the start has none
  const button = (text: string) => js(`(() => { const b = [...document.querySelectorAll('.live button')].find((e) => e.textContent.trim() === ${JSON.stringify(text)}); b?.click(); return !!b; })()`);
  await button("Lamp");
  const same = async () => {
    await js("document.querySelector('.test-port').dispatchEvent(new CustomEvent('put', { detail: [77.19, 84.71] }))");
    await js("document.querySelector('.test-port').dispatchEvent(new CustomEvent('route', { detail: [77.6, 83.9] }))");
    await pause(300);
    await settled();
    const m = /(?:(\d+) h )?(\d+)/.exec(await fact("time"));
    return 60 * Number(m?.[1] ?? 0) + Number(m?.[2] ?? 0);
  };
  await button("Back to the start");
  const wild = await same();
  check("nothing to walk again yet", (await js("document.querySelector('[data-again]').disabled")) === true);
  await key("Enter");
  await until(`!(${walking}) && !(${box})`, 25);
  await settled();
  await press("[data-again]");
  await pause(300);
  await settled();
  check("walked again 10 times, a track shows", /10 more times.*a track shows/.test(await note()), await note());
  await key("Escape");
  const worn = await same();
  check("the way is faster on it", worn < 0.85 * wild, `${wild} min, then ${worn}`);
  await key("Escape");
  await js("document.querySelector('#test-state-name').value = 'Path check'");
  await button("Save");
  await until("[...document.querySelectorAll('.live button')].some((b) => b.textContent === 'Path check')", 10);
  await button("Back to the start");
  const none = await same();
  await key("Escape");
  await button("Path check");
  await pause(1500);
  await settled();
  const kept = await same();
  await key("Escape");
  check("the start has no path, the saved state keeps it", none === wild && kept === worn, `${none} and ${kept} min`);
  // (its own one: another window may have saved a state too)
  for (let i = 0; i < 2; i++) await js("document.querySelector('.live [aria-label=\"Delete Path check\"]')?.click()");
  await until("!document.querySelector('.live [aria-label=\"Delete Path check\"]')", 10);
  // getting lost: a beginner in the fog ends beside their point and nothing says so before; an
  // expert ends far nearer; on a clear day the beginner still drifts, far less
  const lost = async (skill: number, weather: string) => {
    await button("Back to the start");
    await js(`(() => { const e = document.querySelector('#hiking'); e.value = ${skill}; e.dispatchEvent(new Event('input')); document.querySelector('[data-weather=${weather}]').click(); })()`);
    await pause(800);
    await js("document.querySelector('.test-port').dispatchEvent(new CustomEvent('route', { detail: [78.9, 83.6] }))");
    await pause(500);
    await settled();
    const before = await note();
    await key("Enter");
    await until(`!(${walking})`, 40);
    await settled();
    const after = await note();
    // (once more with nothing left to undo would leave the test map)
    for (let i = 0; i < 4 && (await js(box)) === true; i++) await key("Escape");
    const m = /([\d.]+) (m|km) off/.exec(after);
    return { before, after, off: m ? Number(m[1]) * (m[2] === "km" ? 1000 : 1) : 0 };
  };
  const [green, expert, clear] = [await lost(0, "fog"), await lost(100, "fog"), await lost(0, "clear")];
  check("a beginner loses the line in the fog", /off the point aimed for/.test(green.after) && green.off > 150, green.after);
  check("nothing warns before the walk", !/off|line|drift/i.test(green.before), green.before);
  check("an expert keeps far nearer to it", expert.off < green.off / 2, expert.after || "on the point");
  check("on a clear day they still drift, far less", clear.off > 0 && clear.off < green.off / 2, `${clear.after || "on the point"}, ${green.off} m in the fog`);
  console.log(bad ? `movement check: FAILED, ${bad}` : "movement check: all passed");
  return bad ? 1 : 0;
}
