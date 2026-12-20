// The Niben carved into the lore land as sea (world/tamriel/loreNiben.js): without the carve the river breaks into
// pools below the Niben Bay, so Lake Rumare is cut off from the Topal Bay; with it a ship's water runs from the open
// sea up to the lake round the Imperial City's isle. Both traces the game makes carry it, and the squares the river
// runs through are sea on the trace's square grid, where the sea lanes find their way.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { LORE_LAND } from '../../src/world/tamriel/loreLandData.js';
import { decodeLoreCells } from '../../src/world/tamriel/loreLand.js';
import { LORE_NIBEN, LORE_WATERFRONT_ARM, LORE_NIBEN_HALF, carveLoreNiben, loreNibenSquares, toSegment } from '../../src/world/tamriel/loreNiben.js';
import { loreTraceAlone } from '../../src/world/tamriel/loreTrace.js';

const { width: W, height: H, cellsPerUnit: C } = LORE_LAND;
const cellOf = (u, v) => Math.floor(v * C) * W + Math.floor(u * C);
const TOPAL_BAY = [180.5, 185], LAKE_EAST = [169.68, 130.78], LAKE_WEST = [164.12, 126.85], NIBEN_BAY = [171.73, 142.47];
/** Each leg of a run, [a, b] in map squares. */
const legsOf = (run) => run.slice(1).map((b, k) => [run[k], b]);
/** Each leg of the river's course, and each leg carved: the river's and the Waterfront's arm. */
const LEGS = LORE_NIBEN.flatMap(legsOf), CARVED = [...LEGS, ...legsOf(LORE_WATERFRONT_ARM)];

/** The sea cells (height 0) 4-connected to `from`. @param {Uint8Array} cells @param {number[]} from */
function seaFrom(cells, from) {
  const seen = new Uint8Array(W * H), start = cellOf(...from), stack = [start];
  assert.equal(cells[start], 0, 'the flood starts at sea');
  seen[start] = 1;
  while (stack.length) {
    const i = stack.pop(), x = i % W, y = (i - x) / W;
    for (const j of [x > 0 ? i - 1 : -1, x < W - 1 ? i + 1 : -1, y > 0 ? i - W : -1, y < H - 1 ? i + W : -1])
      if (j >= 0 && !seen[j] && cells[j] === 0) { seen[j] = 1; stack.push(j); }
  }
  return seen;
}

test('lore Niben: the heightmap alone leaves Lake Rumare cut off from the Topal Bay, and the carve joins them', () => {
  const before = decodeLoreCells(LORE_LAND);
  const cut = seaFrom(before, TOPAL_BAY);
  for (const at of [LAKE_EAST, LAKE_WEST, NIBEN_BAY]) {
    assert.equal(before[cellOf(...at)], 0, `${at} is water on the heightmap`);
    assert.equal(cut[cellOf(...at)], 0, `${at} is cut off without the carve`);
  }
  const after = carveLoreNiben(decodeLoreCells(LORE_LAND), LORE_LAND);
  const joined = seaFrom(after, TOPAL_BAY);
  for (const at of [LAKE_EAST, LAKE_WEST, NIBEN_BAY]) assert.equal(joined[cellOf(...at)], 1, `${at} reached from the Topal Bay`);
});

