// A road runs on into its town (world/road/waysIn.js): an arm that stops at a town's stamped edge is laid on, round its
// houses, to the town's nearest street - a road in paving two tiles wide, a track in dirt.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { layWaysIn } from '../../../src/world/road/waysIn.js';
import { GATE_BLOCK } from '../../../src/world/road/gateRoads.js';
import { TILE } from '../../../src/world/road/roadPainter.js';

const D = 128;
const read = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');

/** A town of grass at (50..69, 50..69) with a street down x = 52 and a house across the straight way in, and an arm from
 *  the east along rows 60 and 61 that stops at the town's edge. */
function town({ kind = 'road', house = true, street = 52 } = {}) {
  const tilemap = new Uint8Array(D * D), paths = new Uint8Array(D * D), blocked = new Uint8Array(D * D);
  for (let y = 50; y < 70; y++) for (let x = 50; x < 70; x++) tilemap[y * D + x] = TILE.grass;
  for (let y = 50; y < 70; y++) tilemap[y * D + street] = TILE.road;
  if (house) for (let y = 57; y < 64; y++) for (let x = 58; x < 62; x++) blocked[y * D + x] = GATE_BLOCK.hard;
  for (const y of kind === 'road' ? [60, 61] : [60]) for (let x = 70; x < D; x++) { tilemap[y * D + x] = kind === 'road' ? TILE.road : 0; paths[y * D + x] = 1; }
  return { tilemap, paths, blocked, rect: { xMin: 48, xMax: 71, yMin: 48, yMax: 71 }, corners: new Uint8Array(129 * 129).fill(TILE.grass) };
}
/** Whether the painted tiles join the arm to the street: a walk over them from the arm's end reaches a street tile. */
function joins(t, from, streetX) {
  const seen = new Set([from]), q = [from];
  while (q.length) {
    const i = q.shift(), x = i % D, y = (i - x) / D;
    if (x === streetX) return true;
    for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]]) {
      const j = x + dx + (y + dy) * D;
      if (!seen.has(j) && (t.paths[j] || (x + dx === streetX && t.tilemap[j]))) { seen.add(j); q.push(j); }
    }
  }
  return false;
}

test('WAYS-IN a road that stops at its town\'s edge runs on to the town\'s street, round a house, in paving two tiles wide; a track in dirt; a run already on a street, nothing (mutants: the way unlaid, the house crossed, the width, the diagonal, the flat, the kind, the joined run)', () => {
  const t = town();
  assert.equal(layWaysIn(t.tilemap, t.paths, t.blocked, t.rect, t.corners), 1, 'one way in');
  assert.ok(joins(t, 60 * D + 70, 52), 'the road reaches the street');
  for (let i = 0; i < D * D; i++) if (t.blocked[i] === GATE_BLOCK.hard) assert.equal(t.paths[i], 0, 'never across the house');
  const laid = [];
  for (let y = 50; y < 70; y++) for (let x = 53; x < 70; x++) if (t.paths[y * D + x]) laid.push(y * D + x);
  assert.ok(laid.every((i) => t.tilemap[i] === TILE.road), 'in paving');
  const wide = laid.filter((i) => laid.includes(i + 1) || laid.includes(i - 1) ? laid.includes(i + D) || laid.includes(i - D) : true).length;
  assert.ok(laid.length >= 2 * 14 && wide > laid.length / 2, `two tiles wide (${laid.length} laid)`);
  const beside = (i) => [1, -1, D, -D].some((d) => t.paths[i + d] || (i + d) % D === 52);
  assert.ok(laid.every(beside), 'one band: no tile laid beside the way at its corner alone (mutant: the diagonal\'s corner unfilled)');
  const flat = town();
  flat.blocked[65 * D + 60] = GATE_BLOCK.soft;   // a flat beside the way's right-hand lane
  layWaysIn(flat.tilemap, flat.paths, flat.blocked, flat.rect, flat.corners);
  assert.ok(flat.paths[64 * D + 60] && !flat.paths[65 * D + 60] && flat.tilemap[65 * D + 60] === TILE.grass, 'no lane over a flat (mutant: the flat paved)');
  const track = town({ kind: 'track' });
  assert.equal(layWaysIn(track.tilemap, track.paths, track.blocked, track.rect, track.corners), 1);
  assert.ok(joins(track, 60 * D + 70, 52), 'the track reaches the street');
  const tl = [];
  for (let y = 50; y < 70; y++) for (let x = 53; x < 70; x++) if (track.paths[y * D + x]) tl.push(track.tilemap[y * D + x]);
  assert.ok(tl.length > 10 && tl.every((v) => v === TILE.dirt), 'in dirt');
  const on = town({ street: 69, house: false });
  assert.equal(layWaysIn(on.tilemap, on.paths, on.blocked, on.rect, on.corners), 0, 'a road already on a street lays none');
  const walled = town();
  for (let y = 46; y < 74; y++) walled.blocked[y * D + 66] = GATE_BLOCK.hard;   // a wall across the town and its margin
  assert.equal(layWaysIn(walled.tilemap, walled.paths, walled.blocked, walled.rect, walled.corners), 0, 'no way through a wall: none laid');
  // houses wall to wall along the town's edge but for a gap five tiles along: the way runs the open margin to it
  const row = town({ house: false });
  for (let y = 50; y < 70; y++) if (y < 64 || y > 65) row.blocked[y * D + 69] = row.blocked[y * D + 68] = GATE_BLOCK.hard;
  for (let y = 58; y < 66; y++) row.tilemap[y * D + 70] = 0;   // the margin before the edge, open ground
  for (const y of [60, 61]) row.tilemap[y * D + 71] = TILE.road;
  for (let i = 0; i < D * D; i++) if (row.paths[i] && (i % D) < 72) row.paths[i] = (i % D) === 71 ? 1 : 0;
  assert.equal(layWaysIn(row.tilemap, row.paths, row.blocked, row.rect, row.corners), 1, 'round by the margin');
  assert.ok(row.paths[64 * D + 69] || row.paths[65 * D + 69], 'through the gap');
  const sea = town({ house: false });
  for (let y = 50; y < 70; y++) sea.blocked[y * D + 69] = GATE_BLOCK.hard;
  for (let y = 58; y < 66; y++) sea.tilemap[y * D + 70] = 0;
  for (let x = 69; x <= 71; x++) for (let y = 56; y <= 68; y++) sea.corners[x + y * 129] = 0;
  assert.equal(layWaysIn(sea.tilemap, sea.paths, sea.blocked, sea.rect, sea.corners), 0, 'never over water');
  // a town's outline past its rect (TOWN-SHAPES): its ground the outline's, so a road met there is laid on all the same
  const shaped = town(), mask = new Uint8Array(D * D);
  for (let y = 48; y < 72; y++) for (let x = 48; x < 72; x++) mask[y * D + x] = 1;
  assert.equal(layWaysIn(shaped.tilemap, shaped.paths, shaped.blocked, { xMin: 50, xMax: 60, yMin: 50, yMax: 69, mask }, shaped.corners), 1, 'on the outline past the rect (mutant: the rect alone)');
});

