// The website's pictures are drawn by code at build time, pixel by pixel, and written as PNG files. This is the
// sheet they are drawn on: a grid of colours, the few strokes a pixel picture needs, and the PNG writer. Nothing
// here reads a file of the game, so every picture is the site's own.
import { deflateSync } from 'node:zlib';

/** @typedef {[number, number, number, number]} Ink red, green, blue and cover, each 0..255 */
/** @typedef {{ width: number, height: number, data: Uint8ClampedArray }} Sheet */

/** An ink from `#rrggbb` or `#rrggbbaa`. @param {string} hex @param {number} [cover] @returns {Ink} */
export function ink(hex, cover) {
  const text = hex.replace('#', '');
  const part = (at) => parseInt(text.slice(at, at + 2), 16);
  return [part(0), part(2), part(4), cover ?? (text.length > 6 ? part(6) : 255)];
}

/** The ink between two, `share` of the way from the first. @param {Ink} from @param {Ink} to @param {number} share @returns {Ink} */
export const mixInk = (from, to, share) =>
  /** @type {Ink} */ (from.map((value, at) => Math.round(value + (to[at] - value) * share)));

/** A clear sheet. @param {number} width @param {number} height @returns {Sheet} */
export const makeSheet = (width, height) => ({ width, height, data: new Uint8ClampedArray(width * height * 4) });

/** A run of numbers in 0..1 that is the same for the same seed, so a picture is the same at every build. */
export function seededRandom(seed) {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let mixed = Math.imul(state ^ (state >>> 15), 1 | state);
    mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), 61 | mixed)) ^ mixed;
    return ((mixed ^ (mixed >>> 14)) >>> 0) / 4294967296;
  };
}

// The ordered pattern a pixel picture shades with: a cell is inked when the share asked for passes its threshold.
const BAYER = [
  [0, 32, 8, 40, 2, 34, 10, 42],
  [48, 16, 56, 24, 50, 18, 58, 26],
  [12, 44, 4, 36, 14, 46, 6, 38],
  [60, 28, 52, 20, 62, 30, 54, 22],
  [3, 35, 11, 43, 1, 33, 9, 41],
  [51, 19, 59, 27, 49, 17, 57, 25],
  [15, 47, 7, 39, 13, 45, 5, 37],
  [63, 31, 55, 23, 61, 29, 53, 21],
];

/** Whether the pattern inks the cell at `x, y` for a share of 0..1. */
export const patternOn = (x, y, share) => share * 64 > BAYER[y & 7][x & 7] + 0.5;

/** Ink one cell, laying a part-clear ink over what is there. @param {Sheet} sheet @param {Ink} colour */
export function dot(sheet, x, y, colour) {
  const col = Math.round(x);
  const row = Math.round(y);
  if (col < 0 || row < 0 || col >= sheet.width || row >= sheet.height) return;
  const at = (row * sheet.width + col) * 4;
  const cover = colour[3] / 255;
  if (cover >= 1 || sheet.data[at + 3] === 0) {
    sheet.data.set(colour, at);
    return;
  }
  const under = sheet.data[at + 3] / 255;
  const out = cover + under * (1 - cover);
  for (let part = 0; part < 3; part++)
    sheet.data[at + part] = (colour[part] * cover + sheet.data[at + part] * under * (1 - cover)) / out;
  sheet.data[at + 3] = out * 255;
}

/** The ink at a cell, clear outside the sheet. @param {Sheet} sheet @returns {Ink} */
export function inkAt(sheet, x, y) {
  if (x < 0 || y < 0 || x >= sheet.width || y >= sheet.height) return [0, 0, 0, 0];
  const at = (y * sheet.width + x) * 4;
  return [sheet.data[at], sheet.data[at + 1], sheet.data[at + 2], sheet.data[at + 3]];
}

/** A filled box. @param {Sheet} sheet @param {Ink} colour */
export function box(sheet, x, y, width, height, colour) {
  for (let row = 0; row < height; row++) for (let col = 0; col < width; col++) dot(sheet, x + col, y + row, colour);
}

/** A box shaded by the pattern: `share(col, row)` of its cells take the ink. @param {Sheet} sheet @param {Ink} colour */
export function shade(sheet, x, y, width, height, colour, share) {
  for (let row = y; row < y + height; row++)
    for (let col = x; col < x + width; col++) if (patternOn(col, row, share(col, row))) dot(sheet, col, row, colour);
}

/** A filled disc, or an oval when `tall` differs from `wide`. @param {Sheet} sheet @param {Ink} colour */
export function disc(sheet, cx, cy, wide, colour, tall = wide) {
  for (let row = Math.floor(-tall); row <= Math.ceil(tall); row++)
    for (let col = Math.floor(-wide); col <= Math.ceil(wide); col++)
      if ((col * col) / (wide * wide) + (row * row) / (tall * tall) <= 1) dot(sheet, cx + col, cy + row, colour);
}

