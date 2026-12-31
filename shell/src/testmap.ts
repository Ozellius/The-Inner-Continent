// The sandbox's Test map tab (GM6d): the fixed square kept in data/sandbox/testmap, or a square
// of a generated world opened live (cut out of it by the core and kept a while), and those next to
// it as the explorer walks on (the sheets of the map are shared by a world's squares), its hash,
// its map drawn by the core (once, then kept; the season is laid over it), what a cell holds, the
// snow and the ice of a day, the game that runs on it (engine.ts) and the games the user saves.
import { app, ipcMain, type WebContents } from "electron";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import * as fs from "node:fs";
import * as path from "node:path";
import { Engine } from "./engine";
import { behind } from "./generate";

interface TestDeps {
  root: string;
  /** target/sandbox */
  sandbox: string;
  /** The folder of the saved games. */
  states: string;
  exe: () => string;
  run: (file: string, args: string[], env: NodeJS.ProcessEnv) => Promise<string>;
  /** A generated world the sandbox knows: its folder, and its bake if there is one. */
  world: (code: unknown) => { code: string; label: string; km: number; dir: string; bake?: string };
}

interface Drawing {
  /** Set once it has ended: "" when it went well. */
  ended?: string;
  stop?: () => void;
}

/** Squares of generated worlds kept beside the test map: cells and pictures. */
const SQUARES_KEPT = 6;
/** Worlds whose shared sheets and parts of the paper map are kept. */
const WORLDS_KEPT = 3;
/** What was used so lately is never cleared, ms: another window may be on it. Each window marks
 * its own every minute. */
const IN_USE = 180_000;
/** Side of a square, of a sheet and of a part of the paper map, km (core/src/testmap.rs). */
const [SQUARE_KM, SHEET_KM, PART_KM] = [10, 2, 20];
/** Parts of the paper map drawn at the same time. */
const PARTS_AT_ONCE = 2;
/** A square: its folder, the world it was cut from (none: the test map), its corner, km. */
interface Square {
  dir: string;
  world: string | null;
  x0: number;
  y0: number;
}
/** A land index file. Its places' seeds are longer than a JavaScript number holds exactly: they
 * are kept as text. */
export const readIndex = (file: string): unknown => JSON.parse(fs.readFileSync(file, "utf-8").replace(/"seed":\s*(\d+)/g, '"seed":"$1"'));
/** A part of a file. */
function slice(file: string, from: number, size: number): Uint8Array {
  const b = new Uint8Array(size);
  const fd = fs.openSync(file, "r");
  try {
    fs.readSync(fd, b, 0, size, from);
  } finally {
    fs.closeSync(fd);
  }
  return b;
}

/** Cells a side of a day's snow and ice (core/src/sky.rs, 40 m). */
const SNOW_N = 250;

