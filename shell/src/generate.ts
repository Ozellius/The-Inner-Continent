// The sandbox's Map generation tab, shell side: live previews of world settings, a queue of
// worlds to make (one at a time, `worldgen make`, core/src/make.rs), their progress sent to the
// page as it comes, cancelling, deleting a made world, and the disk space left.
import { type ChildProcess, type ChildProcessByStdio, execFile, spawn } from "node:child_process";
import * as fs from "node:fs";
import * as path from "node:path";
import * as os from "node:os";
import { type Readable } from "node:stream";
import { type BrowserWindow, ipcMain } from "electron";

interface GenDeps {
  root: string;
  sandbox: string;
  exe: () => string;
  win: () => BrowserWindow | undefined;
}

/** One world in the queue, as the page sees it. */
interface Job {
  id: number;
  code: string;
  label: string;
  state: "waiting" | "running" | "done" | "failed" | "cancelled";
  /** 0 to 1, an estimate. */
  progress: number;
  started?: number;
  /** Estimated seconds in all. */
  expected: number;
  step?: string;
  stepLabel?: string;
  sub?: string;
  steps: { step: string; label: string; facts?: [string, string][]; image?: string }[];
  error?: string;
  seconds?: number;
}

// the share of the time each step takes (measured on 100 km worlds), and how many timed
// sub-steps the generator prints in it (WORLD_TIME, DETAIL_TIME)
const STEP_SHARE: Record<string, [number, number, number]> = {
  sheet: [0, 0.01, 1],
  terrain: [0.01, 0.08, 33],
  detail: [0.08, 0.63, 41],
  index: [0.63, 1, 1],
};

const jobs: Job[] = [];
let nextId = 1;
let child: ChildProcess | undefined;
let running: Job | undefined;

/** A long work of the core on all processor cores lets the window go first. */
export function behind(p: ChildProcess): void {
  try {
    if (p.pid) os.setPriority(p.pid, os.constants.priority.PRIORITY_BELOW_NORMAL);
  } catch {
    // it has ended already, or the system refuses: it runs as any other
  }
}

const send = (d: GenDeps) => d.win()?.webContents.send("gen:jobs", jobs);

/** The generator's pace the kept times were taken at: times of a slower one are not counted
 * (2: the faster generator, TRANSMISSION 575). Raised when making a world gets much faster. */
const PACE = 2;

interface Made {
  km2: number;
  s: number;
  pace?: number;
}

/** Seconds a world of this side should take, from the worlds made so far (or 0.018 s per km²). */
function expectedSeconds(d: GenDeps, km: number): number {
  const f = path.join(d.sandbox, "_history.json");
  let rate = 0.018;
  try {
    const h = JSON.parse(fs.readFileSync(f, "utf-8")) as Made[];
    const recent = h.filter((r) => r.pace === PACE).slice(-8);
    if (recent.length) rate = recent.reduce((a, r) => a + r.s, 0) / recent.reduce((a, r) => a + r.km2, 0);
  } catch {
    // no history yet
  }
  return 20 + rate * km * km;
}

function remember(d: GenDeps, km: number, s: number) {
  const f = path.join(d.sandbox, "_history.json");
  let h: Made[] = [];
  try {
    h = JSON.parse(fs.readFileSync(f, "utf-8"));
  } catch {
    // first one
  }
  h.push({ km2: km * km, s, pace: PACE });
  fs.mkdirSync(d.sandbox, { recursive: true });
  fs.writeFileSync(f, JSON.stringify(h.slice(-20)));
}

/** Windows holds the files of a program for a moment after it was stopped. */
const PATIENT = { maxRetries: 10, retryDelay: 100 };

