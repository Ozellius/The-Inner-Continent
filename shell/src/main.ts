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
// --shot=<file.png>: see takeShot (checks/shot.ts, loaded only then).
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
    if (!fs.existsSync(f)) continue;
    // (a world whose file is damaged is left out: the others stay on the list)
    try {
      out.push(JSON.parse(fs.readFileSync(f, "utf-8")) as WorldInfo);
    } catch (e) {
      console.warn(`${f}: ${String(e)}`);
    }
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
    const work = path.join(SANDBOX, "_detail", `${process.pid}_${detailRuns++}`);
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
  // Of all a page may ask (camera, place, notifications...), the game's only copies text.
  const allowed = (what: string) => what === "clipboard-sanitized-write";
  win.webContents.session.setPermissionRequestHandler((_page, what, answer) => answer(allowed(what)));
  win.webContents.session.setPermissionCheckHandler((_page, what) => allowed(what));
  void win.loadFile(CLIENT_PAGE);
  return win;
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
      import("./checks/shot.js")
        .then((c) => c.takeShot(win, path.resolve(SHOT)))
        .catch((e: unknown) => {
          console.error(`shot: ${String(e)}`);
          app.exit(1);
        }),
    );
  }
  if (SMOKE_TEST) {
    win.webContents.once("did-finish-load", () => void import("./checks/smoke.js").then((c) => c.runSmokeTest(win)));
    win.webContents.once("did-fail-load", (_e, code, desc) => {
      console.error(`smoke test: page failed to load (${code} ${desc}): ${CLIENT_PAGE}`);
      app.exit(1);
    });
  }
});

app.on("window-all-closed", () => app.quit());
