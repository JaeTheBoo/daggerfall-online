// A town stands in its meadow (world/terrain/townMeadow.js): the land's own dirt and stone patches shrink to grass round
// a town's ground, whole within TOWN_MEADOW.near, none past TOWN_MEADOW.reach, none at the pixel's edge; the beach's dirt
// and the water the land's.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { townMeadowField, TOWN_MEADOW } from '../../../src/world/terrain/townMeadow.js';
import { generateTileData, tileDataAt, sampleHeight, MEADOW_SPREAD } from '../../../src/world/terrain/terrainTiles.js';
import { HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT } from '../../../src/world/terrain/terrainSampler.js';

const D = 128, C = 129, DIRT = 1, GRASS = 2, STONE = 3;
const box = (x0, x1, y0, y1) => {
  const g = new Uint8Array(D * D);
  for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) g[x + y * D] = 1;
  return g;
};
/** Ripwych Commons' pixel: the noise lays dirt and stone patches there (the land flat, above the beach). */
const PX = 206, PY = 212;
const land = (v) => new Float32Array(HEIGHTMAP_DIMENSION * HEIGHTMAP_DIMENSION).fill(v);

test('TOWN-MEADOW the field: whole on the town\'s corners and within near, none past reach, smooth and falling between, none at the pixel\'s edge (mutants: the falloff unread; the edge unfaded; a diagonal\'s step 1)', () => {
  const { near, reach, edge } = TOWN_MEADOW;
  const f = townMeadowField(box(50, 69, 50, 79));
  assert.equal(f[50 + 50 * C], 1, 'a corner of the town\'s own tile');
  assert.equal(f[70 + 79 * C], 1, 'its far corner');
  assert.equal(f[50 - near + 60 * C], 1, 'near tiles out');
  assert.equal(f[50 - reach + 60 * C], 0, 'reach tiles out');
  let last = 1;
  for (let d = near; d <= reach; d++) {
    const v = f[50 - d + 60 * C];
    assert.ok(v <= last, `falling at ${d}`);
    if (d > near && d < reach) assert.ok(v > 0 && v < 1, `between at ${d}: ${v}`);
    last = v;
  }
  // a diagonal is SQRT2 a step: 12 tiles out each way is some 17, not 12
  const diagonal = f[50 - 12 + (50 - 12) * C], square = f[50 - 17 + 60 * C];
  assert.ok(Math.abs(diagonal - square) < 0.06, `the diagonal ${diagonal} as far as 17 straight ${square}`);
  // a town by the pixel's edge: none on the edge, half the meadow half the band in
  const g = townMeadowField(box(6, 20, 40, 80));
  assert.equal(g[0 + 60 * C], 0, 'the edge itself');
  assert.equal(g[edge / 2 + 60 * C], 0.5, 'half the band in, inside near of the town');
  assert.equal(g[edge + 60 * C], 1);
});

test('TOWN-MEADOW the land: DFU\'s own past the meadow, no dirt or stone where it is whole, a patch only shrinking between, the beach\'s dirt and the water kept (mutants: the spreads unclosed; the stone kept; the meadow growing a patch; the beach unread)', () => {
  const town = box(50, 69, 50, 79), field = townMeadowField(town), flat = land(0.2);
  const dfu = generateTileData(flat, PX, PY), mead = generateTileData(flat, PX, PY, undefined, field);
  let patched = 0, stone = 0, shrunk = 0;
  for (let i = 0; i < C * C; i++) {
    if (field[i] === 0) assert.equal(mead[i], dfu[i], `corner ${i}: past the meadow DFU's own`);
    if (field[i] === 1) {
      if (dfu[i] !== GRASS) patched++;
      if (dfu[i] === STONE) stone++;
      assert.equal(mead[i], GRASS, `corner ${i}: the meadow whole`);
    }
    if (mead[i] !== dfu[i]) {
      assert.equal(mead[i], GRASS, 'a patch shrinks to grass, never to another patch');
      shrunk++;
    }
  }
  assert.ok(patched > 40 && stone > 10, `the noise laid dirt and stone by the town (${patched}, ${stone} stone)`);
  assert.ok(shrunk > patched, 'and shrank past the whole meadow');
  // the beach's dirt and the water: the land's, under any meadow
  const beach = sampleHeight(33 / MAX_TERRAIN_HEIGHT), sea = sampleHeight(20 / MAX_TERRAIN_HEIGHT);
  for (let x = 0; x < 40; x++) {
    assert.equal(tileDataAt(beach, x, 60, PX, PY, 1), DIRT, 'the beach');
    assert.equal(tileDataAt(sea, x, 60, PX, PY, 1), 0, 'the sea');
  }
  assert.ok(MEADOW_SPREAD.dirt < 0.226 && MEADOW_SPREAD.stone >= 1, 'the whole meadow\'s spreads past the noise\'s range');
});

test('TOWN-MEADOW the wiring: the pixel\'s build hands its town\'s ground to the field and the field to the land\'s corners, before its edge marches (mutants: the meadow never handed)', () => {
  const src = readFileSync(new URL('../../../src/world/terrain/terrainGen.js', import.meta.url), 'utf8');
  const meadow = src.indexOf('townMeadowField(locationRect.mask ?? locationRect.shape)');
  const corners = src.indexOf('generateTileData(classic ?? samples, px, py, undefined, meadow)');
  const edge = src.indexOf('townEdgeCorners(tileData');
  assert.ok(meadow > 0 && corners > meadow && edge > corners, 'the field, the corners, then the edge');
});
