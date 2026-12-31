// The checks of Look, Observe and Analyse, and of the explorer's voice.
import { type BrowserWindow } from "electron";
import * as fs from "node:fs";
import { pressKey } from "./common";

/** Look, Observe and Analyse (--shot-test-look): the menu of a right click, what it refuses, the
 * time they take, what stops them, what they find and measure. A picture of each step is kept
 * beside the one of --shot. */
export async function checkLook(win: BrowserWindow, file: string): Promise<number> {
  const js = (s: string): Promise<unknown> => win.webContents.executeJavaScript(s);
  const pause = (ms: number) => new Promise((r) => setTimeout(r, ms));
  let bad = 0;
  const check = (what: string, ok: boolean, more = "") => {
    if (!ok) bad++;
    console.log(`${ok ? "ok    " : "FAILED"} ${what}${more ? ` (${more})` : ""}`);
  };
  const until = async (test: string, s: number) => {
    for (let i = 0; i < 20 * s; i++) {
      if ((await js(test)) === true) return true;
      await pause(50);
    }
    return false;
  };
  const key = async (k: string) => {
    await js(pressKey(k));
    await pause(300);
  };
  const picture = async (name: string) => fs.writeFileSync(file.replace(/\.png$/, `_${name}.png`), (await win.webContents.capturePage()).toPNG());
  const put = async (x: number, y: number) => {
    await js(`document.querySelector('.test-port').dispatchEvent(new CustomEvent('put', { detail: [${x}, ${y}] }))`);
    await pause(1500);
    await key("f");
    await pause(1200);
  };
  const slider = (i: number, v: number) => js(`(() => { const e = document.querySelectorAll('.live input[type=range]')[${i}]; e.value = ${v}; e.dispatchEvent(new Event('input')); })()`);
  // a real right click, so far from the middle of the map, where the explorer is
  const menu = async (dx: number, dy: number) => {
    const [x, y] = (await js("(() => { const r = document.querySelector('.test-port').getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()")) as [number, number];
    const p = { x: Math.round(x + dx), y: Math.round(y + dy), button: "right" as const, clickCount: 1 };
    win.webContents.sendInputEvent({ type: "mouseDown", ...p });
    win.webContents.sendInputEvent({ type: "mouseUp", ...p });
    return until("!document.querySelector('.look-menu').hidden", 3);
  };
  const row = (name: string) => `document.querySelector('.look-row[data-do=${name}]')`;
  const refused = async (name: string) => ((await js(`${row(name)}.getAttribute('aria-disabled') === 'true'`)) ? String(await js(`${row(name)}.querySelector('small').textContent`)) : "");
  const pick = (name: string) => js(`${row(name)}.click()`);
  const doing = "!document.querySelector('.look-doing').hidden";
  const said = async () => (await js("[...document.querySelectorAll('.seen-row')].map((e) => [e.dataset.id, e.children[1].textContent])")) as [string, string][];
  win.setContentSize(1600, 900);
  win.webContents.focus();

  // 480 m from a cave of the test map, too far for it to show by itself
  await slider(0, 196);
  await slider(1, 12);
  await put(79.77, 84.91);
  check("a right click opens the menu", await menu(14, 9));
  check("it lists what already works", String(await js("[...document.querySelectorAll('.look-row')].map((b) => b.dataset.do).join()")).startsWith("Look,Observe,Analyse,Build small,Build large"));
  check("Analyse says why not", (await refused("Analyse")) === "nothing to measure", await refused("Analyse"));
  await picture("menu");
  await key("Escape");
  check("Escape closes it", (await js("document.querySelector('.look-menu').hidden")) === true);
  await menu(-50, 75);
  check("beyond 40 m it tells the distance", /away, reaches 40 m/.test(await refused("Analyse")), await refused("Analyse"));
  await pick("Look");
  await until("!document.querySelector('.look-tip').hidden", 3);
  const seen = String(await js("document.querySelector('.look-tip').textContent"));
  check("Look says a line at once, kept with its ID", (await said()).length === 1 && (await said())[0][1] === seen, (await said()).join(": "));
  const [tx, ty] = (await js("(() => { const t = document.querySelector('.look-tip').getBoundingClientRect(), r = document.querySelector('.test-port').getBoundingClientRect(); return [t.left + t.width / 2 - r.left - r.width / 2, t.top - r.top - r.height / 2]; })()")) as [number, number];
  check("under the spot looked at", Math.abs(tx + 50) < 12 && ty > 75 && ty < 105, `${Math.round(tx)}, ${Math.round(ty)}`);
  await picture("look");

  // an Observe: left with Esc, then to its end
  await key("o");
  check("O starts an Observe", (await js(doing)) === true);
  await picture("observe");
  await key("Escape");
  check("Escape leaves it without a result", (await js(doing)) === false && (await said()).length === 1);
  const t = Date.now();
  await key("o");
  await until(`!(${doing})`, 12);
  const took = (Date.now() - t) / 1000;
  check("it lasts 5 seconds", took > 4.5 && took < 7, `${took.toFixed(1)} s`);
  const found = await said();
  check("it finds the cave", found.some((r) => r[0] === "LK-0187" || /cave|Cold air flows/.test(r[1])), found.map((r) => r.join(": ")).join(" | "));
  const metres = (await js("[...document.querySelectorAll('.seen-row small')].map((e) => { const m = /, ([\\d.]+) (k?)m /.exec(e.textContent); return m ? Number(m[1]) * (m[2] ? 1000 : 1) : 0; })")) as number[];
  check("the nearest first", found.length < 3 || (metres[0] <= metres[1] && metres[1] <= metres[2]), metres.join(", "));
  await picture("found");
  await key("o");
  await until(`!(${doing})`, 12);
  check("a second one finds nothing new", (await said())[0][0] === "LK-0086", (await said())[0].join(": "));
  await key("a");
  check("A opens the menu of the place under one's feet", (await js("document.querySelector('.look-where')?.textContent")) === "Here" && (await js("document.querySelector('.look-menu').hidden")) === false);
  await key("Escape");

  // near, it shows by itself
  await js("[...document.querySelectorAll('.live button')].find((b) => b.textContent.includes('Forget all')).click()");
  await pause(800);
  const none = (await said()).length;
  await put(79.52, 85.33);
  const near = await said();
  check("20 m from it, the cave shows by itself", none === 0 && near.length === 1 && near[0][0] === "LK-0018", near.map((r) => r.join(": ")).join(" | "));
  await picture("near");

  // walking stops for it, and moving leaves it
  await js("document.querySelector('.test-port').dispatchEvent(new CustomEvent('route', { detail: [79.60, 85.45] }))");
  await pause(1500);
  const walks = "document.querySelector('[data-button=Move]').getAttribute('aria-pressed') === 'true'";
  await js("document.querySelector('[data-button=Move]').click()");
  const went = await until(walks, 5);
  await key("o");
  check("an Observe stops the walk", went && (await js(walks)) === false && (await js(doing)) === true);
  await js("document.querySelector('[data-button=Move]').click()");
  await until(walks, 5);
  check("and moving leaves the Observe", (await js(walks)) === true && (await js(doing)) === false);
  await key("Escape");
  await key("Escape");
  await key("Escape");

  // the ice of the lake, in February
  await slider(0, 40);
  await put(81.39, 77.41);
  await menu(4, 4);
  check("Analyse is there on the ice", (await refused("Analyse")) === "", await refused("Analyse"));
  await picture("lake");
  await pick("Analyse");
  const a = Date.now();
  check("the ice takes its time", await until(doing, 3));
  await until(`!(${doing})`, 30);
  const long = (Date.now() - a) / 1000;
  const ice = (await said())[0];
  check("it lasts 20 seconds and gives the real ice", long > 18 && long < 23 && /^Ice about \d+ cm thick/.test(ice[1]), `${long.toFixed(1)} s, ${ice.join(": ")}`);
  await picture("ice");
  console.log(bad ? `${bad} failed` : "all as expected");
  return bad ? 1 : 0;
}

