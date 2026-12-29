// The sandbox's Test map tab (GM6d): the fixed square kept in data/sandbox/testmap, or a square
// of a generated world opened live (cut out of it by the core and kept a while), its hash,
// its map drawn by the core (once, then kept; the season is laid over it), what a cell holds, the
// snow and the ice of a day, the game that runs on it (engine.ts) and the games the user saves.
import { app, ipcMain, type WebContents } from "electron";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import * as fs from "node:fs";
import * as path from "node:path";
import { Engine } from "./engine";
import { behind } from "./generate";

export interface TestDeps {
  root: string;
  /** target/sandbox */
  sandbox: string;
  /** The folder of the saved games. */
  states: string;
  exe: () => string;
  run: (file: string, args: string[], env: NodeJS.ProcessEnv) => Promise<string>;
  /** A generated world the sandbox knows: its folder, and its bake if there is one. */
  world: (code: unknown) => { code: string; label: string; dir: string; bake?: string };
}

interface Drawing {
  /** Set once it has ended: "" when it went well. */
  ended?: string;
  stop?: () => void;
}

/** Squares of generated worlds kept beside the test map: cells and pictures. */
const SQUARES_KEPT = 3;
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
  const kept = path.join(d.sandbox, "_test");
  const squares = path.join(d.sandbox, "_live");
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
  const folder = (what: "map" | "year"): string => path.join(kept, program(), name(dir), what);
  /** Clears what is of no more use in `where`: what another program made, then the squares
   * opened longest ago. */
  const tidy = (where: string, keep: string[]): void => {
    const own = path.join(where, program());
    if (!fs.existsSync(where)) return;
    // (a file still in use goes the next time)
    const drop = (f: string) => {
      try {
        fs.rmSync(f, { recursive: true, force: true, maxRetries: 3 });
      } catch (e) {
        console.warn(`not cleared yet: ${String(e)}`);
      }
    };
    for (const f of fs.readdirSync(where)) if (path.join(where, f) !== own) drop(path.join(where, f));
    if (!fs.existsSync(own)) return;
    const old = fs.readdirSync(own).filter((f) => !keep.includes(f)).map((f) => ({ f: path.join(own, f), at: fs.statSync(path.join(own, f)).mtimeMs }));
    for (const o of old.sort((a, b) => b.at - a.at).slice(SQUARES_KEPT - 1)) drop(o.f);
  };
  /** The square of a world around a point, cut out of it unless it is kept (about 7 s from a
   * bake; without one the ground is worked out first, which takes minutes). */
  const cuts = new Map<string, Promise<string>>();
  const cut = async (code: unknown, x: unknown, y: unknown): Promise<string> => {
    const w = d.world(code);
    const at = [x, y].map((v) => {
      if (typeof v !== "number" || !Number.isFinite(v)) throw new Error("bad point");
      return v.toFixed(3);
    });
    const index = path.join(w.dir, "index.json");
    const made = [index, ...(w.bake ? [path.join(w.bake, "meta.json")] : [])].map((f) => String(fs.statSync(f).mtimeMs));
    const out = path.join(squares, program(), short(w.code, ...at, ...made));
    if (!fs.existsSync(path.join(out, "hash.txt"))) {
      let p = cuts.get(out);
      if (!p) {
        p = (async () => {
          const cutWith = async (env: NodeJS.ProcessEnv) => {
            fs.rmSync(out, { recursive: true, force: true });
            fs.mkdirSync(out, { recursive: true });
            return (await d.run(d.exe(), ["testmap", "square", out, w.code, index, ...at], env)).trim();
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
    tidy(squares, [path.basename(out)]);
    return out;
  };
  const dayOf = (v: unknown): number => {
    if (typeof v !== "number" || !Number.isFinite(v)) throw new Error("bad day");
    return Math.min(365, Math.max(1, Math.round(v)));
  };

  ipcMain.handle("test:open", async (_e, at: unknown) => {
    const { code, x, y } = (at ?? {}) as Record<string, unknown>;
    const turn = ++opened;
    const next = at ? await cut(code, x, y) : fixed;
    if (turn !== opened) throw new Error("another map was opened meanwhile");
    close();
    dir = next;
    const state = read("state.json");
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
    const walk = Object.fromEntries((table("move/walk_rules") as { id: string; value: number }[]).map((v) => [v.id, v.value]));
    // (the scenarios are of the fixed map only)
    const scenarios = at ? [] : table("sandbox/scenarios");
    return { state, scenarios, walk, paths: table("move/path_levels"), legend: table("map/legend"), index: readIndex(path.join(dir, "index.json")), hash, expected, rules, weathers, debug };
  });
  // the cells: heights, grounds, plant covers and how dense, waters, cliffs as drawn
  ipcMain.handle("test:ground", async () => {
    const at = dir;
    const cliffs = path.join(await year(), "cliffs.u8");
    const f = (name: string) => new Uint8Array(fs.readFileSync(path.join(at, name)));
    return { n: (read("meta.json") as { n: number }).n, heights: f("e.f32"), ground: f("ground.u8"), veg: f("veg.u8"), cover: f("vden.u8"), water: f("water.u8"), cliffs: new Uint8Array(fs.readFileSync(cliffs)) };
  });

  // the snow and ice of every day of the year, worked out once (about a second)
  const years = new Map<string, Promise<string>>();
  const year = (): Promise<string> => {
    const out = folder("year");
    if (fs.existsSync(path.join(out, "done"))) return Promise.resolve(out);
    let p = years.get(out);
    if (!p) {
      p = d
        .run(d.exe(), ["testmap", "year", dir, out], {})
        .then(() => {
          fs.writeFileSync(path.join(out, "done"), "");
          return out;
        })
        .finally(() => years.delete(out));
      years.set(out, p);
    }
    return p;
  };
  ipcMain.handle("test:snow", async (_e, v: unknown) => {
    const day = dayOf(v);
    const out = await year();
    const size = SNOW_N * SNOW_N;
    const part = (name: string) => slice(path.join(out, name), (day - 1) * size, size);
    return { n: SNOW_N, snow: part("snow.u8"), ice: part("ice.u8") };
  });
  // every plant of the map (core/src/mapdraw/draw.rs, plants)
  ipcMain.handle("test:plants", async () => new Uint8Array(fs.readFileSync(path.join(await year(), "plants.bin"))));
  // the altitudes along the contours (core/src/numbers), the farthest scales first
  ipcMain.handle("test:numbers", async () => JSON.parse(fs.readFileSync(path.join(await year(), "numbers.json"), "utf-8")) as unknown);
  // how each kind of ground and each plant is coloured on a day (core/src/mapdraw/tint.rs)
  ipcMain.handle("test:colours", async (_e, v: unknown) => {
    const out = await year();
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
    const engine = new Engine(d.exe(), ["testmap", "play", dir, files], d.root, tell, (why) => tell(null, {}, why));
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
      if (typeof intent !== "object" || intent === null || JSON.stringify(intent).length > 10_000) throw new Error("bad intent");
      return playing().ask(intent as Record<string, unknown>);
    };
    run().then(
      (ok) => answer(null, ok),
      (x: unknown) => answer(x instanceof Error ? x.message : String(x)),
    );
  });
  // a scenario replayed by the core, as the automatic checks do (core/src/scenario.rs)
  ipcMain.handle("test:replay", async (_e, id: unknown) => {
    if (dir !== fixed) throw new Error("the scenarios are of the test map");
    if (typeof id !== "string" || !/^[a-z_]+$/.test(id)) throw new Error("bad scenario");
    return JSON.parse(await d.run(d.exe(), ["testmap", "scenario", dir, id, await year()], {})) as unknown;
  });

  // the saved games: one small file each, named by the user; each square has its own
  const states = (): string => {
    if (dir === fixed) return d.states;
    const s = read("state.json") as { code: string; x0: number; y0: number };
    return path.join(d.states, `${s.code}_${s.x0}_${s.y0}`);
  };
  const file = (name: unknown): string => {
    if (typeof name !== "string" || !/^[\p{L}\p{N}][\p{L}\p{N} _-]{0,39}$/u.test(name)) throw new Error("a name takes letters, digits, spaces, - and _, up to 40");
    return path.join(states(), `${name.trim()}.json`);
  };
  ipcMain.handle("test:states", () => (fs.existsSync(states()) ? fs.readdirSync(states()).filter((f) => f.endsWith(".json")).map((f) => f.slice(0, -5)).sort((a, b) => a.localeCompare(b)) : []));
  ipcMain.handle("test:save", async (_e, name: unknown) => {
    const f = file(name);
    const kept = await playing().ask({ do: "keep" });
    fs.mkdirSync(path.dirname(f), { recursive: true });
    fs.writeFileSync(f, `${JSON.stringify(kept)}\n`);
  });
  // (whether it was saved on this same map)
  ipcMain.handle("test:load", (_e, name: unknown) => playing().ask({ do: "load", kept: JSON.parse(fs.readFileSync(file(name), "utf-8")) as unknown }));
  ipcMain.handle("test:forget", (_e, name: unknown) => fs.rmSync(file(name), { force: true }));

  // starts the drawing of the map if it is not kept, and says which pictures are there
  ipcMain.handle("test:pictures", (_e, x: unknown, y: unknown) => {
    // the point looked at: its sheets are drawn first
    const at = [x, y].map((c) => (typeof c === "number" && Number.isFinite(c) ? Math.max(0, c) : 0).toFixed(2));
    const out = folder("map");
    if (!drawings.has(out) || !fs.existsSync(out)) {
      const map = path.dirname(out);
      if (fs.existsSync(map)) fs.utimesSync(map, new Date(), new Date());
      tidy(kept, [name(fixed), name(dir)]);
      // one map is drawn at a time: the one looked at (another goes on later where it stopped)
      for (const [k, o] of drawings) {
        if (o.ended === undefined) o.stop?.();
        if (k !== out && !fs.existsSync(path.join(k, "done"))) drawings.delete(k);
      }
      const dr: Drawing = {};
      drawings.set(out, dr);
      if (fs.existsSync(path.join(out, "done"))) dr.ended = "";
      else {
        fs.mkdirSync(out, { recursive: true });
        let err = "";
        const p = spawn(d.exe(), ["testmap", "draw", dir, out, ...at], { cwd: d.root, stdio: ["ignore", "ignore", "pipe"] });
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
    const dr = drawings.get(out) as Drawing;
    const names = fs.existsSync(out) ? fs.readdirSync(out).filter((f) => f.endsWith(".webp")).map((f) => f.slice(0, -5)) : [];
    return { names, ended: dr.ended };
  });
  ipcMain.handle("test:picture", (_e, name: unknown) => {
    if (typeof name !== "string" || !/^(woods|(season_)?(whole|masses|far|\d_\d)|ground_\d_\d)$/.test(name)) throw new Error("bad picture name");
    return new Uint8Array(fs.readFileSync(path.join(folder("map"), `${name}.webp`)));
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