/** Removes what a world left behind (a cancelled or failed one, or one deleted). */
function removeWorld(d: GenDeps, code: string) {
  for (const p of [
    path.join(d.sandbox, code),
    path.join(d.root, "target", "bakes", code),
    path.join(d.root, "target", "bakes", `${code}.part`),
    path.join(d.root, "target", "index", `${code}.json`),
  ]) {
    fs.rmSync(p, { recursive: true, force: true, ...PATIENT });
  }
  // the terrain cache of the code (worldgen::cache, target/worlds)
  const wc = path.join(d.root, "target", "worlds");
  if (fs.existsSync(wc)) {
    for (const f of fs.readdirSync(wc)) if (f.startsWith(`${code}.`)) fs.rmSync(path.join(wc, f), { force: true, ...PATIENT });
  }
}

function sizeOf(p: string): number {
  if (!fs.existsSync(p)) return 0;
  const st = fs.statSync(p);
  if (!st.isDirectory()) return st.size;
  return fs.readdirSync(p).reduce((a, f) => a + sizeOf(path.join(p, f)), 0);
}

function worldBytes(d: GenDeps, code: string): number {
  return (
    sizeOf(path.join(d.sandbox, code)) +
    sizeOf(path.join(d.root, "target", "bakes", code)) +
    sizeOf(path.join(d.root, "target", "index", `${code}.json`))
  );
}

function pump(d: GenDeps) {
  if (running) return;
  const job = jobs.find((j) => j.state === "waiting");
  if (!job) return;
  running = job;
  job.state = "running";
  job.started = Date.now();
  job.progress = 0;
  send(d);
  let errText = "";
  // the end of the job, whichever way it comes: the next one starts
  const finish = (failed?: string) => {
    if (running !== job) return;
    child = undefined;
    running = undefined;
    if (failed === undefined && job.state !== "cancelled") {
      job.state = "done";
      job.progress = 1;
      job.seconds = ((Date.now() - (job.started ?? Date.now())) / 1000) | 0;
      const km = Number(/_S([\d.]+)/.exec(job.code)?.[1] ?? 100);
      remember(d, km, job.seconds);
    } else {
      if (job.state !== "cancelled") {
        job.state = "failed";
        job.error = errText.trim() || failed;
      }
      try {
        removeWorld(d, job.code);
      } catch (e) {
        console.warn(`${job.code}: ${String(e)}`);
      }
    }
    send(d);
    pump(d);
  };
  let p: ChildProcessByStdio<null, Readable, Readable>;
  try {
    p = spawn(d.exe(), ["make", job.code, `--label=${job.label}`], {
      cwd: d.root,
      env: { ...process.env, WORLD_TIME: "1", DETAIL_TIME: "1" },
      stdio: ["ignore", "pipe", "pipe"],
    });
  } catch (e) {
    finish(String(e));
    return;
  }
  p.on("error", (e) => finish(e.message));
  child = p;
  behind(p);
  let subs = 0;
  // the bar: the step's share, moved by its finished sub-steps and, between them, by the time
  // an average world takes (never past the step's end)
  const advance = () => {
    const [a, b, n] = STEP_SHARE[job.step ?? "sheet"] ?? [0, 1, 1];
    const bySubs = a + (b - a) * Math.min(subs / n, 0.98);
    const byTime = job.started ? (Date.now() - job.started) / 1000 / job.expected : 0;
    job.progress = Math.max(job.progress, bySubs, Math.min(byTime, b - 0.01));
  };
  let outBuf = "";
  p.stdout.on("data", (chunk: Buffer) => {
    outBuf += chunk.toString();
    let i: number;
    while ((i = outBuf.indexOf("\n")) >= 0) {
      const line = outBuf.slice(0, i).trim();
      outBuf = outBuf.slice(i + 1);
      if (!line.startsWith("{")) continue;
      try {
        const ev = JSON.parse(line) as Record<string, unknown>;
        const step = String(ev.step ?? "");
        if (ev.ev === "step") {
          job.step = step;
          job.stepLabel = String(ev.label ?? step);
          job.sub = undefined;
          subs = 0;
          job.steps.push({ step, label: job.stepLabel });
          job.progress = Math.max(job.progress, STEP_SHARE[step]?.[0] ?? job.progress);
        } else if (ev.ev === "facts") {
          const s = job.steps.find((x) => x.step === step);
          if (s) s.facts = ev.facts as [string, string][];
        } else if (ev.ev === "image") {
          const s = job.steps.find((x) => x.step === step);
          const f = path.resolve(d.root, String(ev.path));
          if (s && fs.existsSync(f)) s.image = `data:image/png;base64,${fs.readFileSync(f).toString("base64")}`;
        }
        send(d);
      } catch {
        // not one of ours
      }
    }
  });
  let errBuf = "";
  p.stderr.on("data", (chunk: Buffer) => {
    errBuf += chunk.toString();
    let i: number;
    while ((i = errBuf.indexOf("\n")) >= 0) {
      const line = errBuf.slice(0, i).replace(/\r$/, "");
      errBuf = errBuf.slice(i + 1);
      // "  streams: routed: 0.4 s": a sub-step just finished
      const m = /^\s+(.+?):\s+[\d.]+ s$/.exec(line);
      if (m) {
        subs++;
        job.sub = m[1];
        advance();
        send(d);
      } else if (line.trim()) errText = (errText + "\n" + line).slice(-600);
    }
  });
  p.on("close", (codeNum) => finish(codeNum === 0 ? undefined : `worldgen stopped (exit ${String(codeNum)})`));
  // the time estimate moves the bar between sub-steps too
  const tick = setInterval(() => {
    if (job.state !== "running") {
      clearInterval(tick);
      return;
    }
    advance();
    send(d);
  }, 1000);
}

