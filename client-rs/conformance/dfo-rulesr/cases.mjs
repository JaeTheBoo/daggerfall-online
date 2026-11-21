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

/** The fixtures' synthetic ground: a smooth hashed field over Bay pixels, 0..255, seeded - the same numbers in Rust. */
export function groundOf(seed) {
  const hash = (ix, iy) => {
    let h = (Math.imul(ix, 0x27d4eb2d) ^ Math.imul(iy, 0x165667b1) ^ seed) >>> 0;
    h = Math.imul(h ^ (h >>> 15), 0x2c1b3c6d) >>> 0;
    h = Math.imul(h ^ (h >>> 12), 0x297a2d39) >>> 0;
    return ((h ^ (h >>> 15)) >>> 0) / 4294967296;
  };
  const field = (x, y, cell) => {
    const fx = x / cell, fy = y / cell, ix = Math.floor(fx), iy = Math.floor(fy);
    const tx = fx - ix, ty = fy - iy, sx = tx * tx * (3 - 2 * tx), sy = ty * ty * (3 - 2 * ty);
    const a = hash(ix, iy), b = hash(ix + 1, iy), c = hash(ix, iy + 1), d = hash(ix + 1, iy + 1);
    return a + (b - a) * sx + (c - a) * sy + (a - b - c + d) * sx * sy;
  };
  return (x, y) => Math.max(0, Math.min(255, Math.floor(-40 + 160 * field(x, y, 40) + 50 * field(x, y, 9))));
}
