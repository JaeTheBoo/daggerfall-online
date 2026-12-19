// The seam between the lore land and Daggerfall's own Bay (src/world/tamriel/loreSeam.js): the Bay's own cells inside
// its rectangle, the lore's beyond the band, and a membrane between that meets both. Small made-up grids hold the law;
// where ARENA2_PATH names the data, the real Bay is seamed into the real lore land as well.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { relaxMembrane, SEAM_BAND, SEAM_RELAX, seamLoreToBay, seamProvinces } from '../../src/world/tamriel/loreSeam.js';
import { LORE_LAND } from '../../src/world/tamriel/loreLandData.js';
import { decodeLoreCells } from '../../src/world/tamriel/loreLand.js';

// a 120 x 80 grid at 2 cells a square; the Bay 80 x 40 pixels at 4 a square, so its rectangle is cells 40..80 x 30..50
const FRAME = Object.freeze({ width: 120, height: 80, cellsPerUnit: 2, bayPixelsPerUnit: 4, bayOrigin: { x: 20, y: 15 } });
const RECT = Object.freeze({ left: 40, top: 30, right: 80, bottom: 50 });
const BAND = SEAM_BAND * FRAME.cellsPerUnit;

/**
 * A lore grid and a Bay from two rules.
 * @param {(column: number, row: number) => number} loreAt a lore cell's height (0 at sea)
 * @param {(x: number, y: number) => number} bayAt a Bay pixel's height (0 at sea)
 */
function seamOf(loreAt, bayAt) {
  const cells = new Uint8Array(FRAME.width * FRAME.height);
  for (let row = 0; row < FRAME.height; row++) for (let column = 0; column < FRAME.width; column++) cells[row * FRAME.width + column] = loreAt(column, row);
  const bay = { width: 80, height: 40, landAt: (x, y) => bayAt(x, y) > 0, heightAt: bayAt };
  return { cells, seamed: seamLoreToBay(cells, FRAME, bay) };
}

/** How far a cell's centre lies outside the Bay's rectangle, cells. */
const outside = (column, row) =>
  Math.hypot(Math.max(RECT.left - column - 0.5, 0, column + 0.5 - RECT.right), Math.max(RECT.top - row - 0.5, 0, row + 0.5 - RECT.bottom));

test('lore seam: the membrane settles to the straight line between two held ends', () => {
  const width = 12;
  const field = new Float32Array(3 * width);
  for (let column = 0; column < width; column++) {
    field[column] = 10 - column;
    field[2 * width + column] = 10 - column;
  }
  field[width] = 10;
  field[2 * width - 1] = -1;
  const free = Int32Array.from({ length: width - 2 }, (_, k) => width + 1 + k);
  relaxMembrane([field], width, free, SEAM_RELAX);
  for (let column = 1; column < width - 1; column++) assert.ok(Math.abs(field[width + column] - (10 - column)) < 1e-3, `cell ${column} ${field[width + column]}`);
});

test('lore seam: the Bay inside its rectangle, the lore untouched beyond the band', () => {
  const { cells, seamed } = seamOf(
    (column, row) => (row < 70 ? 30 + ((column * 7 + row * 3) % 11) : 0),
    (x, y) => (y < 20 ? 90 + (x % 5) : 0),
  );
  for (let row = 0; row < FRAME.height; row++)
    for (let column = 0; column < FRAME.width; column++) {
      const index = row * FRAME.width + column;
      const out = outside(column, row);
      // a cell inside reads the Bay pixel under its centre: two pixels a cell, so pixel 2 * (column - left) + 1
      if (out === 0) assert.equal(seamed[index], row - RECT.top < 10 ? 90 + ((2 * (column - RECT.left) + 1) % 5) : 0, `cell ${column},${row} is the Bay's`);
      else if (out >= BAND) assert.equal(seamed[index], cells[index], `cell ${column},${row} is the lore's`);
    }
});

test('lore seam: a coast that crosses the edge bends from the Bay\'s crossing into the lore\'s', () => {
  // the Bay's coast meets its bottom edge at column 50, the lore's runs down column 60
  const { seamed } = seamOf(
    (column) => (column >= 60 ? 20 : 0),
    (x) => (x >= 20 ? 20 : 0),
  );
  const firstLand = (row) => {
    for (let column = 0; column < FRAME.width; column++) if (seamed[row * FRAME.width + column]) return column;
    return -1;
  };
  assert.ok(Math.abs(firstLand(RECT.bottom) - 50) <= 2, `next to the edge the coast is at ${firstLand(RECT.bottom)}`);
  assert.equal(firstLand(RECT.bottom + BAND), 60, "at the band's outer edge the coast is the lore's");
  for (let row = RECT.bottom + 1; row < RECT.bottom + BAND; row++) assert.ok(firstLand(row) >= firstLand(row - 1), `the coast turns back at row ${row}`);
});

