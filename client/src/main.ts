// Client entry point. The client only draws and sends intents; the Rust core decides.
// M2 (early part): the game menu and the sandbox with the test worlds' places.
import { Application } from "pixi.js";
// The page forbids eval (Content-Security-Policy); this module lets PixiJS work without it.
import "pixi.js/unsafe-eval";
// The two interface fonts (design: IBM Plex Mono for data and the interface, EB Garamond for
// names), bundled with the game so it runs offline.
import "@fontsource/ibm-plex-mono/400.css";
import "@fontsource/ibm-plex-mono/600.css";
import "@fontsource/ibm-plex-mono/300-italic.css";
import "@fontsource/ibm-plex-mono/400-italic.css";
import "@fontsource/ibm-plex-mono/500-italic.css";
import "@fontsource/ibm-plex-mono/600-italic.css";
// (the others offered in Settings: each is read only once it is shown)
import "@fontsource/roboto-mono/400.css";
import "@fontsource/roboto-mono/600.css";
import "@fontsource/jetbrains-mono/400.css";
import "@fontsource/jetbrains-mono/600.css";
import "@fontsource/share-tech-mono/400.css";
import "@fontsource/eb-garamond/400.css";
// (500: the names on the maps, notes.ts)
import "@fontsource/eb-garamond/500.css";
import "@fontsource/eb-garamond/600.css";
import "./style.css";
import "./look.css";
import "./api";
import { showMenu } from "./menu";
import { showSandbox } from "./sandbox";
import { loadSettings } from "./settings";

async function start(): Promise<void> {
  loadSettings();
  const app = new Application();
  await app.init({ backgroundAlpha: 0, antialias: true, autoDensity: true, resolution: window.devicePixelRatio });
  // the interface size (Settings) changes how many screen pixels a page pixel has: the map is
  // drawn again at the new one, so it stays sharp
  window.addEventListener("resize", () => {
    if (app.renderer.resolution !== window.devicePixelRatio) app.renderer.resize(app.screen.width, app.screen.height, window.devicePixelRatio);
  });
  const root = document.getElementById("game") as HTMLElement;
  let leave: () => void = () => {};
  const menu = () => {
    leave();
    leave = showMenu(root, () => void sandbox());
  };
  const sandbox = async () => {
    leave();
    leave = () => {};
    leave = await showSandbox(root, app, menu);
  };
  menu();
  window.gameStatus = "ready";
}

start().catch((err: unknown) => {
  window.gameStatus = `error: ${String(err)}`;
  console.error(err);
});