test('WAYS-IN the wiring (by source): the build hands the kernel each town\'s houses, and the kernel lays the ways after the gates\' roads, the yards and a grown town\'s roads out keeping the paths without them (mutants: the houses unhanded; the ways unlaid; the yards on the new paths; the roads out off the ways)', () => {
  assert.match(read('src/scenes/pixelBuild.js'), /if \(locationRect && !locationRect\.own\) locationRect\.wayBlocks = townWayBlocks\(groundLocation, maps, blocks\);/);
  assert.match(read('tools/lib/onlineGround.mjs'), /if \(rect && !rect\.own\) rect\.wayBlocks = townWayBlocks\(loc, maps, blocks\);/);
  const gen = read('src/world/terrain/terrainGen.js');
  assert.ok(gen.indexOf('layWaysIn(tilemap, paths, locationRect.wayBlocks, locationRect, tileData)') > gen.indexOf('layGateRoads(tilemap, paths, tileData, locationRect.gateRoads, locationRect.mask)'), 'after the gates\' roads');
  assert.match(gen, /led = Uint8Array\.from\(paths\);\n\s+if \(layWaysIn\(tilemap, paths, locationRect\.wayBlocks, locationRect, tileData\)\) yardPaths \?\?= led;/);
  assert.ok(gen.includes('standTownGrowth(px, py, samples, growth, locationRect, { paths, led, tilemap, camps, wet })'), 'a grown town reads its roads out off the roads as painted');
});

test('WAYS-IN with ARENA2: on the Bay\'s towns as the game builds them, every road or track that reaches a town meets one of its streets - Deerpath\'s three, a walled city\'s, a hamlet\'s and three villages\' (mutants: the ways unlaid)', { skip: !process.env.ARENA2_PATH ? 'ARENA2_PATH not set - real-data validation skipped' : false, timeout: 900_000 }, async () => {
  const { loadOnlineGround } = await import('../../../tools/lib/onlineGround.mjs');
  const { longitudeLatitudeToMapPixel } = await import('../../../src/formats/mapsFile.js');
  const { WATER_MASK_TABLE } = await import('../../../src/world/water/waterCorners.js');
  const { convertTile } = await import('../../../src/world/terrain/terrainSurface.js');
  const g = await loadOnlineGround(process.env.ARENA2_PATH);
  const near = (i, test) => { const x = i % D, y = (i - x) / D; return [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]].some(([dx, dy]) => x + dx >= 0 && y + dy >= 0 && x + dx < D && y + dy < D && test(x + dx + (y + dy) * D)); };
  let runs = 0;
  for (const [region, name] of [[59, 'Deerpath'], [17, 'Daggerfall'], [17, 'Ripwych'], [60, 'Longcart'], [1, 'Lezar'], [17, 'Aldtower Hill']]) {
    let loc = null;
    for (let l = 0; l < g.maps.baseLocationCount(region) && !loc; l++) if (g.maps.getLocation(region, l)?.name === name) loc = g.maps.getLocation(region, l);
    if (!loc) continue;
    const t = loc.mapTableData, p = longitudeLatitudeToMapPixel(t.longitude, t.latitude), b = await g.ground(loc, p.x, p.y);
    const road = (i) => !!b.paths[i] && b.tilemap[i] !== 0xff && !WATER_MASK_TABLE[convertTile(b.tilemap[i])], town = (i) => !!b.townGround?.[i] && !b.paths[i];   // a river's or a stream's tiles are no road's
    const street = (i) => town(i) && [46, 47, 55, 1].includes(b.tilemap[i] & 0x3f);
    const seen = new Uint8Array(D * D);
    for (let s = 0; s < D * D; s++) {
      if (seen[s] || !road(s)) continue;
      const run = [s];
      seen[s] = 1;
      for (let k = 0; k < run.length; k++) { const i = run[k], x = i % D, y = (i - x) / D; for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]]) { const j = x + dx + (y + dy) * D; if (x + dx >= 0 && y + dy >= 0 && x + dx < D && y + dy < D && !seen[j] && road(j)) { seen[j] = 1; run.push(j); } } }
      if (!run.some((i) => near(i, town))) continue;
      runs++;
      assert.ok(run.some((i) => near(i, street)), `${name}: a road that reaches the town meets its streets`);
    }
  }
  assert.ok(runs >= 3, `${runs} roads into towns read`);
});
