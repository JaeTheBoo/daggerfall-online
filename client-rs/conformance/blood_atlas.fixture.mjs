// The blood atlas (src/combat/blood/bloodArt.js atlasBuilder, pickCell): the sheet the default seed draws, and a small
// one, each as its size, its cells' UV rects and an FNV-1a hash of each cell's RGBA texels (top row first).
// crates/dfo-ui-frame/tests/blood_atlas.rs builds the same sheets and compares every hash.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { buildBloodAtlas, pickCell, mulberry32 } from '../../src/combat/blood/bloodArt.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'blood');

const fnv = (bytes) => {
  let h = 0x811c9dc5;
  for (const b of bytes) h = Math.imul(h ^ b, 0x01000193) >>> 0;
  return h;
};
const sheet = (opts) => {
  const a = buildBloodAtlas(opts);
  const cell = a.width / (opts.cells ?? 8);
  const hashes = a.cells.map((c, i) => {
    const row = Math.floor(i / (opts.cells ?? 8)),
      col = i % (opts.cells ?? 8);
    const bytes = [];
    for (let py = 0; py < cell; py++) {
      const o = ((row * cell + py) * a.width + col * cell) * 4;
      bytes.push(...a.colors.subarray(o, o + cell * 4));
    }
    return fnv(bytes);
  });
  const rng = mulberry32(7);
  const picks = Array.from({ length: 6 }, () => pickCell(a, 'spatter', rng));
  return { opts, width: a.width, height: a.height, cells: a.cells, hashes, picks };
};
mkdirSync(out, { recursive: true });
writeFileSync(
  join(out, 'atlas.json'),
  JSON.stringify({ small: sheet({ size: 128, cells: 4, seed: 0x5eed }), full: sheet({}) }),
);
