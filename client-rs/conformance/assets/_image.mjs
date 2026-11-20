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
 * The JS readers' answers for every file, then for broken copies of the `samples`: each cut short at a few lengths,
 * keyed `NAME@LENGTH`, so the Rust readers are held to the same failures. A sample given as `NAME@LENGTH` is cut
 * at that length only. `one(bytes, name)` reads one file.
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
  }
  return out;
}

/**
 * One frame as the JS decodes it: sizes plus FNV hashes of the indexed pixels, of getColor32's RGBA (default
 * arguments, the file's own palette) and of getWindowColors32's mask. `{empty:true}` for an empty bitmap,
 * `{error:true}` when the reader throws.
 */
export function frame(file, decode) {
  try {
    const b = decode();
    if (!b.data) return { empty: true };
    const rgba = file.getColor32(b).colors;
    const win = file.getWindowColors32(b).colors;
    return { w: b.width, h: b.height, px: fnv(b.data), rgba: fnv(rgba), win: fnv(win) };
  } catch {
    return { error: true };
  }
}