/** A straight line, one cell thick. @param {Sheet} sheet @param {Ink} colour */
export function line(sheet, x0, y0, x1, y1, colour) {
  const steps = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0), 1);
  for (let step = 0; step <= steps; step++)
    dot(sheet, x0 + ((x1 - x0) * step) / steps, y0 + ((y1 - y0) * step) / steps, colour);
}

/** A filled shape from its corners, in order. @param {Sheet} sheet @param {number[][]} corners @param {Ink} colour */
export function shape(sheet, corners, colour) {
  const rows = corners.map((corner) => corner[1]);
  for (let row = Math.floor(Math.min(...rows)); row <= Math.ceil(Math.max(...rows)); row++) {
    const cuts = [];
    for (let at = 0; at < corners.length; at++) {
      const [ax, ay] = corners[at];
      const [bx, by] = corners[(at + 1) % corners.length];
      if (ay === by || row + 0.5 < Math.min(ay, by) || row + 0.5 >= Math.max(ay, by)) continue;
      cuts.push(ax + ((row + 0.5 - ay) / (by - ay)) * (bx - ax));
    }
    cuts.sort((left, right) => left - right);
    for (let pair = 0; pair + 1 < cuts.length; pair += 2)
      for (let col = Math.round(cuts[pair]); col < Math.round(cuts[pair + 1]); col++) dot(sheet, col, row, colour);
  }
}

/** Land seen side on: every column inked from its height down to `floor`. @param {Sheet} sheet @param {number[]} heights @param {Ink} colour */
export function land(sheet, heights, colour, floor = sheet.height, left = 0) {
  for (let col = 0; col < heights.length; col++)
    for (let row = Math.round(heights[col]); row < floor; row++) dot(sheet, left + col, row, colour);
}

/**
 * A band of sky or water: inks laid top to bottom, each shading into the next by the pattern.
 * @param {Sheet} sheet @param {Ink[]} inks
 */
export function fade(sheet, x, y, width, height, inks) {
  const bands = inks.length - 1;
  for (let row = 0; row < height; row++) {
    const along = (row / Math.max(1, height - 1)) * bands;
    const band = Math.min(bands - 1, Math.floor(along));
    for (let col = 0; col < width; col++)
      dot(sheet, x + col, y + row, patternOn(x + col, y + row, along - band) ? inks[band + 1] : inks[band]);
  }
}

/** Rings of light round a point, each fainter than the one inside it. @param {Sheet} sheet @param {Ink} colour */
export function halo(sheet, cx, cy, reach, colour, strength = 0.5, rings = 5) {
  for (let ring = rings; ring >= 1; ring--) {
    const size = (reach * ring) / rings;
    const cover = Math.round(255 * strength * (1 - (ring - 1) / rings) ** 1.6);
    disc(sheet, cx, cy, size, [colour[0], colour[1], colour[2], cover]);
  }
}

/**
 * A small picture typed as rows of letters, each letter an ink of `inks`; a dot or a space is clear.
 * @param {Sheet} sheet @param {readonly string[]} rows @param {Record<string, Ink>} inks
 */
export function stamp(sheet, rows, x, y, inks, { flip = false, scale = 1 } = {}) {
  rows.forEach((text, row) => {
    for (let col = 0; col < text.length; col++) {
      const colour = inks[text[flip ? text.length - 1 - col : col]];
      if (colour) box(sheet, x + col * scale, y + row * scale, scale, scale, colour);
    }
  });
}

/** One sheet laid over another at `x, y`. @param {Sheet} sheet @param {Sheet} over */
export function lay(sheet, over, x = 0, y = 0) {
  for (let row = 0; row < over.height; row++)
    for (let col = 0; col < over.width; col++) {
      const colour = inkAt(over, col, row);
      if (colour[3]) dot(sheet, x + col, y + row, colour);
    }
}

/** A sheet with every cell `times` cells wide and tall. @param {Sheet} sheet @returns {Sheet} */
export function grown(sheet, times) {
  const out = makeSheet(sheet.width * times, sheet.height * times);
  for (let row = 0; row < out.height; row++)
    for (let col = 0; col < out.width; col++) {
      const from = (Math.floor(row / times) * sheet.width + Math.floor(col / times)) * 4;
      out.data.set(sheet.data.subarray(from, from + 4), (row * out.width + col) * 4);
    }
  return out;
}

/**
 * A height for every column: a ridge that wanders between `top`, its highest peak, and `foot`, its lowest dip.
 * A higher `rough` gives a more broken line.
 */
