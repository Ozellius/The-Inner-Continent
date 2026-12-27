// Electron shell: opens the game window and loads the built client (client/dist).
//
// With --smoke-test it waits until the client reports "ready", then quits with
// exit code 0, or 1 on an error or after 30 s. CI uses it to check that the
// window really opens on Windows and Linux.
import { app, BrowserWindow, dialog, ipcMain } from "electron";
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
  await key("s");
  check("S opens the settings", (await open()) === true);
  await click("[data-set=text] button:nth-child(5)");
  check("a text colour applies", (await css("text")) === "#86dfe4" && gold === "#f7cf46");
  await click("[data-set=border] button:nth-child(4)");
  check("a border colour redraws the casing", (await css("box")) !== casing);
  await click("[data-set=tape] button:nth-child(7)");
  check("a dark label takes light letters", (await css("tape-ink")) === "#f7f4ea");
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
  check("the choices are kept", (await cast()) && (await fog()) === "#3c444c dots #e8762c" && (await css("tape-ink")) === "#f7f4ea" && Math.abs(win.webContents.getZoomFactor() - 1.3) < 0.001);
  await key("s");
  await click(".set-foot button");
  check("Default values brings the first look back", (await css("text")) === gold && (await css("box")) === casing && !(await cast()) && (await fog()) === "#efe6d2 none #d7cbb2" && Math.abs(win.webContents.getZoomFactor() - 1) < 0.001);
  await key("Escape");
  await js("localStorage.setItem('settings', '{broken')");
  await reloadPage(win);
  check("broken settings give the defaults", (await js("window.gameStatus")) === "ready" && (await css("text")) === gold);
  console.log(bad ? `settings check: FAILED, ${bad}` : "settings check: all passed");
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
  const key = (k: string) => js(`window.dispatchEvent(new KeyboardEvent('keydown', { key: '${k}' }))`);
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
  await key("b");
  check("B opens the test map again", await until(`${title}.includes('Test map') && ${open} && document.querySelector('.test-box .about p').textContent === 'The same world as at every launch.'`));
  check("without the states of the square", (await js(has("Square check"))) === false);
  await key("l");
  await key("v");
  // (left at once, then asked again: only the last map asked for may open)
  await key("b");
  await key("l");
  await key("v");
  check("the square opens again, the same", (await until(`${title}.includes('Live view') && ${open}`)) && (await hash()) === first, first);
  check("with its states", await until(has("Square check")));
  await press("Delete");
  await press("Really?");
  check("which can be deleted", await until(`!${has("Square check")}`));
  check("no message is left over the map", await until("document.querySelector('.test-box .paper-wait').hidden === true", 60));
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
  const key = async (keyCode: string) => {
    win.webContents.sendInputEvent({ type: "keyDown", keyCode });
    if (keyCode.length === 1) win.webContents.sendInputEvent({ type: "char", keyCode });
    win.webContents.sendInputEvent({ type: "keyUp", keyCode });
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
  await key("v");
  await key("c");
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
  await key("v");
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
  check("a river is waded, and its time told", /^1 · \d+ min$/.test(summer.fords), summer.fords);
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
  await button("Delete");
  await button("Really?");
  await pause(300);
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
  await js("window.dispatchEvent(new KeyboardEvent('keydown', { key: 'a' }))");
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
    await js(`window.dispatchEvent(new KeyboardEvent('keydown', { key: '${k}' }))`);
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
    if (side.scrollHeight > side.clientHeight + 2) out.push('the column scrolls by ' + (side.scrollHeight - side.clientHeight));
    for (const e of document.querySelectorAll('.gui .key-btn, .gui .gui-rows dd')) if (e.scrollWidth > e.clientWidth + 1) out.push(e.textContent + ' is cut');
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
      await key("x");
    }
  }
  check("the Route box is among them", (await js("document.querySelector('.gui-route').hidden")) === false);
  await key("Escape");
  win.webContents.setZoomFactor(1);
  await pause();
  const place = () => js("document.querySelector('.test-port .paper-layer').style.transform");
  const bar = () => js("document.querySelector('.gui-scale').textContent + document.querySelector('.gui-scale i').style.width");
  const folded = () => js("document.querySelector('.test-box').classList.contains('folded')");
  await key("f");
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
  await key("c");
  const p1 = await place();
  const later = Number(await js("(() => { const l = [...document.querySelectorAll('.gui [aria-disabled=true]')]; l.forEach((b) => b.click()); return l.filter((b) => /^Comes with M/.test(b.title)).length; })()"));
  await pause();
  check("the greyed buttons do nothing and say when they come", later === 11 && (await place()) === p1 && (await js("document.querySelector('.settings')")) === null, String(later));
  await key("x");
  check("X folds the column and the tabs", (await folded()) === true && (await js("document.querySelector('.sb-tabs').offsetHeight + document.querySelector('.test-box > .side').offsetHeight")) === 0);
  await key("Escape");
  check("Escape brings them back", (await folded()) === false && Number(await js("document.querySelector('.sb-tabs').offsetHeight")) > 0);
  await press("Settings");
  check("Settings opens the settings", (await js("document.querySelector('.settings') !== null")) === true);
  await key("Escape");
  console.log(bad ? `game interface check: FAILED, ${bad}` : "game interface check: all passed");
  return bad ? 1 : 0;
}

