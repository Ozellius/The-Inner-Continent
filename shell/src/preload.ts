// The bridge between the game page and the shell: the only calls the page can make. The page
// has no Node access (context isolation, sandbox); each call goes to a handler in main.ts.
import { contextBridge, ipcRenderer } from "electron";

contextBridge.exposeInMainWorld("game", {
  /** Leaves the game. */
  quit: (): Promise<void> => ipcRenderer.invoke("app:quit"),
  /** The sandbox's test worlds (target/sandbox, written by tools/sandbox/build.py). */
  worlds: (): Promise<unknown> => ipcRenderer.invoke("sandbox:worlds"),
  /** One world: its land index and its overview picture (a data URL). */
  world: (code: string): Promise<unknown> => ipcRenderer.invoke("sandbox:world", code),
  /** The 20 m map of a square of a world, drawn by the review tools (a data URL). */
  detail: (code: string, x0: number, y0: number, km: number): Promise<unknown> =>
    ipcRenderer.invoke("sandbox:detail", code, x0, y0, km),
  /** What the 20 m map holds at a point (debug text). */
  probe: (code: string, x: number, y: number): Promise<unknown> => ipcRenderer.invoke("sandbox:probe", code, x, y),
});
