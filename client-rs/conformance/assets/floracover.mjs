// The woods past the streamed grid (src/world/terrain/floraCover.js) and the forest field it reads
// (terrainNature.js forestCover, forestAt): each law over a spread of inputs, inside and past the Bay, as FNV hashes.
// bandTreesPixel with the Real forests switch off over Bay pixels of WOODS.WLD.
import './_worldpins.mjs';
import { WoodsFile } from '../../../src/formats/woodsFile.js';
import { fnv, readArena2 } from './_util.mjs';

const F = await import('../../../src/world/terrain/floraCover.js');
const N = await import('../../../src/world/terrain/terrainNature.js');

/** Pixels: the Bay's, and past it on every side. */
export const PIXELS = [[100, 200], [640, 330], [1200, 300], [-50, -40], [400, 900]];
/** A middle-ring pixel's 9 x 9 heights (world units): slopes, flats, a beach and a cliff. */
export const heightsOf = (px, py) => {
  const h = [];
  for (let j = 0; j < 9; j++)
    for (let i = 0; i < 9; i++) h.push(((i * 37 + j * 91 + px * 3 + py * 7) % 61) * 7.3 + (i > 6 ? 900 * (i - 6) : 0));
  return h;
};
export const specs = () => {
  const out = [];
  for (const a of [500, 503, 504, 510, 302]) for (const desert of [false, true]) for (const forests of [false, true]) out.push(F.floraSpec(a, desert, forests));
  return out;
};

export default function (arena2) {
  const field = [];
  for (const [px, py] of PIXELS) for (let k = 0; k < 40; k++) {
    const tx = px * 128 + k * 9.5, tz = -py * 128 + k * 3.25;
    field.push(N.forestCover(tx, tz), N.forestAt(tx, tz));
  }
  const ring = {}, cover = {};
  for (const [px, py] of PIXELS) {
    ring[`${px},${py}`] = fnv(F.midRingFloraPixel(heightsOf(px, py), px, py));
    cover[`${px},${py}`] = fnv(F.midRingCoverPixel(px, py));
  }
  const sp = specs();
  const trees = [];
  for (const s of sp)
    for (const wood of [0, 0.3, 1]) for (const [d, g, st] of [[1, 0, 0], [0, 1, 0], [0.25, 0.5, 0.25]]) for (const byte of [20, 128, 200])
      trees.push(F.treesPerTile(wood, d, g, st, s, byte));
  for (const s of sp) trees.push(F.expectedTrees(s, 90));
  const canopy = [];
  for (const t of [0, 0.01, 0.2, 0.5, 2]) for (const c of [3, 6.5, 11]) canopy.push(F.canopyCover(t, c));
  const stands = [];
  for (const ny of [0.5, 0.6427, 0.643, 0.9]) for (const h of [39.9, 40, 300]) stands.push(F.standsTrees(ny, h) ? 1 : 0);
  const packs = [];
  for (const c of [0, 0.15, 0.4, 0.5123, 0.85, 1]) packs.push(F.packCover(c));
  const unpack = [];
  for (let b = 0; b < 256; b += 15) unpack.push(F.unpackCover(b));
  const woods = new WoodsFile();
  if (!woods.load(readArena2(arena2, 'WOODS.WLD'))) throw new Error('WOODS.WLD did not load');
  const band = {};
  for (const [px, py, archive, climateType] of [[200, 200, 504, 1], [650, 300, 500, 1], [450, 150, 503, 0], [800, 120, 510, 1]])
    band[`${px},${py},${archive},${climateType}`] = fnv(F.bandTreesPixel({ woods, px, py, archive, climateType, forests: false }));
  return {
    specs: sp.map((s) => [s.forests, s.desert, String(s.treeShare)]),
    field: fnv(Float64Array.from(field)),
    ring,
    cover,
    trees: fnv(Float64Array.from(trees)),
    canopy: fnv(Float64Array.from(canopy)),
    stands: stands.join(''),
    packs,
    unpack: fnv(Float64Array.from(unpack)),
    band,
  };
}
