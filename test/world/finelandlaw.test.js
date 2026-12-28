// The land's law on a fine grid (src/world/tamriel/fineLandLaw.js): exact distances, fields made a tile at a time,
// each cell centre on its own side, and coasts and borders that run straight across a diagonal of cells. Read through
// tamrielLand.js as every reader reads it, and walked into lines by tamrielLines.js.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { FINE_TILE, fineLandLaw, squaredDistances } from '../../src/world/tamriel/fineLandLaw.js';
import { coastDepthAt, isProvinceAt, landLabelAt, landLaw, landSideAt, provinceKeyAt, provinceLeadAt, setTamrielTrace, tamrielTrace, PROVINCE_OF_ID } from '../../src/world/tamriel/tamrielLand.js';
import { setTamrielFit } from '../../src/world/tamriel/tamrielFrame.js';
import { lawLines } from '../../src/world/tamriel/tamrielLines.js';

const SCALE = 8;

/**
 * A fine trace of `w` x `h` map squares whose labels follow a rule over cell (column, row).
 * @param {number} w @param {number} h @param {(column: number, row: number) => number} labelOf
 */
function fineTrace(w, h, labelOf) {
  const labels = new Uint8Array(w * SCALE * h * SCALE);
  for (let row = 0; row < h * SCALE; row++) for (let column = 0; column < w * SCALE; column++) labels[row * w * SCALE + column] = labelOf(column, row);
  const land = new Uint8Array(w * h);
  const province = new Uint8Array(w * h);
  return { w, h, land, province, cellsPerUnit: SCALE, labels };
}

afterEach(() => {
  setTamrielTrace(null);
  setTamrielFit(null);
});

test('fine land law: the distance transform is exact', () => {
  const width = 23;
  const height = 17;
  const targets = new Uint8Array(width * height);
  for (const index of [5, 77, 200, 391]) targets[index] = 1;
  const squared = squaredDistances(targets, width, height);
  for (let index = 0; index < targets.length; index++) {
    let best = Infinity;
    for (let other = 0; other < targets.length; other++) {
      if (!targets[other]) continue;
      const dx = (index % width) - (other % width);
      const dy = Math.floor(index / width) - Math.floor(other / width);
      best = Math.min(best, dx * dx + dy * dy);
    }
    assert.equal(squared[index], best, `cell ${index}`);
  }
});

test('fine land law: each cell centre keeps its own label, and a diagonal coast runs straight', () => {
  // land where column + row < 40: the coast passes between centres whose sums are 39 and 40
  const trace = fineTrace(10, 8, (column, row) => (column + row < 40 ? 3 : 0));
  const law = landLaw(trace);
  assert.equal(law.fine, true);
  for (let row = 0; row < 64; row++)
    for (let column = 0; column < 80; column++)
      assert.equal(landLabelAt(law, (column + 0.5) / SCALE, (row + 0.5) / SCALE), trace.labels[row * 80 + column], `cell ${column},${row}`);
  for (let row = 10; row < 30; row++) {
    // along a row of points, in cells from the grid's corner, the coast is midway between the centres: x + y = 40.5
    // the walk starts two cells in: off the grid is sea, so the grid's own edge is a coast
    const y = row + 0.3;
    let x = 2;
    while (landSideAt(law, (x + 0.01) / SCALE, y / SCALE)) x += 0.01;
    assert.ok(Math.abs(x + y - 40.5) < 0.06, `row ${row}: the coast at ${x.toFixed(2)}, the line at ${(40.5 - y).toFixed(2)}`);
  }
});

test('fine land law: a border between two provinces stands midway between their cells', () => {
  const trace = fineTrace(6, 4, (column) => (column < 20 ? 1 : 2));
  const law = landLaw(trace);
  for (const y of [0.3, 1.7, 3.2]) {
    assert.equal(landLabelAt(law, 2.49, y), 1);
    assert.equal(landLabelAt(law, 2.51, y), 2);
    assert.equal(provinceLeadAt(law, 2.49, y, 1, 2), true);
    assert.equal(provinceLeadAt(law, 2.51, y, 1, 2), false);
  }
});

test("fine land law: the coast's depth in map squares, held to one either way", () => {
  // land in the top 40 rows of cells: the waterline five map squares down (and off the grid is sea, so its top too)
  setTamrielTrace(fineTrace(4, 8, (column, row) => (row < 40 ? 5 : 0)));
  assert.ok(Math.abs(/** @type {number} */ (coastDepthAt(2, 5 - 2 / SCALE)) - 2 / SCALE) < 1e-6, 'two cells inland');
  assert.ok(Math.abs(/** @type {number} */ (coastDepthAt(2, 5 + 3 / SCALE)) + 3 / SCALE) < 1e-6, 'three cells out to sea');
  assert.equal(coastDepthAt(2, 2.5), 1, 'deep inland');
  assert.equal(coastDepthAt(2, 7), -1, 'far out at sea');
  assert.equal(coastDepthAt(-1, 2), -1, 'off the grid');
});

