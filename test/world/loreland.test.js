// The lore land: Tamriel's heights from Transbot9's All Tamriel Heightmap, bent onto ESO's coasts past the Bay and baked
// onto the map grid at the Bay's own scale (tools/loreTamriel/bakeLoreLand.mjs). Where ARENA2_PATH and LORE_MASTER (the
// reduced master's base path, with the bend's .aim and .bend beside it) name the data, the bake is re-run and held to
// the shipped cells.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { LORE_LAND } from '../../src/world/tamriel/loreLandData.js';
import { decodeLoreCells, gradientFilter, gradientUnfilter } from '../../src/world/tamriel/loreLand.js';
import {
  bakeCells,
  BAY_PLACEMENT,
  CEILING_BYTE,
  CELLS_PER_UNIT,
  fitHeightCurve,
  MASTER_PX_PER_UNIT,
  quantile,
  readBend,
  sampleBay,
} from '../../tools/loreTamriel/bakeLoreLand.mjs';
import { readMaster } from '../../tools/loreTamriel/reduceHeightmap.mjs';

test('lore land: the module is one grid over the whole frame, the Bay placed in it at the measured scale', () => {
  assert.equal(LORE_LAND.cellsPerUnit, CELLS_PER_UNIT);
  assert.equal(LORE_LAND.width, LORE_LAND.pictureWidth * CELLS_PER_UNIT);
  assert.equal(LORE_LAND.height, LORE_LAND.pictureHeight * CELLS_PER_UNIT);
  assert.deepEqual([LORE_LAND.pictureWidth, LORE_LAND.pictureHeight], [320, 256]);
  assert.ok(Math.abs(LORE_LAND.bayPixelsPerUnit - MASTER_PX_PER_UNIT / BAY_PLACEMENT.scale) < 1e-5);
  assert.ok(Math.abs(LORE_LAND.bayOrigin.x * MASTER_PX_PER_UNIT - BAY_PLACEMENT.originX) < 1e-4);
  assert.ok(Math.abs(LORE_LAND.bayOrigin.y * MASTER_PX_PER_UNIT - BAY_PLACEMENT.originY) < 1e-4);
});

test('lore land: the cells decode to heights under the ceiling, sea at the frame edge, a continent between', () => {
  const cells = decodeLoreCells(LORE_LAND);
  assert.equal(cells.length, LORE_LAND.width * LORE_LAND.height);
  let land = 0;
  let highest = 0;
  for (const value of cells)
    if (value) {
      land++;
      highest = Math.max(highest, value);
    }
  assert.ok(highest <= CEILING_BYTE && highest > 150, `the highest cell ${highest}`);
  assert.ok(land > 1_000_000 && land < 2_000_000, `${land} land cells`);
  const { width, height } = LORE_LAND;
  for (const index of [0, width - 1, (height - 1) * width, width * height - 1]) assert.equal(cells[index], 0, 'a corner at sea');
  // the continent's central highlands, north of Lake Rumare: a box of land standing well over the shore
  let lowest = 255;
  for (let row = 820; row <= 860; row++) for (let column = 1420; column <= 1460; column++) lowest = Math.min(lowest, cells[row * width + column]);
  assert.ok(lowest > 20, `the highlands' lowest cell ${lowest}`);
});

test('lore land: the gradient filter round-trips, the clamps included', () => {
  const width = 5;
  const cells = Uint8Array.from([0, 255, 0, 255, 0, 255, 255, 1, 0, 3, 7, 200, 9, 254, 2, 0, 0, 0, 128, 129]);
  const filtered = gradientFilter(cells, width);
  assert.notDeepEqual([...filtered], [...cells]);
  assert.deepEqual([...gradientUnfilter(Uint8Array.from(filtered), width)], [...cells]);
});

test('lore land: the height curve goes through both pinned quantiles of a power law', () => {
  const heights = Array.from({ length: 1000 }, (_, index) => 100 + index * 20);
  const bytes = heights.map((height) => 0.05 * height ** 0.8);
  const curve = fitHeightCurve(bytes, heights);
  assert.ok(Math.abs(curve.power - 0.8) < 1e-9 && Math.abs(curve.scale - 0.05) < 1e-9, JSON.stringify(curve));
  assert.equal(quantile([3, 1, 2], 0.5), 2);
});

const MASTER = process.env.LORE_MASTER;
const ARENA2 = process.env.ARENA2_PATH;
test(
  'lore land: the bake re-run from the master and the Bay reproduces the shipped cells',
  {
    skip:
      !MASTER || !ARENA2 || !['u16', 'aim', 'bend'].every((ending) => existsSync(`${MASTER}.${ending}`))
        ? 'needs LORE_MASTER, its bend beside it, and ARENA2_PATH'
        : false,
  },
  async () => {
    const master = readMaster(/** @type {string} */ (MASTER));
    const { bayBytes, loreHeights } = await sampleBay(/** @type {string} */ (ARENA2), master);
    const curve = fitHeightCurve(bayBytes, loreHeights);
    assert.ok(Math.abs(curve.scale - LORE_LAND.curve.scale) < 1e-6 && Math.abs(curve.power - LORE_LAND.curve.power) < 1e-5);
    const grid = bakeCells(master, curve, readBend(/** @type {string} */ (MASTER)));
    assert.deepEqual([grid.width, grid.height], [LORE_LAND.width, LORE_LAND.height]);
    assert.ok(Buffer.from(grid.cells).equals(Buffer.from(decodeLoreCells(LORE_LAND))), 'the cells, byte for byte');
  },
);
