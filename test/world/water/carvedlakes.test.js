// @ts-check
// The lakes and rivers carved past the Bay are painted water, and the kernel's heights do not know it. A water bed that
// read its neighbours by height alone saw a bank at every pixel seam inside a lake, and drew a grid of shallows across
// it. A spawned ruin read the kernel before the carve and stood in the lake, its own rect a dry square in the water.
// These run on the lore trace alone and a synthetic WOODS.WLD, so no game data is needed.
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { waterBedDepths, bedHalo, BED_DEPTH, BED_HALO_TILES } from '../../../src/world/water/waterBed.js';
import { WATER_DRAW_MASK_TABLE } from '../../../src/world/water/waterCorners.js';
import { HEIGHTMAP_DIMENSION } from '../../../src/world/terrain/terrainSampler.js';
import { WATER } from '../../../src/world/terrain/terrainTiles.js';
import { LORE_LAND } from '../../../src/world/tamriel/loreLandData.js';
import { loreTraceAlone, loreFit } from '../../../src/world/tamriel/loreTrace.js';
import { setTamrielTrace } from '../../../src/world/tamriel/tamrielLand.js';
import { setTamrielFit } from '../../../src/world/tamriel/tamrielFrame.js';
import { groundWoods, bayEdgeDistance, SEAM_PX } from '../../../src/world/tamriel/tamrielGround.js';
import {
  tamrielWaters,
  paintTamrielWaters,
  paintsWaterAt,
  carvedWaterNear,
  waterAt,
  PLACE_WATER_CLEAR_M,
} from '../../../src/world/tamriel/tamrielWaters.js';
import {
  createSpawnGround,
  spawnGroundDry,
  BLOCK_M,
  SPAWN_CLEARANCE_M,
} from '../../../src/world/spawnedDungeons.js';
import { WoodsFile } from '../../../src/formats/woodsFile.js';
import { syntheticWoodsBytes } from '../../landformWorld.mjs';

const TILES = 128;
const VERTICES = TILES + 1;
/** A kernel sample well above the beach band: land by its height alone. */
const LAND_SAMPLE = 0.5;
/** A pixel in the middle of Lake Fjalding, where a reported Elite ruin stood. */
const FJALDING_MIDDLE = Object.freeze([2022, -159]);
/** A pixel of Skyrim's dry land south of Lake Fjalding. */
const FJALDING_SOUTH_SHORE = Object.freeze([2022, -175]);
/** A pixel of the Bay's own land: its waters are WOODS.WLD's and Basic Roads'. */
const BAY_PIXEL = Object.freeze([500, 250]);
/** Steps from a pixel's middle, Bay pixels: 0.3 of a pixel is about 250 metres, inside the places' clearance. */
const SHORE_OFFSETS = Object.freeze([
  [0.3, 0],
  [-0.3, 0],
  [0, 0.3],
  [0, -0.3],
]);
/** Bay pixel (x, y) from the waters' pixel key, x * 65536 + y, where y may be negative. @param {number} key */
const pixelOfKey = (key) => {
  const x = Math.round(key / 65536);
  return [x, key - x * 65536];
};

setTamrielTrace(loreTraceAlone(LORE_LAND));
setTamrielFit(loreFit(LORE_LAND));
after(() => {
  setTamrielTrace(null);
  setTamrielFit(null);
});

/** Every vertex depth on one edge of a pixel's grid. @param {Float32Array} depths @param {'west'|'east'|'south'|'north'} edge */
function edgeDepths(depths, edge) {
  const out = [];
  for (let k = 0; k < VERTICES; k++) {
    if (edge === 'west') out.push(depths[k * VERTICES]);
    if (edge === 'east') out.push(depths[k * VERTICES + TILES]);
    if (edge === 'south') out.push(depths[k]);
    if (edge === 'north') out.push(depths[TILES * VERTICES + k]);
  }
  return out;
}

