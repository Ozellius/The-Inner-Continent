// What the window checks share.
import { type BrowserWindow } from "electron";

// --shot=<file.png> saves a picture of the window once the client is ready, then quits (for
// reviews); with --shot-sandbox it first opens the sandbox and waits for its world, with
// --shot-layers=<kinds> it shows only those layers, with --shot-world=<label> it opens that world, with --shot-record=<n> it opens the card of the world's n-th record, and with --shot-detail it
// draws that place's 20 m map; --shot-hover-ridge then shows a ridge's path.
export const argValue = (name: string) => process.argv.find((a) => a.startsWith(`--${name}=`))?.slice(name.length + 3);

/** Loads the page again and waits for the client (the page itself may not navigate, so its own
 * location.reload() does nothing). */
export async function reloadPage(win: BrowserWindow): Promise<void> {
  const loaded = new Promise<void>((r) => win.webContents.once("did-finish-load", () => r()));
  win.webContents.reload();
  await loaded;
  for (let i = 0; i < 100; i++) {
    if ((await win.webContents.executeJavaScript("window.gameStatus").catch(() => undefined)) === "ready") break;
    await new Promise((r) => setTimeout(r, 100));
  }
}

/** The script that presses a key in the page; a capital letter is Shift and that letter. */
export const pressKey = (k: string): string =>
  `document.body.dispatchEvent(new KeyboardEvent('keydown', ${JSON.stringify({ key: k, shiftKey: /^[A-Z]$/.test(k), bubbles: true, cancelable: true })}))`;

/** Listens to the page from here on: what goes wrong in it unseen (an error nobody catches, a
 * promise that fails) is printed. The answer: how many there were so far. */
export function pageErrors(win: BrowserWindow): () => number {
  let wrong = 0;
  win.webContents.on("console-message", (e) => {
    if (e.level !== "error") return;
    wrong++;
    console.error(`FAILED the page: ${e.message.replace(/data:\S{40,}/g, "data:…").slice(0, 400)} (${e.sourceId.split("/").pop() ?? ""}:${e.lineNumber})`);
  });
  return () => wrong;
}