test("lore seam: heights meet the Bay's at its edge and fade to the lore's across the band", () => {
  const { seamed } = seamOf(
    () => 20,
    () => 100,
  );
  const column = 60;
  const heights = [];
  for (let row = RECT.bottom; row < RECT.bottom + BAND + 2; row++) heights.push(seamed[row * FRAME.width + column]);
  assert.ok(heights[0] > 90, `next to the edge ${heights[0]}`);
  assert.equal(heights[heights.length - 1], 20);
  for (let k = 1; k < heights.length; k++) assert.ok(heights[k] <= heights[k - 1], `heights ${heights}`);
});

test("lore seam: inside the Bay's rectangle a land cell takes its Bay pixel's province, a sea cell none", () => {
  const { seamed } = seamOf(
    () => 20,
    (x, y) => (y < 20 ? 30 : 0),
  );
  const provinces = new Uint8Array(seamed.length).fill(7);
  seamProvinces(provinces, seamed, FRAME, { width: 80, height: 40, provinceAt: (x) => (x < 40 ? 1 : 2) });
  for (let row = 0; row < FRAME.height; row++)
    for (let column = 0; column < FRAME.width; column++) {
      const index = row * FRAME.width + column;
      const want = outside(column, row) > 0 ? 7 : row - RECT.top >= 10 ? 0 : column - RECT.left < 20 ? 1 : 2;
      assert.equal(provinces[index], want, `cell ${column},${row}`);
    }
});

const ARENA2 = process.env.ARENA2_PATH;
test(
  "lore seam: the real Bay meets the lore land along its whole edge, and the isles west of it that twinned its own land are sea",
  { skip: !ARENA2 || !existsSync(join(ARENA2, 'WOODS.WLD')) ? 'needs ARENA2_PATH' : false },
  async () => {
    const { WoodsFile } = await import('../../src/formats/woodsFile.js');
    const { MapsFile } = await import('../../src/formats/mapsFile.js');
    const { isWaterPixel } = await import('../../src/ui/overworldModel.js');
    const bytes = (name) => new Uint8Array(readFileSync(join(/** @type {string} */ (ARENA2), name)));
    const woods = new WoodsFile();
    woods.load(bytes('WOODS.WLD'));
    const maps = new MapsFile();
    maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
    const bay = {
      width: 1000,
      height: 500,
      landAt: (x, y) => !isWaterPixel(maps.getClimateIndex(x, y), woods.getHeightMapValue(x, y)),
      heightAt: (x, y) => woods.getHeightMapValue(x, y),
    };
    const cells = decodeLoreCells(LORE_LAND);
    const seamed = seamLoreToBay(cells, LORE_LAND, bay);
    const { width, cellsPerUnit } = LORE_LAND;
    const step = cellsPerUnit / LORE_LAND.bayPixelsPerUnit;
    const left = LORE_LAND.bayOrigin.x * cellsPerUnit;
    const top = LORE_LAND.bayOrigin.y * cellsPerUnit;
    const right = left + bay.width * step;
    const bottom = top + bay.height * step;
    // each edge cell of the rectangle against the band cell beyond it: the same side of the coast, crossings aside
    let pairs = 0;
    let agree = 0;
    const pair = (inside, beyond) => {
      pairs++;
      if (!seamed[inside] === !seamed[beyond]) agree++;
    };
    for (let column = Math.ceil(left - 0.5); column <= Math.floor(right - 0.5); column++) {
      pair(Math.ceil(top - 0.5) * width + column, (Math.ceil(top - 0.5) - 1) * width + column);
      pair(Math.floor(bottom - 0.5) * width + column, (Math.floor(bottom - 0.5) + 1) * width + column);
    }
    for (let row = Math.ceil(top - 0.5); row <= Math.floor(bottom - 0.5); row++) {
      pair(row * width + Math.ceil(left - 0.5), row * width + Math.ceil(left - 0.5) - 1);
      pair(row * width + Math.floor(right - 0.5), row * width + Math.floor(right - 0.5) + 1);
    }
    assert.ok(agree / pairs > 0.99, `${agree} of ${pairs} edge cells agree with the band beyond them`);
    const band = SEAM_BAND * cellsPerUnit;
    let changedBeyond = 0;
    for (let row = 0; row < LORE_LAND.height; row++)
      for (let column = 0; column < width; column++) {
        const out = Math.hypot(Math.max(left - column - 0.5, 0, column + 0.5 - right), Math.max(top - row - 0.5, 0, row + 0.5 - bottom));
        if (out >= band && seamed[row * width + column] !== cells[row * width + column]) changedBeyond++;
      }
    assert.equal(changedBeyond, 0, 'past the band every cell is the lore land');
    // the isles west of the Bay, between squares 52..62 and 100..118, twinned its own land: the bake drops them, and the
    // seam lays none there
    let lore = 0;
    let seamedLand = 0;
    for (let row = 100 * cellsPerUnit; row < 118 * cellsPerUnit; row++)
      for (let column = 52 * cellsPerUnit; column < 62 * cellsPerUnit; column++) {
        if (cells[row * width + column]) lore++;
        if (seamed[row * width + column]) seamedLand++;
      }
    assert.deepEqual([lore, seamedLand], [0, 0], "the isles that twinned the Bay's land are sea");
  },
);
