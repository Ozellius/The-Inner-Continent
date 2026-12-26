// The bridge between the game page and the shell: the only calls the page can make. The page
// has no Node access (context isolation, sandbox); each call goes to a handler in main.ts.
import { contextBridge, ipcRenderer, webFrame } from "electron";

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
  /** The fixed test map: its state, places and hash; its pictures on a day of the year; a cell. */
  /** (with a point of a generated world: the square around it, live) */
  testOpen: (at: unknown): Promise<unknown> => ipcRenderer.invoke("test:open", at),
  testPictures: (day: number, x: number, y: number): Promise<unknown> => ipcRenderer.invoke("test:pictures", day, x, y),
  /** What grows in each cell; how the plants colour the ground on a day. */
  testPlants: (): Promise<unknown> => ipcRenderer.invoke("test:plants"),
  testTint: (day: number): Promise<unknown> => ipcRenderer.invoke("test:tint", day),
  testPicture: (day: number, name: string): Promise<unknown> => ipcRenderer.invoke("test:picture", day, name),
  /** The cells of its ground; the snow and ice of a day; the sky and light of a state's day. */
  testNumbers: (): Promise<unknown> => ipcRenderer.invoke("test:numbers"),
  testGround: (): Promise<unknown> => ipcRenderer.invoke("test:ground"),
  testSnow: (day: number): Promise<unknown> => ipcRenderer.invoke("test:snow", day),
  testDay: (state: unknown): Promise<unknown> => ipcRenderer.invoke("test:day", state),
  testSee: (state: unknown): Promise<unknown> => ipcRenderer.invoke("test:see", state),
  /** The way between points, over the ground known (null: all of it). */
  testWay: (ask: unknown, known: unknown): Promise<unknown> => ipcRenderer.invoke("test:way", ask, known),
  /** The paths once a way was walked so many times more; after a trip, or on another day. */
  testAgain: (ask: unknown, known: unknown): Promise<unknown> => ipcRenderer.invoke("test:again", ask, known),
  testTrip: (trip: unknown): Promise<unknown> => ipcRenderer.invoke("test:trip", trip),
  testReplay: (id: unknown): Promise<unknown> => ipcRenderer.invoke("test:replay", id),
  testHash: (state: unknown): Promise<unknown> => ipcRenderer.invoke("test:hash", state),
  /** The saved test states. */
  testStates: (): Promise<unknown> => ipcRenderer.invoke("test:states"),
  testSave: (name: string, state: unknown, paths: unknown): Promise<unknown> => ipcRenderer.invoke("test:save", name, state, paths),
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
