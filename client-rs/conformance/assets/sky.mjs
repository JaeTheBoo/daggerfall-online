// Every SKY##.DAT through src/formats/skyFile.js: each frame's palette and indexed pixels, a few frames' RGBA, and the
// file-name gate.
import { SkyFile } from '../../../src/formats/skyFile.js';
import { fnv, readArena2 } from './_util.mjs';
import { names } from './_image.mjs';

/** The frames whose getColor32 is hashed: enough to hold the row flip and the per-frame palette, cheap to run. */
export const SKY_COLOR_FRAMES = [
  [0, 0],
  [1, 0],
  [0, 17],
  [1, 31],
];

export default function (arena2) {
  const files = {};
  for (const name of names(arena2, /^SKY\d\d\.DAT$/i)) {
    const f = new SkyFile();
    const loaded = f.load(readArena2(arena2, name), name);
    const palettes = [];
    for (let i = 0; i < 32; i++) palettes.push(fnv(f.getDFPalette(i).paletteBuffer));
    const bitmaps = [];
    for (let r = 0; r < 2; r++) for (let i = 0; i < 32; i++) bitmaps.push(fnv(f.getDFBitmap(r, i).data));
    const colors = SKY_COLOR_FRAMES.map(([r, i]) => fnv(f.getColor32(r, i).colors));
    files[name] = { loaded, recordCount: f.recordCount, frameCount: f.getFrameCount(1), palettes, bitmaps, colors };
  }
  const gate = {};
  for (const n of ['SKY00.DAT', 'SKYPAL.DAT', 'sky07.dat', 'FOO.BIN', 'SKY.X', 'X.DAT']) gate[n] = new SkyFile().load(new Uint8Array(0), n);
  return { files, gate, indexToFileName: [0, 7, 31].map((i) => SkyFile.indexToFileName(i)) };
}