export function registerTestMap(d: TestDeps): void {
  const fixed = path.join(d.root, "data", "sandbox", "testmap");
  // the square shown: the test map's folder, or that of a square of a world
  let dir = fixed;
  let opened = 0;
  /** The square opened, those prepared from it by their corner ("x0_y0"), and where the game
   * began. */
  let square: Square = { dir: fixed, world: null, x0: 0, y0: 0 };
  let around = new Map<string, Square>();
  let coming: Square | null = null;
  const key = (s: { x0: number; y0: number }) => `${s.x0}_${s.y0}`;
  /** The square a page speaks of: by its corner, or the one shown. */
  const named = (k: unknown): Square => {
    if (k === null || k === undefined) return square;
    const s = typeof k === "string" ? around.get(k) : undefined;
    if (!s) throw new Error("this ground is not ready");
    return s;
  };
  const kept = path.join(d.sandbox, "_test");
  const squares = path.join(d.sandbox, "_live");
  const sheets = path.join(d.sandbox, "_sheets");
  const read = (f: string): unknown => JSON.parse(fs.readFileSync(path.join(dir, f), "utf-8"));
  const drawings = new Map<string, Drawing>();

  const short = (...parts: string[]): string => {
    const h = createHash("sha256");
    for (const p of parts) h.update(`${p}\n`);
    return h.digest("hex").slice(0, 12);
  };
  /** The program the pictures and the squares were made by. */
  const program = (): string => {
    const st = fs.statSync(d.exe());
    return short(`${st.size} ${st.mtimeMs}`);
  };
  const name = (square: string): string => short(fs.readFileSync(path.join(square, "hash.txt"), "utf-8"));
  /** The folder of the pictures, or of the tables of the year, by program, then by map: another
   * map or program gives another folder, so an old picture is never shown. */
  const folder = (what: "map" | "year", of = dir): string => path.join(kept, program(), name(of), what);
  /** Clears what is of no more use in `where`: what another program made, then the squares
   * opened longest ago. */
  const tidy = (where: string, keep: string[], most = SQUARES_KEPT): void => {
    const own = path.join(where, program());
    if (!fs.existsSync(where)) return;
    // (a file still in use goes the next time)
    const drop = (f: string) => {
      try {
        if (Date.now() - fs.statSync(f).mtimeMs < IN_USE) return;
        fs.rmSync(f, { recursive: true, force: true, maxRetries: 3 });
      } catch (e) {
        console.warn(`not cleared yet: ${String(e)}`);
      }
    };
    for (const f of fs.readdirSync(where)) if (path.join(where, f) !== own) drop(path.join(where, f));
    if (!fs.existsSync(own)) return;
    const old = fs.readdirSync(own).filter((f) => !keep.includes(f)).map((f) => ({ f: path.join(own, f), at: fs.statSync(path.join(own, f)).mtimeMs }));
    for (const o of old.sort((a, b) => b.at - a.at).slice(Math.max(0, most - keep.length))) drop(o.f);
  };
  /** The square of a world around a point, cut out of it unless it is kept (about 7 s from a
   * bake; without one the ground is worked out first, which takes minutes). */
  const cuts = new Map<string, Promise<string>>();
  const files = (w: ReturnType<TestDeps["world"]>): string[] => {
    const index = path.join(w.dir, "index.json");
    return [index, ...(w.bake ? [path.join(w.bake, "meta.json")] : [])].map((f) => String(fs.statSync(f).mtimeMs));
  };
  /** What all the squares of a world share: the sheets of its map, the parts of its paper map. */
  const shared = (code: string, what: "map" | "paper"): string => {
    const w = d.world(code);
    const own = path.join(sheets, program(), short(w.code, ...files(w)));
    if (!fs.existsSync(path.join(own, what))) fs.mkdirSync(path.join(own, what), { recursive: true });
    return path.join(own, what);
  };
  const cut = async (code: unknown, x: unknown, y: unknown, corner?: [number, number]): Promise<string> => {
    const w = d.world(code);
    const at = [x, y].map((v) => {
      if (typeof v !== "number" || !Number.isFinite(v)) throw new Error("bad point");
      return v.toFixed(3);
    });
    const index = path.join(w.dir, "index.json");
    const from = corner ? [corner.join(",")] : [];
    const out = path.join(squares, program(), short(w.code, ...at, ...from, ...files(w)));
    if (!fs.existsSync(path.join(out, "hash.txt"))) {
      let p = cuts.get(out);
      if (!p) {
        p = (async () => {
          const cutWith = async (env: NodeJS.ProcessEnv) => {
            fs.rmSync(out, { recursive: true, force: true });
            fs.mkdirSync(out, { recursive: true });
            return (await d.run(d.exe(), ["testmap", "square", out, w.code, index, ...at, ...from], env)).trim();
          };
          let hash: string;
          try {
            if (!w.bake) throw new Error("no bake");
            hash = await cutWith({ BAKE: w.bake });
          } catch (e) {
            if (/no ground to stand on|less than/.test(String(e))) throw e;
            // (no bake, or one made by another version: the detail pass of the square)
            hash = await cutWith({ DETAIL: "1" });
          }
          fs.writeFileSync(path.join(out, "hash.txt"), `${hash}\n`);
          return out;
        })().finally(() => cuts.delete(out));
        cuts.set(out, p);
      }
      await p;
    }
    // (opened now: the last to go)
    fs.utimesSync(out, new Date(), new Date());
    tidy(squares, [...new Set([out, dir].filter((f) => f !== fixed).map((f) => path.basename(f)))]);
    return out;
  };
  /** The square of the world shown whose corner is there: cut, its year worked out. */
  const next = async (x0: number, y0: number): Promise<Square> => {
    const { world } = square;
    if (!world) throw new Error("the test map ends here");
    const k = key({ x0, y0 });
    const turn = opened;
    let s = around.get(k);
    if (!s || !fs.existsSync(path.join(s.dir, "hash.txt"))) {
      s = { dir: await cut(world, x0 + SQUARE_KM / 2, y0 + SQUARE_KM / 2, [x0, y0]), world, x0, y0 };
      if (turn !== opened) throw new Error("another map was opened meanwhile");
      around.set(k, s);
    }
    coming = s;
    await year(s.dir);
    return s;
  };
  const dayOf = (v: unknown): number => {
    if (typeof v !== "number" || !Number.isFinite(v)) throw new Error("bad day");
    return Math.min(365, Math.max(1, Math.round(v)));
  };

  ipcMain.handle("test:open", async (_e, at: unknown) => {
    const { code, x, y } = (at ?? {}) as Record<string, unknown>;
    const turn = ++opened;
    const to = at ? await cut(code, x, y) : fixed;
    if (turn !== opened) throw new Error("another map was opened meanwhile");
    close();
    dir = to;
    const state = read("state.json") as { code: string; x0: number; y0: number };
    square = { dir, world: at ? state.code : null, x0: state.x0, y0: state.y0 };
    around = new Map([[key(square), square]]);
    coming = null;
    start = square;
    const hash = (await d.run(d.exe(), ["testmap", "hash", dir], {})).trim();
    const expected = fs.readFileSync(path.join(dir, "hash.txt"), "utf-8").trim();
    const rules: Record<string, unknown> = {};
    for (const f of ["land_index", "traces", "trails", "beavers", "finds", "specials"]) {
      const p = path.join(d.root, "data", "game", "sites", `${f}.json`);
      if (fs.existsSync(p)) rules[f] = JSON.parse(fs.readFileSync(p, "utf-8"));
    }
    const weathers = (JSON.parse(fs.readFileSync(path.join(d.root, "data", "game", "sky", "weather.json"), "utf-8")) as { id: string; name: string }[]).map((w) => ({ id: w.id, name: w.name }));
    // the debug layer: the tables the cells point into, and the texts of Look
    const table = (p: string): unknown => JSON.parse(fs.readFileSync(path.join(d.root, "data", "game", `${p}.json`), "utf-8"));
    const debug = { ...Object.fromEntries(["ground_types", "vegetation_types", "forest_stands", "shrub_stands"].map((t) => [t, table(`world/${t}`)])), texts: table("text/look") };
    const numbers = (p: string) => Object.fromEntries((table(p) as { id: string; value: number }[]).map((v) => [v.id, v.value]));
    const walk = numbers("move/walk_rules");
    // (the places that are hidden until found)
    const hidden = new Set((table("look/look_places") as { id: string; seen_from?: number }[]).filter((r) => r.seen_from !== undefined).map((r) => r.id));
    const names = (table("map/names") as { kind: string }[]).map((r) => ({ ...r, hidden: hidden.has(r.kind) }));
    // (the scenarios are of the fixed map only)
    const scenarios = at ? [] : table("sandbox/scenarios");
    return { state, scenarios, walk, paths: table("move/path_levels"), legend: table("map/legend"), names, notes: numbers("map/note_rules"), cairns: table("move/cairns"), index: readIndex(path.join(dir, "index.json")), hash, expected, rules, weathers, debug };
  });
  // the cells: heights, grounds, plant covers and how dense, waters, cliffs as drawn
  /** The sinkholes of a square (none where the world has none). */
  const holes = (at: string): unknown => {
    const f = path.join(at, "dolines.json");
    return fs.existsSync(f) ? JSON.parse(fs.readFileSync(f, "utf-8")) : [];
  };
  ipcMain.handle("test:ground", async (_e, k: unknown) => {
    const at = named(k).dir;
    const cliffs = path.join(await year(at), "cliffs.u8");
    const f = (name: string) => new Uint8Array(fs.readFileSync(path.join(at, name)));
    return { n: (JSON.parse(fs.readFileSync(path.join(at, "meta.json"), "utf-8")) as { n: number }).n, heights: f("e.f32"), ground: f("ground.u8"), veg: f("veg.u8"), cover: f("vden.u8"), water: f("water.u8"), cliffs: new Uint8Array(fs.readFileSync(cliffs)), holes: holes(at) };
  });

  // the snow and ice of every day of the year, worked out once (about a second)
  const years = new Map<string, Promise<string>>();
  const year = (of = dir): Promise<string> => {
    const out = folder("year", of);
    if (fs.existsSync(path.join(out, "done"))) return Promise.resolve(out);
    let p = years.get(out);
    if (!p) {
      p = d
        .run(d.exe(), ["testmap", "year", of, out], {})
        .then(() => {
          fs.writeFileSync(path.join(out, "done"), "");
          return out;
        })
        .finally(() => years.delete(out));
      years.set(out, p);
    }
    return p;
  };
  ipcMain.handle("test:snow", async (_e, v: unknown, k: unknown) => {
    const day = dayOf(v);
    const out = await year(named(k).dir);
    const size = SNOW_N * SNOW_N;
    const part = (name: string) => slice(path.join(out, name), (day - 1) * size, size);
    return { n: SNOW_N, snow: part("snow.u8"), ice: part("ice.u8") };
  });
  // every plant of the map (core/src/mapdraw/draw.rs, plants)
  ipcMain.handle("test:plants", async (_e, k: unknown) => new Uint8Array(fs.readFileSync(path.join(await year(named(k).dir), "plants.bin"))));
  // the altitudes along the contours (core/src/numbers), the farthest scales first
  ipcMain.handle("test:numbers", async (_e, k: unknown) => JSON.parse(fs.readFileSync(path.join(await year(named(k).dir), "numbers.json"), "utf-8")) as unknown);
  // where the names of its places can lie (core/src/names.rs)
  ipcMain.handle("test:names", async (_e, k: unknown) => JSON.parse(fs.readFileSync(path.join(await year(named(k).dir), "names.json"), "utf-8")) as unknown);
  // how each kind of ground and each plant is coloured on a day (core/src/mapdraw/tint.rs)
  ipcMain.handle("test:colours", async (_e, v: unknown, k: unknown) => {
    const out = await year(named(k).dir);
    const part = (name: string) => {
      const f = path.join(out, name);
      const size = fs.statSync(f).size / 365;
      return slice(f, (dayOf(v) - 1) * size, size);
    };
    return { tint: part("tint.i16"), leaves: part("leaves.u8") };
  });

  // the game on the square shown, for the page that asked for it: it ends with another map, on
  // the page's word, or when the program ends (its input closes)
  let game: { id: number; engine: Engine } | null = null;
  let start = square;
  /** A square of the world, ready to walk on: read by the game too. */
  const bring = async (x0: number, y0: number): Promise<Square> => {
    const s = await next(x0, y0);
    await playing().ask({ do: "ground", dir: s.dir, year: await year(s.dir) });
    return s;
  };
  /** Marks the squares of this window as in use: the one shown and the one ahead. */
  const using = (): void => {
    const now = new Date();
    const world = square.world ? [path.dirname(shared(square.world, "map"))] : [];
    const all = [square, coming ?? square].filter((s) => fs.existsSync(path.join(s.dir, "hash.txt"))).flatMap((s) => [s.dir, path.dirname(folder("map", s.dir))]);
    for (const f of [...all, ...world].filter((f) => f !== fixed && fs.existsSync(f))) fs.utimesSync(f, now, now);
  };
  setInterval(() => {
    try {
      using();
    } catch (e) {
      console.warn(`not marked: ${String(e)}`);
    }
  }, 60_000).unref();
  /** The game goes on on another square. */
  const enter = (s: Square): void => {
    square = s;
    dir = s.dir;
    // (used now: the last to go)
    fs.utimesSync(dir, new Date(), new Date());
  };
  const close = (): void => {
    game?.engine.stop();
    game = null;
  };
  const playing = (): Engine => {
    if (!game) throw new Error("no game is running");
    return game.engine;
  };
  ipcMain.handle("test:play", async (e, id: unknown) => {
    if (typeof id !== "number") throw new Error("bad game");
    const at = dir;
    const files = await year();
    if (at !== dir) throw new Error("another map was opened meanwhile");
    close();
    const page: WebContents = e.sender;
    const tell = (...m: unknown[]) => {
      if (!page.isDestroyed()) page.send("test:up", id, ...m);
    };
    const engine = new Engine(d.exe(), ["testmap", "play", dir, files, ...(square.world ? [d.world(square.world).bake ?? []].flat() : [])], d.root, tell, (why) => tell(null, {}, why));
    game = { id, engine };
    page.once("destroyed", () => {
      if (game?.engine === engine) close();
    });
  });
  ipcMain.on("test:stop", (_e, id: unknown) => {
    if (game?.id === id) close();
  });
  // (answered by a message as the updates are, so that they keep their order)
  ipcMain.on("test:do", (e, id: unknown, ask: unknown, intent: unknown) => {
    const answer = (error: string | null, ok?: unknown) => {
      if (!e.sender.isDestroyed()) e.sender.send("test:re", ask, error, ok);
    };
    const run = async () => {
      if (game?.id !== id) throw new Error("no game is running");
      if (typeof intent !== "object" || intent === null || JSON.stringify(intent).length > 200_000) throw new Error("bad intent");
      const it = intent as Record<string, unknown>;
      // (the page names a square; its folders are the shell's business)
      if (it.do === "ground" || it.do === "load") throw new Error("bad intent");
      if (it.do === "enter") {
        const s = named(it.square);
        const ok = await playing().ask({ do: "enter" });
        enter(s);
        return ok;
      }
      if (it.do === "start" && key(start) !== key(square)) {
        const s = await bring(start.x0, start.y0);
        const ok = await playing().ask(it);
        enter(s);
        return ok;
      }
      return playing().ask(it);
    };
    run().then(
      (ok) => answer(null, ok),
      (x: unknown) => answer(x instanceof Error ? x.message : String(x)),
    );
  });
  // the square whose corner is there, once it can be entered (`near`: the point looked at): its
  // key, its places
  ipcMain.handle("test:next", async (_e, x0: unknown, y0: unknown) => {
    const c = [x0, y0].map((v) => {
      if (typeof v !== "number" || !Number.isInteger(v) || v < 0) throw new Error("bad corner");
      return v;
    });
    const s = await next(c[0], c[1]);
    return { square: key(s), index: readIndex(path.join(s.dir, "index.json")) };
  });
  ipcMain.handle("test:bring", async (_e, k: unknown) => {
    const s = named(k);
    await bring(s.x0, s.y0);
  });
  // a scenario replayed by the core, as the automatic checks do (core/src/scenario.rs)
  ipcMain.handle("test:replay", async (_e, id: unknown) => {
    if (dir !== fixed) throw new Error("the scenarios are of the test map");
    if (typeof id !== "string" || !/^[a-z_]+$/.test(id)) throw new Error("bad scenario");
    return JSON.parse(await d.run(d.exe(), ["testmap", "scenario", dir, id, await year()], {})) as unknown;
  });

  // the saved games: one small file each, named by the user; each world has its own (before 29
  // Dec each square had: those folders are read too)
  const states = (): string[] => {
    if (!square.world) return [d.states];
    const code = square.world;
    const old = fs.existsSync(d.states) ? fs.readdirSync(d.states).filter((f) => f.startsWith(`${code}_`) && /^\d+_\d+$/.test(f.slice(code.length + 1))) : [];
    return [code, ...old].map((f) => path.join(d.states, f));
  };
  const file = (name: unknown): string => {
    if (typeof name !== "string" || !/^[\p{L}\p{N}][\p{L}\p{N} _-]{0,39}$/u.test(name)) throw new Error("a name takes letters, digits, spaces, - and _, up to 40");
    const all = states().map((s) => path.join(s, `${name.trim()}.json`));
    return all.find((f) => fs.existsSync(f)) ?? all[0];
  };
  ipcMain.handle("test:states", () => {
    const all = states().filter((s) => fs.existsSync(s)).flatMap((s) => fs.readdirSync(s));
    return [...new Set(all.filter((f) => f.endsWith(".json")).map((f) => f.slice(0, -5)))].sort((a, b) => a.localeCompare(b));
  });
  ipcMain.handle("test:save", async (_e, name: unknown) => {
    const f = path.join(states()[0], path.basename(file(name)));
    const kept = await playing().ask({ do: "keep" });
    fs.mkdirSync(path.dirname(f), { recursive: true });
    // written beside it, then put in its place: a crash never leaves half a saved game
    const part = `${f}.part`;
    fs.writeFileSync(part, `${JSON.stringify(kept)}\n`);
    fs.renameSync(part, f);
  });
  // (whether it was saved on this same map)
  ipcMain.handle("test:load", async (_e, name: unknown) => {
    let kept: { state?: { x0?: unknown; y0?: unknown } };
    try {
      kept = JSON.parse(fs.readFileSync(file(name), "utf-8"));
    } catch {
      throw new Error("this saved game cannot be read: its file is damaged");
    }
    const { x0, y0 } = kept.state ?? {};
    if (!square.world || typeof x0 !== "number" || typeof y0 !== "number" || key({ x0, y0 }) === key(square)) return playing().ask({ do: "load", kept });
    // (saved on another square of this world)
    const s = await bring(x0, y0);
    const same = await playing().ask({ do: "load", kept });
    enter(s);
    return same;
  });
  ipcMain.handle("test:forget", (_e, name: unknown) => fs.rmSync(file(name), { force: true }));

  /** Where the sheets of a square are, and the number of its first one there. */
  const sheetsOf = (s: Square): { at: string; i: number; j: number } => {
    // (a square of an old saved game may lie between the sheets of its world: it has its own)
    if (!s.world || s.x0 % SHEET_KM || s.y0 % SHEET_KM) return { at: folder("map", s.dir), i: 0, j: 0 };
    return { at: shared(s.world, "map"), i: s.x0 / SHEET_KM, j: s.y0 / SHEET_KM };
  };
  // starts the drawing of a square's map if it is not kept, and says which pictures are there
  ipcMain.handle("test:pictures", (_e, x: unknown, y: unknown, k: unknown) => {
    const s = named(k);
    // the point looked at, km from the square's corner: its sheets are drawn first
    const at = [x, y].map((c) => (typeof c === "number" && Number.isFinite(c) ? Math.max(0, c) : 0).toFixed(2));
    const out = folder("map", s.dir);
    const { at: from, i, j } = sheetsOf(s);
    // (the next square waits until the one looked at is drawn)
    const busy = s !== square && drawings.get(folder("map"))?.ended === undefined;
    if (!busy && (!drawings.has(out) || !fs.existsSync(out))) {
      const map = path.dirname(out);
      if (fs.existsSync(map)) fs.utimesSync(map, new Date(), new Date());
      tidy(kept, [...new Set([fixed, square.dir, s.dir].map(name))], SQUARES_KEPT + 1);
      if (s.world) {
        const own = path.dirname(shared(s.world, "map"));
        fs.utimesSync(own, new Date(), new Date());
        tidy(sheets, [path.basename(own)], WORLDS_KEPT);
      }
      // one map is drawn at a time: the one looked at (another goes on later where it stopped)
      for (const [f, o] of drawings) {
        if (o.ended === undefined) o.stop?.();
        if (f !== out && !fs.existsSync(path.join(f, "done"))) drawings.delete(f);
      }
      const dr: Drawing = {};
      drawings.set(out, dr);
      if (fs.existsSync(path.join(out, "done"))) dr.ended = "";
      else {
        fs.mkdirSync(out, { recursive: true });
        let err = "";
        const p = spawn(d.exe(), ["testmap", "draw", s.dir, out, ...at, ...(from === out ? [] : [from])], { cwd: d.root, stdio: ["ignore", "ignore", "pipe"] });
        behind(p);
        p.stderr.on("data", (b: Buffer) => (err += b.toString()));
        p.on("error", (e) => (dr.ended = e.message));
        p.on("close", (code) => {
          if (code === 0) fs.writeFileSync(path.join(out, "done"), "");
          dr.ended ??= code === 0 ? "" : err.slice(-400) || `stopped (${String(code)})`;
          // a drawing that failed can be asked for again
          if (code !== 0 && drawings.get(out) === dr) drawings.delete(out);
        });
        dr.stop = () => p.kill();
      }
    }
    const inside = (f: string): boolean => {
      const c = /^(?:ground_|season_)?(\d+)_(\d+)$/.exec(f)?.slice(1).map(Number);
      const n = SQUARE_KM / SHEET_KM;
      return !!c && c[0] >= i && c[0] < i + n && c[1] >= j && c[1] < j + n;
    };
    const list = (f: string) => (fs.existsSync(f) ? fs.readdirSync(f).filter((g) => g.endsWith(".webp")).map((g) => g.slice(0, -5)) : []);
    const names = from === out ? list(out) : [...list(out), ...list(from).filter(inside)];
    return { names, first: [i, j], ended: drawings.get(out)?.ended };
  });
  ipcMain.handle("test:picture", (_e, name: unknown, k: unknown) => {
    if (typeof name !== "string" || !/^(woods|(season_)?(whole|masses|far|\d+_\d+)|ground_\d+_\d+)$/.test(name)) throw new Error("bad picture name");
    const s = named(k);
    return new Uint8Array(fs.readFileSync(path.join(/\d_\d/.test(name) ? sheetsOf(s).at : folder("map", s.dir), `${name}.webp`)));
  });

  // a part of the big paper map of the world shown, drawn the first time it is asked for (about
  // 8 s); of the test map, only its own square is known. Null: this world has no bake.
  const parts = new Map<string, Promise<void>>();
  let drawn = 0;
  const line: (() => void)[] = [];
  ipcMain.handle("test:paper", async (_e, i: unknown, j: unknown) => {
    const { world } = square;
    const [a, b] = [i, j].map((v) => {
      if (typeof v !== "number" || !Number.isInteger(v) || v < 0) throw new Error("bad part");
      return v;
    });
    const w = world ? d.world(world) : null;
    if (w && !w.bake) return null;
    const st = JSON.parse(fs.readFileSync(path.join(fixed, "state.json"), "utf-8")) as { x0: number; y0: number; km: number };
    const out = w ? path.join(shared(w.code, "paper"), `${a}_${b}`) : path.join(folder("map", fixed), "paper");
    if (!fs.existsSync(path.join(out, "done"))) {
      let p = parts.get(out);
      if (!p) {
        p = (async () => {
          if (drawn >= PARTS_AT_ONCE) await new Promise<void>((go) => line.push(go));
          drawn++;
          try {
            const args = w ? ["part", out, w.code, path.join(w.dir, "index.json"), String(a), String(b)] : ["paper", fixed, out];
            await d.run(d.exe(), ["testmap", ...args], w?.bake ? { BAKE: w.bake } : {});
            fs.writeFileSync(path.join(out, "done"), "");
          } finally {
            drawn--;
            line.shift()?.();
          }
        })().finally(() => parts.delete(out));
        parts.set(out, p);
      }
      await p;
    }
    const f = (n: string) => new Uint8Array(fs.readFileSync(path.join(out, n)));
    const rows = (n: string): unknown => JSON.parse(fs.readFileSync(path.join(out, `${n}.json`), "utf-8"));
    const km = w ? Math.min(PART_KM, w.km) : st.km;
    const at = (v: number) => Math.min(v * PART_KM, (w?.km ?? 0) - km);
    return { x: w ? at(a) : st.x0, y: w ? at(b) : st.y0, km, paper: f("paper.webp"), far: f("far.webp"), numbers: rows("numbers"), names: rows("names") };
  });
  ipcMain.handle("test:cell", async (_e, x: unknown, y: unknown) => {
    const n = (v: unknown) => {
      if (typeof v !== "number" || !Number.isFinite(v)) throw new Error("bad number");
      return v.toFixed(4);
    };
    return JSON.parse(await d.run(d.exe(), ["testmap", "cell", dir, n(x), n(y)], {})) as unknown;
  });
  app.on("will-quit", () => {
    for (const o of drawings.values()) if (o.ended === undefined) o.stop?.();
    close();
  });
}