async function takeShot(win: BrowserWindow, file: string): Promise<void> {
  const js = (s: string) => win.webContents.executeJavaScript(s).catch(() => undefined);
  const wait = async (test: string) => {
    for (let i = 0; i < 240 && !(await js(test)); i++) await new Promise((r) => setTimeout(r, 250));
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
    // keys (e.g. c++ to centre on the explorer and zoom in); it prints the hash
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
      await js(`window.dispatchEvent(new KeyboardEvent('keydown', { key: '${liveAt ? "v" : "t"}' }))`);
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
      if (process.argv.includes("--shot-test-scenes")) {
        app.exit(await checkScenes(win));
        return;
      }
      if (process.argv.includes("--shot-test-live")) {
        app.exit(await checkLive(win));
        return;
      }
      if (process.argv.includes("--shot-test-move")) {
        app.exit(await checkMove(win));
        return;
      }
      for (const key of argValue("shot-test") ?? "") {
        await js(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(key)} }))`);
        await new Promise((r) => setTimeout(r, 400));
      }
      // --shot-test-replay=<id>[,<step>]: replays that scenario, then opens that step of it
      const scene = argValue("shot-test-replay")?.split(",");
      if (scene) {
        await js("window.dispatchEvent(new KeyboardEvent('keydown', { key: 'a' }))");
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
      // --shot-test-then=<keys>: keys pressed after the walk (e.g. C+ to centre there)
      for (const key of argValue("shot-test-then") ?? "") {
        await js(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(key)} }))`);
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
      // --shot-test-route=76.5,82.4;78.0,79.3: draws the way through these points; with
      // --shot-test-go=<speed>[,<seconds>] the explorer walks it, for so long (else to its end)
      const route = argValue("shot-test-route")?.split(";") ?? [];
      for (const at of route) {
        await js(`document.querySelector('.test-port').dispatchEvent(new CustomEvent('route', { detail: [${at.split(",").map(Number).join(", ")}] }))`);
        await new Promise((r) => setTimeout(r, 1200));
      }
      const [pace, seconds] = argValue("shot-test-go")?.split(",").map(Number) ?? [];
      if (pace) {
        await js(`document.querySelector('[data-speed="${pace}"]').click()`);
        await js("window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter' }))");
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
        await js(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(key)} }))`);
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
      await js("window.dispatchEvent(new KeyboardEvent('keydown', { key: 'g' }))");
      const m = argValue("shot-gen");
      if (m) await js(`window.dispatchEvent(new KeyboardEvent('keydown', { key: '${{ random: "1", custom: "2", code: "3" }[m] ?? "2"}' }))`);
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
      await js("window.dispatchEvent(new KeyboardEvent('keydown', { key: 'p' }))");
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
        await js("window.dispatchEvent(new KeyboardEvent('keydown', { key: '+' }))");
        await new Promise((r) => setTimeout(r, 100));
      }
      // --shot-grid: with the map grid
      if (process.argv.includes("--shot-grid")) await js("window.dispatchEvent(new KeyboardEvent('keydown', { key: 'g' }))");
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
        await js("window.dispatchEvent(new KeyboardEvent('keydown', { key: 'f' }))");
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
        await js("window.dispatchEvent(new KeyboardEvent('keydown', { key: 'd' }))");
        await wait("document.querySelector('.detail-pic img') !== null || /Could not/.test(document.querySelector('.status').textContent)");
      }
    }
  }
  // --shot-settings: the settings window over the screen shown
  if (process.argv.includes("--shot-settings")) await js("window.dispatchEvent(new KeyboardEvent('keydown', { key: 's' }))");
  await new Promise((r) => setTimeout(r, 1500));
  // --shot-hover-ridge: the pointer put on the first ridge found on the 20 m map or the paper
  // map, to show its path
  if (process.argv.includes("--shot-hover-ridge")) {
    await js(`(() => { const t = document.querySelector('.detail-pic img') ?? document.querySelector('.paper-layer:not(.test-port *)')?.parentElement;
      if (!t) return;
      const r = t.getBoundingClientRect();
      for (let y = r.top + 4; y < r.bottom; y += 8) for (let x = r.left + 4; x < r.right; x += 8) {
        t.dispatchEvent(new PointerEvent('pointermove', { clientX: x, clientY: y, bubbles: true }));
        if (document.querySelector('.ridge-hover polyline')) return;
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
      return { code: w.code, label: w.label, dir: path.join(SANDBOX, w.code), bake: bakeDir(w.code) };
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
