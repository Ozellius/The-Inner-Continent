// Electron shell: opens the game window and loads the built client (client/dist).
//
// With --smoke-test it waits until the client reports "ready", then quits with
// exit code 0, or 1 on an error or after 30 s. CI uses it to check that the
// window really opens on Windows and Linux.
import { app, BrowserWindow, nativeImage, dialog, ipcMain } from "electron";
import { execFile } from "node:child_process";
import * as fs from "node:fs";
import * as path from "node:path";
import { behind, generating, registerGenerate, stopAll } from "./generate";
import { readIndex, registerTestMap } from "./testmap";

const SMOKE_TEST = process.argv.includes("--smoke-test");
const SMOKE_TIMEOUT_MS = 30_000;
// --shot=<file.png>: see takeShot.
const SHOT = process.argv.find((a) => a.startsWith("--shot="))?.slice(7);
// the panning test needs a real window, drawn by the graphics card as the player sees it
const HIDDEN = SHOT !== undefined && !process.argv.includes("--shot-pan");
const ROOT = path.join(__dirname, "..", "..");
const CLIENT_PAGE = path.join(ROOT, "client", "dist", "index.html");

// The sandbox's test worlds, prepared by tools/sandbox/build.py (M2, early part).
const SANDBOX = path.join(ROOT, "target", "sandbox");
const EXE_NAME = process.platform === "win32" ? "worldgen.exe" : "worldgen";

interface WorldInfo {
  code: string;
  label: string;
  km: number;
  /** Made in the sandbox's Map generation tab (can be deleted there). */
  made?: boolean;
}

function sandboxWorlds(): WorldInfo[] {
  // (the folders starting with _ are the sandbox's own: previews, the 20 m maps drawn)
  if (!fs.existsSync(SANDBOX)) return [];
  const out: WorldInfo[] = [];
  for (const d of fs.readdirSync(SANDBOX)) {
    if (d.startsWith("_")) continue;
    const f = path.join(SANDBOX, d, "world.json");
    if (fs.existsSync(f)) out.push(JSON.parse(fs.readFileSync(f, "utf-8")) as WorldInfo);
  }
  // in the order of the test world list
  const list = path.join(ROOT, "tools", "sandbox", "worlds.txt");
  const order = fs.existsSync(list) ? fs.readFileSync(list, "utf-8").split(/\r?\n/).map((l) => l.split("|")[0]) : [];
  // the test worlds first, in the list's order, then the worlds made here
  const rank = (w: WorldInfo) => (order.includes(w.code) ? order.indexOf(w.code) : order.length + (w.made ? 1 : 0));
  return out.sort((a, b) => rank(a) - rank(b) || a.label.localeCompare(b.label));
}

/** A world code the sandbox knows (never a path the page made up). */
function knownWorld(code: unknown): WorldInfo {
  const w = sandboxWorlds().find((x) => x.code === code);
  if (!w) throw new Error(`unknown sandbox world: ${String(code)}`);
  return w;
}

function worldgenExe(): string {
  const env = process.env.WORLDGEN_EXE;
  if (env) return env;
  for (const dir of ["target/release", "target/wip/release"]) {
    const p = path.join(ROOT, dir, EXE_NAME);
    if (fs.existsSync(p)) return p;
  }
  throw new Error("no worldgen program: build it with cargo build --release --bin worldgen");
}

function run(file: string, args: string[], env: NodeJS.ProcessEnv, long = false): Promise<string> {
  return new Promise((resolve, reject) => {
    const p = execFile(file, args, { cwd: ROOT, env: { ...process.env, ...env }, maxBuffer: 64 << 20 }, (err, out, stderr) =>
      err ? reject(new Error(`${path.basename(file)}: ${stderr.slice(-400) || err.message}`)) : resolve(out),
    );
    if (long) behind(p);
  });
}

/** The world baked by `worldgen bake` (tools/sandbox/build.py), if there is one. */
function bakeDir(code: string): string | undefined {
  const d = path.join(ROOT, "target", "bakes", code);
  return fs.existsSync(path.join(d, "meta.json")) ? d : undefined;
}

/** A number in a range, from the page. */
const num = (v: unknown, lo: number, hi: number) => {
  if (typeof v !== "number" || !Number.isFinite(v)) throw new Error("bad number");
  return Math.min(Math.max(v, lo), hi);
};

let detailRuns = 0;

type PaperMeta = { stamp: string; drawing?: string; px: number; sheets: { file: string; x: number; y: number }[] };
const paperRuns = new Map<string, Promise<void>>();
const bakeStamp = (bake: string): string => String((JSON.parse(fs.readFileSync(path.join(bake, "meta.json"), "utf-8")) as { stamp?: unknown }).stamp ?? "");

/** The version of the core's map drawing. */
const drawStamp = async (): Promise<string> => (await run(worldgenExe(), ["draw-stamp"], {})).trim();

/** The kept paper map of a world, if it was drawn from this bake by this version of the drawing. */
async function paperMeta(code: string, bake: string): Promise<PaperMeta | undefined> {
  const f = path.join(SANDBOX, code, "paper.json");
  if (!fs.existsSync(f)) return undefined;
  try {
    const m = JSON.parse(fs.readFileSync(f, "utf-8")) as PaperMeta;
    if (m.stamp !== bakeStamp(bake) || m.drawing !== (await drawStamp())) return undefined;
    return m.sheets.every((s) => fs.existsSync(path.join(SANDBOX, code, s.file))) ? m : undefined;
  } catch {
    return undefined;
  }
}

/** Draws the paper map into the world's folder: one WebP, or sheets past 16383 px (the core
 * writes `paper_<column>_<row>.webp` then, cnt x cnt sheets of ceil(px / cnt) px). */
async function drawPaper(code: string, km: number, bake: string): Promise<void> {
  const dir = path.join(SANDBOX, code);
  for (const f of fs.readdirSync(dir)) if (/^paper.*\.(webp|json)$/.test(f)) fs.rmSync(path.join(dir, f));
  await run(worldgenExe(), ["paper", code, path.join(dir, "paper.webp"), `--index=${path.join(dir, "index.json")}`], { BAKE: bake }, true);
  const px = Math.round((km * 1000) / 20);
  let sheets: PaperMeta["sheets"];
  if (fs.existsSync(path.join(dir, "paper.webp"))) sheets = [{ file: "paper.webp", x: 0, y: 0 }];
  else {
    const cnt = Math.ceil(px / 16000);
    const side = Math.ceil(px / cnt);
    sheets = [];
    for (let j = 0; j < cnt; j++) for (let i = 0; i < cnt; i++) sheets.push({ file: `paper_${i}_${j}.webp`, x: i * side, y: j * side });
  }
  const meta: PaperMeta = { stamp: bakeStamp(bake), drawing: await drawStamp(), px, sheets };
  fs.writeFileSync(path.join(dir, "paper.json"), JSON.stringify(meta));
}

/** The altitude numbers of a world's kept paper map (`worldgen numbers`: made once, about 5 s for
 * 100 km). The map opens without them if they cannot be made. */
async function paperNumbers(code: string, bake: string): Promise<unknown[]> {
  const dir = path.join(SANDBOX, code);
  try {
    await run(worldgenExe(), ["numbers", code, dir], { BAKE: bake });
    const v = JSON.parse(fs.readFileSync(path.join(dir, "paper_numbers.json"), "utf-8")) as { numbers?: unknown };
    return Array.isArray(v.numbers) ? v.numbers : [];
  } catch (e) {
    console.error("paper map numbers:", e);
    return [];
  }
}

