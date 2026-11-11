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

test('WAYS-IN a way ends on a street, never a lone tile of a block\'s dirt; it may end on a road already joined, so the order of the roads decides nothing; the town\'s road parts the roads come into are joined; it keeps off a flat where it can; its second lane on its arm\'s side; a road met by a dirt street runs a tile into it (mutants: the speck taken, the joined road unread, the parts unjoined, the flat priced as ground, the lane\'s side, the step into the street)', () => {
  // a lone dirt tile by the arm's end is no street: the way runs on to the town's street
  const speck = town({ house: false });
  speck.tilemap[60 * D + 66] = TILE.dirt;
  assert.equal(layWaysIn(speck.tilemap, speck.paths, speck.blocked, speck.rect, speck.corners), 1);
  assert.ok(joins(speck, 60 * D + 70, 52), 'on to the street, past the speck');
  // houses leave one corridor: the second road's only way to the street is the first's way, and it ends on it
  const two = town({ house: false });
  for (let x = 53; x < 70; x++) for (let y = 50; y < 70; y++) if (y < 60 || y === 62 || y === 63 || y > 65 || x < 66) if (y !== 60 && y !== 61) two.blocked[y * D + x] = GATE_BLOCK.hard;   // the second road's rows end short of the street
  for (const y of [62, 63]) for (const x of [66, 67]) two.blocked[y * D + x] = 0;   // a gap from the second road's rows up to the corridor
  for (const y of [64, 65]) for (let x = 70; x < D; x++) { two.tilemap[y * D + x] = TILE.road; two.paths[y * D + x] = 1; }
  for (let x = 70; x < D; x++) { two.tilemap[62 * D + x] = TILE.grass; two.tilemap[63 * D + x] = TILE.grass; }   // the two roads apart
  layWaysIn(two.tilemap, two.paths, two.blocked, two.rect, two.corners);
  assert.ok(joins(two, 60 * D + 70, 52) && joins(two, 64 * D + 70, 52), 'both roads meet the street, the second by the first\'s way');
  // two street parts, a road into each: joined through the town
  const parts = town({ house: false, street: 64 });
  for (let y = 50; y < 70; y++) parts.tilemap[y * D + 55] = TILE.road;
  for (const y of [55, 56]) for (let x = 0; x < 50; x++) { parts.tilemap[y * D + x] = TILE.road; parts.paths[y * D + x] = 1; }
  layWaysIn(parts.tilemap, parts.paths, parts.blocked, parts.rect, parts.corners);
  const through = (t, from, to) => { const seen = new Set([from]), q = [from]; while (q.length) { const i = q.shift(); if (i === to) return true; const x = i % D, y = (i - x) / D; for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]]) { const j = x + dx + (y + dy) * D; if (x + dx >= 0 && y + dy >= 0 && x + dx < D && y + dy < D && !seen.has(j) && (t.paths[j] || (t.tilemap[j] & 0x3f) === TILE.road)) { seen.add(j); q.push(j); } } } return false; };
  assert.ok(through(parts, 60 * D + 100, 55 * D + 10), 'the east road runs on through the town to the west road');
  // a row of flats with a gap far up it: the way takes the gap, the longer way; with none, it passes under them
  const trees = town({ house: false });
  for (let y = 50; y < 70; y++) if (y !== 50 && y !== 51) trees.blocked[y * D + 58] = GATE_BLOCK.soft;
  layWaysIn(trees.tilemap, trees.paths, trees.blocked, trees.rect, trees.corners);
  assert.ok(joins(trees, 60 * D + 70, 52), 'joined');
  for (let y = 50; y < 70; y++) assert.ok(!(trees.blocked[y * D + 58] === GATE_BLOCK.soft && trees.paths[y * D + 58]), `no way under a flat (row ${y})`);
  const wood = town({ house: false });
  for (let y = 50; y < 70; y++) wood.blocked[y * D + 58] = GATE_BLOCK.soft;
  assert.equal(layWaysIn(wood.tilemap, wood.paths, wood.blocked, wood.rect, wood.corners), 1, 'no gap: under them all the same');
  // straight in from the west, the second lane is the arm's own row, to the left of the way: the band runs on in the arm's line
  const straight = town({ house: false, street: 67 });
  for (let y = 61; y < 70; y++) straight.tilemap[y * D + 67] = TILE.grass;   // the street ends at the arm's row 60: the way runs along it
  for (const y of [60, 61]) for (let x = 70; x < D; x++) { straight.tilemap[y * D + x] = 0; straight.paths[y * D + x] = 0; }
  for (const y of [60, 61]) for (let x = 0; x < 50; x++) { straight.tilemap[y * D + x] = TILE.road; straight.paths[y * D + x] = 1; }
  assert.equal(layWaysIn(straight.tilemap, straight.paths, straight.blocked, straight.rect, straight.corners), 1);
  for (let x = 51; x < 66; x++) for (let y = 50; y < 70; y++) assert.equal(!!straight.paths[y * D + x], y === 60 || y === 61, `(${x}, ${y}) in the arm's rows`);
  // a road met by a street of dirt: its paving runs a tile into it
  const earth = town({ house: false });
  for (let y = 50; y < 70; y++) earth.tilemap[y * D + 52] = TILE.dirt;
  layWaysIn(earth.tilemap, earth.paths, earth.blocked, earth.rect, earth.corners);
  assert.ok([60, 61].some((y) => earth.tilemap[y * D + 52] === TILE.road && earth.paths[y * D + 52]), 'a tile of the street paved where the road meets it');
});

