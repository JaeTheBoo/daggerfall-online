// The Aetherbright (dfo_mobiles::dragon_shiny) against src/characters/dwarvenDragonShiny.js: every colour on a
// 0..255 grid, and hand-built PNG byte strings - indexed, palette after the pixels, truncated, not a PNG. Read by
// crates/dfo-mobiles/tests/dragon_shiny.rs.
import { aetherbrightColour, aetherbrightPng } from '../../../src/characters/dwarvenDragonShiny.js';

const chunk = (type, body) => {
  const n = body.length;
  return [(n >>> 24) & 255, (n >>> 16) & 255, (n >>> 8) & 255, n & 255, ...[...type].map((c) => c.charCodeAt(0)), ...body, 1, 2, 3, 4];
};
const SIG = [137, 80, 78, 71, 13, 10, 26, 10];

export default function aetherbright() {
  const colours = [];
  for (let r = 0; r < 256; r += 15) for (let g = 0; g < 256; g += 15) for (let b = 0; b < 256; b += 15) colours.push([r, g, b, ...aetherbrightColour(r, g, b)]);
  const pal = Array.from({ length: 3 * 40 + 2 }, (_, i) => (i * 37 + 11) & 255);
  const ihdr = chunk('IHDR', [0, 0, 0, 4, 0, 0, 0, 4, 8, 3, 0, 0, 0]);
  const pngs = [
    [...SIG, ...ihdr, ...chunk('PLTE', pal), ...chunk('IDAT', [9, 9]), ...chunk('IEND', [])],
    [...SIG, ...ihdr, ...chunk('IDAT', [9, 9]), ...chunk('PLTE', pal), ...chunk('IEND', [])],
    [...SIG, ...ihdr, ...chunk('PLTE', pal)].slice(0, 60),
    [1, 2, 3],
  ].map((p) => [p, Array.from(aetherbrightPng(new Uint8Array(p)))]);
  return { colours, pngs };
}
