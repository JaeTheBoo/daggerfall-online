// Shared by the image parts (texture, img, cifrci, cfa): palettes by name and one frame's record.
import { readdirSync } from 'node:fs';
import { DFPalette } from '../../../src/formats/dfPalette.js';
import { fnv, readArena2 } from './_util.mjs';

/** A palette file loaded the way the game loads it (MAP.PAL takes the x4 by its name). */
export function palette(arena2, name) {
  const p = new DFPalette();
  if (!p.load(readArena2(arena2, name), name)) throw new Error(`palette ${name} did not load`);
  return p;
}

/** Upper-case names of every ARENA2 file whose name matches `re`, sorted. */
export function names(arena2, re) {
  return readdirSync(arena2)
    .filter((n) => re.test(n))
    .map((n) => n.toUpperCase())
    .sort();
}

/**
 * The JS readers' answers for every file, then for broken copies of the `samples`, so the Rust readers are held to
 * the same failures: each cut short at a few lengths (keyed `NAME@LENGTH`), and each with 64 bytes at a few offsets
 * overwritten with 0xFF (keyed `NAME#OFFSET`), which breaks pixel data while the headers before it still read. A
 * sample given as `NAME@LENGTH` is cut at that length only. `one(bytes, name)` reads one file.
 */
export function corpus(arena2, re, samples, one) {
  const out = {};
  for (const name of names(arena2, re)) out[name] = one(readArena2(arena2, name), name);
  for (const sample of samples) {
    const [name, at] = sample.split('@');
    const bytes = readArena2(arena2, name);
    const all = [0, 1, 11, 13, 30, 300, bytes.length >> 1, bytes.length - 1];
    const lengths = (at ? [Number(at)] : all).filter((n) => n < bytes.length);
    for (const n of new Set(lengths)) out[`${name}@${n}`] = one(bytes.subarray(0, n), name);
    if (at) continue;
    for (const k of [1, 2, 3, 4, 5, 6, 7]) {
      const off = Math.floor((bytes.length * k) / 8);
      const broken = bytes.slice();
      broken.fill(0xff, off, off + 64);
      out[`${name}#${off}`] = one(broken, name);
    }
  }
  return out;
}

/**
 * One frame as the JS decodes it: sizes plus FNV hashes of the indexed pixels, of getColor32's RGBA (default
 * arguments, the file's own palette), of getColor32 with every argument set (`cut`) and of getWindowColors32's mask.
 * `{empty:true}` for an empty bitmap, `{error:true}` when the reader throws.
 */
export function frame(file, decode) {
  try {
    const b = decode();
    if (!b.data) return { empty: true };
    const rgba = file.getColor32(b).colors;
    const cut = file.getColor32(b, 0, 1, 0xff, 128).colors;
    const win = file.getWindowColors32(b).colors;
    return { w: b.width, h: b.height, px: fnv(b.data), rgba: fnv(rgba), cut: fnv(cut), win: fnv(win) };
  } catch {
    return { error: true };
  }
}
