// The landmarks' law as the JS lays it (src/world/lands/landProps.js): every variant's measures, a pixel's sites over
// a few world origins (inside and past the Bay) on made-up ground (`stub*`, the Rust test's same), the feet test over a
// grid of points, and the landmarks stood with their bodies. Hashes of Float64Array/Float32Array buffers.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const lp = await import('../../../src/world/lands/landProps.js');
const f64 = (v) => fnv(Float64Array.from(v));

/** The world tile's dice: murmur3's finaliser over (wx, wz, salt), 0..1. */
export const stubDraw = (wx, wz, salt) => {
  let h = Math.imul(wx | 0, 0x9e3779b1) ^ Math.imul(wz | 0, 0x85ebca77) ^ Math.imul(salt, 0xc2b2ae3d);
  h = Math.imul(h ^ (h >>> 16), 0x85ebca6b);
  h = Math.imul(h ^ (h >>> 13), 0xc2b2ae35);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
const tileHash = (ti) => Math.floor(stubDraw(ti, 7, 3) * 4294967296);
export const stubTile = (ti) => {
  const v = tileHash(ti) % 40;
  const rec = v < 28 ? lp.LAND_FOOT_RECORDS[v % 11] : v < 34 ? lp.WATER_RECORDS[v % 5] : 46;
  return ti % 3 === 0 ? rec | 0x40 : rec;
};
export const stubGround = (x, z) => 20 + 0.01 * x + 0.02 * z + ((x * z) % 17) * 0.1;
const A = [
  { kind: 'hist', rate: 0.9, where: 'any', looks: ['hist'] },
  { kind: 'spire', rate: 0.8, where: 'plains', looks: ['frost', 'lichen', 'mound'] },
  { kind: 'parasol', rate: 0.7, where: 'woods', patch: 0.6, looks: ['ascadian', 'xylaria', 'telvanni'] },
  { kind: 'grove', rate: 0.6, where: 'any', looks: ['cherry', 'maple', 'ginkgo'] },
  { kind: 'vines', rate: 0.9, where: 'plains', looks: ['vine'] },
  { kind: 'reeds', rate: 0.95, where: 'wet', looks: ['reed', 'cane'] },
];
const B = [
  { kind: 'parasol', rate: 0.9, where: 'any', looks: ['hist', 'deshaan', 'nope'] },
  { kind: 'spire', rate: 0.9, where: 'woods', patch: 0.3, looks: ['basalt', 'menhir'] },
  { kind: 'reeds', rate: 0.5, where: 'any', looks: ['reed'] },
];
export const stubOwners = (ti) => (ti % 128 < 64 ? A : Math.floor(ti / 128) < 32 ? B : null);

function sitesAt(ox, oz, named) {
  return lp.landSites({
    ox,
    oz,
    tiles: 128,
    tileM: 6.4,
    owners: stubOwners,
    wood: (x, y) => ((x * 7 + y * 13) % 100) / 100,
    tile: stubTile,
    clear: (ti) => ti % 97 === 0,
    steep: (ti) => (tileHash(ti) >>> 8) % 50,
    beach: (ti) => ti % 53 === 0,
    ground: stubGround,
    draw: stubDraw,
    named: named ? new Set(named) : null,
  });
}

export default async function () {
  const measures = [];
  for (let k = 0; k < 6; k++) {
    const kind = ['parasol', 'spire', 'hist', 'reeds', 'vines', 'grove'][k];
    for (let v = 0; v < { parasol: 4, spire: 5, hist: 3, reeds: 3, vines: 2, grove: 3 }[kind]; v++) {
      const m = lp.landMeasures(kind, v);
      measures.push(f64([m.top, m.reach, m.stalk, m.foot, m.sink, ...m.parts.flatMap((p) => [p.x, p.z, p.r, p.h])]));
    }
  }
  const cases = [
    [2048, 1024, null],
    [-4096, 7680, null],
    [131072, -256, null],
    [2048, 1024, ['spire', 'vines']],
  ].map(([ox, oz, named]) => {
    const s = sitesAt(ox, oz, named);
    const off = lp.landFeetOff(s, 6.4);
    const hits = [];
    for (let z = 0; z < 819.2; z += 3.7) for (let x = 0; x < 819.2; x += 3.7) hits.push(off && off(x, z) ? 1 : 0);
    const stood = lp.standLandProps(1, 2, s, (x) => x < 600);
    return {
      count: s.length / lp.LAND_PROP_FLOATS,
      sites: fnv(s),
      feet: off ? fnv(Uint8Array.from(hits)) : null,
      stood: stood ? fnv(stood.set.props) : null,
      bodies: stood ? f64(stood.bodies.flatMap((b) => [...b.c, b.r, b.h])) : null,
    };
  });
  return { looks: lp.LAND_LOOK_NAMES, measures, cases };
}