/** The bed of a pixel painted water on every tile, its neighbours land by height, and `paintsWater` the halo's paint test. */
function wholeLakeBed(px, py, paintsWater) {
  const allWater = new Uint8Array(TILES * TILES);
  const halo = bedHalo(() => LAND_SAMPLE, px, py, WATER_DRAW_MASK_TABLE, paintsWater);
  return waterBedDepths(allWater, { halo });
}

test('the seam halo: a neighbour painted water keeps the bed deep to the seam, where its heights alone made a bank', () => {
  const [px, py] = FJALDING_MIDDLE;
  const byHeights = wholeLakeBed(px, py, null);
  for (const edge of /** @type {const} */ (['west', 'east', 'south', 'north']))
    assert.ok(
      edgeDepths(byHeights, edge).every((depth) => depth === 0),
      `${edge}: by height alone the seam is a bank`,
    );
  const painted = wholeLakeBed(px, py, () => true);
  assert.ok(
    painted.every((depth) => depth === BED_DEPTH),
    'painted all round: every vertex at the bed depth',
  );
});

test("the seam halo asks each neighbour of its own corners: the pixel it names and that pixel's own tile frame", () => {
  const [px, py] = FJALDING_MIDDLE;
  const asked = [];
  const southOnly = (neighbourPx, neighbourPy, x, y) => {
    asked.push({ neighbourPx, neighbourPy, x, y });
    return neighbourPx === px && neighbourPy === py + 1;
  };
  const depths = wholeLakeBed(px, py, southOnly);
  // the tile frame runs north from the pixel's south edge, and Bay y runs south: the south neighbour meets row 0
  assert.ok(edgeDepths(depths, 'south').slice(BED_HALO_TILES, -BED_HALO_TILES).every((depth) => depth === BED_DEPTH));
  assert.ok(edgeDepths(depths, 'north').every((depth) => depth === 0), 'the north seam is still a bank');
  for (const call of asked) {
    assert.ok(Math.abs(call.neighbourPx - px) <= 1 && Math.abs(call.neighbourPy - py) <= 1, 'a neighbour of the pixel');
    assert.ok(call.x >= 0 && call.x <= TILES && call.y >= 0 && call.y <= TILES, "inside the neighbour's own frame");
    if (call.neighbourPy === py + 1) assert.ok(call.y >= TILES - BED_HALO_TILES, "the south neighbour's north rows");
  }
});

test('paintsWaterAt answers the paint, corner by corner, on a lake shore and on a river', () => {
  const law = tamrielWaters();
  assert.ok(law, 'the lore trace compiles its waters');
  const fjalding = law.lakes.find((lake) => lake.key === 'fjalding');
  assert.ok(fjalding);
  const corners = HEIGHTMAP_DIMENSION * HEIGHTMAP_DIMENSION;
  /** @param {number} px @param {number} py */
  const paintedCount = (px, py) => paintTamrielWaters(new Uint8Array(corners).fill(1), px, py);
  let shore = null;
  for (let px = Math.floor(fjalding.box[0]); px <= Math.floor(fjalding.box[2]) && !shore; px++) {
    const count = paintedCount(px, Math.floor(fjalding.box[1]) + 1);
    if (count > 0 && count < corners) shore = [px, Math.floor(fjalding.box[1]) + 1];
  }
  assert.ok(shore, 'a pixel of the shore, part water and part land');
  const river = law.rivers[0];
  const middlePoint = Math.floor(river.n / 2);
  const riverPixel = [Math.floor(river.pts[2 * middlePoint]), Math.floor(river.pts[2 * middlePoint + 1])];
  for (const [px, py] of [shore, riverPixel]) {
    const tileData = new Uint8Array(corners).fill(1);
    assert.ok(paintTamrielWaters(tileData, px, py) > 0, `(${px}, ${py}) holds painted water`);
    for (let y = 0; y < HEIGHTMAP_DIMENSION; y++)
      for (let x = 0; x < HEIGHTMAP_DIMENSION; x++)
        assert.equal(paintsWaterAt(px, py, x, y), tileData[y * HEIGHTMAP_DIMENSION + x] === WATER, `(${px}, ${py}) at ${x}, ${y}`);
  }
  const [bayX, bayY] = BAY_PIXEL;
  assert.equal(paintsWaterAt(bayX, bayY, 64, 64), false, 'the Bay is not painted');
  // a river that comes down into the Bay crosses the seam's pixels, and the paint stops short of them
  const seamPixel = [...law.pixels.keys()].map(pixelOfKey).find(([px, py]) => bayEdgeDistance(px, py) <= SEAM_PX);
  assert.ok(seamPixel, "a river's pixel in the seam");
  for (let y = 0; y < HEIGHTMAP_DIMENSION; y++)
    for (let x = 0; x < HEIGHTMAP_DIMENSION; x++) assert.equal(paintsWaterAt(seamPixel[0], seamPixel[1], x, y), false);
});

