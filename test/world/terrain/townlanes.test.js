// A lane leads somewhere (world/terrain/townLanes.js): a town's lane that runs out to its ground's edge with nothing
// beyond is taken up back to where it leads - a fork, a yard, a house, a field - before the land is marched.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { takeUpLanes, laneTile, TOWN_LANE } from '../../../src/world/terrain/townLanes.js';

const D = 128, C = 129, DIRT = 1, GRASS = 2, WATER = 0;
const at = (x, y) => x + y * D;

/** A town of grass from (30, 30) to (70, 70), its ground the mask, the land round it grass corners. */
function town() {
  const tiles = new Uint8Array(D * D), mask = new Uint8Array(D * D), blocks = new Uint8Array(D * D), corners = new Uint8Array(C * C).fill(GRASS);
  for (let y = 30; y <= 70; y++) for (let x = 30; x <= 70; x++) { tiles[at(x, y)] = GRASS; mask[at(x, y)] = 1; }
  const dirt = (x0, x1, y0, y1) => { for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) tiles[at(x, y)] = DIRT; };
  return { tiles, mask, blocks, corners, dirt, take: () => takeUpLanes(tiles, corners, mask, blocks) };
}

test('TOWN-LANES a lane to the edge: taken up back to its fork, the fork and the lane it meets kept (mutants: nothing taken; the fork walked through; the end unwalked)', () => {
  const t = town();
  t.dirt(35, 65, 50, 50);   // a street across the town
  t.dirt(50, 50, 51, 70);   // a lane off it to the north edge, the land past it
  assert.equal(t.take(), 20);
  for (let y = 51; y <= 70; y++) assert.equal(t.tiles[at(50, y)], 0, `(50, ${y}) the land's`);
  for (let x = 35; x <= 65; x++) assert.equal(t.tiles[at(x, 50)], DIRT, `(${x}, 50) the street whole`);
});

test('TOWN-LANES a lane to a door or between fields: kept to the door, kept whole between the fields (mutants: the house unread; the fields unread)', () => {
  const t = town();
  for (let y = 40; y <= 44; y++) for (let x = 40; x <= 44; x++) t.blocks[at(x, y)] = 1;   // a house
  t.dirt(42, 42, 45, 70);   // its lane to the edge
  for (let y = 55; y <= 69; y++) { for (let x = 55; x <= 58; x++) t.blocks[at(x, y)] = 2; for (let x = 60; x <= 63; x++) t.blocks[at(x, y)] = 2; }   // two fields
  t.dirt(59, 59, 55, 70);   // the lane between them
  t.take();
  for (const y of [45, 46]) assert.equal(t.tiles[at(42, y)], DIRT, `(42, ${y}) within TOWN_LANE.by of the house`);
  assert.equal(t.tiles[at(42, 47)], 0, 'past it, the land');
  for (let y = 55; y <= 70; y++) assert.equal(t.tiles[at(59, y)], DIRT, `(59, ${y}) between the fields`);
});

test('TOWN-LANES a lane along the edge: its dead end taken up to its fork, its side never notched; a loop on the edge, a yard on the edge, a yard a lane leads to and a lane to the water kept (mutants: the width unread; a yard\'s corner taken; a loop\'s corner cut; the water unread)', () => {
  // a lane hugging the edge from its dead end, round a corner and down to a street
  const a = town();
  a.dirt(40, 56, 59, 59);   // the street
  a.dirt(36, 48, 70, 70);   // along the edge, the land north of every tile
  a.dirt(48, 48, 60, 69);   // down to the street
  a.take();
  for (let x = 36; x <= 48; x++) assert.equal(a.tiles[at(x, 70)], 0, `(${x}, 70) taken`);
  assert.equal(a.tiles[at(48, 60)], 0);
  assert.equal(a.tiles[at(48, 59)], DIRT, 'the street kept');
  // a loop: two wide along the edge, down both sides to a street - nothing leads nowhere
  const b = town();
  b.dirt(36, 48, 50, 50);
  b.dirt(36, 48, 69, 70);
  b.dirt(36, 36, 51, 68);
  b.dirt(48, 48, 51, 68);
  const before = b.tiles.slice();
  assert.equal(b.take(), 0, 'the loop whole');
  assert.deepEqual(b.tiles, before);
  // a yard on the edge: its rim is no lane
  const c = town();
  c.dirt(40, 52, 60, 70);
  assert.equal(c.take(), 0, 'the yard whole');
  // a lane into a yard: taken up to the yard's rim, the yard whole
  const e = town();
  e.dirt(44, 56, 40, 52);
  e.dirt(50, 50, 53, 70);
  e.take();
  for (let y = 53; y <= 70; y++) assert.equal(e.tiles[at(50, y)], 0, `(50, ${y}) the lane taken`);
  for (let y = 40; y <= 52; y++) for (let x = 44; x <= 56; x++) assert.equal(e.tiles[at(x, y)], DIRT, `(${x}, ${y}) the yard`);
  // a lane to the water: the shore is where it leads
  const d = town();
  d.dirt(35, 65, 50, 50);
  d.dirt(50, 50, 51, 70);
  for (let x = 45; x <= 56; x++) for (let y = 71; y <= 73; y++) d.corners[x + y * C] = WATER;
  assert.equal(d.take(), 0, 'its end at the shore');
  assert.ok(TOWN_LANE.wide >= 3, 'a lane with its two flanks is one lane');
});

test('TOWN-LANES a lane\'s tile: the paving, or dirt at a corner; never grass, the water\'s sentinel or the open cell (mutants: a flank unread)', () => {
  assert.equal(laneTile(DIRT), true);
  assert.equal(laneTile(46), true, 'the paving');
  assert.equal(laneTile(GRASS), false);
  assert.equal(laneTile(0xff), false);
  assert.equal(laneTile(63), false, 'past the ground records');
  assert.equal(laneTile(0), false);
  // a dirt-to-grass transition carries the dirt at its corners
  let flanks = 0;
  for (let rec = 4; rec < 56; rec++) if (laneTile(rec)) flanks++;
  assert.ok(flanks > 5, `the dirt's transitions are a lane's flanks (${flanks})`);
});

test('TOWN-LANES the wiring: the pixel\'s build takes up its lanes on its ground with its houses and fields, before its edge marches (mutants: the lanes never taken)', () => {
  const src = readFileSync(new URL('../../../src/world/terrain/terrainGen.js', import.meta.url), 'utf8');
  const lanes = src.indexOf('takeUpLanes(tilemap, tileData, locationRect.mask ?? null, locationRect.wayBlocks)');
  const edge = src.indexOf('townEdgeCorners(tileData');
  assert.ok(lanes > 0 && edge > lanes, 'the lanes, then the edge');
});
