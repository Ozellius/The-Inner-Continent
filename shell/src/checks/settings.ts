// The check of the settings window.
import { type BrowserWindow } from "electron";
import { reloadPage } from "./common";

// --shot-settings-check (with --shot): works the settings window with real key and mouse events
// and prints what fails: opening, colours, size, keyboard, keeping, defaults, closing.
export async function checkSettings(win: BrowserWindow): Promise<number> {
  const js = (s: string): Promise<unknown> => win.webContents.executeJavaScript(s);
  const pause = (ms = 200) => new Promise((r) => setTimeout(r, ms));
  const key = async (keyCode: string) => {
    win.webContents.sendInputEvent({ type: "keyDown", keyCode });
    if (keyCode.length === 1) win.webContents.sendInputEvent({ type: "char", keyCode });
    win.webContents.sendInputEvent({ type: "keyUp", keyCode });
    await pause();
  };
  const click = async (sel: string) => {
    const at = (await js(`(() => { const r = document.querySelector(${JSON.stringify(sel)}).getBoundingClientRect();
      return [r.left + r.width / 2, r.top + r.height / 2]; })()`)) as [number, number];
    const f = win.webContents.getZoomFactor();
    const p = { x: Math.round(at[0] * f), y: Math.round(at[1] * f), button: "left" as const, clickCount: 1 };
    win.webContents.sendInputEvent({ type: "mouseDown", ...p });
    win.webContents.sendInputEvent({ type: "mouseUp", ...p });
    await pause();
  };
  const css = (name: string) => js(`document.documentElement.style.getPropertyValue('--${name}')`);
  const open = () => js("document.querySelector('.settings') !== null");
  let bad = 0;
  const check = (what: string, ok: boolean) => {
    if (!ok) bad++;
    console.log(`${ok ? "ok    " : "FAILED"} ${what}`);
  };
  win.webContents.focus();
  const [gold, casing] = [await css("text"), await css("box")];
  // the whole menu with the keyboard alone: the arrows to an entry, Enter opens it, Tab to the
  // pages, the arrows from page to page, Enter on a key and then the new one
  const enter = async () => {
    win.webContents.sendInputEvent({ type: "keyDown", keyCode: "Enter" });
    win.webContents.sendInputEvent({ type: "char", keyCode: "\r" });
    win.webContents.sendInputEvent({ type: "keyUp", keyCode: "Enter" });
    await pause();
  };
  const focused = async () => String(await js("(() => { const e = document.activeElement; return (e.ariaLabel ?? e.querySelector('.label')?.textContent ?? e.textContent).trim(); })()"));
  const reach = async (keyCode: string, name: string) => {
    for (let i = 0; i < 40 && (await focused()) !== name; i++) {
      win.webContents.sendInputEvent({ type: "keyDown", keyCode });
      win.webContents.sendInputEvent({ type: "keyUp", keyCode });
      await pause(30);
    }
    return (await focused()) === name;
  };
  check("the arrows go through every entry of the menu", (await reach("Down", "Sandbox")) && (await reach("Down", "New game")) && (await reach("Up", "Settings")));
  await enter();
  check("Enter opens the settings", (await open()) === true);
  check("Tab reaches the pages", await reach("Tab", "Interface"));
  const pageShown = async () => String(await js("document.querySelector('.set-page:not([hidden])').ariaLabel"));
  await key("Right");
  const second = await pageShown();
  await key("Right");
  const third = await pageShown();
  await key("Right");
  const fourth = await pageShown();
  await key("Right");
  check("the arrows turn the pages", second === "Map" && third === "Signs" && fourth === "Texts" && (await pageShown()) === "Keys");
  const rigKey = () => js("document.querySelector('[data-rebind=rig]').textContent");
  check("Tab reaches a key", await reach("Tab", "Key of Rig"));
  await enter();
  await key("z");
  check("Enter and a key change it", (await rigKey()) === "Z");
  check("Tab reaches the default values", await reach("Tab", "Default values"));
  await enter();
  check("which bring the key back", (await rigKey()) === "R");
  check("Tab reaches Close", await reach("Tab", "CloseEsc"));
  await enter();
  check("which closes the settings, back on their entry", (await open()) === false && (await focused()) === "Settings");
  await key("s");
  check("S opens the settings", (await open()) === true);
  await click("[data-set=text] button:nth-child(5)");
  check("a text colour applies", (await css("text")) === "#86dfe4" && gold === "#f7cf46");
  await click("[data-set=border] button:nth-child(4)");
  check("a border colour redraws the casing", (await css("box")) !== casing);
  await click("[data-set=tape] button:nth-child(7)");
  check("a dark label takes light letters", (await css("tape-ink")) === "#f7f4ea");
  const turn = async (n: number) => {
    await click(`.set-tabs button:nth-child(${n})`);
  };
  const font = async () => String(await js("getComputedStyle(document.body).fontFamily"));
  const plex = await font();
  await click("[data-set=font] button:nth-child(4)");
  await js("document.fonts.ready.then(() => 1)");
  check("another interface font is loaded and applies", plex.startsWith('"IBM Plex Mono"') && (await font()).startsWith('"Share Tech Mono"') && (await js("document.fonts.check('12px \"Share Tech Mono\"') && [...document.fonts].some((f) => f.family.includes('Share Tech') && f.status === 'loaded')")) === true);
  check("the boxes cannot be moved from the title screen", (await js("[...document.querySelectorAll('.settings button')].find((b) => b.textContent === 'Move the boxes').ariaDisabled")) === "true");
  await turn(2);
  await click("[data-set=shadows] button:nth-child(2)");
  const cast = async () => (await js("JSON.parse(localStorage.getItem('settings')).shadows")) === "cast";
  check("the map shadows can be cast", await cast());
  const shading = () => js("JSON.parse(localStorage.getItem('settings')).skyShade");
  const first = await shading();
  await click("[data-set=skyShade] button:nth-child(2)");
  check("the depth shading is off at first and can be chosen", first === "off" && (await shading()) === "half");
  const lit = async () => js("JSON.parse(localStorage.getItem('settings')).sunlit");
  const before = await lit();
  await click("[data-set=sunlit] button:nth-child(2)");
  check("the sunlit slopes are on at first and can be left out", before === "on" && (await lit()) === "off");
  await js("(() => { const e = [...document.querySelectorAll('input.size')].at(-1); e.value = 150; e.dispatchEvent(new Event('input')); })()");
  check("the ground's colours take another strength", (await css("vivid")) === "1.5");
  const kept = async (k: string) => js(`JSON.parse(localStorage.getItem('settings')).${k}`);
  const inkOff = () => js("document.querySelector('[data-set=fogInk]').parentElement.inert");
  check("without a pattern its colour waits", (await inkOff()) === true);
  await click("[data-set=fog] button:nth-child(6)");
  await click("[data-set=fogPattern] button:nth-child(4)");
  check("a pattern lets its colour be chosen", (await inkOff()) === false);
  await click("[data-set=fogInk] button:nth-child(6)");
  const fog = async () => `${await kept("fog")} ${await kept("fogPattern")} ${await kept("fogInk")}`;
  check("the fog of war takes a colour, a pattern and its colour", (await fog()) === "#3c444c dots #e8762c");
  await js("(() => { const i = document.querySelector('[data-set=text] input'); i.value = '#202020'; i.dispatchEvent(new Event('change')); })()");
  check("a text colour too dark is made lighter", (await css("text")) !== "#202020");
  // the keys: Stats takes O, so Observe takes C; Escape leaves a key as it is
  await turn(5);
  const keys = () => js("[...document.querySelectorAll('.set-key .key-btn')].map((b) => b.textContent).join(' ')").then(String);
  const first3 = await keys();
  await click("[data-rebind=stats]");
  await key("o");
  const swapped = await keys();
  check("a key taken is swapped", swapped === first3.replace(" O ", " # ").replace(" C ", " O ").replace(" # ", " C ") && String(await js("document.querySelector('.set-note').textContent")).startsWith("Observe had this key"));
  await click("[data-rebind=rig]");
  await key("Escape");
  check("Escape leaves a key as it is", (await keys()) === swapped && (await open()) === true);
  await click("[data-rebind=rig]");
  await key("Tab");
  check("Tab cannot be a key", (await keys()) === swapped && String(await js("document.querySelector('.set-note').textContent")).includes("cannot be used"));
  await key("9");
  check("a free key is taken", (await keys()) === swapped.replace(" R ", " 9 "));
  const mine = await keys();
  await turn(1);
  await js("document.querySelector('input.size').focus()");
  for (let i = 0; i < 2; i++) await key("Right");
  check("the arrow keys change the size by 5 %", Math.abs(win.webContents.getZoomFactor() - 1.1) < 0.001);
  for (let i = 0; i < 6; i++) await key("Right");
  check("the size stops at 130 %", Math.abs(win.webContents.getZoomFactor() - 1.3) < 0.001);
  const inside = await js("(() => { const r = document.querySelector('.settings').getBoundingClientRect(); return r.left >= 0 && r.top >= 0 && r.right <= innerWidth && r.bottom <= innerHeight; })()");
  check("the window fits at 130 %", inside === true);
  await key("x");
  check("the keys of the screen behind are held", (await open()) === true && (await js("document.querySelector('.menu') !== null")) === true);
  await key("Escape");
  check("Escape closes them", (await open()) === false && (await js("document.querySelector('.menu') !== null")) === true);
  await js("window.beforeReload = true");
  await reloadPage(win);
  check("the page is loaded again", (await js("window.beforeReload === undefined && window.gameStatus === 'ready'")) === true);
  check("the choices are kept", (await cast()) && (await fog()) === "#3c444c dots #e8762c" && (await font()).startsWith('"Share Tech Mono"') && (await css("tape-ink")) === "#f7f4ea" && Math.abs(win.webContents.getZoomFactor() - 1.3) < 0.001);
  await key("s");
  check("the changed keys are kept", (await keys()) === mine);
  const inside2 = [];
  for (const n of [1, 2, 3, 4, 5]) {
    await turn(n);
    inside2.push(await js("(() => { const r = document.querySelector('.settings').getBoundingClientRect(); return r.left >= 0 && r.top >= 0 && r.right <= innerWidth && r.bottom <= innerHeight; })()"));
  }
  check("every page fits at 130 %", inside2.every((v) => v === true));
  await turn(1);
  await click(".set-foot button");
  check("Default values keeps to its page", (await css("text")) === gold && (await cast()) && (await keys()) === mine);
  for (const n of [2, 3, 4, 5]) {
    await turn(n);
    await click(".set-foot button");
  }
  check("the default keys come back", (await keys()) === first3);
  check("Default values brings the first look back", (await css("text")) === gold && (await css("box")) === casing && (await font()) === plex && !(await cast()) && (await fog()) === "#efe6d2 none #d7cbb2" && Math.abs(win.webContents.getZoomFactor() - 1) < 0.001);
  await key("Escape");
  await js("localStorage.setItem('settings', '{broken')");
  await reloadPage(win);
  check("broken settings give the defaults", (await js("window.gameStatus")) === "ready" && (await css("text")) === gold);
  console.log(bad ? `settings check: FAILED, ${bad}` : "settings check: all passed");
  return bad ? 1 : 0;
}
