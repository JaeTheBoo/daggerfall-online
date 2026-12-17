// The lore trace (src/world/tamriel/loreTrace.js): the lore land seamed to a Bay, its provinces, the Bay's own regions
// inside its rectangle, and the coarse grid beside the fine. The frame is the lore land's. Where ARENA2_PATH names the
// data, the real Bay is built in and read as every reader reads the land.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { LORE_LAND } from '../../src/world/tamriel/loreLandData.js';
import { decodeLoreCells } from '../../src/world/tamriel/loreLand.js';
import { loreNibenSquares } from '../../src/world/tamriel/loreNiben.js';
import { bayOfReads, buildLoreTrace, loreFit } from '../../src/world/tamriel/loreTrace.js';
import { BAY_ORIGIN, PICTURE_H, PICTURE_W, PIXELS_PER_PICTURE_UNIT, pictureToBay, setTamrielFit, tamrielFit } from '../../src/world/tamriel/tamrielFrame.js';
import { NO_PROVINCE, provinceKeyAt, provinceKeyBeyondBay, setTamrielTrace } from '../../src/world/tamriel/tamrielLand.js';

const { width, cellsPerUnit } = LORE_LAND;
const cellsPerBayPixel = cellsPerUnit / LORE_LAND.bayPixelsPerUnit;
const rectLeft = LORE_LAND.bayOrigin.x * cellsPerUnit;
const rectTop = LORE_LAND.bayOrigin.y * cellsPerUnit;
/** The fine cell under a Bay pixel's centre. @param {number} x @param {number} y */
const cellOfBayPixel = (x, y) => Math.floor(rectTop + (y + 0.5) * cellsPerBayPixel) * width + Math.floor(rectLeft + (x + 0.5) * cellsPerBayPixel);

afterEach(() => {
  setTamrielTrace(null);
  setTamrielFit(null);
});

test("lore trace: the frame is the lore land's, and so is the fit it starts with", () => {
  assert.equal(PICTURE_W, LORE_LAND.pictureWidth);
  assert.equal(PICTURE_H, LORE_LAND.pictureHeight);
  assert.equal(PIXELS_PER_PICTURE_UNIT, LORE_LAND.bayPixelsPerUnit);
  const fit = loreFit(LORE_LAND);
  assert.deepEqual(fit, { ox: BAY_ORIGIN.x, oy: BAY_ORIGIN.y, ppu: PIXELS_PER_PICTURE_UNIT });
  assert.deepEqual(tamrielFit(), fit);
});

test("lore trace: inside the Bay's rectangle a land cell takes its region's province; the coarse grid follows the fine but for the Niben's squares", () => {
  // a Bay drawn from the lore land itself, its west half Breton and its east half Redguard
  const cells = decodeLoreCells(LORE_LAND);
  const bay = {
    width: 1000,
    height: 500,
    landAt: (x, y) => cells[cellOfBayPixel(x, y)] > 0,
    heightAt: (x, y) => cells[cellOfBayPixel(x, y)],
    provinceAt: (x) => (x < 500 ? 1 : 2),
  };
  const trace = buildLoreTrace(LORE_LAND, bay);
  assert.equal(trace.labels.length, LORE_LAND.width * LORE_LAND.height);
  assert.equal(trace.relief.length, trace.labels.length);
  for (let y = 10; y < 490; y += 37)
    for (let x = 10; x < 990; x += 41) {
      if (Math.abs(x - 500) < 3) continue;
      const cell = cellOfBayPixel(x, y);
      assert.equal(trace.labels[cell], trace.relief[cell] ? (x < 500 ? 1 : 2) : 0, `Bay pixel ${x},${y}`);
    }
  const niben = new Set(loreNibenSquares().map(([x, y]) => y * trace.w + x));
  for (let y = 0; y < trace.h; y++)
    for (let x = 0; x < trace.w; x++) {
      let land = 0;
      for (let row = y * cellsPerUnit; row < (y + 1) * cellsPerUnit; row++)
        for (let column = x * cellsPerUnit; column < (x + 1) * cellsPerUnit; column++) if (trace.labels[row * width + column]) land++;
      const most = 2 * land > cellsPerUnit * cellsPerUnit ? 1 : 0;
      assert.equal(trace.land[y * trace.w + x], niben.has(y * trace.w + x) ? 0 : most, `square ${x},${y}`);
    }
  // isles past the nine provinces are land on the heightmap and sea on the trace, and all its land is a province's
  for (const [u, v, name] of [[24, 95.5, 'the far western isles'], [98.8, 235.6, 'Pyandonea']]) {
    const cell = Math.floor(v * cellsPerUnit) * width + Math.floor(u * cellsPerUnit);
    assert.ok(cells[cell] > 0, `${name}: land on the heightmap`);
    assert.deepEqual([trace.labels[cell], trace.relief[cell]], [0, 0], `${name}: sea on the trace`);
  }
  for (let cell = 0; cell < trace.labels.length; cell++) {
    if (trace.relief[cell] && !(trace.labels[cell] > 0 && trace.labels[cell] < NO_PROVINCE)) assert.fail(`cell ${cell} is land of no province`);
  }
});

const ARENA2 = process.env.ARENA2_PATH;
test(
  "lore trace: on the real Bay, Daggerfall's regions inside it and the lore's provinces past it, read as every reader reads them",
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
    const heightAt = (x, y) => woods.getHeightMapValue(x, y);
    const bay = bayOfReads({
      landAt: (x, y) => !isWaterPixel(maps.getClimateIndex(x, y), heightAt(x, y)),
      heightAt,
      regionAt: (x, y) => maps.getRegionIndexAt(x, y),
    });
    const trace = buildLoreTrace(LORE_LAND, bay);
    // the Bay's land inside its rectangle: each land cell the province of the region under its centre
    let checked = 0;
    for (let y = 5; y < 495; y += 7)
      for (let x = 5; x < 995; x += 7) {
        const cell = cellOfBayPixel(x, y);
        if (!trace.relief[cell]) continue;
        checked++;
        const centreX = Math.floor(((cell % width) + 0.5 - rectLeft) / cellsPerBayPixel);
        const centreY = Math.floor((Math.floor(cell / width) + 0.5 - rectTop) / cellsPerBayPixel);
        assert.equal(trace.labels[cell], bay.provinceAt(centreX, centreY), `Bay pixel ${x},${y}`);
      }
    assert.ok(checked > 3000, `${checked} land cells checked`);
    setTamrielTrace(trace);
    setTamrielFit(loreFit(LORE_LAND));
    const cities = { Imperial: [171.6, 121.6], Skyrim: [169, 81], Morrowind: [217, 106], BlackMarsh: [207, 178], Sumurset: [68, 188] };
    for (const [province, [u, v]] of Object.entries(cities)) {
      assert.equal(provinceKeyAt(u, v), province, `${province} at ${u},${v}`);
      const [bx, by] = pictureToBay(u, v);
      assert.equal(provinceKeyBeyondBay(Math.floor(bx), Math.floor(by)), province, `${province}'s Bay pixel`);
    }
    assert.equal(provinceKeyAt(24, 95.5), null, 'the far western isles: land of no province');
  },
);