function registerSandbox(): void {
  ipcMain.handle("sandbox:worlds", () => sandboxWorlds());
  ipcMain.handle("sandbox:world", (_e, code: unknown) => {
    const w = knownWorld(code);
    const dir = path.join(SANDBOX, w.code);
    const index: unknown = readIndex(path.join(dir, "index.json"));
    // overview.jpg from tools/sandbox/build.py, overview.png from the Map generation tab
    const jpg = path.join(dir, "overview.jpg");
    const overview = fs.existsSync(jpg)
      ? `data:image/jpeg;base64,${fs.readFileSync(jpg).toString("base64")}`
      : `data:image/png;base64,${fs.readFileSync(path.join(dir, "overview.png")).toString("base64")}`;
    const mk = path.join(dir, "make.json");
    const made: unknown = fs.existsSync(mk) ? JSON.parse(fs.readFileSync(mk, "utf-8")) : undefined;
    // the rules that chose the places (data/game/sites), shown on each place's card
    const rules: Record<string, unknown> = {};
    for (const f of ["land_index", "traces", "trails", "beavers", "finds", "specials"]) {
      const p = path.join(ROOT, "data", "game", "sites", `${f}.json`);
      if (fs.existsSync(p)) rules[f] = JSON.parse(fs.readFileSync(p, "utf-8"));
    }
    // the rain seasons and their reasons (worlds from G8)
    const sf = path.join(dir, "seasons.json");
    const seasons: unknown = fs.existsSync(sf) ? JSON.parse(fs.readFileSync(sf, "utf-8")) : undefined;
    return { ...w, index, overview, rules, make: made, seasons };
  });
  // the 20 m map of a square, drawn as the review sheets draw it (the detail pass, then the
  // map drawing of the core); a few seconds
  ipcMain.handle("sandbox:detail", async (_e, code: unknown, x0: unknown, y0: unknown, km: unknown) => {
    const w = knownWorld(code);
    const n = (v: unknown, lo: number, hi: number) => Math.round(num(v, lo, hi));
    const size = n(km, 1, 6);
    const [x, y] = [n(x0, 0, Math.floor(w.km) - size), n(y0, 0, Math.floor(w.km) - size)];
    const dir0 = path.join(SANDBOX, w.code);
    const work = path.join(SANDBOX, "_detail", String(detailRuns++));
    fs.rmSync(work, { recursive: true, force: true });
    fs.mkdirSync(work, { recursive: true });
    const tiles = path.join(work, "tiles");
    const list = path.join(work, "list.txt");
    const png = path.join(work, "map.png");
    fs.writeFileSync(list, `${tiles} ${x} ${y} ${size}\n`);
    try {
      const exe = worldgenExe();
      // read from the baked world when there is one (fast, and the same cells the probe
      // reads); a bake made by another version is refused: then the detail pass of the square
      const bake = bakeDir(w.code);
      try {
        if (!bake) throw new Error("no bake");
        await run(exe, ["tiles-batch", w.code, list], { BAKE: bake });
      } catch {
        await run(exe, ["tiles-batch", w.code, list], { DETAIL: "1" });
      }
      // the map drawing in the core (core/src/mapdraw, a port of tools/parity/tiles.mjs)
      const index = path.join(dir0, "index.json");
      await run(exe, ["draw", tiles, png, `--index=${index}`, "--px=900", "--symbols=screen", "--day=196"], {});
      return { x0: x, y0: y, km: size, image: `data:image/png;base64,${fs.readFileSync(png).toString("base64")}` };
    } finally {
      fs.rmSync(work, { recursive: true, force: true });
    }
  });
  // the big paper map: the whole world at 20 m a pixel with the paper symbols, drawn by
  // `worldgen paper` the first time it is asked for (about a minute and a half for 100 km) and kept in the
  // world's folder with the bake's stamp (a new bake or a new version of the drawing draws it again); one drawing a world at a time
  ipcMain.handle("sandbox:paperState", async (_e, code: unknown) => {
    const w = knownWorld(code);
    const bake = bakeDir(w.code);
    if (!bake) return { ready: false, baked: false, km: w.km };
    return { ready: (await paperMeta(w.code, bake)) !== undefined, baked: true, km: w.km, drawing: paperRuns.has(w.code) };
  });
  ipcMain.handle("sandbox:paper", async (_e, code: unknown) => {
    const w = knownWorld(code);
    const bake = bakeDir(w.code);
    if (!bake) throw new Error("this world has no bake yet");
    let meta = await paperMeta(w.code, bake);
    if (!meta) {
      let p = paperRuns.get(w.code);
      if (!p) {
        p = drawPaper(w.code, w.km, bake).finally(() => paperRuns.delete(w.code));
        paperRuns.set(w.code, p);
      }
      await p;
      meta = await paperMeta(w.code, bake);
      if (!meta) throw new Error("the paper map was not written");
    }
    const dir = path.join(SANDBOX, w.code);
    return {
      km: w.km,
      px: meta.px,
      numbers: await paperNumbers(w.code, bake),
      sheets: meta.sheets.map((s) => ({ x: s.x, y: s.y, image: new Uint8Array(fs.readFileSync(path.join(dir, s.file))) })),
    };
  });
  // what the 20 m map holds at a point (debug): the detail pass's cell and the cover, read
  // from the baked world
  ipcMain.handle("sandbox:probe", async (_e, code: unknown, x: unknown, y: unknown) => {
    const w = knownWorld(code);
    const bake = bakeDir(w.code);
    if (!bake) throw new Error("this world has no bake: run py tools/sandbox/build.py");
    const at = (v: unknown) => num(v, 0, w.km - 0.01).toFixed(3);
    return run(worldgenExe(), ["probe", w.code, bake, at(x), at(y)], {});
  });
}

function createWindow(): BrowserWindow {
  const win = new BrowserWindow({
    width: 1280,
    height: 800,
    backgroundColor: "#1b201c",
    title: "The Inner Continent",
    webPreferences: {
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
      preload: path.join(__dirname, "preload.js"),
      // a picture for a review is drawn off-screen (Windows may refuse to capture the window)
      offscreen: HIDDEN,
      // checks and review pictures start from the default settings and never touch the player's
      // (a session kept in memory only)
      ...(HIDDEN ? { partition: "check" } : {}),
    },
    show: !HIDDEN,
  });
  win.removeMenu();
  // The window only ever shows the game's own page: no navigation away from it and no new
  // windows (code review, 15 Dec).
  win.webContents.on("will-navigate", (event) => event.preventDefault());
  win.webContents.setWindowOpenHandler(() => ({ action: "deny" }));
  void win.loadFile(CLIENT_PAGE);
  return win;
}

async function runSmokeTest(win: BrowserWindow): Promise<void> {
  const deadline = Date.now() + SMOKE_TIMEOUT_MS;
  while (Date.now() < deadline) {
    const status: unknown = await win.webContents
      .executeJavaScript("window.gameStatus")
      .catch(() => undefined);
    if (status === "ready") {
      console.log("smoke test: window opened and client ready");
      app.exit(0);
      return;
    }
    if (typeof status === "string" && status.startsWith("error")) {
      console.error(`smoke test: client failed: ${status}`);
      app.exit(1);
      return;
    }
    await new Promise((resolve) => setTimeout(resolve, 250));
  }
  console.error("smoke test: client not ready after 30 s");
  app.exit(1);
}

// --shot=<file.png> saves a picture of the window once the client is ready, then quits (for
// reviews); with --shot-sandbox it first opens the sandbox and waits for its world, with
// --shot-layers=<kinds> it shows only those layers, with --shot-world=<label> it opens that world, with --shot-record=<n> it opens the card of the world's n-th record, and with --shot-detail it
// draws that place's 20 m map; --shot-hover-ridge then shows a ridge's path.
const argValue = (name: string) => process.argv.find((a) => a.startsWith(`--${name}=`))?.slice(name.length + 3);

/** Loads the page again and waits for the client (the page itself may not navigate, so its own
 * location.reload() does nothing). */
async function reloadPage(win: BrowserWindow): Promise<void> {
  const loaded = new Promise<void>((r) => win.webContents.once("did-finish-load", () => r()));
  win.webContents.reload();
  await loaded;
  for (let i = 0; i < 100; i++) {
    if ((await win.webContents.executeJavaScript("window.gameStatus").catch(() => undefined)) === "ready") break;
    await new Promise((r) => setTimeout(r, 100));
  }
}

/** The script that presses a key in the page; a capital letter is Shift and that letter. */
const pressKey = (k: string): string =>
  `document.body.dispatchEvent(new KeyboardEvent('keydown', ${JSON.stringify({ key: k, shiftKey: /^[A-Z]$/.test(k), bubbles: true, cancelable: true })}))`;

