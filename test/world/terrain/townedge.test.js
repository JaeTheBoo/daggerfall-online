// A town's ground meets the land by the land's own march (world/terrain/townEdge.js): the corners a stamped tile beside
// the land owns take the kinds it wears, so the land's tiles round a town's dirt march into it through the transitions.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { townEdgeCorners } from '../../../src/world/terrain/townEdge.js';
import { assignTiles, marchTile } from '../../../src/world/terrain/terrainTiles.js';
import { GROUND_KIND } from '../../../src/world/terrain/groundEdge.js';

const D = 128, C = 129, { water: WATER, dirt: DIRT, grass: GRASS } = GROUND_KIND;
const grassLand = () => new Uint8Array(C * C).fill(GRASS);

test('TOWN-EDGE a town\'s dirt beside the land: its corners the dirt\'s, so the land round it marches into it - a transition each side, never a hard square edge; a tile inside the town or off its ground moves none (mutants: no corner moved; a tile inside it read; off its ground read)', () => {
  const corners = grassLand(), tiles = new Uint8Array(D * D), mask = new Uint8Array(D * D);
  for (let y = 60; y < 64; y++) for (let x = 60; x < 64; x++) { tiles[y * D + x] = DIRT; mask[y * D + x] = 1; }   // a 4 x 4 of the town's dirt
  tiles[10 * D + 10] = DIRT;   // a stamped tile off the town's ground: its own
  const moved = townEdgeCorners(corners, tiles, mask);
  assert.equal(moved, 24, 'its 5 x 5 corners less the middle one, which no tile beside the land owns');
  assert.equal(corners[60 * C + 60], DIRT);
  assert.equal(corners[10 * C + 10], GRASS, 'off the town\'s ground: the land\'s');
  assignTiles(corners, tiles, true);
  // the land's tile west of the dirt marches half dirt: its east corners the town's
  assert.equal(tiles[61 * D + 59], marchTile(GRASS, DIRT, GRASS, DIRT), 'a transition beside the town');
  assert.notEqual(tiles[61 * D + 59] & 0x3f, GRASS, 'never whole grass against whole dirt');
  // a tile in the middle of a wide town touches no land: its corners need not move
  const inner = grassLand(), wide = new Uint8Array(D * D).fill(0), all = new Uint8Array(D * D);
  for (let y = 20; y < 40; y++) for (let x = 20; x < 40; x++) { wide[y * D + x] = 2; all[y * D + x] = 1; }
  wide[30 * D + 30] = DIRT;
  townEdgeCorners(inner, wide, all);
  assert.equal(inner[30 * C + 30], GRASS, 'a dirt tile with no land beside it shapes nothing');
});

test('TOWN-EDGE the sea is never written: a water corner stays water; a transition\'s corners its own kinds (mutants: the water overwritten; a transition\'s corners swapped)', () => {
  const corners = grassLand(), tiles = new Uint8Array(D * D), mask = new Uint8Array(D * D);
  corners[50 * C + 50] = WATER;
  tiles[50 * D + 50] = DIRT; mask[50 * D + 50] = 1;
  townEdgeCorners(corners, tiles, mask);
  assert.equal(corners[50 * C + 50], WATER, 'the shore the sea\'s');
  assert.equal(corners[50 * C + 51], DIRT);
  // a dirt-grass transition (record 10, unturned: dirt at its south-east corner alone) gives each corner its own kind
  const t = grassLand(), tt = new Uint8Array(D * D), m = new Uint8Array(D * D).fill(1);
  tt[70 * D + 70] = 12;   // record 12 unturned: its south-east corner the dirt (groundEdge.js's table)
  townEdgeCorners(t, tt, m);
  assert.deepEqual([t[70 * C + 70], t[70 * C + 71], t[71 * C + 70], t[71 * C + 71]], [GRASS, DIRT, GRASS, GRASS]);
});
