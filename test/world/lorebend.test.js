// The bend's tools (tools/loreTamriel): ESO's coast read from its map's colours, the field that carries the heightmap's
// land onto a coast with the Bay held still and landmarks pinned, and the new ground the bend adds. Small made-up maps
// and grids stand in for the real ones, which stay out of the repository.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { bilinear, doubled, gaussianBlur, signedDistance, squaredDistance } from '../../tools/loreTamriel/fieldMath.mjs';
import { cutStraits, esoLandMask, maskPieces } from '../../tools/loreTamriel/esoCoast.mjs';
import {
  bendField,
  bentPoint,
  displacementAt,
  freedomAt,
  nearBayFreedom,
  RAMP_SQUARES,
  readField,
  writeField,
} from '../../tools/loreTamriel/bendField.mjs';
import { growNewGround } from '../../tools/loreTamriel/newGround.mjs';

test('lore bend: the distance transform is exact, the blur keeps its sum, the signed distance changes sign at the edge', () => {
  const width = 13;
  const height = 9;
  const mask = Array.from({ length: width * height }, (_, at) => (at % 7 === 3 || at === 50 ? 1 : 0));
  const distances = squaredDistance(mask, width, height);
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      let best = Infinity;
      for (let at = 0; at < mask.length; at++)
        if (mask[at]) best = Math.min(best, ((at % width) - x) ** 2 + (Math.floor(at / width) - y) ** 2);
      assert.equal(distances[y * width + x], best, `cell ${x}, ${y}`);
    }
  const spike = Array.from({ length: 21 }, (_, at) => (at === 10 ? 12 : 0));
  const blurred = gaussianBlur(spike, 21, 1, 1.5);
  assert.ok(Math.abs(blurred.reduce((sum, value) => sum + value, 0) - 12) < 1e-4);
  const half = Uint8Array.from({ length: 10 }, (_, at) => (at < 5 ? 1 : 0));
  assert.deepEqual([...signedDistance(half, 10, 1, 3)], [3, 3, 2.5, 1.5, 0.5, -0.5, -1.5, -2.5, -3, -3]);
  assert.equal(bilinear([1, 2, 3, 4], 2, 2, 0.5, 0.5), 2.5);
  assert.equal(doubled([1, 1, 1, 1], 2, 2).length, 16);
});

/**
 * A made-up map in ESO's colours: paper, the sea's halo round each island, a warm island with a lake, inked round, its
 * south pale and its halo broken on the north-west, an island drawn in a pale fill of its own, a warm patch with no halo
 * round it, and a ring of ink drawn on the paper.
 * @returns {{ width: number, height: number, data: Uint8Array }} RGBA
 */
function madeUpMap() {
  const width = 300;
  const height = 200;
  const data = new Uint8Array(width * height * 4);
  const paint = (/** @type {number} */ x, /** @type {number} */ y, /** @type {number[]} */ colour) =>
    data.set([...colour, 255], (y * width + x) * 4);
  const PAPER = [185, 178, 160];
  const HALO = [140, 152, 140];
  const WARM = [212, 170, 110];
  const PALE = [205, 186, 120];
  const INK = [110, 84, 33];
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      const warm = Math.hypot(x - 70, y - 100);
      const pale = Math.hypot(x - 180, y - 100);
      const patch = Math.hypot(x - 260, y - 40);
      let colour = PAPER;
      const drawing = Math.hypot(x - 250, y - 150);
      if (warm < 38 || pale < 38) colour = HALO;
      if (warm >= 30 && x < 70 && y < 100 && Math.abs(x - y + 30) < 5) colour = PAPER;
      if (warm < 30) colour = INK;
      if (warm < 29) colour = y > 112 ? PALE : WARM;
      if (warm < 5) colour = HALO;
      if (pale < 30) colour = PALE;
      if (patch < 12) colour = WARM;
      if (drawing >= 30 && drawing < 32) colour = INK;
      paint(x, y, colour);
    }
  return { width, height, data };
}

