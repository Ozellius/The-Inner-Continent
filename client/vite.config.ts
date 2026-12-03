import { defineConfig } from "vite";

// base "./" makes the built page load from a file:// path inside Electron.
export default defineConfig({
  base: "./",
  build: { outDir: "dist", emptyOutDir: true },
});