/** Whether road tiles - the painted (paths) and the town's own paving and dirt - join tile `from` to tile `to`, 8-way. */
const linked = (t, from, to) => {
  const way = (j) => !!t.paths[j] || [TILE.road, TILE.dirt].includes(t.tilemap[j] & 0x3f);
  const seen = new Set([from]), q = [from];
  while (q.length) {
    const i = q.shift();
    if (i === to) return true;
    const x = i % D, y = (i - x) / D;
    for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]]) { const j = x + dx + (y + dy) * D; if (x + dx >= 0 && y + dy >= 0 && x + dx < D && y + dy < D && !seen.has(j) && way(j)) { seen.add(j); q.push(j); } }
  }
  return false;
};

test('WAYS-IN a place with no street (a temple\'s or a farm\'s grass): the roads that come to it are joined through its ground, round its house, one road past it, and a piece of the painted road left in its ground joined with them; a road that comes alone is left as it lies (mutants: the loose runs unjoined; their tiles closed to the way)', () => {
  const place = () => {
    const t = town({ house: true });
    for (let y = 50; y < 70; y++) t.tilemap[y * D + 52] = TILE.grass;   // no street
    for (const y of [55, 56]) for (let x = 0; x < 50; x++) { t.tilemap[y * D + x] = TILE.road; t.paths[y * D + x] = 1; }   // a road from the west
    return t;
  };
  const t = place();
  for (const y of [60, 61]) for (const x of [64, 65]) { t.tilemap[y * D + x] = TILE.road; t.paths[y * D + x] = 1; }   // a piece of the road in its ground
  assert.ok(layWaysIn(t.tilemap, t.paths, t.blocked, t.rect, t.corners) >= 1);
  assert.ok(linked(t, 60 * D + 100, 55 * D + 10), 'the east road runs on past the place to the west road');
  assert.ok(linked(t, 60 * D + 100, 60 * D + 64), 'the piece in its ground joined with them');
  for (let y = 57; y < 64; y++) for (let x = 58; x < 62; x++) assert.equal(t.paths[y * D + x], 0, `never through its house (${x}, ${y})`);
  // one road alone to the place: nothing to join it to, and no street to run on to
  const alone = town({ house: true });
  for (let y = 50; y < 70; y++) alone.tilemap[y * D + 52] = TILE.grass;
  const before = Uint8Array.from(alone.paths);
  assert.equal(layWaysIn(alone.tilemap, alone.paths, alone.blocked, alone.rect, alone.corners), 0);
  assert.deepEqual(alone.paths, before, 'left as it lies');
});

