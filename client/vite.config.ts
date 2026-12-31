import { defineConfig } from "vite";

// base "./" makes the built page load from a file:// path inside Electron. Fonts stay files: the
// page's Content-Security-Policy refuses a font written inside the style sheet, which is what the
// build does to small ones (31 Dec).
export default defineConfig({
  base: "./",
  build: { outDir: "dist", emptyOutDir: true, assetsInlineLimit: (file) => (/\.woff2?$/.test(file) ? false : undefined) },
});
