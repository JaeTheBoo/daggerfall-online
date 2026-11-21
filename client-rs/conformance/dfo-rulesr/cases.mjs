// The dfo-rulesr fixtures' shared writer: [name, args, answer] cases, with the numbers JSON cannot carry (NaN, the
// infinities, -0) written as tagged strings ("#num:NaN") so the Rust tests read them back as numbers.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
export const RULESR_FIXTURES = join(here, "..", "fixtures", "dfo-rulesr");

const tag = (_k, v) =>
  typeof v === 'number' && (!Number.isFinite(v) || Object.is(v, -0)) ? `#num:${Object.is(v, -0) ? '-0' : String(v)}` : v;

/** A case list: `add(name, args, answer)`, then `write(file)`. */
export function rulesrCases() {
  const cases = [];
  return {
    add: (name, args, answer) => cases.push([name, args, answer === undefined ? null : answer]),
    write(file) {
      mkdirSync(RULESR_FIXTURES, { recursive: true });
      const text = JSON.stringify(cases, tag);
      // Each fixture file stays under 1 MB: split a part's cases over several files instead.
      if (text.length >= 1_000_000) throw new Error(`${file}: ${text.length} bytes, over 1 MB`);
      writeFileSync(join(RULESR_FIXTURES, file), text);
      return cases.length;
    },
  };
}

/** mulberry32: the fixtures' own die. */
export function mulberry32(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** A die that records what it rolled: `roll()` draws, `rolls` is the stream the Rust side replays. */
export function recorder(seed) {
  const rng = mulberry32(seed);
  const rolls = [];
  return { roll: () => { const v = rng(); rolls.push(v); return v; }, rolls };
}

/** FNV-1a over a list of integers, each taken as a uint32. */
export function fnvInts(list) {
  let h = 2166136261 >>> 0;
  for (const v of list) h = Math.imul(h ^ (v >>> 0), 16777619) >>> 0;
  return h;
}

/** The fixtures' smooth hashed field (0..1 at a cell's lattice, eased between), seeded - the same numbers in Rust. */
export function fieldOf(seed) {
  const hash = (ix, iy) => {
    let h = (Math.imul(ix, 0x27d4eb2d) ^ Math.imul(iy, 0x165667b1) ^ seed) >>> 0;
    h = Math.imul(h ^ (h >>> 15), 0x2c1b3c6d) >>> 0;
    h = Math.imul(h ^ (h >>> 12), 0x297a2d39) >>> 0;
    return ((h ^ (h >>> 15)) >>> 0) / 4294967296;
  };
  return (x, y, cell) => {
    const fx = x / cell, fy = y / cell, ix = Math.floor(fx), iy = Math.floor(fy);
    const tx = fx - ix, ty = fy - iy, sx = tx * tx * (3 - 2 * tx), sy = ty * ty * (3 - 2 * ty);
    const a = hash(ix, iy), b = hash(ix + 1, iy), c = hash(ix, iy + 1), d = hash(ix + 1, iy + 1);
    return a + (b - a) * sx + (c - a) * sy + (a - b - c + d) * sx * sy;
  };
}

/** The fixtures' synthetic ground: Bay pixels, 0..255, seeded. */
export function groundOf(seed) {
  const field = fieldOf(seed);
  return (x, y) => Math.max(0, Math.min(255, Math.floor(-40 + 160 * field(x, y, 40) + 50 * field(x, y, 9))));
}

/** A pixel's 129 x 129 samples (x * 129 + y, y north) off the seeded field over the world's samples: `lo` plus `amp`
 *  of the field, so neighbouring pixels meet. */
export function samplesOf(seed, px, py, lo, amp) {
  const field = fieldOf(seed);
  const S = new Float32Array(129 * 129);
  for (let x = 0; x < 129; x++)
    for (let y = 0; y < 129; y++) S[x * 129 + y] = lo + amp * field(px * 128 + x, py * 128 + 128 - y, 37);
  return S;
}

/** A town's outline (townShapeField's codes over 128 x 128 tiles, `x + y * 128`): a disc of buildings about (cx, cy)
 *  `rb` tiles across, its margin out to `rm` - each tile 1 + its distance past the buildings in quarter tiles. */
export function shapeOf(cx, cy, rb, rm) {
  const out = new Uint8Array(128 * 128);
  for (let y = 0; y < 128; y++)
    for (let x = 0; x < 128; x++) {
      const d = Math.hypot(x + 0.5 - cx, y + 0.5 - cy);
      if (d <= rm) out[x + y * 128] = 1 + Math.round(4 * Math.max(0, d - rb));
    }
  return out;
}

/** FNV-1a over a Float32Array's bits. */
export const fnvF32 = (a) => fnvInts(new Uint32Array(Float32Array.from(a).buffer));

/** FNV-1a over a list of numbers' Float64 bits. */
export const fnvF64 = (list) => fnvInts(new Uint32Array(Float64Array.from(list).buffer));
