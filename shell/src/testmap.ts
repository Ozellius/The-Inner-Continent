// The sandbox's Test map tab (GM6d): the fixed square kept in data/sandbox/testmap, its hash,
// its map drawn by the core (once for a day of the year, then kept) and what a cell holds.
import { ipcMain } from "electron";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import * as fs from "node:fs";
import * as path from "node:path";

export interface TestDeps {
  root: string;
  /** target/sandbox */
  sandbox: string;
  exe: () => string;
  run: (file: string, args: string[], env: NodeJS.ProcessEnv) => Promise<string>;
}

interface Drawing {
  /** Set once it has ended: "" when it went well. */
  ended?: string;
}

export function registerTestMap(d: TestDeps): void {
  const dir = path.join(d.root, "data", "sandbox", "testmap");
  const kept = path.join(d.sandbox, "_test");
  const read = (f: string): unknown => JSON.parse(fs.readFileSync(path.join(dir, f), "utf-8"));
  const drawings = new Map<string, Drawing>();

  /** The folder of the pictures of a day: another map, another program or other colours give
   * another folder, so an old picture is never shown. */
  const folder = (day: number): string => {
    const h = createHash("sha256");
    h.update(fs.readFileSync(path.join(dir, "hash.txt")));
    const st = fs.statSync(d.exe());
    h.update(`${st.size} ${st.mtimeMs}`);
    return path.join(kept, h.digest("hex").slice(0, 12), String(day));
  };
  const dayOf = (v: unknown): number => {
    if (typeof v !== "number" || !Number.isFinite(v)) throw new Error("bad day");
    return Math.min(365, Math.max(1, Math.round(v)));
  };

  ipcMain.handle("test:open", async () => {
    const state = read("state.json");
    const hash = (await d.run(d.exe(), ["testmap", "hash", dir], {})).trim();
    const expected = fs.readFileSync(path.join(dir, "hash.txt"), "utf-8").trim();
    const rules: Record<string, unknown> = {};
    for (const f of ["land_index", "traces", "trails", "beavers", "finds", "specials"]) {
      const p = path.join(d.root, "data", "game", "sites", `${f}.json`);
      if (fs.existsSync(p)) rules[f] = JSON.parse(fs.readFileSync(p, "utf-8"));
    }
    return { state, index: read("index.json"), hash, expected, rules };
  });

  // starts the drawing of a day if it is not kept, and says which pictures are there
  ipcMain.handle("test:pictures", (_e, v: unknown) => {
    const day = dayOf(v);
    const out = folder(day);
    if (!drawings.has(out)) {
      // the pictures of another map or program are of no more use
      const now = path.basename(path.dirname(out));
      if (fs.existsSync(kept)) for (const f of fs.readdirSync(kept)) if (f !== now) fs.rmSync(path.join(kept, f), { recursive: true, force: true });
      const dr: Drawing = {};
      drawings.set(out, dr);
      if (fs.existsSync(path.join(out, "done"))) dr.ended = "";
      else {
        fs.mkdirSync(out, { recursive: true });
        let err = "";
        const p = spawn(d.exe(), ["testmap", "draw", dir, out, String(day)], { cwd: d.root, stdio: ["ignore", "ignore", "pipe"] });
        p.stderr.on("data", (b: Buffer) => (err += b.toString()));
        p.on("error", (e) => (dr.ended = e.message));
        p.on("close", (code) => {
          if (code === 0) fs.writeFileSync(path.join(out, "done"), "");
          dr.ended ??= code === 0 ? "" : err.slice(-400) || `stopped (${String(code)})`;
          // a drawing that failed can be asked for again
          if (code !== 0) drawings.delete(out);
        });
        process.once("exit", () => p.kill());
      }
    }
    const dr = drawings.get(out) as Drawing;
    const names = fs.existsSync(out) ? fs.readdirSync(out).filter((f) => f.endsWith(".webp")).map((f) => f.slice(0, -5)) : [];
    return { names, ended: dr.ended };
  });
  ipcMain.handle("test:picture", (_e, v: unknown, name: unknown) => {
    if (typeof name !== "string" || !/^(whole|\d_\d)$/.test(name)) throw new Error("bad picture name");
    const f = path.join(folder(dayOf(v)), `${name}.webp`);
    return `data:image/webp;base64,${fs.readFileSync(f).toString("base64")}`;
  });
  ipcMain.handle("test:cell", async (_e, x: unknown, y: unknown) => {
    const n = (v: unknown) => {
      if (typeof v !== "number" || !Number.isFinite(v)) throw new Error("bad number");
      return v.toFixed(4);
    };
    return JSON.parse(await d.run(d.exe(), ["testmap", "cell", dir, n(x), n(y)], {})) as unknown;
  });
}
