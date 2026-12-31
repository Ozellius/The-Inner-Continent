// The bridge between the game page and the shell: the only calls the page can make. The page
// has no Node access (context isolation, sandbox); each call goes to a handler in main.ts.
import { contextBridge, ipcRenderer, webFrame } from "electron";

type Up = (told: unknown, maps: unknown, ended?: string) => void;
/** The game being played (one at a time): its number, who hears of its changes, and the intents
 * not answered yet. */
let play: { id: number; up: Up } | null = null;
let plays = 0;
let asked = 0;
const waiting = new Map<number, { done: (v: unknown) => void; fail: (e: Error) => void }>();
ipcRenderer.on("test:up", (_e, id: number, told: unknown, maps: unknown, ended?: string) => {
  if (play?.id === id) play.up(told, maps, ended);
});
ipcRenderer.on("test:re", (_e, ask: number, error: string | null, ok: unknown) => {
  const w = waiting.get(ask);
  waiting.delete(ask);
  if (error === null) w?.done(ok);
  else w?.fail(new Error(error));
});

contextBridge.exposeInMainWorld("game", {
  /** Leaves the game. */
  quit: (): Promise<void> => ipcRenderer.invoke("app:quit"),
  /** The interface size (Settings): 1 is 100 %. */
  zoom: (factor: number): void => webFrame.setZoomFactor(Math.min(2, Math.max(0.5, Number(factor) || 1))),
  /** The sandbox's test worlds (target/sandbox, written by tools/sandbox/build.py). */
  worlds: (): Promise<unknown> => ipcRenderer.invoke("sandbox:worlds"),
  /** One world: its land index and its overview picture (a data URL). */
  world: (code: string): Promise<unknown> => ipcRenderer.invoke("sandbox:world", code),
  /** The 20 m map of a square of a world, drawn by the review tools (a data URL). */
  detail: (code: string, x0: number, y0: number, km: number): Promise<unknown> =>
    ipcRenderer.invoke("sandbox:detail", code, x0, y0, km),
  /** What the 20 m map holds at a point (debug text). */
  probe: (code: string, x: number, y: number): Promise<unknown> => ipcRenderer.invoke("sandbox:probe", code, x, y),
  /** The big paper map: whether it is drawn, and the map itself (drawn the first time). */
  paperState: (code: string): Promise<unknown> => ipcRenderer.invoke("sandbox:paperState", code),
  paper: (code: string): Promise<unknown> => ipcRenderer.invoke("sandbox:paper", code),
  /** The fixed test map: its state, places and hash; its pictures; a cell. */
  /** (with a point of a generated world: the square around it, live) */
  testOpen: (at: unknown): Promise<unknown> => ipcRenderer.invoke("test:open", at),
  testPictures: (x: number, y: number, square?: string): Promise<unknown> => ipcRenderer.invoke("test:pictures", x, y, square),
  /** The square of the world whose corner is there, made ready; then read by the game too. */
  testNext: (x0: number, y0: number): Promise<unknown> => ipcRenderer.invoke("test:next", x0, y0),
  testBring: (square: string): Promise<unknown> => ipcRenderer.invoke("test:bring", square),
  /** A part of the big paper map of its world. */
  testPaper: (i: number, j: number): Promise<unknown> => ipcRenderer.invoke("test:paper", i, j),
  /** (all of these: of the square shown, or of the one named) */
  /** What grows in each cell; how the plants colour the ground on a day. */
  testPlants: (square?: string): Promise<unknown> => ipcRenderer.invoke("test:plants", square),
  testColours: (day: number, square?: string): Promise<unknown> => ipcRenderer.invoke("test:colours", day, square),
  testPicture: (name: string, square?: string): Promise<unknown> => ipcRenderer.invoke("test:picture", name, square),
  /** The cells of its ground; the snow and ice of a day. */
  testNumbers: (square?: string): Promise<unknown> => ipcRenderer.invoke("test:numbers", square),
  testNames: (square?: string): Promise<unknown> => ipcRenderer.invoke("test:names", square),
  testGround: (square?: string): Promise<unknown> => ipcRenderer.invoke("test:ground", square),
  testSnow: (day: number, square?: string): Promise<unknown> => ipcRenderer.invoke("test:snow", day, square),
  /** Starts the game on the square that is open: `up` hears of what changes, and of its end if it
   * stops by itself. Returns what closes it. */
  testPlay: async (up: Up): Promise<() => void> => {
    const id = Date.now() * 1000 + (plays++ % 1000);
    play = { id, up };
    await ipcRenderer.invoke("test:play", id);
    return () => {
      if (play?.id === id) play = null;
      ipcRenderer.send("test:stop", id);
    };
  },
  /** One intent of the player; answered once it is done and `up` has heard of it. */
  testDo: (intent: unknown): Promise<unknown> =>
    new Promise((done, fail) => {
      waiting.set(++asked, { done, fail });
      ipcRenderer.send("test:do", play?.id, asked, intent);
    }),
  testReplay: (id: unknown): Promise<unknown> => ipcRenderer.invoke("test:replay", id),
  /** The saved games. */
  testStates: (): Promise<unknown> => ipcRenderer.invoke("test:states"),
  testSave: (name: string): Promise<unknown> => ipcRenderer.invoke("test:save", name),
  testLoad: (name: string): Promise<unknown> => ipcRenderer.invoke("test:load", name),
  testForget: (name: string): Promise<unknown> => ipcRenderer.invoke("test:forget", name),
  testCell: (x: number, y: number): Promise<unknown> => ipcRenderer.invoke("test:cell", x, y),
  /** Map generation: the generator version, a code checked, a live preview of a code. */
  genVersion: (): Promise<unknown> => ipcRenderer.invoke("gen:version"),
  genCheck: (code: string): Promise<unknown> => ipcRenderer.invoke("gen:check", code),
  genPreview: (code: string): Promise<unknown> => ipcRenderer.invoke("gen:preview", code),
  /** Queues a world to make; the queue comes back through onJobs. */
  genStart: (code: string, label: string): Promise<unknown> => ipcRenderer.invoke("gen:start", code, label),
  genJobs: (): Promise<unknown> => ipcRenderer.invoke("gen:jobs"),
  genCancel: (id: number): Promise<unknown> => ipcRenderer.invoke("gen:cancel", id),
  genDismiss: (id: number): Promise<unknown> => ipcRenderer.invoke("gen:dismiss", id),
  genSize: (code: string): Promise<unknown> => ipcRenderer.invoke("gen:size", code),
  genDelete: (code: string): Promise<unknown> => ipcRenderer.invoke("gen:delete", code),
  genDisk: (): Promise<unknown> => ipcRenderer.invoke("gen:disk"),
  genMemory: (): Promise<unknown> => ipcRenderer.invoke("gen:memory"),
  /** Calls `f` with the whole queue each time it changes; returns the unsubscribe. */
  onJobs: (f: (jobs: unknown) => void): (() => void) => {
    const h = (_e: unknown, jobs: unknown) => f(jobs);
    ipcRenderer.on("gen:jobs", h);
    return () => ipcRenderer.removeListener("gen:jobs", h);
  },
});