export function ridge(random, width, top, foot, rough = 0.55) {
  let size = 1;
  while (size < width) size *= 2;
  const heights = new Float64Array(size + 1);
  heights[0] = random();
  heights[size] = random();
  let sway = 1;
  for (let span = size; span > 1; span /= 2) {
    for (let at = span / 2; at < size; at += span)
      heights[at] = (heights[at - span / 2] + heights[at + span / 2]) / 2 + (random() - 0.5) * sway;
    sway *= rough;
  }
  const cut = Array.from(heights.subarray(0, width));
  const most = Math.max(...cut);
  const least = Math.min(...cut);
  return cut.map((value) => foot - ((value - least) / (most - least || 1)) * (foot - top));
}

/** Ink laid by the pattern only on cells that are inked already, so a shadow stays inside a shape. */
export function tint(sheet, x, y, width, height, colour, share) {
  for (let row = y; row < y + height; row++)
    for (let col = x; col < x + width; col++)
      if (inkAt(sheet, col, row)[3] && patternOn(col, row, share(col, row))) dot(sheet, col, row, colour);
}

/** A ball lit from one side: its inks run from the dark side to the lit one, shaded by the pattern. */
export function orb(sheet, cx, cy, size, inks, lightX = -0.45, lightY = -0.55) {
  const lightZ = Math.sqrt(Math.max(0, 1 - lightX * lightX - lightY * lightY));
  for (let row = -size; row <= size; row++)
    for (let col = -size; col <= size; col++) {
      const flat = (col * col + row * row) / (size * size);
      if (flat > 1) continue;
      const lit = Math.max(0, (col / size) * lightX + (row / size) * lightY + Math.sqrt(1 - flat) * lightZ);
      const along = Math.min(0.999, lit) * (inks.length - 1);
      const band = Math.floor(along);
      dot(sheet, cx + col, cy + row, patternOn(cx + col, cy + row, along - band) ? inks[band + 1] : inks[band]);
    }
}

const CRC_TABLE = Array.from({ length: 256 }, (_unused, at) => {
  let value = at;
  for (let bit = 0; bit < 8; bit++) value = value & 1 ? 0xedb88320 ^ (value >>> 1) : value >>> 1;
  return value >>> 0;
});

function crcOf(bytes) {
  let value = 0xffffffff;
  for (const byte of bytes) value = CRC_TABLE[(value ^ byte) & 0xff] ^ (value >>> 8);
  return (value ^ 0xffffffff) >>> 0;
}

function chunk(kind, body) {
  const head = Buffer.alloc(8);
  head.writeUInt32BE(body.length, 0);
  head.write(kind, 4, 'latin1');
  const tail = Buffer.alloc(4);
  tail.writeUInt32BE(crcOf(Buffer.concat([head.subarray(4), body])), 0);
  return Buffer.concat([head, body, tail]);
}

/**
 * A sheet as a PNG file. A picture of 256 inks or fewer is written with a palette, which is what keeps a page's
 * pictures to a few kilobytes each.
 * @param {Sheet} sheet @returns {Buffer}
 */
export function pngOf(sheet) {
  const { width, height, data } = sheet;
  const seen = new Map();
  const cells = new Uint32Array(width * height);
  for (let at = 0; at < cells.length; at++) {
    const cover = data[at * 4 + 3];
    const key = cover ? ((data[at * 4] << 24) | (data[at * 4 + 1] << 16) | (data[at * 4 + 2] << 8) | cover) >>> 0 : 0;
    cells[at] = key;
    if (seen.size <= 256 && !seen.has(key)) seen.set(key, seen.size);
  }
  const head = Buffer.alloc(13);
  head.writeUInt32BE(width, 0);
  head.writeUInt32BE(height, 4);
  head[8] = 8;
  const parts = [Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a])];
  if (seen.size <= 256) {
    head[9] = 3;
    const inks = Buffer.alloc(seen.size * 3);
    const covers = Buffer.alloc(seen.size);
    for (const [key, at] of seen) {
      inks.writeUIntBE(key >>> 8, at * 3, 3);
      covers[at] = key & 0xff;
    }
    const rows = Buffer.alloc((width + 1) * height);
    for (let row = 0; row < height; row++)
      for (let col = 0; col < width; col++) rows[row * (width + 1) + 1 + col] = seen.get(cells[row * width + col]);
    parts.push(chunk('IHDR', head), chunk('PLTE', inks), chunk('tRNS', covers), chunk('IDAT', deflateSync(rows, { level: 9 })));
  } else {
    head[9] = 6;
    const rows = Buffer.alloc((width * 4 + 1) * height);
    for (let row = 0; row < height; row++)
      Buffer.from(data.buffer, data.byteOffset + row * width * 4, width * 4).copy(rows, row * (width * 4 + 1) + 1);
    parts.push(chunk('IHDR', head), chunk('IDAT', deflateSync(rows, { level: 9 })));
  }
  parts.push(chunk('IEND', Buffer.alloc(0)));
  return Buffer.concat(parts);
}
