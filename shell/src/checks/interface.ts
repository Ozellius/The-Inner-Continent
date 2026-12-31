// The check of the game's interface at several window sizes.
import { type BrowserWindow } from "electron";
import * as fs from "node:fs";
import * as path from "node:path";
import { argValue, pressKey } from "./common";

// --shot-test-ui (with --shot-test): the game's interface over the test map at several window
// sizes: no box may cover another nor leave the map, and its keys must do what they say.
export async function checkGameUi(win: BrowserWindow): Promise<number> {
  const js = (s: string): Promise<unknown> => win.webContents.executeJavaScript(s);
  const pause = (ms = 300) => new Promise((r) => setTimeout(r, ms));
  let bad = 0;
  const check = (what: string, ok: boolean, more = "") => {
    if (!ok) bad++;
    console.log(`${ok ? "ok    " : "FAILED"} ${what}${ok ? "" : ` ${more}`}`);
  };
  const key = async (k: string) => {
    await js(pressKey(k));
    await pause();
  };
  const press = async (label: string) => {
    await js(`document.querySelector('[data-button="${label}"]').click()`);
    await pause();
  };
  const faults = `(() => {
    const r = (e) => e.getBoundingClientRect(), m = r(document.querySelector('.test-map')), out = [];
    const all = [...document.querySelectorAll('.gui .box, .test-fold')].filter((e) => !e.hidden);
    for (const [i, e] of all.entries()) {
      const a = r(e);
      if (a.left < m.left - 1 || a.top < m.top - 1 || a.right > m.right + 1 || a.bottom > m.bottom + 1) out.push(e.className + ' leaves the map');
      for (const o of all.slice(i + 1)) {
        const b = r(o);
        if (a.left < b.right - 1 && b.left < a.right - 1 && a.top < b.bottom - 1 && b.top < a.bottom - 1) out.push(e.className + ' covers ' + o.className);
      }
    }
    const side = document.querySelector('.test-box > .side');
    if (side.scrollHeight > side.clientHeight + 2) out.push('the column scrolls by ' + (side.scrollHeight - side.clientHeight) + ': ' + [...side.children].map((e) => (e.className || e.tagName) + ' ' + e.offsetHeight).join(', ') + ' ' + document.querySelector('.test-box .about').innerText.replace(/\\s+/g, ' '));
    for (const e of document.querySelectorAll('.gui .gui-rows dd')) if (e.scrollWidth > e.clientWidth + 1) out.push(e.textContent + ' is cut');
    // (the key of a button stands over its corner; its name must fit inside the edges)
    for (const e of document.querySelectorAll('.gui .key-btn')) {
      const name = e.querySelector(':scope > span:not(.key)'), k = e.querySelector('.key');
      if (!name) continue;
      const [a, b] = [r(e), r(name)], edge = e.clientLeft * a.width / e.offsetWidth;
      if (name.scrollWidth > name.clientWidth + 1 && getComputedStyle(name).display !== 'inline' || b.left < a.left + edge - 1 || b.right > a.right - edge + 1) out.push(name.textContent + ' is cut');
      if (k && (r(k).left < a.left || r(k).right > a.right + 1 || r(k).top < a.top - 1)) out.push('the key of ' + name.textContent + ' leaves its button');
    }
    // the map is drawn, all over its place (asked of its canvas: right after a change of size, a
    // picture of an off-screen window lacks it, an ordinary window does not)
    const c = [...document.querySelectorAll('.test-port > canvas')].find((e) => e.width > 300), s = document.createElement('canvas');
    s.width = s.height = 16;
    const g = s.getContext('2d');
    g.drawImage(c, 0, 0, 16, 16);
    const dark = [...g.getImageData(0, 0, 16, 16).data].filter((v, i) => i % 4 === 1 && v < 60).length;
    if (dark > 8) out.push('the map is black at ' + dark + ' places of 256');
    if (r(c).width < c.parentElement.clientWidth - 2 || r(c).height < c.parentElement.clientHeight - 2) out.push('the map does not fill its place');
    return out.join('; ');
  })()`;
  // (with a way drawn, so that the Route box is there too)
  await js("document.querySelector('.test-port').dispatchEvent(new CustomEvent('route', { detail: [77.13, 85.85] }))");
  await pause(1500);
  for (const [w, h, size] of [[1920, 1080, 1], [1600, 900, 1], [1536, 864, 1], [1366, 768, 1], [1280, 800, 1], [1280, 720, 1], [1920, 1080, 1.3], [1280, 800, 1.3]] as const) {
    win.setContentSize(w, h);
    win.webContents.setZoomFactor(size);
    for (const folded of [false, true]) {
      await pause(500);
      const f = String(await js(faults));
      check(`${w} x ${h}, size ${Math.round(size * 100)} %, column ${folded ? "folded" : "open"}`, f === "", f);
      await key("X");
    }
  }
  check("the Route box is among them", (await js("document.querySelector('.gui-route').hidden")) === false);
  await key("Escape");
  win.webContents.setZoomFactor(1);
  await pause();
  const place = () => js("document.querySelector('.test-port .paper-layer').style.transform");
  const bar = () => js("document.querySelector('.gui-scale').textContent + document.querySelector('.gui-scale i').style.width");
  const folded = () => js("document.querySelector('.test-box').classList.contains('folded')");
  await key("F");
  const [p0, b0] = [await place(), await bar()];
  await press("Centre");
  check("Centre moves the map to the explorer", (await place()) !== p0);
  const b1 = await bar();
  await press("Zoom");
  const b2 = await bar();
  check("Zoom comes closer", b2 !== b1 && b1 !== b0);
  await js("document.querySelector('[data-button=Zoom]').dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true }))");
  await pause();
  check("a right click on Zoom goes back", (await bar()) === b1);
  // the four zooms (user, 26 Dec): no other, and the wheel stops at the last
  const bars = new Set<string>();
  for (const k of ["-", "-", "-", "-", "-", "+", "+", "+", "+", "+"]) {
    await key(k);
    bars.add(String(await bar()));
  }
  check("the map has four zooms", bars.size === 4, [...bars].join(", "));
  await js("document.querySelector('[data-button=Legend]').click()");
  await pause();
  const rows = Number(await js("document.querySelectorAll('.legend-row').length"));
  check("Legend lists what is in view", rows >= 6 && (await js("[...document.querySelectorAll('.legend h4')][0].textContent")) === "This region", `${rows} rows`);
  await js("document.querySelector('[data-button=Legend]').click()");
  check("and closes", (await js("document.querySelector('.gui-key').offsetHeight")) === 0);
  await key("f");
  const p1 = await place();
  const later = Number(await js("(() => { const l = [...document.querySelectorAll('.gui [aria-disabled=true]')]; l.forEach((b) => b.click()); return l.filter((b) => /^Comes with M/.test(b.title)).length; })()"));
  await pause();
  check("the greyed buttons do nothing and say when they come", later === 6 && (await place()) === p1 && (await js("document.querySelector('.settings')")) === null, String(later));
  await key("X");
  check("X folds the column and the tabs", (await folded()) === true && (await js("document.querySelector('.sb-tabs').offsetHeight + document.querySelector('.test-box > .side').offsetHeight")) === 0);
  await key("Escape");
  check("Escape brings them back", (await folded()) === false && Number(await js("document.querySelector('.sb-tabs').offsetHeight")) > 0);
  const chips = String(await js("[...document.querySelectorAll('.gui [data-act]')].map((b) => b.querySelector('.key').textContent).join(' ')"));
  check("every button shows its key", chips.split(" ").length === 16 && new Set(chips.split(" ")).size === 16, chips);
  await key("k");
  const listed = () => js("document.querySelector('.gui-key').offsetHeight > 0");
  const opened = await listed();
  await key("k");
  check("K opens and closes the Legend", opened === true && (await listed()) === false);
  await key("s");
  check("Settings opens the settings", (await js("document.querySelector('.settings') !== null")) === true);
  await key("Escape");

  // the boxes moved by hand, with a real mouse
  win.webContents.focus();
  const boxAt = async (cls: string) => (await js(`(() => { const r = document.querySelector('.gui-${cls}').getBoundingClientRect(), m = document.querySelector('.gui').getBoundingClientRect(); return { x: r.left - m.left, y: r.top - m.top, w: r.width, h: r.height, W: m.width, H: m.height, X: r.left, Y: r.top }; })()`)) as Record<"x" | "y" | "w" | "h" | "W" | "H" | "X" | "Y", number>;
  const near = (a: number, b: number) => Math.abs(a - b) <= 1.5;
  const mouse = (type: "mouseDown" | "mouseMove" | "mouseUp", x: number, y: number) => win.webContents.sendInputEvent({ type, x: Math.round(x), y: Math.round(y), button: "left", clickCount: 1 });
  /** Drags a box; the mouse stays in the window. */
  const drag = async (cls: string, toX: number, toY: number) => {
    const b = await boxAt(cls);
    const [x, y] = [b.X + b.w / 2, b.Y + b.h / 2];
    const inside = (v: number, max: number) => Math.max(3, Math.min(v, max - 3));
    const [dx, dy] = [inside(x + toX, b.X - b.x + b.W) - x, inside(y + toY, b.Y - b.y + b.H) - y];
    mouse("mouseDown", x, y);
    for (let i = 1; i <= 8; i++) {
      mouse("mouseMove", x + (dx * i) / 8, y + (dy * i) / 8);
      await pause(30);
    }
    mouse("mouseUp", x + dx, y + dy);
    await pause();
  };
  const moving = () => js("document.querySelector('.gui').classList.contains('moving')");
  const button = async (label: string) => {
    await js(`[...document.querySelectorAll('.settings button, .gui-moving button')].find((b) => b.textContent.startsWith('${label}')).click()`);
    await pause();
  };
  const said = () => js("document.querySelector('.moving-note').textContent").then(String);
  win.setContentSize(1600, 900);
  await pause(800);
  const start = { cond: await boxAt("cond"), legend: await boxAt("legend"), env: await boxAt("env"), act: await boxAt("act") };
  await press("Settings");
  await button("Move the boxes");
  check("Move the boxes closes the settings and starts", (await moving()) === true && (await js("document.querySelector('.settings')")) === null);
  const still = await place();
  await drag("cond", -420, 300);
  const c = await boxAt("cond");
  check("a box follows the mouse", Math.abs(c.x - start.cond.x + 420) <= 9 && Math.abs(c.y - 300) <= 9, JSON.stringify([start.cond, c]));
  await drag("cond", start.cond.x - c.x - 6, -100);
  const c2 = await boxAt("cond");
  check("it snaps to the side", near(c2.x, start.cond.x), JSON.stringify([start.cond, c2]));
  await drag("env", 3000, 3000);
  const [env, legend] = [await boxAt("env"), await boxAt("legend")];
  check("a box stays on the map", near(env.x + env.w, env.W) && near(env.y + env.h, env.H), JSON.stringify(env));
  check("Legend follows Surroundings", near(legend.x, env.x) && near(legend.y + legend.h + 4 * (env.w / 238), env.y), JSON.stringify([env, legend]));
  check("boxes on top of each other are named", /^On top of each other: .*Surroundings/.test(await said()) && (await said()).includes("Buttons"), await said());
  await drag("env", -500, -250);
  check("and no longer once they are apart", (await said()).startsWith("Drag"), await said());
  check("the map waits meanwhile", (await place()) === still);
  const press2 = async (keyCode: string, times = 1) => {
    for (let i = 0; i < times; i++) {
      win.webContents.sendInputEvent({ type: "keyDown", keyCode });
      win.webContents.sendInputEvent({ type: "keyUp", keyCode });
      await pause(60);
    }
  };
  const e0 = await boxAt("env");
  await press2("Left", 4);
  await press2("Up", 2);
  const e1 = await boxAt("env");
  const k = e0.w / 238;
  check("the arrow keys move the box chosen", near(e0.x - e1.x, 20 * k) && near(e0.y - e1.y, 10 * k), JSON.stringify([e0, e1]));
  if (argValue("shot-moving")) fs.writeFileSync(path.resolve(argValue("shot-moving") as string), (await win.webContents.capturePage()).toPNG());
  await press2("Tab");
  check("Tab goes to the next box", (await js("document.activeElement.getAttribute('aria-label')")) === "Legend");
  await press2("Escape");
  check("Escape ends it, back in the settings", (await moving()) === false && (await js("document.querySelector('.settings') !== null")) === true);
  await key("Escape");
  check("the keys of the map work again", (await js("document.querySelectorAll('[inert]').length")) === 0);
  for (const [w, h] of [[1920, 1080], [1280, 720], [1600, 900]]) {
    win.setContentSize(w, h);
    await pause(800);
    const out = await js(`(() => { const m = document.querySelector('.gui').getBoundingClientRect(); return [...document.querySelectorAll('.gui > .box')].filter((e) => { const a = e.getBoundingClientRect(); return a.width && (a.left < m.left - 1 || a.top < m.top - 1 || a.right > m.right + 1 || a.bottom > m.bottom + 1); }).map((e) => e.className).join(); })()`);
    check(`the moved boxes stay on a page of ${w} x ${h}`, out === "", String(out));
  }
  const kept = JSON.stringify(await js("JSON.parse(localStorage.getItem('settings')).places"));
  check("the places are kept", kept.includes("cond") && kept.includes("env") && !kept.includes("legend"), kept);
  await press("Settings");
  await button("Reset places");
  await key("Escape");
  await pause();
  const back = { cond: await boxAt("cond"), legend: await boxAt("legend"), env: await boxAt("env"), act: await boxAt("act") };
  check("Reset places puts them back", JSON.stringify(back) === JSON.stringify(start), JSON.stringify([start, back]));
  console.log(bad ? `game interface check: FAILED, ${bad}` : "game interface check: all passed");
  return bad ? 1 : 0;
}