test('fine land law: fields are made only where a read needs them, the same in any order', () => {
  const rule = (column, row) => (Math.hypot(column - 100, row - 70) < 40 ? 4 : column > 150 ? 7 : 0);
  const law = fineLandLaw(fineTrace(24, 16, rule));
  assert.equal(law.tilesMade(), 0, 'the build makes no tile');
  law.labelAt(2, 2);
  assert.equal(law.tilesMade(), 0, 'a square of one label reads none');
  const points = [];
  for (let y = 0.05; y < 16; y += 0.21) for (let x = 0.05; x < 24; x += 0.23) points.push([x, y]);
  const forward = points.map(([x, y]) => law.coastDepthAt(x, y));
  assert.ok(law.tilesMade() > 0 && law.tilesMade() <= Math.ceil((24 * SCALE) / FINE_TILE) * Math.ceil((16 * SCALE) / FINE_TILE));
  const reversed = fineLandLaw(fineTrace(24, 16, rule));
  const backward = [...points].reverse().map(([x, y]) => reversed.coastDepthAt(x, y)).reverse();
  assert.deepEqual(backward, forward);
});

test('fine land law: asking for one province answers as the whole law does, on fine labels, on a picture and on the authored shape, and makes that province\'s fields alone', () => {
  // Skyrim west of a border with Cyrodiil, Elsweyr past a strait
  const rule = (column, row) => (row < 12 || column > 170 ? 0 : column < 60 ? 3 : column < 110 ? 9 : column < 122 ? 0 : 7);
  const fine = fineTrace(24, 16, rule);
  const picture = { w: 24, h: 16, land: new Uint8Array(24 * 16), province: new Uint8Array(24 * 16) };
  for (let i = 0; i < picture.land.length; i++) {
    picture.province[i] = rule((i % 24) * SCALE + 4, Math.floor(i / 24) * SCALE + 4);
    picture.land[i] = picture.province[i] ? 1 : 0;
  }
  const ids = Object.keys(PROVINCE_OF_ID).map(Number);
  const points = [];
  for (let y = -0.4; y < 16.5; y += 0.17) for (let x = -0.4; x < 24.5; x += 0.19) points.push([x, y]);
  for (const trace of [fine, picture, null]) {
    setTamrielTrace(trace);
    const held = new Set();
    for (const [x, y] of points) {
      const key = provinceKeyAt(x, y);
      held.add(key);
      for (const id of ids) if (isProvinceAt(x, y, id) !== (key === PROVINCE_OF_ID[id])) assert.fail(`province ${id} at ${x},${y}`);
    }
    if (trace) assert.deepEqual(held, new Set([null, ...[3, 9, 7].map((id) => PROVINCE_OF_ID[id])]));
  }
  const tilesFor = (ask) => {
    setTamrielTrace(fineTrace(24, 16, rule));
    for (const [x, y] of points) ask(x, y);
    return landLaw(tamrielTrace()).tilesMade();
  };
  const whole = tilesFor(provinceKeyAt), one = tilesFor((x, y) => isProvinceAt(x, y, 7));
  assert.ok(one > 0 && one < whole, `${one} tiles for one province, ${whole} for all`);
});

test("fine land law: the map's lines follow the fine coast", () => {
  // an island, a disc of 30 cells' radius: its coast drawn at 4 map pixels a map square, so half a pixel a cell
  const trace = fineTrace(16, 12, (column, row) => (Math.hypot(column + 0.5 - 64, row + 0.5 - 48) < 30 ? 6 : 0));
  setTamrielTrace(trace);
  setTamrielFit({ ox: 0, oy: 0, ppu: 4 });
  const lines = lawLines(trace);
  const { segs } = lines.all();
  assert.ok(segs.length > 40, `${segs.length} pieces`);
  for (const seg of segs) {
    assert.equal(seg.kind, 'coast');
    for (const id of [seg.a, seg.b]) {
      const point = lines.points.get(id);
      if (!point) continue;
      // map pixels to cells: 2 cells a pixel; the coast's radius stands within a cell of the disc's
      const radius = Math.hypot(point.x * 2 - 64, point.y * 2 - 48);
      assert.ok(Math.abs(radius - 30) < 1, `a point at radius ${radius.toFixed(2)}`);
    }
  }
});