test('WAYS-IN parts that cannot meet the first still meet each other, and across a village wider than a way in reaches - its roads in ending on its two far sides, round its houses, within WAY_IN.join (mutants: the parts joined from the first alone; the join\'s reach a way in\'s; a run no street is in reach of unjoined)', () => {
  // a wide village (x 10 to 117): a street patch at each end, a road into each, and a third patch walled in by houses
  const tilemap = new Uint8Array(D * D), paths = new Uint8Array(D * D), blocked = new Uint8Array(D * D);
  for (let y = 40; y < 90; y++) for (let x = 10; x < 118; x++) tilemap[y * D + x] = TILE.grass;
  for (const x of [12, 13, 114, 115]) for (let y = 60; y < 70; y++) tilemap[y * D + x] = TILE.road;
  for (const y of [64, 65]) { for (let x = 0; x < 10; x++) { tilemap[y * D + x] = TILE.road; paths[y * D + x] = 1; } for (let x = 118; x < D; x++) { tilemap[y * D + x] = TILE.road; paths[y * D + x] = 1; } }
  // the walled-in patch, south, its road in from the south through its one opening, then shut behind it
  for (let x = 58; x < 62; x++) for (let y = 42; y < 46; y++) tilemap[y * D + x] = TILE.road;
  for (let x = 56; x < 64; x++) for (let y = 40; y < 48; y++) if ((x === 56 || x === 63 || y === 47 || y === 40) && !(y === 40 && (x === 59 || x === 60))) blocked[y * D + x] = GATE_BLOCK.hard;
  for (const x of [59, 60]) for (let y = 0; y < 40; y++) { tilemap[y * D + x] = TILE.road; paths[y * D + x] = 1; }
  for (const y of [38, 39]) for (let x = 0; x < D; x++) if (x !== 59 && x !== 60) tilemap[y * D + x] = 0xff;   // water along its south: its opening the way out
  const corners = new Uint8Array(129 * 129).fill(TILE.grass);
  layWaysIn(tilemap, paths, blocked, { xMin: 8, xMax: 119, yMin: 38, yMax: 91 }, corners);
  assert.ok(linked({ paths, tilemap }, 64 * D + 2, 64 * D + 125), 'the west road runs on through the village to the east road');
  // a road into the village's far end, no street in a way in's reach of it (a city's ring of farms): joined to the town
  const far = { tilemap: new Uint8Array(D * D), paths: new Uint8Array(D * D) };
  for (let y = 40; y < 90; y++) for (let x = 10; x < 118; x++) far.tilemap[y * D + x] = TILE.grass;
  for (const x of [12, 13]) for (let y = 60; y < 70; y++) far.tilemap[y * D + x] = TILE.road;
  for (const y of [64, 65]) { for (let x = 0; x < 10; x++) { far.tilemap[y * D + x] = TILE.road; far.paths[y * D + x] = 1; } for (let x = 118; x < D; x++) { far.tilemap[y * D + x] = TILE.road; far.paths[y * D + x] = 1; } }
  layWaysIn(far.tilemap, far.paths, new Uint8Array(D * D), { xMin: 8, xMax: 119, yMin: 38, yMax: 91 }, corners);
  assert.ok(linked(far, 64 * D + 2, 64 * D + 125), 'the far road joined to the town\'s');
});

test('WAYS-IN never round the town\'s outside: a cut road outside its wall, past a way in\'s reach of every opening, is left as it lies - the joining of the town\'s parts lays no road along the wall\'s foot past its outline (mutants: the band past the outline open to a join)', () => {
  // a town of grass (50..69 each way), its outline the stamped ground, walled on the north, west and east; a street down
  // x = 52 and a road from the south into it; a cut road outside the north wall, its only way round the west corner
  const tilemap = new Uint8Array(D * D), paths = new Uint8Array(D * D), blocked = new Uint8Array(D * D), mask = new Uint8Array(D * D);
  for (let y = 50; y < 70; y++) for (let x = 50; x < 70; x++) { tilemap[y * D + x] = TILE.grass; mask[y * D + x] = 1; }
  for (let k = 50; k < 70; k++) { blocked[69 * D + k] = GATE_BLOCK.hard; blocked[k * D + 50] = GATE_BLOCK.hard; blocked[k * D + 69] = GATE_BLOCK.hard; }
  for (let y = 50; y < 69; y++) tilemap[y * D + 52] = TILE.road;
  for (const x of [51, 52]) for (let y = 0; y < 50; y++) { tilemap[y * D + x] = TILE.road; paths[y * D + x] = 1; }
  for (const x of [58, 59]) for (let y = 71; y < 74; y++) { tilemap[y * D + x] = TILE.road; paths[y * D + x] = 1; }
  const before = Uint8Array.from(paths), corners = new Uint8Array(129 * 129).fill(TILE.grass);
  layWaysIn(tilemap, paths, blocked, { xMin: 48, xMax: 71, yMin: 48, yMax: 71, mask }, corners);
  for (let i = 0; i < D * D; i++) if (paths[i] && !before[i]) { const x = i % D, y = (i - x) / D; assert.ok(mask[i] || (y < 50 && x >= 51 && x <= 52), `a way laid round the town's outside (${x}, ${y})`); }
  assert.ok(!linked({ paths, tilemap }, 71 * D + 58, 10 * D + 51), 'the cut road left as it lies');
});

