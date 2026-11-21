// The way out on the compass (crates/dfo-sysb/src/sw/way_out.rs): wayOut.js's cells, field, aim and the reader's
// state machine, on seeded trails (a dungeon's own metres, far corners included).
import * as w from '../../../src/systems/wayOut.js';
import { mulberry32 } from '../../../src/combat/blood/bloodArt.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();

/** A seeded walk on the trail grid: `len` keys from (x0, z0), a storey's step now and then. */
function walk(seed, len, x0, z0) {
  const r = mulberry32(seed);
  const keys = [];
  const seen = new Set();
  let x = x0, y = 0, z = z0;
  for (let k = 0; k < len; k++) {
    const d = Math.floor(r() * 8);
    x += [1, -1, 0, 0, 1, -1, 1, 0][d];
    z += [0, 0, 1, -1, 1, 1, -1, 0][d];
    if (r() < 0.08) y += r() < 0.5 ? 0.5 : -1.5;
    const key = `${x},${y},${z}`;
    if (!seen.has(key)) seen.add(key), keys.push(key);
  }
  return keys;
}

const sorted = (cells) => [...cells.col].sort((a, b) => a[0] - b[0]);
const cellsOut = (cells) => [cells.pts, sorted(cells), cells.read];

for (const [x, z] of [[0, 0], [-1, -1], [5, -7], [-32768, 0], [40000, -40000], [1.5, 2.25], [-0, 0]])
  c.add('cellColumn', [x, z], w.cellColumn(x, z));
for (const [i, j] of [[0, 1], [5, 2], [7, 7], [16777215, 3], [0, 0]]) c.add('stepKey', [i, j], w.stepKey(i, j));
for (const hit of [NaN, Infinity, 0, 0.25, 0.3, 0.74, 0.75, 1, -1])
  for (const len of [1, 0.4, 2]) c.add('stepHitCuts', [hit, len], w.stepHitCuts(hit, len));

const odd = ['1,2,3', 'a,b,c', '1,2', '', ' 4 , 0 , 5 ', '1e1,0,-0', '0x10,0,1', '1,2,3', '2.5,0,-3', '-1,-1,-1', 'Infinity,0,0', '1,2,3,4'];
c.add('trailCells', [odd], cellsOut(w.trailCells(odd)));
c.add('trailCells', [[]], cellsOut(w.trailCells(null)));

const walks = [
  [1, 120, 0, 0], [7, 200, -3, 5], [99, 60, 30000, -30000], [4242, 300, -40000, 12], [5, 8, 0, 0],
];
const clearOf = (i, j) => (i * 7 + j * 13) % 5 !== 0;
const seesOf = (mode) => (p) =>
  mode === 0 ? true : mode === 1 ? false : (((Math.floor(p[0]) * 3 + Math.floor(p[2])) % 3) + 3) % 3 !== 0;
for (const [seed, len, x0, z0] of walks) {
  const keys = walk(seed, len, x0, z0);
  const half = keys.slice(0, keys.length >> 1);
  const cells = w.trailCells(half);
  const before = structuredClone(cellsOut(cells));
  w.trailCells(keys, cells);
  c.add('trailCellsGrow', [half, keys], [before, cellsOut(cells)]);
  for (const k of [0, 3, 17]) {
    const q = cells.pts[k % cells.pts.length];
    for (const off of [[0, 0, 0], [0.4, 0.2, -0.3], [2, 0, 1], [3, 0, 3], [NaN, 0, 0]])
      for (const snap of [w.WAY_SNAP_M, 0.5, 4])
        c.add('nearestCell', [keys, [q[0] + off[0], q[1] + off[1], q[2] + off[2]], snap], w.nearestCell(cells, [q[0] + off[0], q[1] + off[1], q[2] + off[2]], snap));
  }
  const n = cells.pts.length;
  const portals = [[n - 1, 0], [Math.floor(n / 2), 1], [2, 2], [-1, 3]];
  for (const exit of [0, n - 1, -1, n])
    for (const useClear of [false, true])
      for (const ps of [[], portals]) {
        let calls = 0;
        const field = w.wayField(cells, exit, ps, useClear ? (i, j) => (calls++, clearOf(i, j)) : undefined);
        const aims = [];
        for (const mode of [0, 1, 2])
          for (const from of [0, 1, Math.floor(n / 3), n - 1, -1, n])
            aims.push(w.wayPoint(cells, field, from, seesOf(mode)));
        c.add('wayField', [keys, exit, ps, useClear], [[...field.next], [...field.jump], calls, aims]);
      }
  // attach: the field over half the trail, then the rest on to it
  {
    const part = w.trailCells(half);
    const field = w.wayField(part, 0, [], clearOf);
    const from = part.pts.length;
    w.trailCells(keys, part);
    w.attachCells(part, field, from, clearOf);
    c.add('attachCells', [half, keys], [[...field.next], [...field.jump]]);
  }
}

// the reader: scripted aims with a fake clock (each read 0.4 ms on)
for (const [seed, len, x0, z0] of walks.slice(0, 4)) {
  const keys = walk(seed, len, x0, z0);
  let t = 0;
  const clock = () => (t += 0.4);
  const way = w.createWayOut({ clock, stepAsks: 40 });
  const cells = w.trailCells(keys);
  const pt = (i) => cells.pts[Math.min(i, cells.pts.length - 1)];
  const steps = [];
  for (let s = 0; s < 24; s++) {
    const grown = Math.min(keys.length, 10 + s * Math.ceil(keys.length / 12));
    const trail = new Set(keys.slice(0, s === 15 ? 4 : grown));
    const portals = s > 8 ? [{ entrance: { pos: pt(grown - 1) }, exit: { pos: pt(1) } }, null] : [];
    const exitAt = s === 20 ? null : s > 18 ? pt(2) : pt(0);
    const feetI = [grown - 1, grown >> 1, 0, Math.max(0, grown - 4), (grown * 2) / 3 | 0][s % 5];
    const feet = s === 21 ? [9e9, 0, 9e9] : pt(feetI);
    const now = s * 0.7;
    const mode = s % 3;
    const stepClear = s % 4 === 3 ? null : (p, q) => (((Math.floor(p[0] + q[2]) % 4) + 4) % 4) !== 0;
    const a = way.aim(trail, portals, exitAt, feet, seesOf(mode), now, stepClear);
    steps.push([s === 15 ? 4 : grown, portals.length > 0, exitAt, feet, now, mode, stepClear !== null, a, way.builds()]);
  }
  c.add('wayOut', [keys], steps);
}
console.log(`sysb sw_way: ${c.write('sw_way.json')} cases`);