// --shot-settings-check (with --shot): works the settings window with real key and mouse events
// and prints what fails: opening, colours, size, keyboard, keeping, defaults, closing.
async function checkSettings(win: BrowserWindow): Promise<number> {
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

// --shot-test-cross (with --shot-test and --shot-live): the ground follows the explorer. A walk
// goes on on the next square without a stop; the big paper map shows what was discovered on both;
// a game saved there opens from the start's square.
async function checkCross(win: BrowserWindow): Promise<number> {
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
  const picture = async (name: string) => fs.writeFileSync(path.join(path.dirname(SHOT as string), `cross_${name}.png`), (await win.webContents.capturePage()).toPNG());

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
  await js(`window.gaps = []; (() => { let last = performance.now(); const f = (t) => { window.gaps.push(t - last); last = t; if (window.gaps) requestAnimationFrame(f); }; requestAnimationFrame(f); })()`);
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
    const im = nativeImage.createFromPath(path.join(path.dirname(SHOT as string), `cross_${name}.png`));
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
async function checkLive(win: BrowserWindow): Promise<number> {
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
async function checkMove(win: BrowserWindow): Promise<number> {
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

// --shot-test-scenes (with --shot-test): the scenarios in the sandbox's column: a click opens the
// situation, all of them replay as expected, and a click on a step goes to its moment.
async function checkScenes(win: BrowserWindow): Promise<number> {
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
  await pause(500);
  const night = String(await js("document.querySelectorAll('.live .live-value')[1].textContent"));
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
async function checkDebug(win: BrowserWindow): Promise<number> {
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
async function checkGpu(win: BrowserWindow): Promise<number> {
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

/** Look, Observe and Analyse (--shot-test-look): the menu of a right click, what it refuses, the
 * time they take, what stops them, what they find and measure. A picture of each step is kept
 * beside the one of --shot. */
async function checkLook(win: BrowserWindow, file: string): Promise<number> {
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

/** Notes, drawings, names and cairns (--shot-test-notes): written, changed, removed and undone on
 * both maps with a real pointer and real keys; the clock while writing. A picture of each step is
 * kept beside the one of --shot. */
async function checkNotes(win: BrowserWindow, file: string): Promise<number> {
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
  const picture = async (name: string) => {
    win.webContents.invalidate();
    await pause(150);
    fs.writeFileSync(file.replace(/\.png$/, `_${name}.png`), (await win.webContents.capturePage()).toPNG());
  };
  const put = async (x: number, y: number) => {
    await js(`document.querySelector('.test-port').dispatchEvent(new CustomEvent('put', { detail: [${x}, ${y}] }))`);
    await pause(1500);
    await key("f");
    await pause(1200);
  };
  const middle = async () => (await js("(() => { const r = document.querySelector('.test-port').getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()")) as [number, number];
  // real pointer events, so far from the middle of the map
  const mouse = async (type: "mouseDown" | "mouseUp" | "mouseMove", dx: number, dy: number, button: "left" | "right" = "left", held = false) => {
    const [x, y] = await middle();
    const ev: Electron.MouseInputEvent = { type, x: Math.round(x + dx), y: Math.round(y + dy), button, clickCount: 1 };
    if (held) ev.modifiers = ["leftbuttondown"];
    win.webContents.sendInputEvent(ev);
    await pause(25);
  };
  const click = async (dx: number, dy: number, button: "left" | "right" = "left") => {
    await mouse("mouseMove", dx, dy);
    await mouse("mouseDown", dx, dy, button);
    await mouse("mouseUp", dx, dy, button);
    await pause(500);
  };
  const drag = async (points: [number, number][]) => {
    await mouse("mouseMove", ...points[0]);
    await mouse("mouseDown", ...points[0]);
    for (const p of points.slice(1)) await mouse("mouseMove", ...p, "left", true);
    await mouse("mouseUp", ...points[points.length - 1]);
    await pause(500);
  };
  const round = (cx: number, cy: number, rx: number, ry: number): [number, number][] => Array.from({ length: 41 }, (_, i) => [cx + rx * Math.cos((i / 40) * 6.2) * (1 + 0.08 * Math.sin(i)), cy + ry * Math.sin((i / 40) * 6.2)]);
  const type = async (text: string, keep = true) => {
    // (after a shortcut that was used, the page drops a letter that no key goes down for)
    win.webContents.sendInputEvent({ type: "keyDown", keyCode: "Shift" });
    win.webContents.sendInputEvent({ type: "keyUp", keyCode: "Shift" });
    for (const c of text) {
      if (c === "\n") {
        win.webContents.sendInputEvent({ type: "keyDown", keyCode: "Enter" });
        win.webContents.sendInputEvent({ type: "char", keyCode: "\r" });
        win.webContents.sendInputEvent({ type: "keyUp", keyCode: "Enter" });
      } else win.webContents.sendInputEvent({ type: "char", keyCode: c });
      await pause(12);
    }
    if (!keep) return;
    win.webContents.sendInputEvent({ type: "keyDown", keyCode: "Enter", modifiers: ["control"] });
    await pause(500);
  };
  interface Written {
    id: number;
    kind: string;
    ink: string;
    text?: string;
    place?: string;
    line?: unknown[];
    scale: number;
  }
  const marks = async () => JSON.parse(String((await js("document.querySelector('.test-port').dataset.written")) ?? "[]")) as Written[];
  const writing = "!document.querySelector('.pen-paper').hidden";
  const out = "!document.querySelector('.gui-pen').hidden";
  const tool = async (name: string) => {
    await js(`document.querySelector('[data-tool=${name}]').click()`);
    await pause(200);
  };
  const ink = async (name: string) => {
    await js(`document.querySelector('.gui-pen [data-ink=${name}]').click()`);
    await pause(200);
  };
  const menu = async (dx: number, dy: number) => {
    await click(dx, dy, "right");
    await until("!document.querySelector('.look-menu').hidden", 3);
    return (await js("[...document.querySelectorAll('.look-row')].map((b) => [b.dataset.do, b.querySelector('small').textContent, b.getAttribute('aria-disabled') === 'true'])")) as [string, string, boolean][];
  };
  const pick = async (id: string) => {
    await js(`document.querySelector('.look-row[data-do="${id}"]').click()`);
    await pause(500);
  };
  win.setContentSize(1600, 900);
  win.webContents.focus();
  await js("(() => { for (const [i, v] of [[0, 196], [1, 12]]) { const e = document.querySelectorAll('.live input[type=range]')[i]; e.value = v; e.dispatchEvent(new Event('input')); } })()");
  await put(78.4, 83.6);

  // a note: N, a click, a text
  await key("n");
  check("N takes the pen out", (await js(out)) === true);
  await click(-250, -60);
  check("a click opens a text there", (await js(writing)) === true && (await js("document.activeElement?.tagName")) === "TEXTAREA");
  await type("dry wood here,\ngood place for a camp", false);
  await picture("writing");
  win.webContents.sendInputEvent({ type: "keyDown", keyCode: "Enter", modifiers: ["control"] });
  await pause(500);
  let all = await marks();
  check("Ctrl+Enter keeps it, with its two lines", all.length === 1 && all[0].text === "dry wood here,\ngood place for a camp" && all[0].kind === "note", JSON.stringify(all));
  check("the keys of the game did nothing meanwhile", (await js("document.querySelector('.world-map').hidden")) === true && (await js("document.querySelector('.gui-log').hidden")) === true);
  await click(-250, -60);
  check("a click on it opens it again", (await js("document.querySelector('.pen-paper textarea').value")) === "dry wood here,\ngood place for a camp");
  await key("x");
  win.webContents.sendInputEvent({ type: "keyDown", keyCode: "Escape" });
  await pause(400);
  all = await marks();
  check("Esc leaves it as it was, the pen still out", all.length === 1 && (await js(writing)) === false && (await js(out)) === true);
  await click(200, -170);
  await ink("cross");
  await type("up here at dawn", false);
  await click(330, 60);
  all = await marks();
  check("a click beside the text keeps it, in its ink", all.length === 2 && all[1].text === "up here at dawn" && all[1].ink === "cross", JSON.stringify(all[1]));

  // lines, Undo, the rubber
  await tool("draw");
  await drag([[-120, 60], [-90, 20], [-40, -10], [20, -30], [70, -80], [100, -140], [150, -160]]);
  await ink("white");
  await drag(round(-330, 120, 90, 60));
  all = await marks();
  check("two lines are drawn", all.filter((m) => m.kind === "drawing").length === 2 && all[3]?.ink === "white" && (all[3]?.line?.length ?? 0) > 8, `${all.length} marks, ${all[3]?.line?.length} points`);
  await picture("drawn");
  await js("[...document.querySelectorAll('.gui-pen button')].find((b) => b.textContent === 'Undo').click()");
  await pause(400);
  check("Undo takes the last one back", (await marks()).length === 3);
  await tool("rub");
  await drag([[-150, -60], [-60, -40], [-50, 40], [-45, -14]]);
  all = await marks();
  check("the rubber removes the line it goes over, and no more", all.length === 2 && all.every((m) => m.kind === "note"), JSON.stringify(all.map((m) => m.text)));
  await js("window.dispatchEvent(new KeyboardEvent('keydown', { key: 'z', ctrlKey: true, bubbles: true }))");
  await pause(400);
  check("Ctrl+Z brings it back", (await marks()).length === 3);
  await key("Escape");
  check("Esc puts the pen away", (await js(out)) === false);

  // the name of a waterfall, by a right click (78.39, 83.77; 833 pixels a km in this window)
  const fall: [number, number] = [-0.01 * 833, 0.17 * 833];
  let rows = await menu(...fall);
  check("a right click on a waterfall offers its name", rows.some((r) => r[0] === "Name" && r[1] === "Unnamed Falls"), rows.map((r) => r.join(":")).join(" | "));
  await picture("menu");
  await pick("Name");
  check("the pen comes out for it", (await js(writing)) === true);
  await type("Veil\nof Ash");
  all = await marks();
  check("the fall has its name, and the pen is away again", all.at(-1)?.place === "fall 78.390 83.770" && all.at(-1)?.text === "Veil\nof Ash" && (await js(out)) === false, JSON.stringify(all.at(-1)));
  rows = await menu(...fall);
  check("then it offers to change or remove it", ["Edit", "Remove"].every((id) => rows.some((r) => r[0] === id)) && !rows.some((r) => r[0] === "Name"), rows.map((r) => r[0]).join());
  await key("Escape");
  await picture("named");
  rows = await menu(-250, -60);
  check("a right click on a note too", ["Edit", "Remove"].every((id) => rows.some((r) => r[0] === id)));
  await pick("Remove");
  check("and removes it", (await marks()).every((m) => !m.text?.startsWith("dry wood")));

  // the clock while writing
  const at = () => js("document.querySelector('.test-port .paper-grid').dataset.at");
  await js("document.querySelector('.test-port').dispatchEvent(new CustomEvent('route', { detail: [78.0, 83.3] }))");
  await pause(1200);
  await js("document.querySelector('[data-speed=\"10\"]').click()");
  const clock = "document.querySelector('[data-pause]')";
  await js(`${clock}.click()`);
  await pause(300);
  check("the clock can stop while one writes", (await js(`${clock}.textContent`)) === "Clock: stops", String(await js(`${clock}.textContent`)));
  await key("Enter");
  await pause(800);
  const far = async (ms: number) => {
    const a = String(await at()).split(" ").map(Number);
    await pause(ms);
    const b = String(await at()).split(" ").map(Number);
    return 1000 * Math.hypot(a[0] - b[0], a[1] - b[1]);
  };
  const goes = await far(1000);
  await key("n");
  await click(300, 60);
  await pause(400);
  const stops = await far(1000);
  check("the explorer walks, and stands still while one writes", goes > 5 && stops < 0.01, `${goes.toFixed(1)} m, then ${stops.toFixed(1)} m in a second`);
  for (let i = 0; i < 2; i++) {
    await js(`${clock}.click()`);
    await pause(400);
  }
  const slow = await far(1500);
  check("or goes on slowly", (await js(`${clock}.textContent`)) === "Clock: slowed" && slow > 0.01 && slow < goes, `${slow.toFixed(1)} m in a second and a half`);
  await js("document.querySelector('.pen-paper textarea').dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))");
  await pause(500);
  check("then at its own pace", (await far(1000)) > slow);
  await key("Escape");
  for (let i = 0; i < 4 && (await js("document.querySelector('.gui-route').hidden")) === false; i++) await key("Escape");

  // a cairn: stones are needed near, and time
  await js("document.querySelector('[data-speed=\"1\"]').click()");
  const feet = async () => {
    await js("document.querySelector('[data-button=Actions]').click()");
    await until("!document.querySelector('.look-menu').hidden", 3);
    return (await js("[...document.querySelectorAll('.look-row')].map((b) => [b.dataset.do, b.querySelector('small').textContent, b.getAttribute('aria-disabled') === 'true'])")) as [string, string, boolean][];
  };
  await put(78.15, 83.45);
  rows = await feet();
  check("no cairn without loose stones", rows.filter((r) => r[0].startsWith("Build")).length === 2 && rows.filter((r) => r[0].startsWith("Build")).every((r) => r[2] && r[1] === "no loose stones near"), rows.map((r) => r.slice(0, 2).join(":")).join(" | "));
  await key("Escape");
  await put(78.45, 83.83);
  rows = await feet();
  check("stones near: a small one or a large one", rows.some((r) => r[0] === "Build small" && r[1] === "15 min" && !r[2]) && rows.some((r) => r[0] === "Build large" && r[1] === "1 h" && !r[2]), rows.map((r) => r.slice(0, 2).join(":")).join(" | "));
  await picture("build");
  await pick("Build small");
  const doing = "!document.querySelector('.look-doing').hidden";
  check("it takes its time", (await until(doing, 3)) && (await js("document.querySelector('.look-doing span').textContent")) === "Building a cairn");
  await until(`!(${doing})`, 40);
  await pause(500);
  const cairns = JSON.parse(String((await js("document.querySelector('.test-port').dataset.cairns")) ?? "[]")) as { kind: string; state: string }[];
  check("the cairn stands", cairns.length === 1 && cairns[0].kind === "small" && cairns[0].state === "whole", JSON.stringify(cairns));
  rows = await feet();
  check("nothing to repair yet", rows.some((r) => r[0] === "Repair" && r[2]), rows.map((r) => r.slice(0, 2).join(":")).join(" | "));
  await key("Escape");
  await key("k");
  await pause(600);
  // (its sign shows beside the explorer's cross, which would cover it)
  const [area, dark] = JSON.parse(
    String(
      await js(`(() => {
        const c = document.querySelector('.test-port .paper-grid');
        const box = c.getBoundingClientRect();
        const [k, x, y] = [c.width / box.width, c.width / 2, c.height / 2];
        const d = c.getContext('2d').getImageData(x + 10 * k, y - 8 * k, 18 * k, 16 * k).data;
        let n = 0;
        for (let i = 0; i < d.length; i += 4) if (d[i + 3] > 200 && d[i] < 70 && d[i + 1] < 70 && d[i + 2] < 70) n++;
        return JSON.stringify([d.length / 4, n]);
      })()`),
    ),
  ) as [number, number];
  check("its sign stands beside the cross", dark / area > 0.08, `${dark} dark of ${area}`);
  check("the Legend has it", (await js("[...document.querySelectorAll('.legend-row')].some((r) => r.textContent === 'your own cairn')")) === true);
  await key("k");
  await picture("cairn");

  // the big paper map: the same names and notes, and the areas
  await key("m");
  await until("document.querySelector('.world-map').dataset.drawn === 'yes'", 60);
  await pause(1500);
  await key("n");
  await tool("area");
  /** The colours of points of the map, so far from its middle, without what is written. */
  const colours = async (points: [number, number][]) => {
    win.webContents.invalidate();
    await pause(200);
    const image = await win.webContents.capturePage();
    const [b, size] = [image.toBitmap(), image.getSize()];
    const [x, y] = await middle();
    return points.map(([dx, dy]) => {
      const o = 4 * (Math.round(((y + dy) * size.width) / 1600) * size.width + Math.round(((x + dx) * size.width) / 1600));
      return [b[o + 2], b[o + 1], b[o]];
    });
  };
  const ring = round(60, 40, 150, 95).filter((_, i) => i % 4 === 0);
  const within: [number, number][] = [[-50, 60], [160, 60], [0, 95], [60, -30]];
  const same = (a: number[][], b: number[][]) => a.every((c, i) => c.every((v, k) => Math.abs(v - b[i][k]) <= 3));
  const bare = await colours([...ring, ...within]);
  await drag(round(60, 40, 150, 95));
  check("an outline asks for a name", (await js(writing)) === true);
  await type("Low Woods");
  all = await marks();
  check("the area has its name", all.at(-1)?.text === "Low Woods" && (all.at(-1)?.line?.length ?? 0) > 8, JSON.stringify(all.at(-1)).slice(0, 160));
  // its name alone shows; its ground, in purple, while another is drawn: none may overlap
  const purple = await colours(within);
  check("while another is drawn, its ground shows in purple", purple.every((c, i) => c[1] < bare[ring.length + i][1] - 15 && c[2] > c[1]), `${JSON.stringify(purple)}, before ${JSON.stringify(bare.slice(ring.length))}`);
  await tool("write");
  check("else its name alone, no border", same(await colours([...ring, ...within]), bare));
  await tool("area");
  await drag(round(60, 40, 235, 170));
  check("no area goes round another", (await js(writing)) === false && (await js("document.querySelector('.pen-said').textContent")) === 'It runs over "Low Woods": areas cannot overlap', String(await js("document.querySelector('.pen-said').textContent")));
  await picture("refused");
  await drag(round(270, 60, 130, 90));
  await picture("beside");
  check("one drawn over its border stops there", (await js(writing)) === true);
  await type("High Meadows");
  check("both have their names", (await marks()).filter((m) => m.line?.length && m.kind === "name").length === 2);
  await picture("areas");
  await tool("write");
  await click(-160, -120);
  await type("what is up there?");
  check("a note too", (await marks()).at(-1)?.text === "what is up there?" && ((await marks()).at(-1)?.scale ?? 0) > 5, `written at ${(await marks()).at(-1)?.scale.toFixed(1)} m a pixel`);
  await key("Escape");
  await picture("paper");
  check("Esc puts the pen away first, the map stays", (await js(out)) === false && (await js("document.querySelector('.world-map').hidden")) === false);
  rows = await menu(-160, -120);
  check("a right click there offers what was written only", rows.map((r) => r[0]).join() === "Edit,Remove", rows.map((r) => r[0]).join());
  await pick("Remove");
  await key("Escape");
  check("then Esc closes the map", (await js("document.querySelector('.world-map').hidden")) === true);
  await picture("end");
  console.log(bad ? `${bad} failed` : "all as expected");
  return bad ? 1 : 0;
}

/** What happens is told, wherever the explorer is on the screen (--shot-test-news): a menu that a
 * click only closes, the Legend's symbols, a stream crossed, a discovery, the border arrow.
 * With --shot-test-finds: the marks of crossings are on the water drawn, and an Observe tells of
 * what it finds out of the screen. */
async function checkNews(win: BrowserWindow, file: string, finds = false): Promise<number> {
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

/** The thoughts, the status pop-ups and the Log (--shot-test-voices). A
 * picture of each step is kept beside the one of --shot. */
async function checkVoices(win: BrowserWindow, file: string): Promise<number> {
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

// --shot-test-ui (with --shot-test): the game's interface over the test map at several window
// sizes: no box may cover another nor leave the map, and its keys must do what they say.
async function checkGameUi(win: BrowserWindow): Promise<number> {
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

async function takeShot(win: BrowserWindow, file: string): Promise<void> {
  const js = (s: string) => win.webContents.executeJavaScript(s).catch(() => undefined);
  const wait = async (test: string, s = 60) => {
    for (let i = 0; i < 4 * s && !(await js(test)); i++) await new Promise((r) => setTimeout(r, 250));
  };
  await wait("window.gameStatus === 'ready'");
  // --shot-size=1600x900: the size of the page
  const size = argValue("shot-size")?.split("x").map(Number);
  if (size) win.setContentSize(size[0], size[1]);
  if (process.argv.includes("--shot-settings-check")) {
    app.exit(await checkSettings(win));
    return;
  }
  // --shot-look=<name:value,...>: these settings first, e.g. tape:#2f6fae,size:130
  const lookArg = argValue("shot-look");
  if (lookArg) {
    const look = Object.fromEntries(lookArg.split(",").map((p) => p.split(":")).map(([k, v]) => [k, k === "size" ? Number(v) : v]));
    await js(`localStorage.setItem('settings', ${JSON.stringify(JSON.stringify(look))})`);
    await reloadPage(win);
  }
  if (process.argv.includes("--shot-sandbox")) {
    await js("document.querySelector('.menu-sandbox').click()");
    await wait("document.querySelector('.layers .layer') !== null");
    // --shot-world=<label start>: open that world first (e.g. "Volcano G2")
    const world = argValue("shot-world");
    if (world) {
      await js(`(() => { const p = document.querySelector('select.pick');
        const o = [...p.options].find((o) => o.textContent.startsWith(${JSON.stringify(world)}));
        if (o && p.value !== o.value) { p.value = o.value; p.dispatchEvent(new Event('change')); } })()`);
      await new Promise((r) => setTimeout(r, 500));
      await wait("document.querySelector('.layers .layer') !== null");
    }
    // --shot-layers=summit,ridge: only these layers shown
    const layers = argValue("shot-layers");
    if (layers) {
      await js(`(() => { const want = ${JSON.stringify(layers.split(","))};
        document.querySelectorAll('.layer').forEach((l) => {
          const on = want.some((w) => l.textContent.toLowerCase().startsWith(w));
          const b = l.querySelector('input');
          if (b.checked !== on) b.click();
        }); })()`);
    }
    // --shot-test[=<keys>]: the Test map tab, once its map is drawn (up to 3 min), then those
    // keys (e.g. f++ to centre on the explorer and zoom in; X for Shift+X); it prints the hash
    if (process.argv.some((a) => a.startsWith("--shot-test"))) {
      // --shot-live=x,y: a click on that point (km) of the world shown, then its live view
      // instead of the test map
      const liveAt = argValue("shot-live")?.split(",").map(Number);
      if (liveAt) {
        const code = String(await js("document.querySelector('select.pick').value"));
        const km = knownWorld(code).km;
        await js(`(() => { const c = document.querySelector('.map canvas'), r = c.getBoundingClientRect(), z = Math.min(r.width, r.height) / ${km};
          c.setPointerCapture = () => {};
          for (const t of ['pointerdown', 'pointerup']) c.dispatchEvent(new PointerEvent(t, { bubbles: true, pointerId: 1, clientX: r.left + r.width / 2 + (${liveAt[0]} - ${km / 2}) * z, clientY: r.top + r.height / 2 + (${liveAt[1]} - ${km / 2}) * z })); })()`);
      }
      await js(pressKey(liveAt ? "V" : "T"));
      const drawn = async () => {
        for (let i = 0; i < 720; i++) {
          if ((await js(`(document.querySelector('.test-port')?.dataset.drawn ?? '') !== ''`)) === true) break;
          await new Promise((r) => setTimeout(r, 250));
        }
      };
      await drawn();
      if (process.argv.includes("--shot-test-ui")) {
        app.exit(await checkGameUi(win));
        return;
      }
      if (process.argv.includes("--shot-test-look")) {
        app.exit(await checkLook(win, argValue("shot") ?? "look.png"));
        return;
      }
      if (process.argv.includes("--shot-test-news")) {
        app.exit(await checkNews(win, file));
        return;
      }
      if (process.argv.includes("--shot-test-finds")) {
        app.exit(await checkNews(win, file, true));
        return;
      }
      if (process.argv.includes("--shot-test-notes")) {
        app.exit(await checkNotes(win, file));
        return;
      }
      if (process.argv.includes("--shot-test-voices")) {
        app.exit(await checkVoices(win, argValue("shot") ?? "voices.png"));
        return;
      }
      if (process.argv.includes("--shot-test-debug")) {
        app.exit(await checkDebug(win));
        return;
      }
      if (process.argv.includes("--shot-test-gpu")) {
        app.exit(await checkGpu(win));
        return;
      }
      if (process.argv.includes("--shot-test-scenes")) {
        app.exit(await checkScenes(win));
        return;
      }
      if (process.argv.includes("--shot-test-live")) {
        app.exit(await checkLive(win));
        return;
      }
      if (process.argv.includes("--shot-test-cross")) {
        app.exit(await checkCross(win));
        return;
      }
      if (process.argv.includes("--shot-test-move")) {
        app.exit(await checkMove(win));
        return;
      }
      for (const key of argValue("shot-test") ?? "") {
        await js(pressKey(key));
        await new Promise((r) => setTimeout(r, 400));
      }
      // --shot-test-replay=<id>[,<step>]: replays that scenario, then opens that step of it
      const scene = argValue("shot-test-replay")?.split(",");
      if (scene) {
        await js(pressKey("A"));
        await js(`document.querySelector('[data-replay="${scene[0]}"]').click()`);
        await wait("document.querySelector('.scene-step') !== null");
        if (scene[1]) await js(`document.querySelectorAll('.scene-step')[${Number(scene[1]) - 1}].click()`);
        await new Promise((r) => setTimeout(r, 4000));
      }
      // --shot-test-click=0.5,0.5: a click on that point of the map
      const at = argValue("shot-test-click")?.split(",").map(Number);
      if (at) {
        await js(`(() => { const p = document.querySelector('.test-port'); const r = p.getBoundingClientRect(); p.setPointerCapture = () => {};
          for (const t of ['pointerdown', 'pointerup']) p.dispatchEvent(new PointerEvent(t, { bubbles: true, pointerId: 1, clientX: r.left + r.width * ${at[0]}, clientY: r.top + r.height * ${at[1]} })); })()`);
      }
      // --shot-test-hover=0.5,0.5: the pointer over that point in the pictures of the states
      const hoverAt = argValue("shot-test-hover")?.split(",").map(Number);
      const point = () => js(`(() => { const p = document.querySelector('.test-port'); const r = p.getBoundingClientRect();
          p.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, clientX: r.left + r.width * ${hoverAt?.[0]}, clientY: r.top + r.height * ${hoverAt?.[1]} })); })()`);
      // --shot-test-walk=76.5,82.4;78.0,79.3: puts the explorer there, one after the other
      for (const at of argValue("shot-test-walk")?.split(";") ?? []) {
        const [x, y] = at.split(",").map(Number);
        await js(`document.querySelector('.test-port').dispatchEvent(new CustomEvent('put', { detail: [${x}, ${y}] }))`);
        await new Promise((r) => setTimeout(r, 2500));
      }
      // --shot-test-then=<keys>: keys pressed after the walk (e.g. f+ to centre there)
      for (const key of argValue("shot-test-then") ?? "") {
        await js(pressKey(key));
        await new Promise((r) => setTimeout(r, 1200));
      }
      // --shot-test-hiking=<0 to 100>: this skill for the walk
      const hiking = argValue("shot-test-hiking");
      if (hiking) await js(`(() => { const e = document.querySelector('#hiking'); e.value = ${Number(hiking)}; e.dispatchEvent(new Event('input')); })()`);
      // --shot-test-sky=196,12,fog: this day, hour and weather for the walk
      const over = argValue("shot-test-sky")?.split(",");
      if (over) {
        await js(`(() => { const [d, h] = document.querySelectorAll('.live input[type=range]');
          for (const [e, v] of [[d, ${Number(over[0])}], [h, ${Number(over[1])}]]) { e.value = v; e.dispatchEvent(new Event('input')); }
          document.querySelector('[data-weather=${JSON.stringify(over[2])}]').click();
        })()`);
        await new Promise((r) => setTimeout(r, 2000));
      }
      // --shot-test-boat: a boat on the rig; --shot-test-done=<kind x y>,<used or done>;...: the
      // player used these places, or is done with them
      if (process.argv.includes("--shot-test-boat")) await js("[...document.querySelectorAll('.live button')].find((b) => b.textContent === 'Boat').click()");
      for (const at of argValue("shot-test-done")?.split(";") ?? []) {
        await js(`document.querySelector('.test-port').dispatchEvent(new CustomEvent('stage', { detail: ${JSON.stringify(at.split(","))} }))`);
        await new Promise((r) => setTimeout(r, 300));
      }
      // --shot-test-legend: the legend open, at its signs
      if (process.argv.includes("--shot-test-legend")) await js("(() => { const l = document.querySelector('.legend'); l.scrollTop = 1e5; })()");
      // --shot-test-layers: every layer of the live map on
      if (process.argv.includes("--shot-test-layers")) await js("document.querySelectorAll('.test-page .layer input, .layers .layer input').forEach((b) => { if (b.offsetParent && !b.checked) b.click(); })");
      // --shot-test-on=<layer name start>,...: only these layers of the live map on
      const only = argValue("shot-test-on")?.toLowerCase().split(",");
      if (only) await js(`(() => { const want = ${JSON.stringify(only)}; for (const l of document.querySelectorAll('.layer')) { const b = l.querySelector('input'); if (b.offsetParent && b.checked !== want.some((w) => l.title.toLowerCase().startsWith(w))) b.click(); } })()`);
      // --shot-test-keep=<name>: saves the state under that name (in target/sandbox/_states)
      const keep = argValue("shot-test-keep");
      if (keep) {
        await js(`window.game.testSave(${JSON.stringify(keep)})`);
        await new Promise((r) => setTimeout(r, 500));
      }
      // --shot-test-route=76.5,82.4;78.0,79.3: draws the way through these points; with
      // --shot-test-go=<speed>[,<seconds>] the explorer walks it, for so long (else to its end)
      const route = argValue("shot-test-route")?.split(";") ?? [];
      for (const at of route) {
        await js(`document.querySelector('.test-port').dispatchEvent(new CustomEvent('route', { detail: [${at.split(",").map(Number).join(", ")}] }))`);
        await new Promise((r) => setTimeout(r, 1200));
      }
      // --shot-test-trek=<x,y>;<x,y>...: walks to these points one after the other at x60, over as
      // many squares as it takes; <file>_1.png and on: a picture after each
      const trek = argValue("shot-test-trek")?.split(";") ?? [];
      if (trek.length) await js("document.querySelector('[data-speed=\"60\"]').click()");
      for (const [n, at] of trek.entries()) {
        await js(`document.querySelector('.test-port').dispatchEvent(new CustomEvent('route', { detail: [${at.split(",").map(Number).join(", ")}] }))`);
        await new Promise((r) => setTimeout(r, 600));
        await js(pressKey("Enter"));
        await new Promise((r) => setTimeout(r, 400));
        await wait("document.querySelector('[data-button=Move]').getAttribute('aria-pressed') !== 'true'", 100);
        await js(pressKey("f"));
        await wait("document.querySelector('.test-port').dataset.drawn === 'yes'", 60);
        await new Promise((r) => setTimeout(r, 1500));
        const said = String(await js("document.querySelector('.gui-route .route-note').textContent"));
        console.log(`trek ${n + 1}: at ${String(await js("document.querySelector('.test-port .paper-grid').dataset.at"))}, square ${String(await js("document.querySelector('.test-port').dataset.square"))}${said ? `: ${said}` : ""}`);
        fs.writeFileSync(file.replace(/\.png$/, `_${n + 1}.png`), (await win.webContents.capturePage()).toPNG());
        // (one Escape too many would leave the test map)
        for (let i = 0; i < 4 && (await js("document.querySelector('.gui-route').hidden")) === false; i++) {
          await js(pressKey("Escape"));
          await new Promise((r) => setTimeout(r, 300));
        }
      }
      // --shot-test-paper=0,4: the big paper map, zoomed out by so many steps; <file>_paper<n>.png
      for (const far of argValue("shot-test-paper")?.split(",").map(Number) ?? []) {
        await js(pressKey("m"));
        await new Promise((r) => setTimeout(r, 1000));
        for (let i = 0; i < far; i++) {
          await js(pressKey("-"));
          await new Promise((r) => setTimeout(r, 300));
        }
        await wait("document.querySelector('.world-map').dataset.drawn === 'yes'", 100);
        await new Promise((r) => setTimeout(r, 800));
        fs.writeFileSync(file.replace(/\.png$/, `_paper${far}.png`), (await win.webContents.capturePage()).toPNG());
        await js(pressKey("Escape"));
      }
      const [pace, seconds] = argValue("shot-test-go")?.split(",").map(Number) ?? [];
      if (pace) {
        await js(`document.querySelector('[data-speed="${pace}"]').click()`);
        await js(pressKey("Enter"));
        // (how smooth the walk is: the time from each frame to the next)
        await js("(() => { const f = (window.shotFrames = []); let last = 0; const t = (now) => { if (last) f.push(now - last); last = now; requestAnimationFrame(t); }; requestAnimationFrame(t); })()");
        for (let i = 0; i < 4 * (seconds || 100); i++) {
          await new Promise((r) => setTimeout(r, 250));
          if (!seconds && (await js("document.querySelector('[data-button=Move]').getAttribute('aria-pressed')")) === "false") break;
        }
        const f = ((await js("window.shotFrames")) as number[]).sort((a, b) => a - b);
        const at = (q: number) => Math.round(f[Math.min(f.length - 1, Math.floor(q * f.length))] ?? 0);
        console.log(`walk at x${pace}: ${f.length} frames; half under ${at(0.5)} ms, 95 % under ${at(0.95)}, 99 % under ${at(0.99)}, longest ${at(1)}; ${f.filter((v) => v > 50).length} over 50 ms`);
        await new Promise((r) => setTimeout(r, seconds ? 0 : 1500));
      }
      // --shot-test-again=<n>: the walk done again on 10 days, n times; --shot-test-last=<keys>
      // after it
      for (let i = 0; i < Number(argValue("shot-test-again") ?? 0); i++) {
        await js("document.querySelector('[data-again]').click()");
        await new Promise((r) => setTimeout(r, 500));
        await wait("document.querySelector('.gui-route').ariaBusy !== 'true'");
        await new Promise((r) => setTimeout(r, 1500));
      }
      // --shot-test-next=<x,y>;<x,y>: from the first point, the way to the second is drawn
      const nextWay = argValue("shot-test-next")?.split(";") ?? [];
      for (const [i, at] of nextWay.entries()) {
        await js(`document.querySelector('.test-port').dispatchEvent(new CustomEvent('${i ? "route" : "put"}', { detail: [${at.split(",").map(Number).join(", ")}] }))`);
        await new Promise((r) => setTimeout(r, 2000));
      }
      for (const key of argValue("shot-test-last") ?? "") {
        await js(pressKey(key));
        await new Promise((r) => setTimeout(r, 500));
      }
      // --shot-test-states=15,13,clear;196,22.5,clear: a picture of each day, hour and weather,
      // <file>_1.png and on
      const states = argValue("shot-test-states")?.split(";") ?? [];
      for (const [n, st] of states.entries()) {
        const [day, hour, weather] = st.split(",");
        await js(`(() => { const [d, h] = document.querySelectorAll('.live input[type=range]');
          for (const [e, v] of [[d, ${Number(day)}], [h, ${Number(hour)}]]) { e.value = v; e.dispatchEvent(new Event('input')); }
          document.querySelector('[data-weather=${JSON.stringify(weather)}]').click();
        })()`);
        if (hoverAt) await point();
        await new Promise((r) => setTimeout(r, 2000));
        win.webContents.invalidate();
        await new Promise((r) => setTimeout(r, 150));
        fs.writeFileSync(file.replace(/\.png$/, `_${n + 1}.png`), (await win.webContents.capturePage()).toPNG());
      }
      // --shot-test-save: moves the date, saves the state, goes back to the start, loads it again
      // and deletes it; prints the hash after each (the start's must come back, then the saved one)
      if (process.argv.includes("--shot-test-save")) {
        const rest = () => new Promise((r) => setTimeout(r, 2500));
        const hash = async () => String(await js("document.querySelector('[data-hash]')?.textContent"));
        const click = (text: string) => js(`(() => { const b = [...document.querySelectorAll('.live button')].find((e) => e.textContent.trim() === ${JSON.stringify(text)}); b?.click(); return !!b; })()`);
        await click("Back to the start");
        await rest();
        const start = await hash();
        await js("(() => { const e = document.querySelector('.live input[type=range]'); e.value = 40; e.dispatchEvent(new Event('input')); })()");
        await rest();
        const moved = await hash();
        await js("document.querySelector('#test-state-name').value = 'Check 1'");
        await click("Save");
        await rest();
        await click("Back to the start");
        await rest();
        const back = await hash();
        const loaded = await click("Check 1");
        await rest();
        const again = await hash();
        await click("Delete");
        await click("Really?");
        await rest();
        const gone = !(await click("Check 1"));
        const ok = start === back && moved === again && start !== moved && loaded === true && gone;
        console.log(`saved states: ${ok ? "ok" : "WRONG"} (${start} ${moved} ${back} ${again}, loaded ${String(loaded)}, deleted ${String(gone)})`);
      }
      console.log(`test map: ${String(await js("[...document.querySelectorAll('.test-box tr')].find((r) => r.textContent.startsWith('hash'))?.textContent + ' ' + document.querySelector('.test-box .about p')?.textContent"))}`);
      await new Promise((r) => setTimeout(r, 2500));
    }
    // --shot-hover=0.5,0.4: the pointer over that point of the map (shares of its picture)
    const hover = argValue("shot-hover")?.split(",").map(Number);
    if (hover) {
      await js(`(() => { const c = document.querySelector('.map canvas'); const r = c.getBoundingClientRect();
        c.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, clientX: r.left + r.width * ${hover[0]}, clientY: r.top + r.height * ${hover[1]} }));
        const k = document.querySelector('.season-key'); if (k) k.scrollIntoView({ block: 'center' }); })()`);
      await new Promise((done) => setTimeout(done, 300));
    }
    // --shot-gen[=random|custom|code]: the Map generation tab, after its preview is drawn
    if (process.argv.some((a) => a.startsWith("--shot-gen"))) {
      await js(pressKey("G"));
      const m = argValue("shot-gen");
      if (m) await js(pressKey({ random: "1", custom: "2", code: "3" }[m] ?? "2"));
      await wait("document.querySelector('.pv-img')?.getAttribute('src')?.startsWith('data:') === true");
      // --shot-click=<selector>[,<selector>...]: clicks these first (e.g. wind points), in order
      const clicks = argValue("shot-click");
      if (clicks) {
        for (const sel of clicks.split(",")) {
          await js(`document.querySelectorAll(${JSON.stringify(sel.split("#")[0])})[${Number(sel.split("#")[1] ?? 0)}]?.dispatchEvent(new MouseEvent('click', { bubbles: true }))`);
          await new Promise((r) => setTimeout(r, 400));
        }
        await new Promise((r) => setTimeout(r, 1200));
      }
      // --shot-gen-start=<code>: makes that world through the queue and waits for it (up to
      // 20 min; an end-to-end check of the tab)
      const startCode = argValue("shot-gen-start");
      if (startCode) {
        await js(`window.game.genStart(${JSON.stringify(startCode)}, "Shot test")`);
        for (let i = 0; i < 4800; i++) {
          const st: unknown = await js(`window.game.genJobs().then((j) => j.at(-1)?.state)`);
          if (st === "done" || st === "failed" || st === "cancelled") break;
          await new Promise((r) => setTimeout(r, 250));
        }
      }
    }
    // --shot-paper[=<zoom steps>]: the big paper map (drawn first if needed, up to 10 min),
    // then that many + presses
    if (process.argv.some((a) => a.startsWith("--shot-paper"))) {
      await js(pressKey("P"));
      for (let i = 0; i < 2400; i++) {
        const done: unknown = await js("document.querySelector('.paper-layer img') !== null || /could not|no bake/.test(document.querySelector('.paper-wait')?.textContent ?? '')");
        if (done === true) break;
        await new Promise((r) => setTimeout(r, 250));
      }
      // (--shot-paper-at=<x,y>: about this point, km, with the wheel, instead of the middle)
      const about = argValue("shot-paper-at")?.split(",").map(Number);
      for (let i = 0; i < Number(argValue("shot-paper") ?? 0); i++) {
        if (about) {
          await js(`(() => { const port = document.querySelector('.paper .paper-port'), r = port.getBoundingClientRect();
            window.paperAt ??= (() => { const l = document.querySelector('.paper .paper-layer').getBoundingClientRect(), k = l.width / (parseFloat(document.querySelector('.paper .paper-layer').style.width) / 50);
              return [l.left + ${about[0]} * k, l.top + ${about[1]} * k]; })();
            port.dispatchEvent(new WheelEvent('wheel', { deltaY: -1, clientX: window.paperAt[0], clientY: window.paperAt[1], bubbles: true, cancelable: true })); })()`);
          continue;
        }
        await js(pressKey("+"));
        await new Promise((r) => setTimeout(r, 100));
      }
      // --shot-grid: with the map grid
      if (process.argv.includes("--shot-grid")) await js(pressKey("G"));
    }
    // --shot-pan (with --shot-paper): drags the paper map for 3 s at four zooms and prints the
    // time between frames (the M1 gate: a 100 km world pans smoothly)
    if (process.argv.includes("--shot-pan")) {
      const res: unknown = await js(`(async () => {
        const port = document.querySelector('.paper-port'), out = [];
        const key = (k) => window.dispatchEvent(new KeyboardEvent('keydown', { key: k }));
        const frame = () => new Promise((r) => requestAnimationFrame(r));
        const r = port.getBoundingClientRect(), cx = r.left + r.width / 2, cy = r.top + r.height / 2;
        const send = (type, x, y) => port.dispatchEvent(new PointerEvent(type, { clientX: x, clientY: y, pointerId: 1, bubbles: true }));
        port.setPointerCapture = () => {};
        for (const steps of [0, 4, 4, 5]) {
          for (let i = 0; i < steps; i++) key('+');
          for (let i = 0; i < 30; i++) await frame();
          send('pointerdown', cx, cy);
          const gaps = [];
          let last = await frame();
          const t0 = last;
          while (last - t0 < 3000) {
            const a = (last - t0) / 3000 * 4 * Math.PI;
            send('pointermove', cx + 0.4 * r.width * Math.sin(a), cy + 0.4 * r.height * Math.sin(1.5 * a));
            const t = await frame();
            gaps.push(t - last);
            last = t;
          }
          send('pointerup', cx, cy);
          gaps.sort((p, q) => p - q);
          const at = (f) => gaps[Math.min(gaps.length - 1, Math.floor(f * gaps.length))].toFixed(1);
          out.push(document.querySelector('.paper-scale span').textContent + ' bar: ' + gaps.length + ' frames, median ' + at(0.5) + ' ms, 95 % ' + at(0.95) + ' ms, 99 % ' + at(0.99) + ' ms, longest ' + at(1) + ' ms');
        }
        return out.join('\\n');
      })()`);
      console.log(`pan test\n${String(res)}`);
      app.exit(0);
      return;
    }
    // --shot-wheel (with --shot-paper): the wheel zooms about the pointer, so the place under it
    // stays there (user, 22 Dec: the map jumped away); two points off the middle, in and out
    if (process.argv.includes("--shot-wheel")) {
      const size = win.getContentBounds();
      console.log(`wheel test at ${Math.round(win.webContents.getZoomFactor() * 100)} %`);
      const under = async (x: number, y: number) => {
        win.webContents.sendInputEvent({ type: "mouseMove", x: x + 1, y });
        win.webContents.sendInputEvent({ type: "mouseMove", x, y });
        await new Promise((r) => setTimeout(r, 150));
        const s: unknown = await js("document.querySelector('.paper-where').textContent + ' | ' + document.querySelector('.paper-layer:not(.test-port *)').style.transform");
        return { text: String(s), x: parseFloat(String(s)), y: parseFloat(String(s).split("east, ")[1] ?? "") };
      };
      let bad = 0;
      for (const [fx, fy] of [[0.4, 0.35], [0.62, 0.7]]) {
        const [x, y] = [Math.round(size.width * fx), Math.round(size.height * fy)];
        await js(pressKey("F"));
        for (const up of [1, 1, 1, 1, -1, -1]) {
          const a = await under(x, y);
          win.webContents.sendInputEvent({ type: "mouseWheel", x, y, deltaX: 0, deltaY: 120 * up });
          await new Promise((r) => setTimeout(r, 150));
          const b = await under(x, y);
          const off = Math.hypot(a.x - b.x, a.y - b.y);
          if (!(off < 0.15) || a.text.split("|")[1] === b.text.split("|")[1]) {
            bad++;
            console.log(`wheel: from ${a.text} to ${b.text}`);
          }
        }
      }
      console.log(bad ? `wheel test: FAILED, ${bad} of 12 steps` : "wheel test: the place under the pointer stays, 12 steps");
      app.exit(bad ? 1 : 0);
      return;
    }
    // --shot-record=<n> or --shot-record=<name start>, e.g. "longest canyon"
    const recArg = argValue("shot-record");
    const rec = Number(recArg);
    if (recArg !== undefined) {
      const pick = Number.isInteger(rec)
        ? `document.querySelectorAll('.record')[${rec}]`
        : `[...document.querySelectorAll('.record')].find((r) => r.textContent.startsWith(${JSON.stringify(recArg)}))`;
      await js(`${pick}.click()`);
      if (process.argv.includes("--shot-detail")) {
        await js(pressKey("D"));
        await wait("document.querySelector('.detail-pic img') !== null || /Could not/.test(document.querySelector('.status').textContent)");
      }
    }
  }
  // --shot-settings: the settings window over the screen shown
  // --shot-settings[=<page>]: the settings, on that page (1 to 3)
  if (process.argv.some((v) => /^--shot-settings(=|$)/.test(v))) {
    await js(pressKey("s"));
    await js(`document.querySelector('.set-tabs button:nth-child(${Number(argValue("shot-settings") ?? 1)})').click()`);
  }
  await new Promise((r) => setTimeout(r, 1500));
  // --shot-hover-ridge: the pointer put on the first ridge found on the 20 m map or the paper
  // map, to show its path
  if (process.argv.includes("--shot-hover-ridge")) {
    await js(`(() => { const t = document.querySelector('.detail-pic img') ?? document.querySelector('.paper-layer:not(.test-port *)')?.parentElement;
      if (!t) return;
      const r = t.getBoundingClientRect();
      for (let y = r.top + 4; y < r.bottom; y += 8) for (let x = r.left + 4; x < r.right; x += 8) {
        t.dispatchEvent(new PointerEvent('pointermove', { clientX: x, clientY: y, bubbles: true }));
        if (document.querySelector('.line-hover polyline')) return;
      } })()`);
    await new Promise((r) => setTimeout(r, 300));
  }
  // (a still page paints nothing, and the capture would wait for ever: ask for a frame)
  const again = setInterval(() => win.webContents.invalidate(), 200);
  fs.writeFileSync(file, (await win.webContents.capturePage()).toPNG());
  clearInterval(again);
  console.log("shot: saved", file);
  app.exit(0);
}

// (a browser refuses WebGL to a page after two resets of the graphics card; this is no web page,
// and the map draws itself again)
app.disableDomainBlockingFor3DAPIs();
app.whenReady().then(() => {
  ipcMain.handle("app:quit", () => app.quit());
  registerSandbox();
  const win = createWindow();
  const deps = { root: ROOT, sandbox: SANDBOX, exe: worldgenExe, win: () => (win.isDestroyed() ? undefined : win) };
  registerGenerate(deps);
  registerTestMap({
    root: ROOT,
    sandbox: SANDBOX,
    // (checks and review pictures never touch the player's saved states)
    states: HIDDEN ? path.join(SANDBOX, "_states") : path.join(app.getPath("userData"), "test-states"),
    exe: worldgenExe,
    run,
    world: (code) => {
      const w = knownWorld(code);
      return { code: w.code, label: w.label, km: w.km, dir: path.join(SANDBOX, w.code), bake: bakeDir(w.code) };
    },
  });
  // closing while a world is being made asks first; the world is then cancelled
  win.on("close", (ev) => {
    if (!generating() || SHOT || SMOKE_TEST) return;
    const r = dialog.showMessageBoxSync(win, {
      type: "question",
      buttons: ["Keep the game open", "Quit and cancel it"],
      defaultId: 0,
      cancelId: 0,
      message: "A world is being generated.",
      detail: "Quitting cancels it and removes what it has made so far.",
    });
    if (r === 0) ev.preventDefault();
    else stopAll(deps);
  });
  if (SHOT) {
    win.webContents.once("did-finish-load", () =>
      takeShot(win, path.resolve(SHOT)).catch((e: unknown) => {
        console.error(`shot: ${String(e)}`);
        app.exit(1);
      }),
    );
  }
  if (SMOKE_TEST) {
    win.webContents.once("did-finish-load", () => void runSmokeTest(win));
    win.webContents.once("did-fail-load", (_e, code, desc) => {
      console.error(`smoke test: page failed to load (${code} ${desc}): ${CLIENT_PAGE}`);
      app.exit(1);
    });
  }
});

app.on("window-all-closed", () => app.quit());