/** The thoughts, the status pop-ups and the Log (--shot-test-voices). A
 * picture of each step is kept beside the one of --shot. */
export async function checkVoices(win: BrowserWindow, file: string): Promise<number> {
  const js = (s: string): Promise<unknown> => win.webContents.executeJavaScript(s);
  const pause = (ms: number) => new Promise((r) => setTimeout(r, ms));
  let bad = 0;
  const check = (what: string, ok: boolean, more = "") => {
    if (!ok) bad++;
    console.log(`${ok ? "ok    " : "FAILED"} ${what}${more ? ` (${more})` : ""}`);
  };
  const until = async (test: string, s: number) => {
    for (let i = 0; i < 20 * s; i++) {
      if ((await js(test)) === true) return true;
      await pause(50);
    }
    return false;
  };
  const key = async (k: string) => {
    await js(pressKey(k));
    await pause(300);
  };
  const picture = async (name: string) => fs.writeFileSync(file.replace(/\.png$/, `_${name}.png`), (await win.webContents.capturePage()).toPNG());
  const put = async (x: number, y: number) => {
    await js(`document.querySelector('.test-port').dispatchEvent(new CustomEvent('put', { detail: [${x}, ${y}] }))`);
    await pause(700);
    await js(pressKey("f"));
  };
  const weather = (w: string) => js(`document.querySelector('[data-weather=${w}]').click()`);
  const slider = (i: number, v: number) => js(`(() => { const e = document.querySelectorAll('.live input[type=range]')[${i}]; e.value = ${v}; e.dispatchEvent(new Event('input')); })()`);
  const thinks = "!document.querySelector('.thought').hidden";
  const pops = "!document.querySelector('.status-pop').hidden";
  /** Where it is from the middle of the map, where the explorer is: middle, top, bottom, left. */
  const from = async (what: string) => (await js(`(() => { const t = document.querySelector('${what}').getBoundingClientRect(), r = document.querySelector('.test-port').getBoundingClientRect(), x = r.left + r.width / 2, y = r.top + r.height / 2; return [t.left + t.width / 2 - x, t.top - y, t.bottom - y, t.left - x].map(Math.round); })()`)) as number[];
  const set = async (name: string, label: string) => {
    await key("s");
    await js("[...document.querySelectorAll('.settings .tab')].find((b) => b.textContent === 'Texts').click()");
    await js(`[...document.querySelectorAll('[data-set=${name}] button')].find((b) => b.textContent === '${label}').click()`);
    await pause(200);
  };
  const rows = (cls: string) => js(`document.querySelectorAll('.gui-log ${cls}').length`).then(Number);
  win.setContentSize(1600, 900);
  win.webContents.focus();
  await slider(0, 196);
  await slider(1, 12);
  await put(77.77, 81.5);
  await pause(1500);
  await key("l");
  check("L opens the Log, still empty", (await js("document.querySelector('.gui-log').offsetHeight > 0 && document.querySelector('.gui-log .well').textContent === 'nothing yet'")) === true, String(await js("document.querySelector('.gui-log .well').textContent")));
  await key("l");
  check("and closes it", (await js("document.querySelector('.gui-log').offsetHeight")) === 0);

  // the start of an action: under its bar
  await set("thoughts", "Often");
  await key("Escape");
  await key("o");
  check("an Observe sets off a thought", await until(thinks, 5));
  await pause(600);
  const bar = await from(".look-doing");
  const below = await from(".thought");
  check("under the bar of the action", Math.abs(below[0] - bar[0]) < 4 && below[1] >= bar[2], `${bar}; ${below}`);
  await picture("action");
  await until(`document.querySelector('.look-doing').hidden && !(${thinks})`, 15);
  await set("thoughts", "Sometimes");
  await key("Escape");
  // (a new game: nothing said yet)
  await js("[...document.querySelectorAll('.live button')].find((b) => b.textContent === 'Back to the start').click()");
  await pause(1500);
  await put(77.77, 81.5);

  // rain: a thought over the cross, in 4 to 6 seconds
  await weather("rain");
  const t = Date.now();
  check("the rain sets off a thought", await until(thinks, 5));
  const line = String(await js("document.querySelector('.thought').textContent"));
  await pause(900);
  const [mid, , under] = await from(".thought");
  check("over the cross", Math.abs(mid) < 6 && under < -8 && under > -40, `${mid}, ${under}, ${line}`);
  check("without anything to fill in", !/[{}]/.test(line));
  await picture("thought");
  await until(`!(${thinks})`, 9);
  const took = (Date.now() - t) / 1000;
  check("it lasts 4 to 6 seconds", took > 3.8 && took < 7, `${took.toFixed(1)} s`);

  // off the lee of the forest onto a summit: a status, beside the cross
  await put(77.77, 81.05);
  check("a status that changes is told", await until(pops, 5));
  await pause(500);
  const [, top, bottom, left] = await from(".status-pop");
  check("beside the cross", left > 8 && left < 30 && top < 0 && bottom > 0, `${left}, ${top}, ${bottom}, ${await js("document.querySelector('.status-pop').textContent")}`);
  await picture("status");
  check("and no thought so soon", (await js(thinks)) === false);
  await key("l");
  check("the Log keeps both, with the ID of the thought", (await rows(".log-thought")) === 1 && (await rows(".log-status")) === 1 && /^PT-\d{4}$/.test(String(await js("document.querySelector('.log-thought small').textContent"))));
  check("the newest first", (await js("document.querySelector('.log-row').classList.contains('log-status')")) === true);
  check("the Log stays in the map", (await js("(() => { const l = document.querySelector('.gui-log').getBoundingClientRect(), r = document.querySelector('.test-port').getBoundingClientRect(); return l.left >= r.left && l.top >= r.top && l.right <= r.right && l.bottom <= r.bottom; })()")) === true);
  await picture("log");
  check("the column still fits, in another state", (await js("(() => { const c = document.querySelector('.test-box > .side'); return c.scrollHeight <= c.clientHeight + 2; })()")) === true);
  await key("Escape");
  check("Escape closes it", (await js("document.querySelector('.gui-log').hidden")) === true);

  // the outline and the letters
  const look = async () => String(await js("(() => { const c = getComputedStyle(document.querySelector('.set-thought .thought')); return [c.webkitTextStrokeWidth, c.fontWeight, c.fontStyle, c.fontSize, c.backgroundColor].join(' '); })()"));
  await set("popups", "On");
  const first = await look();
  check("a thick outline and medium italics at first", first.startsWith("4.6px 500 italic 13.5px"), first);
  await picture("settings");
  const all = [];
  for (const o of ["Thin", "Shade", "Strip", "Cream", "Tape", "Thick"]) all.push((await set("outline", o), await look()));
  for (const l of ["Upright", "Italic", "Light", "Bold", "Large"]) all.push((await set("letters", l), await look()));
  check("each choice changes them", new Set(all).size >= 9, all.join(" | "));
  console.log(bad ? `${bad} failed` : "all as expected");
  return bad ? 1 : 0;
}
