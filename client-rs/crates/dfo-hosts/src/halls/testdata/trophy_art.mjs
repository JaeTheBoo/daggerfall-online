// Makes trophy_art.json from the JS (scenes/decor/trophyArt.js composeTrophy) over a made-up beast, never game data.
// Run from the repo root: node client-rs/crates/dfo-hosts/src/halls/testdata/trophy_art.mjs
import { writeFileSync } from 'node:fs';
import { composeTrophy } from '../../../../../../src/scenes/decor/trophyArt.js';

const fw = 37, fh = 23, colors = new Uint8Array(fw * fh * 4);
for (let y = 0; y < fh; y++)
  for (let x = 0; x < fw; x++) {
    const i = (y * fw + x) * 4, on = (x - 18) ** 2 / 200 + (y - 10) ** 2 / 60 < 1;
    colors.set([(x * 7) & 255, (y * 11) & 255, (x * y) & 255, on ? 255 : 0], i);
  }
const hex = (a) => Buffer.from(a).toString('hex');
writeFileSync(new URL('./trophy_art.json', import.meta.url), JSON.stringify({
  fw, fh, frame: hex(colors), with: hex(composeTrophy({ width: fw, height: fh, colors }).colors), bare: hex(composeTrophy(null).colors),
}));