test('lore bend: ESO land is warm land the halo rings, and pale land the halo and ink close in; a lake is land, a bare patch and a drawing are not', () => {
  const map = madeUpMap();
  const land = esoLandMask(map);
  const at = (/** @type {number} */ x, /** @type {number} */ y) => land[y * map.width + x];
  assert.equal(at(70, 120), 1, 'the warm island');
  assert.equal(at(70, 100), 1, 'its lake, filled');
  assert.equal(at(70, 122), 1, 'its pale south, inked in where its halo breaks');
  assert.equal(at(180, 100), 1, 'the pale island the halo closes in');
  assert.equal(at(260, 40), 0, 'the warm patch with no halo round it');
  assert.equal(at(70, 134), 0, 'the halo round the warm island');
  assert.equal(at(5, 5), 0, 'the paper');
  assert.equal(at(250, 150), 0, 'the paper a drawing rings');
  assert.equal(maskPieces(land, 1, map.width, map.height).pieces.length, 2);
});

/**
 * A disk of land on a grid of cells.
 * @param {number} squaresWide the frame's width, map squares
 * @param {number} squaresHigh the frame's height, map squares
 * @param {number} cellsPerUnit cells a map square
 * @param {number[]} centre the disk's centre, map squares
 * @param {number} radius its radius, map squares
 * @returns {Uint8Array} 1 on the disk
 */
function diskCells(squaresWide, squaresHigh, cellsPerUnit, centre, radius) {
  const width = squaresWide * cellsPerUnit;
  const land = new Uint8Array(width * squaresHigh * cellsPerUnit);
  for (let at = 0; at < land.length; at++) {
    const u = ((at % width) + 0.5) / cellsPerUnit;
    const v = (Math.floor(at / width) + 0.5) / cellsPerUnit;
    land[at] = Math.hypot(u - centre[0], v - centre[1]) < radius ? 1 : 0;
  }
  return land;
}

const FAR_BOX = Object.freeze({ u0: 0, v0: 0, u1: 1, v1: 1 });
const ONE_LEVEL = Object.freeze([Object.freeze({ perUnit: 1, passes: 150, smoothing: 3 })]);

test('lore bend: a strait the map draws shut is cut to sea along its line, and a line past the map is clipped', () => {
  const width = 40;
  const height = 20;
  const land = new Uint8Array(width * height).fill(1);
  cutStraits(land, width, height, [{ from: [20, -3], to: [20, 23] }, { from: [-6, 10], to: [2, 10] }], 1);
  assert.deepEqual([land[10 * width + 19], land[10 * width + 20], land[10 * width + 21]], [0, 0, 0], 'the strait, three wide');
  assert.deepEqual([land[10 * width + 18], land[10 * width + 22]], [1, 1], 'the land beside it');
  assert.deepEqual([land[10 * width + 2], land[10 * width + 4]], [0, 1], 'the cut off the map clipped to it');
  assert.equal(maskPieces(land, 1, width, height).pieces.length, 2, 'the two shores apart');
});

test('lore bend: the field carries a disk of land onto a coast three squares east', () => {
  const land = diskCells(40, 30, 2, [15, 15], 6);
  const targetAt = (/** @type {number} */ u, /** @type {number} */ v) => Math.hypot(u - 18, v - 15) < 6;
  const field = bendField({
    land,
    cellsPerUnit: 2,
    squaresWide: 40,
    squaresHigh: 30,
    targetAt,
    freedomOf: (u, v) => freedomAt(u, v, FAR_BOX),
    levels: ONE_LEVEL,
    landmarks: [],
  });
  const [du, dv] = displacementAt(field, 18, 15);
  assert.ok(Math.abs(du + 3) < 0.75 && Math.abs(dv) < 0.5, `the disk's centre reads ${du}, ${dv} away`);
  const [eastU] = displacementAt(field, 23.5, 15);
  assert.ok(eastU < -1.5, `the east coast reads ${eastU} west`);
});