test('WAYS-IN a village\'s outline: its unstamped ground between a road\'s end and its street is crossed at twice a street\'s cost, within WAY_IN.reach - 22 tiles of it, past a gate road\'s reach (mutants: the outline priced as the margin, the gate road\'s reach)', () => {
  const tilemap = new Uint8Array(D * D), paths = new Uint8Array(D * D), blocked = new Uint8Array(D * D), mask = new Uint8Array(D * D);
  for (let y = 50; y < 70; y++) for (let x = 50; x < 56; x++) tilemap[y * D + x] = TILE.grass;   // its stamped ground
  for (let y = 50; y < 70; y++) tilemap[y * D + 52] = TILE.road;   // its street
  for (let y = 48; y < 72; y++) for (let x = 48; x < 81; x++) mask[y * D + x] = 1;   // its outline, unstamped past x 55
  for (const y of [60, 61]) for (let x = 78; x < D; x++) { tilemap[y * D + x] = TILE.road; paths[y * D + x] = 1; }
  const corners = new Uint8Array(129 * 129).fill(TILE.grass);
  assert.equal(layWaysIn(tilemap, paths, blocked, { xMin: 48, xMax: 57, yMin: 48, yMax: 71, mask }, corners), 1);
  assert.ok(joins({ tilemap, paths }, 60 * D + 78, 52), 'over the outline to the street');
});

test('WAYS-IN the wiring (by source): the build hands the kernel each town\'s houses, and the kernel lays the ways after the gates\' roads, the yards and a grown town\'s roads out keeping the paths without them (mutants: the houses unhanded; the ways unlaid; the yards on the new paths; the roads out off the ways)', () => {
  assert.match(read('src/scenes/pixelBuild.js'), /if \(locationRect && !locationRect\.own\) locationRect\.wayBlocks = townWayBlocks\(groundLocation, maps, blocks\);/);
  assert.match(read('tools/lib/onlineGround.mjs'), /if \(rect && !rect\.own\) rect\.wayBlocks = townWayBlocks\(loc, maps, blocks\);/);
  const gen = read('src/world/terrain/terrainGen.js');
  assert.ok(gen.indexOf('layWaysIn(tilemap, paths, locationRect.wayBlocks, locationRect, tileData)') > gen.indexOf('layGateRoads(tilemap, paths, tileData, locationRect.gateRoads, locationRect.mask, { far: true })'), 'after the gates\' roads');
  assert.match(gen, /led = Uint8Array\.from\(paths\);\n\s+if \(layWaysIn\(tilemap, paths, locationRect\.wayBlocks, locationRect, tileData\)\) yardPaths \?\?= led;/);
  assert.ok(gen.includes('standTownGrowth(px, py, samples, growth, locationRect, { paths: untrailedIn ?? paths, led, tilemap, camps, wet })'), 'a grown town reads its roads out off the roads as painted');
});

