// The game running in the core (core/src/play.rs): one process for the square that is open. The
// page sends the player's intents, one JSON line each; what changed comes back as a JSON line,
// the bytes of its maps right behind it.
import { type ChildProcess, spawn } from "node:child_process";

/** The maps of an update by name: a byte a cell. */
export type Maps = Record<string, Uint8Array>;
interface Line {
  re?: number;
  ok?: unknown;
  error?: string;
  up?: unknown;
  maps?: [string, number][];
}

export class Engine {
  private readonly process: ChildProcess;
  private readonly waiting = new Map<number, { done: (v: unknown) => void; fail: (e: Error) => void }>();
  private asked = 0;
  private parts: Buffer[] = [];
  private size = 0;
  /** The update whose maps are still on their way, and their bytes. */
  private open: { line: Line; bytes: number } | null = null;
  private stopped = false;

  /** `up`: something changed; `ended`: the game stopped by itself, and why. */
  constructor(
    exe: string,
    args: string[],
    root: string,
    private readonly up: (told: unknown, maps: Maps) => void,
    ended: (why: string) => void,
  ) {
    let err = "";
    const p = (this.process = spawn(exe, args, { cwd: root, stdio: ["pipe", "pipe", "pipe"] }));
    const over = (why: string) => {
      const said = this.stopped ? "the game was closed" : `the game stopped: ${why}`;
      for (const w of this.waiting.values()) w.fail(new Error(said));
      this.waiting.clear();
      if (!this.stopped) ended(said);
      this.stopped = true;
    };
    // (writing to a process that has just ended)
    p.stdin?.on("error", () => {});
    p.stderr?.on("data", (b: Buffer) => (err = (err + b.toString()).slice(-400)));
    p.stdout?.on("data", (b: Buffer) => {
      try {
        this.read(b);
      } catch (e) {
        over(String(e));
        p.kill();
      }
    });
    p.on("error", (e) => over(e.message));
    p.on("close", (code) => over(err.trim() || `code ${String(code)}`));
  }

  /** Sends an intent; answered once it is done and what it changed was told. */
  ask(intent: Record<string, unknown>): Promise<unknown> {
    if (this.stopped) return Promise.reject(new Error("no game is running"));
    const id = ++this.asked;
    return new Promise((done, fail) => {
      this.waiting.set(id, { done, fail });
      this.process.stdin?.write(`${JSON.stringify({ ...intent, id })}\n`);
    });
  }

  stop(): void {
    this.stopped = true;
    this.process.stdin?.end();
    this.process.kill();
  }

  private read(b: Buffer): void {
    this.parts.push(b);
    this.size += b.length;
    if (this.open ? this.size < this.open.bytes : !b.includes(10)) return;
    let all = Buffer.concat(this.parts);
    for (;;) {
      if (this.open) {
        const { line, bytes } = this.open;
        if (all.length < bytes) break;
        const maps: Maps = {};
        let at = 0;
        for (const [name, n] of line.maps ?? []) {
          maps[name] = new Uint8Array(all.subarray(at, at + n));
          at += n;
        }
        this.open = null;
        all = all.subarray(bytes);
        this.up(line.up, maps);
        continue;
      }
      const end = all.indexOf(10);
      if (end < 0) break;
      const line = JSON.parse(all.toString("utf-8", 0, end)) as Line;
      all = all.subarray(end + 1);
      if (line.re === undefined) {
        this.open = { line, bytes: (line.maps ?? []).reduce((t, [, n]) => t + n, 0) };
        continue;
      }
      const w = this.waiting.get(line.re);
      this.waiting.delete(line.re);
      if (line.error === undefined) w?.done(line.ok);
      else w?.fail(new Error(line.error));
    }
    this.parts = [all];
    this.size = all.length;
  }
}