test('a spawned ruin never stands in or by a carved lake or river, and dry land keeps its ruins', () => {
  assert.ok(PLACE_WATER_CLEAR_M >= BLOCK_M + SPAWN_CLEARANCE_M, "a two-block exterior's half and its clearance fit");
  const woods = new WoodsFile();
  woods.load(syntheticWoodsBytes());
  const ground = groundWoods(woods);
  const spawnGround = createSpawnGround(ground);
  const [lakeX, lakeY] = FJALDING_MIDDLE;
  assert.ok(spawnGroundDry(ground, lakeX, lakeY), 'the kernel before the carve reads the lake as dry');
  assert.equal(carvedWaterNear(lakeX, lakeY), true);
  assert.equal(spawnGround(lakeX, lakeY), false, 'no ruin in Lake Fjalding');
  const [shoreX, shoreY] = FJALDING_SOUTH_SHORE;
  assert.equal(carvedWaterNear(shoreX, shoreY), false);
  assert.equal(spawnGround(shoreX, shoreY), true, 'the dry land beside it keeps its ruins');
  // a pixel whose middle is dry, with the lake a few hundred metres off it
  const law = tamrielWaters();
  assert.ok(law);
  const fjalding = law.lakes.find((lake) => lake.key === 'fjalding');
  assert.ok(fjalding);
  const inLake = (x, y) => waterAt(x, y)?.kind === 'lake';
  let byTheShore = null;
  for (let py = Math.floor(fjalding.box[1]) - 1; py <= Math.floor(fjalding.box[3]) + 1 && !byTheShore; py++)
    for (let px = Math.floor(fjalding.box[0]) - 1; px <= Math.floor(fjalding.box[2]) + 1 && !byTheShore; px++) {
      const middleX = px + 0.5,
        middleY = py + 0.5;
      const near = SHORE_OFFSETS.some(([dx, dy]) => inLake(middleX + dx, middleY + dy));
      if (!inLake(middleX, middleY) && near) byTheShore = [px, py];
    }
  assert.ok(byTheShore, 'a pixel by the shore');
  assert.equal(carvedWaterNear(byTheShore[0], byTheShore[1]), true, 'no ruin at the water\'s edge');
  // a river pixel whose middle lies on the channel
  let onChannel = null;
  for (const river of law.rivers)
    for (let i = 0; i < river.n && !onChannel; i++) {
      const x = river.pts[2 * i],
        y = river.pts[2 * i + 1];
      if (Math.hypot(x - Math.floor(x) - 0.5, y - Math.floor(y) - 0.5) < 0.05) onChannel = [Math.floor(x), Math.floor(y)];
    }
  assert.ok(onChannel, "a river crosses a pixel's middle");
  assert.equal(carvedWaterNear(onChannel[0], onChannel[1]), true, 'no ruin on a river');
  const [bayX, bayY] = BAY_PIXEL;
  assert.equal(carvedWaterNear(bayX, bayY), false, "the Bay's ruins are its own");
});
