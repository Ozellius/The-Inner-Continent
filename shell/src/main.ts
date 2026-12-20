// Electron shell: opens the game window and loads the built client (client/dist).
//
// With --smoke-test it waits until the client reports "ready", then quits with
// exit code 0, or 1 on an error or after 30 s. CI uses it to check that the
// window really opens on Windows and Linux.
import { app, BrowserWindow, ipcMain } from "electron";
import { execFile } from "node:child_process";
import * as fs from "node:fs";
import * as path from "node:path";

const SMOKE_TEST = process.argv.includes("--smoke-test");
const SMOKE_TIMEOUT_MS = 30_000;
// --shot=<file.png>: see takeShot.
const SHOT = process.argv.find((a) => a.startsWith("--shot="))?.slice(7);
const ROOT = path.join(__dirname, "..", "..");
const CLIENT_PAGE = path.join(ROOT, "client", "dist", "index.html");

// The sandbox's test worlds, prepared by tools/sandbox/build.py (M2, early part).
const SANDBOX = path.join(ROOT, "target", "sandbox");
const EXE_NAME = process.platform === "win32" ? "worldgen.exe" : "worldgen";

interface WorldInfo {
  code: string;
  label: string;
  km: number;
}

function sandboxWorlds(): WorldInfo[] {
  if (!fs.existsSync(SANDBOX)) return [];
  const out: WorldInfo[] = [];
  for (const d of fs.readdirSync(SANDBOX)) {
    const f = path.join(SANDBOX, d, "world.json");
    if (fs.existsSync(f)) out.push(JSON.parse(fs.readFileSync(f, "utf-8")) as WorldInfo);
  }
  // in the order of the test world list
  const list = path.join(ROOT, "tools", "sandbox", "worlds.txt");
  const order = fs.existsSync(list) ? fs.readFileSync(list, "utf-8").split(/\r?\n/).map((l) => l.split("|")[0]) : [];
  const rank = (w: WorldInfo) => (order.includes(w.code) ? order.indexOf(w.code) : order.length);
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

function run(file: string, args: string[], env: NodeJS.ProcessEnv): Promise<string> {
  return new Promise((resolve, reject) => {
    execFile(file, args, { cwd: ROOT, env: { ...process.env, ...env }, maxBuffer: 64 << 20 }, (err, out, stderr) =>
      err ? reject(new Error(`${path.basename(file)}: ${stderr.slice(-400) || err.message}`)) : resolve(out),
    );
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

function registerSandbox(): void {
  ipcMain.handle("sandbox:worlds", () => sandboxWorlds());
  ipcMain.handle("sandbox:world", (_e, code: unknown) => {
    const w = knownWorld(code);
    const dir = path.join(SANDBOX, w.code);
    const index: unknown = JSON.parse(fs.readFileSync(path.join(dir, "index.json"), "utf-8"));
    const overview = `data:image/jpeg;base64,${fs.readFileSync(path.join(dir, "overview.jpg")).toString("base64")}`;
    // the rules that chose the places (data/game/sites), shown on each place's card
    const rules: Record<string, unknown> = {};
    for (const f of ["land_index", "traces", "trails", "beavers", "finds", "specials"]) {
      const p = path.join(ROOT, "data", "game", "sites", `${f}.json`);
      if (fs.existsSync(p)) rules[f] = JSON.parse(fs.readFileSync(p, "utf-8"));
    }
    return { ...w, index, overview, rules };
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
    backgroundColor: "#f3eedf",
    title: "The Inner Continent",
    webPreferences: {
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
      preload: path.join(__dirname, "preload.js"),
      // a picture for a review is drawn off-screen (Windows may refuse to capture the window)
      offscreen: SHOT !== undefined,
    },
    show: SHOT === undefined,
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
// draws that place's 20 m map.
const argValue = (name: string) => process.argv.find((a) => a.startsWith(`--${name}=`))?.slice(name.length + 3);

async function takeShot(win: BrowserWindow, file: string): Promise<void> {
  const js = (s: string) => win.webContents.executeJavaScript(s).catch(() => undefined);
  const wait = async (test: string) => {
    for (let i = 0; i < 240 && !(await js(test)); i++) await new Promise((r) => setTimeout(r, 250));
  };
  await wait("window.gameStatus === 'ready'");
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
  await new Promise((r) => setTimeout(r, 1500));
  fs.writeFileSync(file, (await win.webContents.capturePage()).toPNG());
  console.log("shot: saved", file);
  app.exit(0);
}

app.whenReady().then(() => {
  ipcMain.handle("app:quit", () => app.quit());
  registerSandbox();
  const win = createWindow();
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
