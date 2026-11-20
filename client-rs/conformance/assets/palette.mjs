// Every *.PAL and *.COL in ARENA2 through src/formats/dfPalette.js: load result, header length, buffer hash.
import { DFPalette } from '../../../src/formats/dfPalette.js';
import { fnv, readArena2 } from './_util.mjs';
import { names } from './_image.mjs';

export default function (arena2) {
  const out = {};
  for (const name of names(arena2, /\.(PAL|COL)$/i)) {
    const p = new DFPalette();
    const loaded = p.load(readArena2(arena2, name), name);
    out[name] = { loaded, headerLength: p.headerLength, hash: fnv(p.paletteBuffer) };
  }
  return out;
}
