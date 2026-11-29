// The home-screen and desktop icons, drawn here and committed under public/icons/ so the manifest and the installer
// have something to point at. The ground is the landing page's night - the enhanced skin's ink, its brass, a pixel star
// field seeded the way pixelGround seeds its own - and on it the owner's monogram (src/assets/branding/
// daggerfall-online-mark.png), scaled down with its own alpha. A maskable icon keeps the monogram inside the inner
// circle a launcher may crop to.
// Re-run: node scripts/makeIcons.mjs
import { deflateSync } from 'node:zlib';
import { writeFileSync, mkdirSync, readFileSync } from 'node:fs';
import { readPng } from '../tools/pngIO.mjs';

const INK = [0x0e, 0x10, 0x13],
  BRASS = [0xc0, 0x8a, 0x3e],
  BONE = [0xe9, 0xe4, 0xd9],
  SLATE = [0x17, 0x1b, 0x21];

function crc32(buf) {
  let c,
    crc = 0xffffffff;
  for (let n = 0; n < buf.length; n++) {
    c = (crc ^ buf[n]) & 0xff;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    crc = (crc >>> 8) ^ c;
  }
  return (crc ^ 0xffffffff) >>> 0;
}
function chunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const td = Buffer.concat([Buffer.from(type, 'ascii'), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(td));
  return Buffer.concat([len, td, crc]);
}
function png(size, pixel) {
  const raw = Buffer.alloc((size * 3 + 1) * size);
  for (let y = 0; y < size; y++) {
    raw[y * (size * 3 + 1)] = 0; // filter: none
    for (let x = 0; x < size; x++) {
      const [r, g, b] = pixel(x, y);
      const o = y * (size * 3 + 1) + 1 + x * 3;
      raw[o] = r;
      raw[o + 1] = g;
      raw[o + 2] = b;
    }
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(size, 0);
  ihdr.writeUInt32BE(size, 4);
  ihdr[8] = 8;
  ihdr[9] = 2;
  ihdr[10] = 0;
  ihdr[11] = 0;
  ihdr[12] = 0; // 8-bit RGB
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', ihdr),
    chunk('IDAT', deflateSync(raw, { level: 9 })),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}

const MARK = readPng(readFileSync(new URL('../src/assets/branding/daggerfall-online-mark.png', import.meta.url)));

/** The monogram's colour at a point of its own pixels, premultiplied by its alpha (bilinear, clamped at the edges). */
function markAt(x, y) {
  const { width: w, height: h, data } = MARK;
  const cx = Math.min(Math.max(x - 0.5, 0), w - 1),
    cy = Math.min(Math.max(y - 0.5, 0), h - 1);
  const x0 = Math.floor(cx),
    y0 = Math.floor(cy),
    x1 = Math.min(x0 + 1, w - 1),
    y1 = Math.min(y0 + 1, h - 1),
    fx = cx - x0,
    fy = cy - y0;
  const out = [0, 0, 0, 0];
  for (const [px, py, k] of [
    [x0, y0, (1 - fx) * (1 - fy)],
    [x1, y0, fx * (1 - fy)],
    [x0, y1, (1 - fx) * fy],
    [x1, y1, fx * fy],
  ]) {
    const i = (py * w + px) * 4,
      a = (data[i + 3] / 255) * k;
    out[0] += data[i] * a;
    out[1] += data[i + 1] * a;
    out[2] += data[i + 2] * a;
    out[3] += a;
  }
  return out;
}

/** The monogram over one icon pixel: 4 x 4 samples averaged, so the scale-down keeps its edges smooth. */
function markOver(x, y, box, ground) {
  const n = 4,
    sx = MARK.width / box.w,
    sy = MARK.height / box.h;
  let r = 0,
    g = 0,
    b = 0,
    a = 0;
  for (let j = 0; j < n; j++) {
    for (let i = 0; i < n; i++) {
      const m = markAt((x - box.x + (i + 0.5) / n) * sx, (y - box.y + (j + 0.5) / n) * sy);
      r += m[0];
      g += m[1];
      b += m[2];
      a += m[3];
    }
  }
  const k = 1 / (n * n);
  a *= k;
  return [0, 1, 2].map((c) => Math.round([r, g, b][c] * k + ground[c] * (1 - a)));
}
// a small deterministic star field (an LCG, the same shape pixelGround uses)
let seed = 0x5eed;
const rnd = () => {
  seed = (seed * 1103515245 + 12345) & 0x7fffffff;
  return seed / 0x7fffffff;
};
const stars = [];
for (let i = 0; i < 90; i++) stars.push([rnd(), rnd() * 0.55, rnd() < 0.2 ? 2 : 1]);

function mark(size, { maskable = false } = {}) {
  // an icon: the monogram 84% of the height; maskable: its whole box inside the inner circle (radius 40%)
  const tall = MARK.height / Math.hypot(MARK.width, MARK.height);
  const h = maskable ? 0.8 * size * tall : 0.84 * size,
    w = (h * MARK.width) / MARK.height;
  const box = { x: (size - w) / 2, y: (size - h) / 2, w, h };
  return png(size, (x, y) => {
    // the ground: ink up top fading to slate at the horizon line
    const t = y / size;
    let c = t > 0.78 ? SLATE : INK;
    for (const [sx, sy, r] of stars) {
      const px = sx * size,
        py = sy * size;
      if (Math.abs(x - px) < r && Math.abs(y - py) < r) c = t < 0.3 ? BONE : BRASS;
    }
    // the brass horizon
    if (y >= size * 0.78 - Math.max(1, size / 96) && y < size * 0.78) c = BRASS;
    if (x + 1 > box.x && x < box.x + box.w && y + 1 > box.y && y < box.y + box.h) c = markOver(x, y, box, c);
    return c;
  });
}

mkdirSync('public/icons', { recursive: true });
writeFileSync('public/icons/icon-192.png', mark(192));
writeFileSync('public/icons/icon-512.png', mark(512));
writeFileSync('public/icons/icon-512-maskable.png', mark(512, { maskable: true }));
console.log('wrote public/icons/icon-192.png, icon-512.png, icon-512-maskable.png');
