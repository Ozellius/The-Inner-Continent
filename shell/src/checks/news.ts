// The check of what is told over the player: finds, crossings, the edge of the screen.
import { type BrowserWindow } from "electron";
import * as fs from "node:fs";
import { pressKey } from "./common";

/** What happens is told, wherever the explorer is on the screen (--shot-test-news): a menu that a
 * click only closes, the Legend's symbols, a stream crossed, a discovery, the border arrow.
 * With --shot-test-finds: the marks of crossings are on the water drawn, and an Observe tells of
 * what it finds out of the screen. */
export async function checkNews(win: BrowserWindow, file: string, finds = false): Promise<number> {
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
  const send = (name: string, x: number, y: number) => js(`document.querySelector('.test-port').dispatchEvent(new CustomEvent('${name}', { detail: [${x}, ${y}] }))`);
  const put = async (x: number, y: number) => {
    await send("put", x, y);
    await pause(700);
    await key("f");
  };
  const click = async (dx: number, dy: number, button: "left" | "right" = "left") => {
    const [x, y] = (await js("(() => { const r = document.querySelector('.test-port').getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()")) as [number, number];
    const p = { x: Math.round(x + dx), y: Math.round(y + dy), button, clickCount: 1 };
    win.webContents.sendInputEvent({ type: "mouseDown", ...p });
    win.webContents.sendInputEvent({ type: "mouseUp", ...p });
    await pause(500);
  };
  const menu = "!document.querySelector('.look-menu').hidden";
  const route = "!document.querySelector('.gui-route').hidden";
  const pops = "!document.querySelector('.news-pop').hidden";
  const text = () => js("document.querySelector('.news-pop').innerText").then((t) => String(t).replace(/\s+/g, " "));
  win.setContentSize(1600, 900);
  win.webContents.focus();
  await js("(() => { for (const [i, v] of [[0, 196], [1, 12]]) { const e = document.querySelectorAll('.live input[type=range]')[i]; e.value = v; e.dispatchEvent(new Event('input')); } })()");
  const done = () => (console.log(bad ? `${bad} failed` : "all as expected"), bad ? 1 : 0);
  if (finds) {
    // the mark of a crossing is on the water that the map draws (user, 31 Dec)
    /** How many of the pixels round a point of the map are water. */
    const blue = (image: Electron.NativeImage, left: number, top: number, [x, y]: [number, number]) => {
      const [b, size] = [image.toBitmap(), image.getSize()];
      const k = size.width / 1600;
      let n = 0;
      for (let j = -2; j <= 2; j++)
        for (let i = -2; i <= 2; i++) {
          const o = 4 * (Math.round((top + y + j) * k) * size.width + Math.round((left + x + i) * k));
          if (b[o] > b[o + 2] + 25 && b[o] > b[o + 1] + 4) n++;
        }
      return n;
    };
    for (const [name, x, y, dx, dy] of [["screen", 78.21, 84.45, 0.2, -0.06], ["second", 77.52, 82.57, 0.18, 0.01], ["third", 74.27, 84.97, 0.18, 0], ["fourth", 76.06, 85.1, 0.18, 0], ["fifth", 80.88, 77.12, 0.18, 0]] as const) {
      await put(x, y);
      await pause(700);
      const [left, top] = (await js("(() => { const r = document.querySelector('.test-port .paper-grid').getBoundingClientRect(); return [r.left, r.top]; })()")) as [number, number];
      win.webContents.invalidate();
      const plain = await win.webContents.capturePage();
      await send("route", x + dx, y + dy);
      await pause(1200);
      const fords = JSON.parse(String((await js("document.querySelector('.test-port .paper-grid').dataset.fords")) ?? "[]")) as [number, number][];
      const wet = fords.map((c) => blue(plain, left, top, c));
      check(`a crossing is marked on the water (${name})`, fords.length > 0 && wet.every((n) => n >= 5), `${fords.map((c) => c.map(Math.round).join()).join(" ")}: ${wet.join()} of 25`);
      await picture(`ford_${name}`);
      await key("Escape");
    }

    // an Observe that finds something far off the screen tells it just the same (user, 31 Dec)
    for (const [name, x, y, closer] of [["wall", 75.732, 78.615, 0], ["hot spring", 73.798, 76.909, 0], ["cave", 79.96, 85.31, 1], ["crystal", 73.01, 76.51, 2]] as const) {
      await put(x, y);
      for (let i = 0; i < closer; i++) await key("+");
      await pause(600);
      await until(`!(${pops})`, 8);
      await key("o");
      const told = await until(pops, 12);
      const said = await text();
      const row = String(await js("document.querySelector('.seen-row small')?.textContent"));
      const m = Number(/, ([0-9.]+) k?m /.exec(row)?.[1]) * (/ km /.test(row) ? 1000 : 1);
      // (its distance is over what the map shows on that side)
      const half = (await js("(() => { const c = document.querySelector('.test-port .paper-grid'); return Math.max(c.clientWidth, c.clientHeight) / 2; })()")) as number;
      const px = m * 0.833 * 2 ** closer;
      check(`an Observe tells of a ${name} out of the screen`, told && /^Discovery! ×\d+$/.test(said) && px > half * 0.95, `${said}, ${row}, ${Math.round(px)} px away, the map ${Math.round(half)} px each way`);
      // (it fades in: it must become plain to read, inside the map, and stay for a while)
      const plain = "(() => { const e = document.querySelector('.news-pop'), r = e.getBoundingClientRect(), m = document.querySelector('.test-port').getBoundingClientRect(); return !e.hidden && +getComputedStyle(e).opacity > 0.95 && r.width > 60 && r.left >= m.left && r.right <= m.right && r.top >= m.top && r.bottom <= m.bottom; })()";
      const read = await until(plain, 2);
      await pause(1500);
      check("and it can be read for a while", read && (await js(plain)) === true);
      await picture(`observe_${name.replaceAll(" ", "_")}`);
      for (let i = 0; i < closer; i++) await key("-");
      await until(`!(${pops})`, 8);
    }
    // (what was found has its sign on the map from then on)
    await picture("found_crystal");
    return done();
  }
  await put(78.2, 84.44);
  await pause(1200);

  // the first click out of a menu only closes it (user, 31 Dec)
  await click(120, -90, "right");
  check("a right click opens the menu", await until(menu, 3));
  await click(-60, -120);
  check("a click elsewhere closes it, and draws no way", (await js(menu)) === false && (await js(route)) === false);
  await click(-60, -120);
  check("the next one does", await until(route, 3));
  await key("Escape");
  await key("n");
  await click(120, -90, "right");
  await until(menu, 3);
  await click(-60, -120);
  check("nor does it write, with the pen in hand", (await js(menu)) === false && (await js("document.querySelector('.pen-paper').hidden")) === true);
  await key("Escape");

  // the Legend: colours and symbols, no piece of the map
  await send("route", 78.4, 84.38);
  await pause(1200);
  await key("k");
  await pause(900);
  const rows = (await js("[...document.querySelectorAll('.legend-row')].map((r) => r.textContent)")) as string[];
  check("the Legend has only symbols and colours", rows.length > 8 && (await js("!document.querySelector('.legend canvas, .legend img') && [...document.querySelectorAll('.legend-row')].every((r) => r.querySelector('svg'))")) === true, `${rows.length} rows`);
  check("and the crossing of the way drawn", rows.includes("stream to wade on your way"), rows.join(", "));
  await picture("legend");
  await js("document.querySelector('.legend').style.maxHeight = 'none'");
  await pause(200);
  await picture("legend_all");
  await js("document.querySelector('.legend').style.maxHeight = ''");
  await key("k");

  // a stream on the way
  await picture("way");
  await key("Enter");
  check("the stream crossed is told", (await until(pops, 40)) && /^Stream crossing \w+( \w+)?, \d+ min$/.test(await text()), await text());
  await pause(500);
  const at = (await js("(() => { const t = document.querySelector('.news-pop').getBoundingClientRect(), r = document.querySelector('.test-port').getBoundingClientRect(); return [t.left + t.width / 2 - r.left, t.bottom - r.top, r.width, r.height]; })()")) as number[];
  check("near the explorer, without an arrow", at[0] > 100 && at[0] < at[2] - 100 && (await js("document.querySelector('.out-arrow').hidden")) === true, at.map(Math.round).join());
  await picture("crossing");
  await until(`!(${route})`, 60);
  await key("l");
  check("the Log keeps it", (await js("[...document.querySelectorAll('.gui-log .log-event')].filter((r) => /Crossed a stream, [0-9.]+ m wide/.test(r.textContent)).length")) === 1, String(await js("[...document.querySelectorAll('.gui-log .log-event')].map((r) => r.textContent).join(' | ')")));
  await key("l");

  // a cave that shows by itself
  await send("put", 75.64, 83.13);
  check("a discovery is told, with how many", (await until(pops, 5)) && /^Discovery! ×\d+$/.test(await text()), await text());
  await key("f");
  await pause(300);
  await picture("discovery");
  const level = await js("getComputedStyle(document.querySelector('.news-pop')).color");
  const others = (await js("['strong', 'help', 'info', 'watch', 'hinder', 'harm', 'crit'].map((l) => { const e = document.createElement('i'); e.className = 'status-pop lv-' + l; document.querySelector('.voices').append(e); const c = getComputedStyle(e).color; e.remove(); return c; })")) as string[];
  check("in a colour of its own", !others.includes(String(level)), String(level));
  await until(`!(${pops})`, 6);

  // the explorer out of the screen: at the border, with an arrow to them
  await put(77.0, 81.0);
  const looks = "(() => { const r = document.querySelector('.test-port').getBoundingClientRect(), b = document.querySelector('.look-doing').getBoundingClientRect(), a = document.querySelector('.out-arrow svg').getBoundingClientRect(); const over = [...document.querySelector('.gui').children].map((e) => e.getBoundingClientRect()).filter((q) => q.width && q.width * q.height < 0.6 * r.width * r.height).some((q) => [a, b].some((p) => p.left < q.right && q.left < p.right && p.top < q.bottom && q.top < p.bottom)); return [document.querySelector('.out-arrow').hidden, a.left + a.width / 2 - r.left, a.top + a.height / 2 - r.top, Math.min(a.left - r.left, r.right - a.right, b.left - r.left, r.right - b.right, a.top - r.top, r.bottom - a.bottom, b.top - r.top, r.bottom - b.bottom), over, r.width, r.height, Number(/rotate\\(([-0-9.e]+)rad/.exec(document.querySelector('.out-arrow').style.transform)?.[1])]; })()";
  for (const [name, dx, dy] of [["left", 1.6, 0.2], ["right", -1.6, 0.1], ["top", 0.3, 1.2], ["bottom", -0.2, -1.2], ["corner", 1.5, 1.1]] as const) {
    await send("look", 77 + dx, 81 + dy);
    await pause(300);
    await key("o");
    await until("!document.querySelector('.look-doing').hidden", 3);
    await pause(400);
    const [hidden, x, y, room, over, w, h, turn] = (await js(looks)) as [boolean, number, number, number, boolean, number, number, number];
    // (the way from the middle of the screen to them)
    const wanted = Math.atan2(-dy, -dx);
    const off = Math.abs(Math.atan2(Math.sin(turn - wanted), Math.cos(turn - wanted)));
    check(`out of the screen, ${name}: an arrow at the border to them, clear of the boxes`, !hidden && room >= 5 && !over && off < 0.02, `arrow at ${Math.round(x)}, ${Math.round(y)} of ${Math.round(w)} by ${Math.round(h)}, ${room.toFixed(0)} px free, ${off.toFixed(3)} rad off${over ? ", over a box" : ""}`);
    await picture(name);
    await key("Escape");
    await pause(200);
  }
  await key("f");
  await pause(300);
  await key("o");
  await pause(500);
  check("back on the screen: no arrow", (await js("document.querySelector('.out-arrow').hidden")) === true);
  await key("Escape");
  console.log(bad ? `${bad} failed` : "all as expected");
  return bad ? 1 : 0;
}
