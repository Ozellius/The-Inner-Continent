// Client entry point. The client only draws and sends intents; the Rust core decides.
// M0: an empty game window with a PixiJS stage, to prove the drawing stack starts.
import { Application } from "pixi.js";
// The page forbids eval (Content-Security-Policy); this module lets PixiJS work without it.
import "pixi.js/unsafe-eval";

// Read by the shell's smoke test: "ready" once the stage is drawn, or the error text.
declare global {
  interface Window {
    gameStatus?: string;
  }
}

async function start(): Promise<void> {
  const app = new Application();
  // Paper colour of the topo map, as the page background.
  await app.init({ resizeTo: window, background: 0xf3eedf, antialias: true });
  document.body.appendChild(app.canvas);
  window.gameStatus = "ready";
}

start().catch((err: unknown) => {
  window.gameStatus = `error: ${String(err)}`;
  console.error(err);
});