test('lore bend: the field is held still in the Bay box and free past its ramp; a landmark is pinned exactly', () => {
  const box = { u0: 2, v0: 2, u1: 8, v1: 8 };
  assert.equal(freedomAt(5, 5, box), 0);
  assert.equal(freedomAt(8 + RAMP_SQUARES / 2, 5, box), 0.5);
  assert.equal(freedomAt(8 + RAMP_SQUARES, 5, box), 1);
  assert.equal(nearBayFreedom(5, 5, box), 1, 'ESO moves freely by the Bay');
  assert.equal(nearBayFreedom(8 + 60, 5, box), 0, 'and not at all far from it');
  const land = diskCells(40, 30, 2, [25, 15], 6);
  const field = bendField({
    land,
    cellsPerUnit: 2,
    squaresWide: 40,
    squaresHigh: 30,
    targetAt: (u, v) => Math.hypot(u - 26, v - 16) < 6,
    freedomOf: (u, v) => freedomAt(u, v, box),
    levels: ONE_LEVEL,
    landmarks: [{ eso: [27, 15], lore: [24, 15] }],
  });
  const [du, dv] = displacementAt(field, 27, 15);
  assert.ok(Math.hypot(27 + du - 24, 15 + dv - 15) < 0.01, `the landmark misses by ${du + 3}, ${dv}`);
  assert.equal(Math.hypot(...displacementAt(field, 5, 5)), 0, "held still in the box");
});

test("lore bend: a heightmap point's bent place reads back to it, and a field round-trips through its file", () => {
  const width = 20;
  const height = 10;
  const field = {
    perUnit: 1,
    width,
    height,
    du: Float32Array.from({ length: width * height }, (_, at) => -2 - 0.02 * (at % width)),
    dv: new Float32Array(width * height).fill(1),
  };
  const [qu, qv] = bentPoint(field, [9, 5]);
  const [du, dv] = displacementAt(field, qu, qv);
  assert.ok(Math.abs(qu + du - 9) < 1e-6 && Math.abs(qv + dv - 5) < 1e-6, `${qu}, ${qv}`);
  const folder = mkdtempSync(join(tmpdir(), 'lorebend-'));
  try {
    writeField(join(folder, 'field.bend'), field);
    const read = readField(join(folder, 'field.bend'));
    assert.deepEqual([read.width, read.height, read.perUnit], [width, height, 1]);
    assert.deepEqual([...read.du], [...field.du]);
    assert.deepEqual([...read.dv], [...field.dv]);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test('lore bend: new ground meets the land beside it, rises inland, and leaves the rest alone', () => {
  const width = 160;
  const height = 120;
  const cells = new Uint8Array(width * height);
  const isNew = new Uint8Array(width * height);
  // old land: x 10..99, rising east; new land: x 100..139; sea round both
  for (let y = 10; y < 110; y++)
    for (let x = 10; x < 140; x++) {
      const at = y * width + x;
      if (x < 100) cells[at] = 5 + Math.round((x - 10) * 0.4) + ((x * 7 + y * 13) % 5);
      else isNew[at] = 1;
    }
  const before = cells.slice();
  const { newCells, pieces } = growNewGround(cells, isNew, width, height, 180);
  assert.deepEqual([newCells, pieces], [40 * 100, 1]);
  for (let at = 0; at < cells.length; at++) if (!isNew[at]) assert.equal(cells[at], before[at], `cell ${at} kept`);
  for (let y = 10; y < 110; y++) for (let x = 100; x < 140; x++) assert.ok(cells[y * width + x] >= 1);
  const row = 60 * width;
  assert.ok(Math.abs(cells[row + 100] - cells[row + 99]) <= 6, `the join: ${cells[row + 99]} then ${cells[row + 100]}`);
  assert.ok(cells[row + 120] > cells[row + 138], `inland ${cells[row + 120]} over the shore's ${cells[row + 138]}`);
});
