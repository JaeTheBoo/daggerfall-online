// King's Gambit's board on the felt (src/world/gambitCloth.js): for tables at four yaws and hosts at an end and a side
// (each flipped and not), the board's numbers, cells' centres, the cells under points, the cells rays press, the lean
// and the cards' yaws, as FNV hashes of their float64s and the cells as lists.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const G = await import('../../../src/world/gambitCloth.js');

const YAWS = [0, 0.7, Math.PI / 2, -2.3];
const FEET = [
  [0, 0, 1.3],
  [0.9, 0, 0.1],
  [-0.2, 0, -1.4],
  [-1.1, 0, 0.3],
];
const tiles = Array.from({ length: 15 * 13 }, (_, i) => ((i * 7) % 5) % 4);
const pieces = [
  { id: 1, col: 7, row: 12 },
  { id: 2, col: 3, row: 9 },
  { id: 3, col: 7, row: 0 },
  { col: 11, row: 4 },
];
/** A float64's bits as 16 hex digits, so the reader takes it exactly. */
const bits = (x) => {
  const d = new DataView(new ArrayBuffer(8));
  d.setFloat64(0, x);
  return d.getBigUint64(0).toString(16).padStart(16, '0');
};
const CLEARS = [undefined, { x0: 0.25, x1: 1, y0: 0, y1: 0.8 }, { x0: 0.5, x1: 0.5, y0: 0, y1: 1 }];

export default function () {
  const cases = [];
  for (const yaw of YAWS)
    for (const feet of FEET)
      for (const flip of [false, true]) {
        const centre = [10.5, 0.82, -4.25];
        const hf = [centre[0] + feet[0], 0, centre[2] + feet[2]];
        // the feet turned with the table, so an end stays an end
        const s = Math.sin(yaw),
          c = Math.cos(yaw);
        hf[0] = centre[0] + feet[0] * c + feet[2] * s;
        hf[2] = centre[2] - feet[0] * s + feet[2] * c;
        const P = G.gambitPlaces({ centre, axisYaw: yaw }, hf, { flip });
        const nums = [P.cell, P.top, ...P.right, ...P.toHost, P.width, P.depth, ...P.corners.flat()];
        for (let r = 0; r < 13; r += 3) for (let k = 0; k < 15; k += 2) nums.push(...P.at(k, r));
        const under = [];
        for (let i = 0; i < 40; i++) {
          const p = [centre[0] + ((i * 37) % 23) * 0.05 - 0.55, P.top, centre[2] + ((i * 53) % 19) * 0.05 - 0.45];
          under.push(P.cellAt(p));
        }
        const presses = [];
        for (let k = 0; k < 60; k++) {
          const eye = [hf[0], 1.25 + (k % 3) * 0.1, hf[2]];
          const t = P.at(k % 15, (k * 5) % 13);
          const to = [t[0] + ((k * 7) % 11 - 5) * 0.004, t[1] + ((k * 3) % 5) * 0.012, t[2] + ((k * 5) % 9 - 4) * 0.004];
          const dir = [to[0] - eye[0], to[1] - eye[1], to[2] - eye[2]];
          presses.push(G.gambitPressCell(P, { tiles, pieces }, eye, dir, k % 4 === 0 ? 2 : null));
        }
        const leans = [];
        for (const clear of CLEARS) {
          const L = G.gambitLean(P, { aspect: 16 / 9, fovY: 1.1, clear });
          leans.push(...L.eye, ...L.fwd, L.box.x0, L.box.x1, L.box.y0, L.box.y1);
        }
        cases.push({
          yaw,
          feet: hf.map(bits),
          flip,
          end: P.end,
          nums: fnv(Float64Array.from(nums)),
          under,
          presses,
          lean: fnv(Float64Array.from(leans)),
          yaws: fnv(Float64Array.from([G.gambitCardYaw(P, 0), G.gambitCardYaw(P, 1)])),
        });
      }
  return { cases };
}
