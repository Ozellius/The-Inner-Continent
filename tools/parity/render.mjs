// Draws a world sheet as the Biome Atlas overview does ("blend" mode: the leading biomes mixed
// by weight, big rivers in blue, a light hillshade), and writes PNG files with no dependency.

import { deflateSync } from "node:zlib";
import { writeFileSync } from "node:fs";

const SEA = [62, 108, 160];
const RIVER = [0x5a, 0x9f, 0xd0];
const LAKE = [120, 175, 220];
const SALT = [225, 220, 200];

function hex(h) {
  return [parseInt(h.slice(1, 3), 16), parseInt(h.slice(3, 5), 16), parseInt(h.slice(5, 7), 16)];
}

/** RGB pixels (N*N*3) of a world: { N, kmpp, E, sea, W, acc, accT, cand: [ids], lake? }, colours by id. */
export function overviewPixels(d, colours) {
  const N = d.N, nc = d.cand.length, px = new Uint8Array(N * N * 3);
  const col = d.cand.map((id) => hex(colours[id]));
  for (let k = 0; k < N * N; k++) {
    let c3;
    if (d.sea[k]) c3 = SEA;
    else if (d.lake && d.lake[k]) c3 = d.lake[k] === 2 ? SALT : LAKE;
    else {
      const top = [];
      for (let c = 0; c < nc; c++) { const v = d.W[k * nc + c]; if (v > 0.12) top.push([v, c]); }
      if (!top.length) { let m = 0; for (let c = 1; c < nc; c++) if (d.W[k * nc + c] > d.W[k * nc + m]) m = c; top.push([1, m]); }
      let s = 0, r = 0, g = 0, b = 0;
      for (const [w, c] of top) { r += col[c][0] * w; g += col[c][1] * w; b += col[c][2] * w; s += w; }
      c3 = [r / s, g / s, b / s];
      if (d.acc[k] > d.accT * 4) c3 = RIVER;
      // big rivers drawn wider (from 40 times the river threshold), so their size shows
      else {
        const i0 = k % N, j0 = (k / N) | 0;
        for (const [di, dj] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
          const ii = i0 + di, jj = j0 + dj;
          if (ii >= 0 && jj >= 0 && ii < N && jj < N && !d.sea[jj * N + ii] && d.acc[jj * N + ii] > d.accT * 40) c3 = RIVER;
        }
      }
      const i = k % N, j = (k / N) | 0;
      const ex = d.E[Math.min(N - 1, i + 1) + j * N] - d.E[Math.max(0, i - 1) + j * N];
      const ey = d.E[i + Math.min(N - 1, j + 1) * N] - d.E[i + Math.max(0, j - 1) * N];
      const sh = 1 + Math.max(-0.16, Math.min(0.16, ((-ex - ey) * 3) / d.kmpp));
      c3 = [c3[0] * sh, c3[1] * sh, c3[2] * sh];
    }
    px[k * 3] = Math.min(255, c3[0]); px[k * 3 + 1] = Math.min(255, c3[1]); px[k * 3 + 2] = Math.min(255, c3[2]);
  }
  return px;
}

const CRC = (() => {
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; t[n] = c >>> 0; }
  return t;
})();
function crc32(buf) { let c = 0xffffffff; for (const b of buf) c = CRC[(c ^ b) & 0xff] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; }
function chunk(type, data) {
  const len = Buffer.alloc(4); len.writeUInt32BE(data.length);
  const td = Buffer.concat([Buffer.from(type, "ascii"), data]);
  const crc = Buffer.alloc(4); crc.writeUInt32BE(crc32(td));
  return Buffer.concat([len, td, crc]);
}

/** Writes an RGB image (w × h, 3 bytes a pixel) as a PNG file. */
export function writePng(path, w, h, rgb) {
  const raw = Buffer.alloc((w * 3 + 1) * h);
  for (let y = 0; y < h; y++) { raw[y * (w * 3 + 1)] = 0; Buffer.from(rgb.buffer, rgb.byteOffset + y * w * 3, w * 3).copy(raw, y * (w * 3 + 1) + 1); }
  const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(w, 0); ihdr.writeUInt32BE(h, 4); ihdr[8] = 8; ihdr[9] = 2; ihdr[10] = 0; ihdr[11] = 0; ihdr[12] = 0;
  writeFileSync(path, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", ihdr), chunk("IDAT", deflateSync(raw)), chunk("IEND", Buffer.alloc(0))]));
}

/** Places images (each N × N RGB) side by side with a gap, scaled up by `scale`. */
export function sideBySide(images, N, scale = 1, gap = 8) {
  const W = images.length * N * scale + (images.length - 1) * gap, H = N * scale;
  const out = new Uint8Array(W * H * 3).fill(255);
  images.forEach((img, n) => {
    const x0 = n * (N * scale + gap);
    for (let y = 0; y < H; y++) for (let x = 0; x < N * scale; x++) {
      const s = (((y / scale) | 0) * N + ((x / scale) | 0)) * 3, d = (y * W + x0 + x) * 3;
      out[d] = img[s]; out[d + 1] = img[s + 1]; out[d + 2] = img[s + 2];
    }
  });
  return { W, H, rgb: out };
}
