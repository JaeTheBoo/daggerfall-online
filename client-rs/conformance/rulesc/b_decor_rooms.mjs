// A house's rooms (systems/decor/decorRooms.js) against the Rust port, over a made house both sides cast into.
import { createDecorRooms } from '../../../src/systems/decor/decorRooms.js';
import { rulescCases } from './cases.mjs';

const { add, write } = rulescCases();

// The house: horizontal slabs { y, x: [a, b], z: [a, b], n } (n the normal's sign) and walls on x or z with a gap.
export const HOUSES = [
  {
    flats: [
      { y: 0, x: [0, 10], z: [0, 8], n: 1 }, { y: 3, x: [0, 10], z: [0, 8], n: -1 },
      { y: 3.2, x: [0, 4], z: [0, 8], n: 1 }, { y: 6, x: [0, 4], z: [0, 8], n: -1 }, { y: 6.2, x: [0, 10], z: [0, 8], n: 1 },
      { y: 0.8, x: [7, 9], z: [6, 8], n: 1 }, { y: 1, x: [1, 2], z: [1, 2], n: -1 }, { y: 2.5, x: [1, 2], z: [1, 2], n: 1 },
    ],
    walls: [{ axis: 0, at: 5, from: 0, to: 8, gap: [3, 4], y: [0, 3] }, { axis: 2, at: 4.5, from: 5, to: 10, gap: null, y: [0, 3] }],
  },
  {
    flats: [{ y: 0, x: [0, 30], z: [0, 30], n: 1 }, { y: 2.5, x: [0, 30], z: [0, 30], n: -1 }, { y: 0.5, x: [10, 20], z: [10, 20], n: 1 }],
    walls: [],
  },
];
export function rayOf(house, nanAt = null) {
  return (o, d, max) => {
    if (nanAt && Math.abs(o[0] - nanAt) < 0.6) return { dist: NaN };
    let best = null;
    if (d[1] !== 0) {
      for (const f of house.flats) {
        const t = (f.y - o[1]) / d[1];
        if (!(t >= 0) || t > max) continue;
        if (o[0] < f.x[0] || o[0] > f.x[1] || o[2] < f.z[0] || o[2] > f.z[1]) continue;
        if (!best || t < best.dist) best = { dist: t, back: Math.sign(d[1]) === f.n };
      }
    } else {
      for (const w of house.walls) {
        const a = w.axis;
        const b = a === 0 ? 2 : 0;
        if (d[a] === 0) continue;
        const t = (w.at - o[a]) / d[a];
        if (!(t >= 0) || t > max) continue;
        const along = o[b] + d[b] * t;
        if (along < w.from || along > w.to || o[1] < w.y[0] || o[1] > w.y[1]) continue;
        if (w.gap && along >= w.gap[0] && along <= w.gap[1]) continue;
        if (!best || t < best.dist) best = { dist: t, back: false };
      }
    }
    return best;
  };
}
const room = (r) => (r ? [r.id, r.name, r.cells, r.floor, [...r.eye]] : null);
const CASES = [
  [0, { min: [0, 0, 0], max: [10, 6.2, 8] }, 1, [50, 100, 600, 100000], null],
  [0, { min: [0, 0, 0], max: [10, 6.2, 8] }, 0.5, [100000], null],
  [0, { min: [0, 0, 0], max: [10, 6.2, 8] }, 1, [100000], 7],
  [1, { min: [0, 0, 0], max: [30, 2.5, 30] }, 0, [3000, 100000], null],
  [1, { min: [0, 0, 0], max: [300, 2.5, 300] }, 1, [100000, 100000], null],
  [0, null, 1, [10], null],
  [0, { min: [0, 0, 0], max: [-1, 1, 1] }, 1, [10], null],
  [0, { min: [0, NaN, 0], max: [1, 1, 1] }, 1, [10], null],
];
for (const [h, box, cell, budgets, nanAt] of CASES) {
  const r = createDecorRooms({ raycastHit: rayOf(HOUSES[h], nanAt), box, cell });
  const trail = [];
  for (const b of budgets) trail.push(r.step(b), r.progress());
  const rooms = r.rooms()?.map(room) ?? null;
  const at = [];
  for (const p of [[1.5, 0.5, 1.5], [8, 1.7, 2], [8, 1.7, 6], [2, 4, 4], [2, 9, 4], [-3, 0, 0], [15, 0.6, 15], [50, 0, 50], 'x'])
    at.push(room(r.roomOf(p)));
  const links = r.links()?.map((l) => [l.a, l.b, l.dir]) ?? null;
  add('decorRooms', [h, box && [box.min, box.max], cell, budgets, nanAt], { trail, rooms, at, links, done: r.done() });
}
console.log('b_decor_rooms', write('b_decor_rooms.json'));
