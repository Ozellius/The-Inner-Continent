// Electron shell: opens the game window and loads the built client (client/dist).
//
// With --smoke-test it waits until the client reports "ready", then quits with
// exit code 0, or 1 on an error or after 30 s. CI uses it to check that the
// window really opens on Windows and Linux.
import { app, BrowserWindow } from "electron";
import * as path from "node:path";

const SMOKE_TEST = process.argv.includes("--smoke-test");
const SMOKE_TIMEOUT_MS = 30_000;
const CLIENT_PAGE = path.join(__dirname, "..", "..", "client", "dist", "index.html");

function createWindow(): BrowserWindow {
  const win = new BrowserWindow({
    width: 1280,
    height: 800,
    backgroundColor: "#f3eedf",
    title: "The Inner Continent",
    webPreferences: { contextIsolation: true, nodeIntegration: false, sandbox: true },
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

app.whenReady().then(() => {
  const win = createWindow();
  if (SMOKE_TEST) {
    win.webContents.once("did-finish-load", () => void runSmokeTest(win));
    win.webContents.once("did-fail-load", (_e, code, desc) => {
      console.error(`smoke test: page failed to load (${code} ${desc}): ${CLIENT_PAGE}`);
      app.exit(1);
    });
  }
});

app.on("window-all-closed", () => app.quit());
