// travel/landPieces.js (and world/tamrielLandPieces.js labelLand, landLabelOf, landRingDry) against
// crates/dfo-rulesc/src/systems/travel/land_pieces.rs: fixtures/rulesc/a_land_pieces.json. The trace and the regions'
// dry land are pure functions both sides compute (no ARENA2, no picture).
import * as L from '../../../src/systems/travel/landPieces.js';
import { labelLand, landLabelOf, landRingDry } from '../../../src/world/tamrielLandPieces.js';
import { setTamrielTrace } from '../../../src/world/tamriel/tamrielLand.js';
import { setTamrielFit } from '../../../src/world/tamriel/tamrielFrame.js';
import { rulescCases, mulberry32 } from './cases.mjs';

const { add, write } = rulescCases();
// The trace: land where a few blobs stand, centres row-major.
const traceLand = (seed, w, h) => {
  const r = mulberry32(seed);
  const blobs = Array.from({ length: 14 }, () => [r() * w, r() * h, 1 + r() * 3]);
  return Array.from({ length: w * h }, (_, i) => (blobs.some(([x, y, s]) => Math.hypot((i % w) - x, Math.floor(i / w) - y) < s) ? 1 : 0));
};
const fits = [{ ox: 200, oy: 300, ppu: 50 }, { ox: 862, oy: 975, ppu: 18.75 }, { ox: 10, oy: 10, ppu: 40 }];
for (const [ti, [w, h]] of [[60, 40], [90, 70]].entries()) {
  const land = traceLand(11 + ti, w, h);
  setTamrielTrace({ w, h, land: Uint8Array.from(land), province: new Uint8Array(w * h) });
  for (const fit of fits) {
    setTamrielFit(fit);
    const r = mulberry32(5 + ti);
    const qs = [];
    const lands = land.flatMap((v, i) => (v ? [i] : []));
    const pt = () => {
      if (r() < 0.5) return [Math.floor(r() * 4000) - 1000, Math.floor(r() * 3000) - 800];
      const i = lands[Math.floor(r() * lands.length)];
      return [Math.floor(((i % w) + r()) * fit.ppu - fit.ox), Math.floor((Math.floor(i / w) + r()) * fit.ppu - fit.oy)];
    };
    for (let i = 0; i < 60; i++) {
      const a = pt(), b = i % 5 === 0 ? [1400, 700] : pt();
      qs.push([a, b, L.apartPastBay({ x: a[0], y: a[1] }, { x: b[0], y: b[1] }, 1000, 500)]);
    }
    qs.push([[5, 5], [999, 499], L.apartPastBay({ x: 5, y: 5 }, { x: 999, y: 499 }, 1000, 500)]);
    add('apartPastBay', [w, h, land, fit], qs);
  }
}
// The regions' dry land: a pattern of the world pixel.
const dryOf = (seed) => (x, y) => (x + seed) % 6 !== 0 && (y + seed) % 5 !== 0 && (x * 3 + y * 7 + seed) % 13 !== 0;
for (const seed of [1, 4]) {
  const dry = dryOf(seed);
  const land = labelLand((u, v) => dry(u + 1003, v + 7), 10, 8);
  add('labelLand', [seed, 1003, 7, 10, 8], { ...land, rowStart: [...land.rowStart], runLen: [...land.runLen], runLabel: [...land.runLabel], ring: [...land.ring] });
  const looks = [];
  for (let v = -1; v <= 8; v++) for (let u = -1; u <= 10; u++) looks.push(landLabelOf(land, u, v));
  looks.push(landLabelOf(land, 2.5, 3), landLabelOf(land, 2, 3.5));
  add('landLabelOf', [seed, 1003, 7, 10, 8], looks);
  const ring = [];
  for (const s of ['N', 'S', 'W', 'E']) for (let t = 0; t < 10; t++) ring.push(landRingDry(land, s, t));
  add('landRingDry', [seed, 1003, 7, 10, 8], ring);
}
// Builds: the lattice, the regions wanted, the order they land in (null: landed with no land), and the queries asked
// after each landing.
const builds = [
  { seed: 1, lattice: { x0: 1000, y0: 600, cols: 3, rows: 2 }, want: [[0, 0], [1, 0], [2, 0], [0, 1], [1, 1], [2, 1]], order: [[1, 0], [0, 0], [2, 1], [0, 1], [1, 1], [2, 0]] },
  { seed: 4, lattice: { x0: 1400, y0: 700, cols: 3, rows: 3 }, want: [[0, 0], [1, 1], [2, 2], [1, 0]], order: [[0, 0], [1, 1], [9, 9], [1, 0], [1, 1], [2, 2]] },
  { seed: 2, lattice: { x0: 0, y0: 0, cols: 2, rows: 1 }, want: [[0, 0], [1, 0]], order: [[0, 0], null, [1, 0]] },
];
const CW = 10, CH = 8;
for (const bd of builds) {
  const dry = dryOf(bd.seed);
  const regions = bd.want.map(([i, j]) => ({ i, j, core: { x0: bd.lattice.x0 + i * CW, y0: bd.lattice.y0 + j * CH, x1: bd.lattice.x0 + (i + 1) * CW, y1: bd.lattice.y0 + (j + 1) * CH } }));
  L.resetExactPieces(bd.lattice, regions);
  const r = mulberry32(bd.seed + 40);
  const pt = () => [bd.lattice.x0 - 2 + Math.floor(r() * (bd.lattice.cols * CW + 4)), bd.lattice.y0 - 2 + Math.floor(r() * (bd.lattice.rows * CH + 4))];
  const steps = [];
  for (const o of bd.order) {
    if (o) {
      const [i, j] = o, x0 = bd.lattice.x0 + i * CW, y0 = bd.lattice.y0 + j * CH;
      L.addExactPieces({ i, j }, labelLand((u, v) => dry(u + x0, v + y0), CW, CH));
    } else L.addExactPieces({ i: 0, j: 0 }, null);
    const qs = [];
    for (let k = 0; k < 80; k++) {
      const a = pt(), b = pt();
      qs.push([a, b, L.apartExact({ x: a[0], y: a[1] }, { x: b[0], y: b[1] })]);
    }
    steps.push([o, qs]);
  }
  add('exact', [bd.seed, bd.lattice, bd.want, CW, CH], steps);
}
L.clearExactPieces();
add('exactCleared', [], L.apartExact({ x: 1, y: 1 }, { x: 2, y: 2 }));
add('consts', [], [L.BAY_PAD, L.PIECE_REACH]);
console.log(`a_land_pieces: ${write('a_land_pieces.json')} cases`);
