// Map Display Test, Electron shell.
// The page is the same as the browser test; this file adds real tile files on disk and the window.
const { app, BrowserWindow, ipcMain } = require("electron");
const path = require("path");
const fs = require("fs/promises");

let dir = null;
const file = (k) => path.join(dir, k.replace(/\//g, "_") + ".bin");

ipcMain.handle("tiles:world", async (_e, km) => {
  dir = path.join(app.getPath("userData"), "tilecache_" + km + "km");
  await fs.rm(dir, { recursive: true, force: true });
  await fs.mkdir(dir, { recursive: true });
  return dir;
});
ipcMain.handle("tiles:write", async (_e, k, data) => {
  await fs.writeFile(file(k), Buffer.from(data.buffer, data.byteOffset, data.byteLength));
});
ipcMain.handle("tiles:read", async (_e, k) => {
  const b = await fs.readFile(file(k));
  return new Uint8Array(b.buffer, b.byteOffset, b.byteLength);
});

app.whenReady().then(() => {
  const win = new BrowserWindow({
    width: 1600,
    height: 900,
    backgroundColor: "#15130f",
    title: "Map Display Test (Electron)",
    webPreferences: {
      preload: path.join(__dirname, "preload.js"),
      contextIsolation: true,
      sandbox: false,
      nodeIntegration: false,
    },
  });
  win.removeMenu();
  win.loadFile("index.html");
  // F12 opens the developer tools, in case something needs checking
  win.webContents.on("before-input-event", (_e, input) => {
    if (input.type === "keyDown" && input.key === "F12") win.webContents.toggleDevTools();
  });
});
app.on("window-all-closed", () => app.quit());