/** Asks the core whether a code is valid: its usual spelling and size, or why not. */
function check(d: GenDeps, code: string): Promise<{ ok: boolean; code?: string; km?: number; error?: string }> {
  return new Promise((resolve) => {
    execFile(d.exe(), ["check", code], { cwd: d.root }, (err, out) => {
      const t = String(out).trim();
      const m = /^ok (\S+) (\S+)$/.exec(t);
      if (!err && m) resolve({ ok: true, km: Number(m[1]), code: m[2] });
      else resolve({ ok: false, error: t.replace(/^[^:]*: /, "") || String(err) });
    });
  });
}

/** A world code from the page, safe to use as a folder name (never a path out of the folder). */
function safeCode(code: unknown): string {
  const c = String(code);
  if (!/^[\w.+-]{1,400}$/.test(c) || c.includes("..")) throw new Error("bad world code");
  return c;
}

let previewN = 0;

export function registerGenerate(d: GenDeps): void {
  ipcMain.handle("gen:version", () => {
    return new Promise<number>((resolve, reject) => {
      execFile(d.exe(), ["version"], { cwd: d.root }, (err, out) => (err ? reject(err) : resolve(Number(String(out).trim()))));
    });
  });
  ipcMain.handle("gen:check", (_e, code: unknown) => check(d, String(code).slice(0, 400)));
  // the world sheet of a code as a small picture, with its facts: well under a second
  ipcMain.handle("gen:preview", async (_e, code: unknown) => {
    const c = await check(d, String(code).slice(0, 400));
    if (!c.ok || !c.code) return { error: c.error };
    const dir = path.join(d.sandbox, "_preview");
    fs.mkdirSync(dir, { recursive: true });
    const f = path.join(dir, `p${process.pid}_${previewN++ % 8}.png`);
    return new Promise((resolve) => {
      execFile(d.exe(), ["preview", c.code as string, f], { cwd: d.root }, (err, out, stderr) => {
        if (err) {
          resolve({ error: String(stderr).trim().slice(-300) || String(err) });
          return;
        }
        const image = `data:image/png;base64,${fs.readFileSync(f).toString("base64")}`;
        fs.rmSync(f, { force: true });
        let facts: [string, string][] = [];
        try {
          facts = JSON.parse(String(out));
        } catch {
          // none
        }
        resolve({ code: c.code, km: c.km, image, facts });
      });
    });
  });
  ipcMain.handle("gen:start", async (_e, code: unknown, label: unknown) => {
    const c = await check(d, String(code).slice(0, 400));
    if (!c.ok || !c.code) return { error: c.error };
    const name = String(label ?? "").trim().slice(0, 60) || c.code;
    if (fs.existsSync(path.join(d.sandbox, c.code, "world.json"))) return { exists: c.code };
    if (jobs.some((j) => j.code === c.code && (j.state === "waiting" || j.state === "running"))) return { queued: c.code };
    // enough disk for this world and the ones queued before it (about 0.09 MB a km², with
    // half again for the bake's working files)
    const need = (km: number) => 1.5 * 0.09e6 * km * km;
    let pending = need(c.km ?? 100);
    for (const j of jobs) if (j.state === "waiting" || j.state === "running") pending += need(Number(/_S([\d.]+)/.exec(j.code)?.[1] ?? 100));
    const free = await fs.promises
      .statfs(d.root)
      .then((st) => st.bavail * st.bsize)
      .catch(() => Infinity);
    if (free < pending) return { error: `Not enough disk space: about ${(pending / 1e9).toFixed(1)} GB needed, ${(free / 1e9).toFixed(1)} GB free.` };
    jobs.push({ id: nextId++, code: c.code, label: name, state: "waiting", progress: 0, expected: expectedSeconds(d, c.km ?? 100), steps: [] });
    send(d);
    pump(d);
    return { ok: true, code: c.code };
  });
  ipcMain.handle("gen:jobs", () => jobs);
  ipcMain.handle("gen:cancel", (_e, id: unknown) => {
    const j = jobs.find((x) => x.id === id);
    if (!j) return;
    if (j.state === "waiting") j.state = "cancelled";
    else if (j.state === "running") {
      j.state = "cancelled";
      child?.kill();
    }
    send(d);
  });
  // a finished, failed or cancelled job off the list
  ipcMain.handle("gen:dismiss", (_e, id: unknown) => {
    const i = jobs.findIndex((x) => x.id === id && x.state !== "running" && x.state !== "waiting");
    if (i >= 0) jobs.splice(i, 1);
    send(d);
  });
  ipcMain.handle("gen:size", (_e, code: unknown) => worldBytes(d, safeCode(code)));
  // a world made in the sandbox, gone with its bake and index (test worlds are kept)
  ipcMain.handle("gen:delete", (_e, code: unknown) => {
    const c = safeCode(code);
    const f = path.join(d.sandbox, c, "world.json");
    if (!fs.existsSync(f)) throw new Error("unknown world");
    const w = JSON.parse(fs.readFileSync(f, "utf-8")) as { made?: boolean };
    if (!w.made) throw new Error("the test worlds are kept (tools/sandbox/build.py)");
    const freed = worldBytes(d, c);
    removeWorld(d, c);
    return freed;
  });
  // the computer's memory, bytes: the largest world it can make (a 100 km bake needs 6.5 GB)
  ipcMain.handle("gen:memory", () => os.totalmem());
  ipcMain.handle("gen:disk", async () => {
    const st = await fs.promises.statfs(d.root);
    return st.bavail * st.bsize;
  });
}

/** Whether a world is being made (the window asks before closing). */
export const generating = () => running !== undefined;

/** Stops the world being made (the window is closing). */
export function stopAll(d: GenDeps): void {
  for (const j of jobs) if (j.state === "waiting" || j.state === "running") j.state = "cancelled";
  if (running) {
    child?.kill();
    try {
      removeWorld(d, running.code);
    } catch (e) {
      // (the window closes all the same; making this world again clears what is left)
      console.warn(`${running.code}: ${String(e)}`);
    }
  }
}
