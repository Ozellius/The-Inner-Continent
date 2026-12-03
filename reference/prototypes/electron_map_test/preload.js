// Exposes the tile store, the clipboard and the engine versions to the page.
const { contextBridge, ipcRenderer, clipboard } = require("electron");

contextBridge.exposeInMainWorld("tileStore", {
  setWorld: (km) => ipcRenderer.invoke("tiles:world", km),
  write: (k, buf) => ipcRenderer.invoke("tiles:write", k, new Uint8Array(buf)),
  read: async (k) => {
    const u = await ipcRenderer.invoke("tiles:read", k);
    return u.buffer.slice(u.byteOffset, u.byteOffset + u.byteLength);
  },
  copy: (t) => clipboard.writeText(t),
  shell: "electron " + process.versions.electron + ", chromium " + process.versions.chrome,
});
