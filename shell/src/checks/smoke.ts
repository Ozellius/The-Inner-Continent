// The smoke test (--smoke-test): the window opens and the client is ready, without an error.
import { app, type BrowserWindow } from "electron";
import { pageErrors } from "./common";

const SMOKE_TIMEOUT_MS = 30_000;

export async function runSmokeTest(win: BrowserWindow): Promise<void> {
  const wrong = pageErrors(win);
  const deadline = Date.now() + SMOKE_TIMEOUT_MS;
  while (Date.now() < deadline) {
    const status: unknown = await win.webContents
      .executeJavaScript("window.gameStatus")
      .catch(() => undefined);
    if (status === "ready") {
      console.log("smoke test: window opened and client ready");
      app.exit(wrong() ? 1 : 0);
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