test('WAYS-IN with ARENA2: on the Bay\'s towns as the game builds them, every road or track that reaches a town meets one of its streets, and all of them are one road through the town - Deerpath\'s three, a walled city\'s, a hamlet\'s and three villages\', and every 25th place of the Bay\'s in one road through it (mutants: the ways unlaid, the parts unjoined)', { skip: !process.env.ARENA2_PATH ? 'ARENA2_PATH not set - real-data validation skipped' : false, timeout: 900_000 }, async () => {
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
    const seen = new Uint8Array(D * D), into = [];
    for (let s = 0; s < D * D; s++) {
      if (seen[s] || !road(s)) continue;
      const run = [s];
      seen[s] = 1;
      for (let k = 0; k < run.length; k++) { const i = run[k], x = i % D, y = (i - x) / D; for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]]) { const j = x + dx + (y + dy) * D; if (x + dx >= 0 && y + dy >= 0 && x + dx < D && y + dy < D && !seen[j] && road(j)) { seen[j] = 1; run.push(j); } } }
      if (!run.some((i) => near(i, town))) continue;
      runs++;
      assert.ok(run.some((i) => near(i, street)), `${name}: a road that reaches the town meets its streets`);
      into.push(run[0]);
    }
    // and every road into the town joined to the others through it: one part of its roads and streets
    const part = new Int32Array(D * D).fill(-1), joined = (i) => road(i) || street(i);
    let parts = 0;
    for (const first of into) {
      if (part[first] >= 0) continue;
      const q = [first];
      part[first] = parts;
      for (let k = 0; k < q.length; k++) { const i = q[k], x = i % D, y = (i - x) / D; for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]]) { const j = x + dx + (y + dy) * D; if (x + dx >= 0 && y + dy >= 0 && x + dx < D && y + dy < D && part[j] < 0 && joined(j)) { part[j] = parts; q.push(j); } } }
      parts++;
    }
    assert.ok(parts <= 1, `${name}: its ${into.length} roads in are one road through the town (${parts} parts)`);
  }
  assert.ok(runs >= 3, `${runs} roads into towns read`);
  // and the Bay's places, every 25th of them: no place's roads in left in pieces through it - a village's two sides, a
  // temple's or a farm's grass, a city's ring of farms
  const pieces = [];
  let swept = 0;
  const seen = new Set();
  for (let r = 0; r < g.maps.regionCount; r++) {
    if (!g.maps.getRegion(r)) continue;
    for (let l = 0; l < g.maps.getRegion(r).locationCount; l++) {
      const loc = g.maps.getLocation(r, l), t = loc?.mapTableData;
      if (!t || !loc.exterior?.exteriorData) continue;
      const p = longitudeLatitudeToMapPixel(t.longitude, t.latitude), key = `${p.x},${p.y}`;
      const at = g.locationAt(p.x, p.y);   // a fresh read each call: the same row, never the same object
      if (seen.has(key) || at?.regionIndex !== r || at?.locationIndex !== l) continue;
      seen.add(key);
      if (seen.size % 25) continue;
      const b = await g.ground(loc, p.x, p.y);
      if (!b.townGround) continue;   // no town's ground to join through
      const road = (i) => !!b.paths[i] && b.tilemap[i] !== 0xff && !WATER_MASK_TABLE[convertTile(b.tilemap[i])], town = (i) => !!b.townGround?.[i] && !b.paths[i];
      const street = (i) => town(i) && [46, 47, 55, 1].includes(b.tilemap[i] & 0x3f), joined = (i) => road(i) || street(i);
      const part = new Int32Array(D * D).fill(-1), ins = new Set();
      let next = 0;
      for (let s = 0; s < D * D; s++) {
        if (part[s] >= 0 || !joined(s)) continue;
        const q = [s];
        part[s] = next;
        let comes = false;
        for (let k = 0; k < q.length; k++) {
          const i = q[k], x = i % D, y = (i - x) / D;
          if (road(i) && near(i, town)) comes = true;
          for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]]) { const j = x + dx + (y + dy) * D; if (x + dx >= 0 && y + dy >= 0 && x + dx < D && y + dy < D && part[j] < 0 && joined(j)) { part[j] = next; q.push(j); } }
        }
        if (comes) ins.add(next);
        next++;
      }
      swept++;
      if (ins.size > 1) pieces.push(`${loc.name} (${p.x},${p.y}): ${ins.size} pieces`);
    }
  }
  assert.ok(swept > 250, `${swept} places swept`);
  assert.deepEqual(pieces, [], 'every place\'s roads in one road through it');
});