test('lore Niben: the carve is a channel about four cells wide along its course, and nothing else moves', () => {
  const before = decodeLoreCells(LORE_LAND), after = carveLoreNiben(decodeLoreCells(LORE_LAND), LORE_LAND);
  let changed = 0;
  for (let i = 0; i < before.length; i++) {
    if (before[i] === after[i]) continue;
    changed++;
    const x = (i % W) + 0.5, y = Math.floor(i / W) + 0.5;
    let near = Infinity;
    for (const [a, b] of CARVED) {
      const [ax, ay] = a.map((v) => v * C), [bx, by] = b.map((v) => v * C);
      const t = Math.max(0, Math.min(1, ((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / ((bx - ax) ** 2 + (by - ay) ** 2)));
      near = Math.min(near, Math.hypot(x - ax - t * (bx - ax), y - ay - t * (by - ay)));
    }
    assert.ok(near <= LORE_NIBEN_HALF, `cell ${x},${y} carved ${near} cells off the course`);
    assert.equal(after[i], 0);
  }
  assert.ok(changed > 500 && changed < 1500, `${changed} cells carved`);
  // every cell along the course's middle is sea, and a cell and a half either side of a straight reach (a cell on the
  // slant, whose cells' centres lie farther off the line): a channel four cells wide, as wide as a voyage's coarse
  // cell, so the channel has no gap a ship cannot pass and a voyage's grid follows it
  for (const [a, b] of CARVED) {
    const length = Math.hypot(b[0] - a[0], b[1] - a[1]), across = [(a[1] - b[1]) / length, (b[0] - a[0]) / length];
    const reach = a[0] === b[0] || a[1] === b[1] ? 1.5 : 1;
    for (let t = 0; t <= 1; t += 0.05)
      for (const side of [-reach, 0, reach]) {
        const u = a[0] + t * (b[0] - a[0]) + (side / C) * across[0], v = a[1] + t * (b[1] - a[1]) + (side / C) * across[1];
        assert.equal(after[cellOf(u, v)], 0, `${u.toFixed(2)},${v.toFixed(2)}`);
      }
  }
});

test('lore Niben: the trace without the Bay carries the carve, and the trace over the Bay carves before its seam', () => {
  const alone = loreTraceAlone(LORE_LAND);
  for (const [u, v] of [...LORE_NIBEN.flat(), ...LORE_WATERFRONT_ARM]) assert.equal(alone.labels[cellOf(u, v)], 0, `${u},${v} is sea in the trace`);
  const source = readFileSync(new URL('../../src/world/tamriel/loreTrace.js', import.meta.url), 'utf8');
  assert.match(source, /export const loreCells = \(lore\) =>\s+raiseLoreIsles\(raiseLoreCauseway\(carveLoreNiben\(decodeLoreCells\(lore\), lore\), lore\), lore\);/);
  assert.match(source, /seamLoreToBay\(loreCells\(lore\), lore, bay\)/);
});

test('lore Niben: every square the course runs through is sea on the square grid, its centre on the river', () => {
  const alone = loreTraceAlone(LORE_LAND), squares = loreNibenSquares();
  // each leg steps a square at a time, straight or on the slant, so the squares join end to end
  for (const [a, b] of LEGS) {
    const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
    assert.ok(Number.isInteger(a[0] - 0.5) && Number.isInteger(a[1] - 0.5), `${a} a square's centre`);
    assert.ok(dx === 0 || dy === 0 || Math.abs(dx) === Math.abs(dy), `${a} to ${b} straight or on the slant`);
  }
  // the river's squares, and one more: the arm's square under the city, the arm ending on a square of the river's
  const river = LEGS.reduce((n, [a, b]) => n + Math.max(Math.abs(b[0] - a[0]), Math.abs(b[1] - a[1])), 0) + LORE_NIBEN.length;
  assert.equal(squares.length, river + 1);
  assert.ok(squares.some(([x, y]) => x === 168 && y === 132), 'the square under the Imperial City');
  const end = LORE_WATERFRONT_ARM.at(-1);
  assert.ok(LEGS.some(([a, b]) => toSegment(end[0], end[1], a[0], a[1], b[0], b[1]) < 1e-9), `the arm ends on the river at ${end}`);
  for (const [x, y] of squares) {
    assert.equal(alone.land[y * alone.w + x], 0, `square ${x},${y} is sea`);
    assert.equal(alone.province[y * alone.w + x], 0, `square ${x},${y} is no province's`);
    assert.equal(alone.labels[cellOf(x + 0.5, y + 0.5)], 0, `square ${x},${y}'s centre is on the river`);
  }
  const source = readFileSync(new URL('../../src/world/tamriel/loreTrace.js', import.meta.url), 'utf8');
  assert.match(source, /for \(const \[x, y\] of loreNibenSquares\(\)\) \{\s+land\[y \* w \+ x\] = 0;/);
});

test('lore Niben: on the square grid a lane finds its way from the Topal Bay up to the lake east of the city', () => {
  const t = loreTraceAlone(LORE_LAND);
  // a square is sea where it is no land and its centre is on the water, as the sea lanes read it
  const sea = (x, y) => x >= 0 && y >= 0 && x < t.w && y < t.h && !t.land[y * t.w + x] && !t.labels[cellOf(x + 0.5, y + 0.5)];
  // a slant step past land holds where the water runs between the centres with half a cell to spare on either side:
  // the lanes' water is a pixel whose four corners are all wet, so a line along a thread of water does not hold
  const slant = (x, y, nx, ny) => {
    const side = 0.5 / C / Math.SQRT2;
    for (const off of [-side, 0, side])
      for (let k = 0; k <= 16; k++) {
        const u = x + 0.5 + ((nx - x) * k) / 16 - (ny - y) * off, v = y + 0.5 + ((ny - y) * k) / 16 + (nx - x) * off;
        if (t.labels[cellOf(u, v)]) return false;
      }
    return true;
  };
  const reach = (from) => {
    const seen = new Set([from.join()]), stack = [from];
    while (stack.length) {
      const [x, y] = stack.pop();
      for (let dy = -1; dy <= 1; dy++)
        for (let dx = -1; dx <= 1; dx++) {
          const nx = x + dx, ny = y + dy;
          if ((!dx && !dy) || seen.has(`${nx},${ny}`) || !sea(nx, ny)) continue;
          if (dx && dy && (!sea(x + dx, y) || !sea(x, y + dy)) && !slant(x, y, nx, ny)) continue;
          seen.add(`${nx},${ny}`);
          stack.push([nx, ny]);
        }
    }
    return seen;
  };
  const lake = LAKE_EAST.map(Math.floor);
  assert.ok(sea(...lake), 'the lake east of the city is sea on the grid');
  assert.ok(reach(TOPAL_BAY.map(Math.floor)).has(lake.join()), 'reached from the Topal Bay');
});
