// Client entry point. The client only draws and sends intents; the Rust core decides.
// M2 (early part): the game menu and the sandbox with the test worlds' places.
import { Application } from "pixi.js";
// The page forbids eval (Content-Security-Policy); this module lets PixiJS work without it.
import "pixi.js/unsafe-eval";
// The two interface fonts (design: IBM Plex Mono for data and the interface, EB Garamond for
// names), bundled with the game so it runs offline.
import "@fontsource/ibm-plex-mono/400.css";
import "@fontsource/ibm-plex-mono/600.css";
import "@fontsource/eb-garamond/400.css";
import "@fontsource/eb-garamond/600.css";
import "./style.css";
import "./api";
import { showMenu } from "./menu";
import { showSandbox } from "./sandbox";

async function start(): Promise<void> {
  const app = new Application();
  // Paper colour of the topo map, as the page background.
  await app.init({ backgroundAlpha: 0, antialias: true, autoDensity: true, resolution: window.devicePixelRatio });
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
