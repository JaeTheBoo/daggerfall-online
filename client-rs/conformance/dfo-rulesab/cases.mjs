// The dfo-rulesab fixtures' shared writer and their made-up height map.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { hash32 } from '../../../src/world/blockHash.js';

const here = dirname(fileURLToPath(import.meta.url));
export const FIXTURES = join(here, '..', 'fixtures', 'dfo-rulesab');

/** A case list: `add(name, args, answer)`, then `write(file)`. */
export function cases() {
  const all = [];
  return {
    add: (name, args, answer) => all.push([name, args, answer === undefined ? null : answer]),
    write(file) {
      mkdirSync(FIXTURES, { recursive: true });
      const text = JSON.stringify(all);
      if (text.length >= 1_000_000) throw new Error(`${file}: ${text.length} bytes, over 1 MB`);
      writeFileSync(join(FIXTURES, file), text);
      return all.length;
    },
  };
}

/** A made-up height byte: low bytes in a region's own amplitude, so coasts, sea and land all turn up. */
const smallByte = (x, y) => hash32(11, x, y) % (2 + (hash32(12, x >> 2, y >> 2) % 14));
const largeByte = (x, y) => hash32(13, x, y) % 8;

/** A woods (getHeightMapValuesRange1Dim, getLargeHeightMapValuesRange) over the made-up bytes that records every
 *  window it hands out, so a case carries its windows and the Rust replays them (no game data). */
export function recordingWoods() {
  const seen = [];
  const read = (kind, byte, x0, y0, d) => {
    const a = new Uint8Array(d * d);
    for (let i = 0; i < d * d; i++) a[i] = byte(x0 + (i % d), y0 + Math.floor(i / d));
    seen.push([kind, x0, y0, d, Array.from(a)]);
    return a;
  };
  return {
    seen,
    getHeightMapValuesRange1Dim: (x, y, dim) => read('s', smallByte, x, y, dim),
    getLargeHeightMapValuesRange: (x, y, dim) => read('l', largeByte, x * 3, y * 3, dim * 3),
  };
}

/** The pixels asked: a block on the Bay, and blocks past it west and north and east and south. */
export const PIXELS = [];
for (const [x0, y0] of [[100, 200], [-300, -50], [1200, 600], [995, 495]])
  for (let dx = 0; dx < 10; dx++) for (let dy = 0; dy < 4; dy++) PIXELS.push([x0 + dx, y0 + dy]);
