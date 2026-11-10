// GATE-ROADS (2026-10-28, the owner: "With cities, roads still do not like up properly with gates and pathways in the
// town. Gates can lead to a bunch of buildings and it just doesnt make any sense"; "No band aids or half assed work";
// bible/03-World/Town-Shapes.md GATE-ROADS).
//  - EVERY GATE ON ITS ROAD (world/road/gateRoads.js, the terrain kernel's): from the town's nearest street inside, through
//    the gate, out to the nearest road the painter laid - round every house, never over water or the wall, along the
//    town's own paving where it leads out; the painter's tiles and the town's paving kept as they lie.
//  - A GATE ON A STREET (world/townWalls.js gatesOnStreets): a wall on its outline moves each road's gate along it to where
//    a way in runs onto the town's paving before any house.
//  - THE GATES HANDED ON (world/townGates.js): a wall's gates, or a kept ring's (Daggerfall's, Beautiful Cities'), in the
//    pixel's tiles, with the tiles their roads may not cross; the pixel's build hands them to the kernel on its rect.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { layGateRoads, gateWay, GATE_ROAD, GATE_BLOCK } from '../../src/world/road/gateRoads.js';
import { gatesOnStreets, opensOntoStreet, townStreets, townHouses, townWall, standTownWall, setTownWallPaths, townWallBlockName, townWallCells, townWallGatesOf, wallPieces, gateOpening, GATE_WAY, GATE_OPENING, GATE_ARMS_MERGE, WALL_MODELS } from '../../src/world/townWalls.js';
import { townGateRoads, blockGates } from '../../src/world/townGates.js';
import { gateFloorless } from '../../src/world/wallModels.js';
import { Arch3dFile } from '../../src/formats/arch3dFile.js';
import { dfMeshToModel } from '../../src/world/meshReader.js';
import { TOWN_OUTLINE_BLOCK, townOutlineBlockJson } from '../../src/world/townOutline.js';
import { DIR } from '../../src/world/road/roadNetwork.js';

const rd = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');
const D = 128, TD = 129;
const idx = (x, y) => x + y * D;
const tileOf = (i) => [i % D, Math.floor(i / D)];

/** A pixel's ground for the kernel's law: grass corners, no tile painted - and its painter's paths. */
function ground() {
  return { tilemap: new Uint8Array(D * D), paths: new Uint8Array(D * D), tileData: new Uint8Array(TD * TD).fill(2), blocked: new Uint8Array(D * D) };
}
/** Whether tile `i` is a road's: a tile the paths hold, or paving. */
const isRoad = (g, i) => !!g.paths[i] || [46, 47, 55].includes(g.tilemap[i] & 0x3f);
/** Whether a run of road tiles joins tile `from` to one `goal(i)` says. */
function joins(g, from, goal) {
  const road = (i) => isRoad(g, i);
  const seen = new Set([from]), stack = [from];
  while (stack.length) {
    const i = stack.pop();
    if (goal(i)) return true;
    const [x, y] = tileOf(i);
    for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) { const j = idx(x + dx, y + dy); if (x + dx >= 0 && y + dy >= 0 && x + dx < D && y + dy < D && !seen.has(j) && road(j)) { seen.add(j); stack.push(j); } }
  }
  return false;
}

test('GATE-ROADS the kernel\'s law: a gate in a wall is joined to the painter\'s road outside round a house, and to the town\'s street inside, its passage through the wall - every tile laid the road\'s own record, the paths holding it; never a house, the wall or water crossed; the painter\'s tiles and the town\'s paving kept as they lie (mutants: the passage uncarved; a house crossed; water crossed; the paving relaid; the paths unmarked)', () => {
  const g = ground();
  for (let x = 0; x < D; x++) { g.tilemap[idx(x, 20)] = 46 | 64; g.paths[idx(x, 20)] = 1; }   // the painter's road, turned
  for (let x = 0; x < D; x++) g.blocked[idx(x, 40)] = GATE_BLOCK.hard;   // the wall
  for (let y = 30; y <= 33; y++) for (let x = 58; x <= 70; x++) g.blocked[idx(x, y)] = GATE_BLOCK.hard;   // a house outside the gate
  for (let y = 46; y <= 80; y++) g.tilemap[idx(64, y)] = 46;   // the town's street
  const before = Uint8Array.from(g.tilemap);
  assert.equal(layGateRoads(g.tilemap, g.paths, g.tileData, { gates: [{ x: 64.5, y: 40.5, ox: 0, oy: -1 }], blocked: g.blocked }), 1);
  assert.ok(joins(g, idx(64, 46), (i) => i < 21 * D && i >= 20 * D), 'the town\'s street joined through the gate to the painter\'s road');
  let laid = 0;
  for (let i = 0; i < D * D; i++) {
    if (g.tilemap[i] === before[i]) continue;
    laid++;
    assert.equal(g.tilemap[i], 46, 'the road\'s own record, unturned');
    assert.equal(g.paths[i], 1, 'the paths hold it');
    assert.ok(g.blocked[i] !== GATE_BLOCK.hard || i === idx(64, 40), `no house nor the wall crossed but the gate's own tile (${tileOf(i)})`);
  }
  assert.ok(laid >= 22 && laid <= 60, `a road round the house, not a field of it (${laid})`);
  for (let x = 0; x < D; x++) assert.equal(g.tilemap[idx(x, 20)], 46 | 64, 'the painter\'s tiles kept, turned as it laid them');
  for (let y = 46; y <= 80; y++) { assert.equal(g.tilemap[idx(64, y)], 46); assert.equal(g.paths[idx(64, y)], 0, 'the town\'s paving its own'); }
  // water: a moat outside the wall - no road over it; with no way round, none laid
  const w = ground();
  for (let x = 0; x < D; x++) { w.tilemap[idx(x, 20)] = 46; w.paths[idx(x, 20)] = 1; w.blocked[idx(x, 40)] = GATE_BLOCK.hard; }
  for (let y = 33; y <= 36; y++) for (let x = 0; x < TD; x++) w.tileData[x + y * TD] = 0;
  const wb = Uint8Array.from(w.tilemap);
  assert.equal(layGateRoads(w.tilemap, w.paths, w.tileData, { gates: [{ x: 64.5, y: 40.5, ox: 0, oy: -1 }], blocked: w.blocked }), 0, 'a moat whole across: no road');
  assert.deepEqual(w.tilemap, wb, '...and nothing laid');
});

test('GATE-ROADS a gate no road comes near is laid on out the way it faces to an arm ahead within GATE_ROAD.far, and the next gate on to its road; the yards\' copies (no `far`) lay none; a diagonal way laid whole (mutants: the far pass unread, its reach, the next gate unjoined, the diagonal\'s corner)', () => {
  const walled = (far) => {
    const g = ground();
    for (let x = 0; x < 6; x++) { g.tilemap[idx(x, 10)] = 46; g.paths[idx(x, 10)] = 1; }   // an arm far off to the south-west
    for (let x = 0; x < D; x++) g.blocked[idx(x, 40)] = GATE_BLOCK.hard;   // the wall
    for (const x of [64, 124]) for (let y = 46; y <= 80; y++) g.tilemap[idx(x, y)] = 46;   // the town's streets to its two gates
    const gates = [{ x: 124.5, y: 40.5, ox: 0, oy: -1 }, { x: 64.5, y: 40.5, ox: 0, oy: -1 }];   // the far one first: past GATE_ROAD.far of the arm
    return { g, laid: layGateRoads(g.tilemap, g.paths, g.tileData, { gates, blocked: g.blocked }, null, { far }) };
  };
  const near = walled(false);
  assert.equal(near.laid, 0, 'no road within GATE_ROAD.reach, and no far pass: none');
  const { g, laid } = walled(true);
  assert.equal(laid, 2, 'both gates laid on');
  const arm = (i) => i >= idx(0, 10) && i <= idx(5, 10);
  assert.ok(joins(g, idx(64, 46), arm), 'the near gate on to the arm');
  assert.ok(joins(g, idx(124, 46), arm), 'the far gate on to the arm, by the near gate\'s road');
  for (let i = 0; i < D * D; i++) {
    if (!g.paths[i] || arm(i) || g.blocked[i] === GATE_BLOCK.hard) continue;
    const [x, y] = tileOf(i), side = [[1, 0], [-1, 0], [0, 1], [0, -1]].some(([dx, dy]) => isRoad(g, idx(x + dx, y + dy)));
    assert.ok(side, `(${x}, ${y}) beside another of its road's tiles, not at a corner alone`);
  }
});

test('GATE-ROADS a far gate\'s road heads out the way it faces: a road beside it along the wall never reached round the town, one ahead reached leaving the wall square, off the town\'s skirts (mutants: no road ahead asked; the skirts\' cost unread; the near pass not outward)', () => {
  const town = () => {
    const g = ground(), mask = new Uint8Array(D * D);
    for (let x = 0; x < D; x++) g.blocked[idx(x, 40)] = GATE_BLOCK.hard;   // the wall, the town north of it
    for (let y = 41; y < D; y++) for (let x = 0; x < D; x++) mask[idx(x, y)] = 1;
    for (let y = 46; y <= 80; y++) g.tilemap[idx(64, y)] = 46;   // the town's street to its gate
    return { g, mask, gates: [{ x: 64.5, y: 40.5, ox: 0, oy: -1 }] };
  };
  // a road beside the gate, just outside the wall to the west: behind its face, so no road round the wall to it
  const beside = town();
  for (let x = 28; x < 34; x++) for (const y of [36, 37]) { beside.g.tilemap[idx(x, y)] = 46; beside.g.paths[idx(x, y)] = 1; }   // within GATE_ROAD.reach
  assert.equal(layGateRoads(beside.g.tilemap, beside.g.paths, beside.g.tileData, { gates: beside.gates, blocked: beside.g.blocked }, beside.mask, { far: true }), 0, 'no road ahead: the gate keeps its passage alone');
  // a road ahead, off to one side: reached, and the road leaves the wall square before it turns
  const ahead = town();
  for (let x = 90; x < D; x++) { ahead.g.tilemap[idx(x, 8)] = 46; ahead.g.paths[idx(x, 8)] = 1; }
  assert.equal(layGateRoads(ahead.g.tilemap, ahead.g.paths, ahead.g.tileData, { gates: ahead.gates, blocked: ahead.g.blocked }, ahead.mask, { far: true }), 1);
  assert.ok(joins(ahead.g, idx(64, 39), (i) => tileOf(i)[1] === 8 && tileOf(i)[0] >= 90), 'the gate on to the road ahead');
  const square = (g) => {
    for (let i = 0; i < D * D; i++) {
      const [x, y] = tileOf(i);
      if (g.paths[i] && y >= 35 && y < 40) assert.ok(Math.abs(x - 64) <= 2, `(${x}, ${y}): square off the wall, never along it`);
    }
  };
  square(ahead.g);
  // a road ahead but low, just past GATE_ROAD.ahead: the cheapest way runs along the skirts or cuts off them at a slant,
  // unless a tile within GATE_ROAD.clear of the town costs GATE_ROAD.hug times
  const low = town();
  for (let x = 100; x < D; x++) for (const y of [31, 32]) { low.g.tilemap[idx(x, y)] = 46; low.g.paths[idx(x, y)] = 1; }
  assert.equal(layGateRoads(low.g.tilemap, low.g.paths, low.g.tileData, { gates: low.gates, blocked: low.g.blocked }, low.mask, { far: true }), 1);
  assert.ok(joins(low.g, idx(64, 39), (i) => tileOf(i)[0] >= 100 && tileOf(i)[1] <= 32), 'the gate on to the low road');
  square(low.g);
});

test('GATE-ROADS a far gate\'s road through the town\'s farmland: along its street and lanes, the fields kept off, laid over the lanes in the kind of the road it meets - a road\'s paved, a track\'s one dirt tile wide, never widened (mutants: the lanes not walked; the road\'s kind unread; the track paved; the track widened)', () => {
  const farm = (goal) => {
    const g = ground(), mask = new Uint8Array(D * D);
    for (let x = 0; x < D; x++) g.blocked[idx(x, 40)] = GATE_BLOCK.hard;   // the wall, the town north of it
    for (let y = 25; y < D; y++) for (let x = 0; x < D; x++) mask[idx(x, y)] = 1;   // its ground past the wall too: the farmland
    for (let y = 25; y < 40; y++) for (let x = 40; x < 124; x++) g.blocked[idx(x, y)] = GATE_BLOCK.soft;   // its fields
    const lane = (x, y, rec = 11) => { g.tilemap[idx(x, y)] = rec; g.blocked[idx(x, y)] = 0; };   // a dirt-to-grass edge's art
    for (let y = 31; y < 40; y++) lane(64, y, 46);   // the gate's street out
    for (let x = 64; x <= 100; x++) if (x !== 80) lane(x, 30);   // a field's lane east, a tile of grass across it
    for (let y = 25; y < 40; y++) g.blocked[idx(80, y)] = 0;   // a grass baulk between two fields
    for (let y = 25; y < 30; y++) lane(100, y);   // and down to the farmland's edge
    for (let x = 96; x < D; x++) { g.tilemap[idx(x, 24)] = goal; g.paths[idx(x, 24)] = 1; }   // the road or the track past it
    const was = g.tilemap.slice();
    assert.equal(layGateRoads(g.tilemap, g.paths, g.tileData, { gates: [{ x: 64.5, y: 40.5, ox: 0, oy: -1 }], blocked: g.blocked }, mask, { far: true }), 1);
    assert.ok(joins(g, idx(64, 39), (i) => tileOf(i)[1] === 24), 'the gate on to the road');
    for (let y = 31; y < 40; y++) assert.equal(g.tilemap[idx(64, y)], 46, `(64, ${y}) the street as it lies`);
    for (let y = 25; y < 40; y++) for (let x = 40; x < 124; x++) if (g.blocked[idx(x, y)] === GATE_BLOCK.soft) assert.equal(g.tilemap[idx(x, y)], was[idx(x, y)], `(${x}, ${y}) a field kept`);
    return { g, was };
  };
  // a road met: the lanes and the baulk paved, the road's
  const road = farm(46);
  for (const [x, y] of [[70, 30], [80, 30], [99, 30], [100, 27]]) {
    assert.equal(road.g.tilemap[idx(x, y)], 46, `(${x}, ${y}) paved`);
    assert.equal(road.g.paths[idx(x, y)], 1, `(${x}, ${y}) the road's`);
  }
  // a track met: the same way a dirt track, one tile wide across the baulk
  const track = farm(10);
  for (const [x, y] of [[70, 30], [80, 30], [99, 30], [100, 27]]) {
    assert.equal(track.g.tilemap[idx(x, y)], 1, `(${x}, ${y}) a dirt tile`);
    assert.equal(track.g.paths[idx(x, y)], 1, `(${x}, ${y}) the track's`);
  }
  for (const y of [29, 31]) assert.equal(track.g.tilemap[idx(80, y)], track.was[idx(80, y)], `(80, ${y}) one wide`);
});

test('GATE-ROADS the opening: a gate\'s passage runs across its opening\'s width - an opening on a tile\'s edge opens onto both tiles, a tower before one the way through the other - and stops at water, never laying a tile of it (mutants: the opening\'s width unread; water walked)', () => {
  // a wall along row 61, its gate's opening's middle on the edge of columns 63 and 64; a tower before column 64 outside,
  // past the gate's floor
  const lay = (half, wetRow = -1) => {
    const g = ground();
    for (let x = 0; x < D; x++) { g.tilemap[idx(x, 90)] = 46; g.paths[idx(x, 90)] = 1; g.blocked[idx(x, 61)] = GATE_BLOCK.hard; if (wetRow >= 0) g.tilemap[idx(x, wetRow)] = 0xff; }
    for (let y = 63; y <= 66; y++) for (let x = 64; x <= 66; x++) g.blocked[idx(x, y)] = GATE_BLOCK.hard;
    const before = Uint8Array.from(g.tilemap), n = layGateRoads(g.tilemap, g.paths, g.tileData, { gates: [{ x: 64, y: 61.5, ox: 0, oy: 1, half }], blocked: g.blocked });
    return { g, before, n };
  };
  const { g, n } = lay(GATE_OPENING.half / 6.4);
  assert.equal(n, 1, 'through the open column');
  assert.ok(joins(g, idx(63, 61), (i) => tileOf(i)[1] === 90), 'the gate joined to the painter\'s road');
  for (let y = 63; y <= 66; y++) for (let x = 64; x <= 66; x++) assert.equal(g.paths[idx(x, y)], 0, `the tower's tiles not laid (${x}, ${y})`);
  assert.equal(lay(0).n, 0, 'its middle\'s line alone meets the tower: the width is the way');
  // a row of water just outside the wall, land past it: the passage stops at it, and nothing is laid
  const w = lay(GATE_OPENING.half / 6.4, 62);
  assert.equal(w.n, 0, 'water before the open ground: no road');
  assert.deepEqual(w.g.tilemap, w.before, 'and no tile of water laid');
});

test('GATE-ROADS the floor: every tile under a gate\'s floor is paved with its passage - its own towers\' beside the opening, which no line gets past, too - and none of them past the floor (mutants: the floor unpaved; its depth unread; its depth the passage\'s; the passage past it uncarved)', () => {
  // a wall along row 61 and its gate, the opening's middle mid column 64; its towers either side, columns 63 and 65, from
  // row 56 to 66 - no line along them gets through - and the town's street up to the gate
  const g = ground();
  for (let x = 0; x < D; x++) { g.tilemap[idx(x, 90)] = 46; g.paths[idx(x, 90)] = 1; g.blocked[idx(x, 61)] = GATE_BLOCK.hard; }
  for (const x of [63, 65]) for (let y = 56; y <= 66; y++) g.blocked[idx(x, y)] = GATE_BLOCK.hard;
  for (let y = 40; y <= 59; y++) g.tilemap[idx(64, y)] = 46;
  assert.equal(layGateRoads(g.tilemap, g.paths, g.tileData, { gates: [{ x: 64.5, y: 61.5, ox: 0, oy: 1, half: GATE_OPENING.half / 6.4 }], blocked: g.blocked }), 1);
  // the floor runs GATE_ROAD.floor either side of the wall's middle: rows 60 to 62
  for (let x = 63; x <= 65; x++) for (let y = 60; y <= 62; y++) {
    assert.equal(g.paths[idx(x, y)], 1, `the floor's tile laid (${x}, ${y})`);
    assert.equal(g.tilemap[idx(x, y)], 46, `the floor's tile a road's (${x}, ${y})`);
  }
  for (const x of [63, 65]) for (const y of [56, 57, 58, 59, 63, 64, 65, 66]) assert.equal(g.paths[idx(x, y)], 0, `a tower's tile past the floor not laid (${x}, ${y})`);
  // a wall five tiles thick, rows 59 to 63: past the floor the passage runs on through it to the open ground either side
  const thick = ground();
  for (let x = 0; x < D; x++) { thick.tilemap[idx(x, 90)] = 46; thick.paths[idx(x, 90)] = 1; for (let y = 59; y <= 63; y++) thick.blocked[idx(x, y)] = GATE_BLOCK.hard; }
  for (let y = 40; y <= 58; y++) thick.tilemap[idx(64, y)] = 46;
  assert.equal(layGateRoads(thick.tilemap, thick.paths, thick.tileData, { gates: [{ x: 64.5, y: 61.5, ox: 0, oy: 1, half: GATE_OPENING.half / 6.4 }], blocked: thick.blocked }), 1);
  for (let y = 59; y <= 63; y++) assert.equal(thick.paths[idx(64, y)], 1, `the passage through the thick wall (64, ${y})`);
  assert.ok(joins(thick, idx(64, 58), (i) => tileOf(i)[1] === 90), 'the street joined through it to the painter\'s road');
});

test('GATE-ROADS a gate with no way out at all (water before it): with `far` its floor is still paved under the arch and its way in laid, no tile of the water touched; the yards\' copies lay none; and a wet tile beside the opening under the floor keeps its water (mutants: the blocked gate unpaved; the floor over water)', () => {
  const lay = (far) => {
    const g = ground();
    for (let x = 0; x < D; x++) { g.blocked[idx(x, 61)] = GATE_BLOCK.hard; g.tilemap[idx(x, 63)] = 0xff; }   // the wall, a moat just outside it
    for (let y = 40; y <= 59; y++) g.tilemap[idx(64, y)] = 46;   // the town's street
    g.tilemap[idx(65, 62)] = 0xff;   // a puddle of the moat beside the opening, under the floor's edge
    const before = Uint8Array.from(g.tilemap);
    const laid = layGateRoads(g.tilemap, g.paths, g.tileData, { gates: [{ x: 64.5, y: 61.5, ox: 0, oy: 1, half: GATE_OPENING.half / 6.4 }], blocked: g.blocked }, null, { far });
    return { g, before, laid };
  };
  const copy = lay(false);
  assert.deepEqual(copy.g.tilemap, copy.before, 'the yards\' copies: nothing laid');
  const { g, laid } = lay(true);
  assert.equal(laid, 0, 'no road given');
  for (const x of [63, 64]) for (const y of [61, 62]) assert.equal(g.paths[idx(x, y)], 1, `its floor paved (${x}, ${y})`);
  assert.ok(joins(g, idx(64, 61), (i) => i === idx(64, 59)), 'in to the town\'s street');
  for (let x = 0; x < D; x++) assert.equal(g.tilemap[idx(x, 63)], 0xff, `the moat kept (${x})`);
  assert.equal(g.tilemap[idx(65, 62)], 0xff, 'the puddle under the floor\'s edge kept');
  assert.equal(g.paths[idx(65, 62)], 0);
});

test('GATE-ROADS a gate no road reaches at all keeps its passage: with `far`, paved through the wall, at its mouth and in to the town\'s street, no way out laid and no road counted; the yards\' copies lay none (mutants: the passage not kept; kept on the yards\' copies; counted as a road; its mouth left out)', () => {
  const walled = (far) => {
    const g = ground();
    for (let x = 0; x < D; x++) g.blocked[idx(x, 40)] = GATE_BLOCK.hard;   // the wall, and no road anywhere
    for (let y = 46; y <= 80; y++) g.tilemap[idx(64, y)] = 46;   // the town's street to its gate
    const before = Uint8Array.from(g.tilemap);
    const laid = layGateRoads(g.tilemap, g.paths, g.tileData, { gates: [{ x: 64.5, y: 40.5, ox: 0, oy: -1, half: GATE_OPENING.half / 6.4 }], blocked: g.blocked }, null, { far });
    return { g, before, laid };
  };
  const copy = walled(false);
  assert.equal(copy.laid, 0);
  assert.deepEqual(copy.g.tilemap, copy.before, 'the yards\' copies: nothing laid');
  const { g, laid } = walled(true);
  assert.equal(laid, 0, 'no road given');
  for (let x = 63; x <= 65; x++) for (const y of [39, 40, 41]) assert.equal(g.paths[idx(x, y)], 1, `its passage and its mouth paved (${x}, ${y})`);
  assert.ok(joins(g, idx(64, 39), (i) => i === idx(64, 46)), 'its mouth joined in to the town\'s street');
  for (let i = 0; i < D * D; i++) if (g.paths[i]) assert.ok(tileOf(i)[1] >= 39 && tileOf(i)[1] <= 45, `nothing laid out past its mouth (${tileOf(i)})`);
});

test('GATE-ROADS the gate drawn without its floor: the gate model\'s faces on the ground left out of a copy, its counts matched - a face only touching the ground kept, a picture with nothing left gone; any other model, or a gate with no floor, the very mesh; the archive\'s own untouched (mutants: the floor kept; every model floorless; the shut gate floored; the counts unmatched; a face touching the ground taken)', () => {
  const face = (...ys) => ({ points: ys.map((y, k) => ({ x: k, y, z: k * 2, u: 0, v: 0 })) });
  const sub = (archive, record, ...planes) => ({ textureArchive: archive, textureRecord: record, totalTriangles: planes.reduce((n, f) => n + f.points.length - 2, 0), planes });
  const mesh = (...subs) => ({ objectId: 446, totalVertices: subs.reduce((n, q) => n + q.planes.reduce((m, f) => m + f.points.length, 0), 0), totalTriangles: subs.reduce((n, q) => n + q.totalTriangles, 0), subMeshes: subs });
  const floor = face(0, 0, 0, 0), side = face(0, -40, -40, 0), lintel = face(-200, -200, -200, -200, -200);
  const m = mesh(sub(317, 2, floor), sub(317, 0, side, face(0, 0, 0)), sub(321, 4, lintel));
  const before = JSON.stringify(m), out = gateFloorless(446, m);
  assert.notEqual(out, m, 'a copy');
  assert.equal(JSON.stringify(m), before, 'the archive\'s own untouched');
  assert.deepEqual(out.subMeshes.map((q) => [q.textureArchive, q.textureRecord, q.planes.length, q.totalTriangles]), [[317, 0, 1, 2], [321, 4, 1, 3]], 'the floor\'s picture gone with it, a face only touching the ground kept');
  assert.equal(out.totalVertices, 4 + 5, 'its points counted again');
  assert.equal(out.totalTriangles, 2 + 3, 'its triangles counted again');
  assert.equal(gateFloorless(445, m), m, 'a length of wall the very mesh');
  assert.deepEqual(gateFloorless(WALL_MODELS.shut, m).subMeshes.length, 2, 'the gate shut by night drawn without its floor too');
  const none = mesh(sub(317, 0, side));
  assert.equal(gateFloorless(446, none), none, 'a gate with no floor the very mesh');
  assert.equal(gateFloorless(446, null), null);
  if (!HAVE) return;
  // Daggerfall's own gate: its one face on the ground (the opening's floor) gone, every other kept
  const arch = new Arch3dFile(); arch.load(new Uint8Array(readFileSync(join(ARENA2, 'ARCH3D.BSA'))));
  const raw = arch.getMesh(arch.getRecordIndex(WALL_MODELS.gate)), drawn = gateFloorless(WALL_MODELS.gate, raw);
  const faces = (q) => q.subMeshes.flatMap((x) => x.planes);
  assert.equal(faces(raw).length - faces(drawn).length, 1, 'one face less');
  assert.ok(!faces(drawn).some((f) => f.points.every((p) => p.y === 0)), 'no face on the ground');
  assert.equal(drawn.totalVertices, faces(drawn).reduce((n, f) => n + f.points.length, 0));
  assert.equal(drawn.totalTriangles, drawn.subMeshes.reduce((n, x) => n + x.totalTriangles, 0));
  const model = dfMeshToModel(drawn, () => ({ width: 64, height: 64 }));
  assert.equal(model.positions.length, drawn.totalVertices * 3, 'built whole');
  assert.equal(model.indices.length, drawn.totalTriangles * 3);
});

test('GATE-ROADS the way: the cheapest within GATE_ROAD.reach - along the town\'s paving where it leads out, round a model or a flat where the way round is short, straight where it can; none past the reach (mutants: the reach unread; the paving\'s cost; a flat\'s cost; the turn unread; a corner cut past a house)', () => {
  const free = () => 1;
  // straight where it can: a way 10 tiles south runs one column
  const s = gateWay(idx(30, 40), free, (i) => tileOf(i)[1] === 30);
  assert.ok(s.every((i) => tileOf(i)[0] === 30), 'straight down its column');
  // a goal 10 rows down and 6 over: every order of six diagonal and four straight steps is as short - the turn's cost
  // takes the one with a single bend
  const bent = gateWay(idx(30, 40), free, (i) => i === idx(36, 30)), steps = bent.slice(1).map((i, k) => i - bent[k]);
  assert.equal(steps.filter((d, k) => k && d !== steps[k - 1]).length, 1, 'one bend, not a zigzag');
  // the reach: a goal 41 tiles away is none
  assert.equal(gateWay(idx(30, 80), free, (i) => tileOf(i)[1] === 80 - Math.ceil(GATE_ROAD.reach) - 1), null);
  assert.ok(gateWay(idx(30, 80), free, (i) => tileOf(i)[1] === 80 - Math.floor(GATE_ROAD.reach) + 1), 'inside it, one');
  // a corner never cut between two houses touching at it
  const blockedAt = new Set([idx(31, 40), idx(30, 39)]);
  const corner = gateWay(idx(30, 40), (i) => (blockedAt.has(i) ? Infinity : 1), (i) => i === idx(31, 39));
  assert.ok(corner.length > 2, 'round the corner, not through it');
  // the town's paving out of its gate is the way: a street running out on the diagonal, the road along it
  const g = ground();
  for (let x = 0; x < D; x++) { g.tilemap[idx(x, 10)] = 46; g.paths[idx(x, 10)] = 1; g.blocked[idx(x, 40)] = GATE_BLOCK.hard; }
  for (let k = 0; k < 20; k++) g.tilemap[idx(64 + k, 37 - k)] = 46;   // the town's street out to the east
  layGateRoads(g.tilemap, g.paths, g.tileData, { gates: [{ x: 64.5, y: 40.5, ox: 0, oy: -1 }], blocked: g.blocked });
  let fresh = 0;
  for (let i = 0; i < D * D; i++) if (g.paths[i] && tileOf(i)[1] > 10) fresh++;
  assert.ok(fresh <= 20, `the road along the street, a short join at its end (${fresh} tiles laid)`);
  assert.ok(joins(g, idx(64, 37), (i) => tileOf(i)[1] === 10), 'joined');
  // a field of flats: the way round them when it is short
  const f = ground();
  for (let x = 0; x < D; x++) { f.tilemap[idx(x, 20)] = 46; f.paths[idx(x, 20)] = 1; f.blocked[idx(x, 40)] = GATE_BLOCK.hard; }
  for (let y = 25; y <= 35; y++) for (let x = 62; x <= 66; x++) f.blocked[idx(x, y)] = GATE_BLOCK.soft;
  layGateRoads(f.tilemap, f.paths, f.tileData, { gates: [{ x: 64.5, y: 40.5, ox: 0, oy: -1 }], blocked: f.blocked });
  for (let i = 0; i < D * D; i++) if (f.blocked[i] === GATE_BLOCK.soft) assert.equal(f.paths[i], 0, `round the flats (${tileOf(i)})`);
  assert.ok(GATE_ROAD.flat > 1 && GATE_ROAD.paved < 1 && GATE_ROAD.turn > 0);
});

/** A round town's line (counter-clockwise, metres) about (102.4, 102.4), radius 90, and its tiles: houses within 72 m but
 *  a street running in along bearing PHI (its paving the tiles within 4 m of its line, 20 to 76 m out). */
const PHI = Math.PI / 2 - 0.3;
function streetTown() {
  const W = 32, H = 32, pts = Array.from({ length: 720 }, (_, i) => /** @type {[number, number]} */ ([102.4 + 90 * Math.cos((2 * Math.PI * i) / 720), 102.4 + 90 * Math.sin((2 * Math.PI * i) / 720)]));
  const off = (x, y) => { const dx = x - 102.4, dy = y - 102.4, along = dx * Math.cos(PHI) + dy * Math.sin(PHI); return { along, aside: Math.abs(-dx * Math.sin(PHI) + dy * Math.cos(PHI)) }; };
  const houses = new Uint8Array(W * 4 * H * 4), streets = new Uint8Array(W * H);
  for (let cy = 0; cy < H * 4; cy++) for (let cx = 0; cx < W * 4; cx++) {
    const x = (cx + 0.5) * 1.6, y = (cy + 0.5) * 1.6, o = off(x, y);
    if (Math.hypot(x - 102.4, y - 102.4) < 72 && !(o.aside < 5 && o.along > 0)) houses[cy * W * 4 + cx] = 1;
  }
  for (let ty = 0; ty < H; ty++) for (let tx = 0; tx < W; tx++) { const o = off((tx + 0.5) * 6.4, (ty + 0.5) * 6.4); if (o.aside < 4 && o.along > 20 && o.along < 76) streets[ty * W + tx] = 1; }
  return { pts, town: { W, H, houses, streets } };
}

test('GATE-ROADS a gate on a street: a road\'s crossing moved along its wall, within GATE_WAY.reach, to the nearest point whose way in runs onto the town\'s paving before any house; one with no street near kept; two roads to one street one gate (mutants: the slide unread; the way\'s width unread; the paving\'s run unread; the reach unread; the merge dropped)', () => {
  const { pts, town } = streetTown();
  const north = /** @type {[number, number]} */ ([102.4, 192.4]);
  assert.equal(opensOntoStreet(north, [0, -1], town), false, 'the road\'s crossing faces houses');
  const [g] = gatesOnStreets(pts, [north], town);
  const want = [102.4 + 90 * Math.cos(PHI), 102.4 + 90 * Math.sin(PHI)];
  assert.ok(Math.hypot(g[0] - want[0], g[1] - want[1]) < 5, `moved along the wall to the street's end (${g.map((v) => v.toFixed(1))} for ${want.map((v) => v.toFixed(1))})`);
  const n = [102.4 - g[0], 102.4 - g[1]].map((v, _, a) => v / Math.hypot(...a));
  assert.ok(opensOntoStreet(g, /** @type {[number, number]} */ (n), town), 'and opens onto it');
  // a crossing on the far side: no street within reach - kept where its road comes in
  const south = /** @type {[number, number]} */ ([102.4, 12.4]);
  assert.deepEqual(gatesOnStreets(pts, [south], town), [south]);
  // two roads either side of the street: one gate
  const a = /** @type {[number, number]} */ ([102.4 + 90 * Math.cos(PHI + 0.25), 102.4 + 90 * Math.sin(PHI + 0.25)]), b = /** @type {[number, number]} */ ([102.4 + 90 * Math.cos(PHI - 0.25), 102.4 + 90 * Math.sin(PHI - 0.25)]);
  assert.equal(gatesOnStreets(pts, [a, b], town).length, 1, `merged within ${GATE_ARMS_MERGE} m`);
  // the paving's run: a tile of it and then a house is no street; two tiles of it are
  const lane = (paved) => { const W = 4, H = 5, houses = new Uint8Array(W * 4 * H * 4), streets = new Uint8Array(W * H); for (let t = 1; t <= paved; t++) streets[t * W + 1] = 1; for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) houses[((paved + 1) * 4 + r) * W * 4 + 4 + c] = 1; return { W, H, houses, streets }; };
  assert.deepEqual([opensOntoStreet([9.6, 0], [0, 1], lane(1)), opensOntoStreet([9.6, 0], [0, 1], lane(2))], [false, true]);
  // the way's width: a house a metre beside its middle stands in it
  const tight = lane(3); for (let r = 4; r < 16; r++) tight.houses[r * 16 + 7] = 1;
  assert.equal(opensOntoStreet([9.6, 0], [0, 1], tight), false, 'a house within the way\'s half width');
  assert.deepEqual({ ...GATE_WAY, reach: Math.round(GATE_WAY.reach * 10) / 10 }, { reach: 76.8, half: 2, depth: 48, paved: 12.8 }, 'three lengths of wall either way; a cart\'s way; two tiles of paving');
});

test('GATE-ROADS the gate\'s opening: its middle 3.185 m along the model\'s -x from its origin, 9.73 m wide (ARCH3D 446\'s floor face, x -8.05 to 1.68 m); a wall on its outline stands each gate\'s opening on its point, not its length\'s middle (mutants: the opening at the origin; the line\'s gate unshifted; the shift the wrong way)', () => {
  assert.deepEqual(GATE_OPENING, { along: -3.185, half: 4.865 });
  assert.ok(Math.abs(GATE_OPENING.along - (-8.05 + 1.68) / 2) < 1e-9 && Math.abs(GATE_OPENING.half - (1.68 + 8.05) / 2) < 1e-9, 'the floor face\'s middle and half width');
  // the model's +x is a piece's (out[1], -out[0]) (townWallModel), so a north-facing gate's opening lies to its west
  assert.deepEqual(gateOpening({ at: [100, 50], out: [0, 1] }).at, [100 - 3.185, 50]);
  assert.deepEqual(gateOpening({ at: [100, 50], out: [0, -1] }).at, [100 + 3.185, 50]);
  // a round wall's gates on four crossings: each opening on its crossing (within its chord's sag), its length's middle not
  const pts = Array.from({ length: 64 }, (_, k) => /** @type {[number, number]} */ ([200 + 150 * Math.cos((k / 64) * 2 * Math.PI), 200 + 150 * Math.sin((k / 64) * 2 * Math.PI)]));
  const crossings = /** @type {Array<[number, number]>} */ ([[350, 200], [200, 350], [50, 200], [200, 50]]);
  const gates = wallPieces(pts, [200, 200], crossings, { onLine: true }).filter((p) => p.model === WALL_MODELS.gate);
  assert.equal(gates.length, 4);
  for (const q of crossings) {
    const g = gates.find((p) => Math.hypot(gateOpening(p).at[0] - q[0], gateOpening(p).at[1] - q[1]) < 1);
    assert.ok(g, `an opening on ${q}`);
    assert.ok(Math.hypot(g.at[0] - q[0], g.at[1] - q[1]) > 3, 'its length\'s middle off it, the opening\'s offset');
  }
});

test('GATE-ROADS a town\'s streets and houses off its blocks: the ground tiles Daggerfall paves (46, 47, 55) in the town\'s tile frame, a house\'s and a wall\'s town-map bytes in its cells - its ground flats aside (mutants: the row unflipped; the flats a house)', () => {
  const gt = Array.from({ length: 16 }, (_, tx) => Array.from({ length: 16 }, (_, r) => ({ textureRecord: tx === 3 && r === 0 ? 46 : tx === 5 && r === 15 ? 55 : 2 })));
  const am = new Uint8Array(4096); am[0] = 7; am[63 * 64 + 1] = 0xfb;
  const s = townStreets(1, 1, () => ({ fldHeader: { groundData: { groundTiles: gt } } }));
  assert.deepEqual([...s.keys()].filter((i) => s[i]), [5, 15 * 16 + 3], 'a block\'s ground tile (tx, 15 - ty)');
  const h = townHouses(1, 1, () => ({ fldHeader: { autoMapData: am } }));
  assert.deepEqual([...h.keys()].filter((i) => h[i]), [63 * 64], 'the town map\'s row r the cell row 63 - r; a ground flat none');
});

/** A location of 3 x 3 blocks whose ring kept (a town mod's, Daggerfall's): `gates` [x, z, rotation, bx, by, own] - a
 *  subrecord in block (bx, by), its gate model turned by `own` on it; a house in the middle block; a flat in another. */
function ringTown(gates) {
  const names = ['A.RMB', 'B.RMB', 'C.RMB', 'D.RMB', 'H.RMB', 'E.RMB', 'F.RMB', 'G.RMB', 'I.RMB'];
  const house = new Uint8Array(4096); for (let r = 20; r < 40; r++) for (let c = 20; c < 40; c++) house[r * 64 + c] = 9;
  const rmb = (name) => {
    const k = names.indexOf(name), bx = k % 3, by = Math.floor(k / 3);
    const subRecords = gates.filter((q) => q[3] === bx && q[4] === by).map(([x, z, rot, , , own = 0]) => ({ xPos: x, zPos: z, yRotation: rot, exterior: { block3dObjectRecords: [{ modelIdNum: WALL_MODELS.gate, xPos: 0, zPos: 0, yRotation: own }] } }));
    return { fldHeader: { autoMapData: name === 'H.RMB' ? house : null }, subRecords, misc3dObjectRecords: [], miscFlatObjectRecords: name === 'B.RMB' ? [{ xPos: 1024, zPos: -2048 }] : [] };
  };
  const loc = { mapTableData: { mapId: 1 }, exterior: { exteriorData: { width: 3, height: 3, blockNames: names } } };
  const maps = { getRmbBlockName: (l, bx, by) => names[by * 3 + bx] };
  const blocks = { checkName: (n) => n, getBlockIndex: (n) => names.indexOf(n), getBlock: (i) => ({ rmbBlock: rmb(names[i]) }) };
  return { loc, maps, blocks };
}

test('GATE-ROADS the gates handed on: a kept ring\'s gate models\' openings in the pixel\'s tiles, facing out by their subrecord\'s turn and their own, with the opening\'s half width; its houses hard, its flats soft; a capital none, a town with no gate none (mutants: the turn unread; the model\'s own turn unread; the origin unshifted; the houses unmarked; the flats hard)', () => {
  const { loc, maps, blocks } = ringTown([[2048, 3584, 0, 1, 0], [2048, 512, 1024, 1, 2]]);
  const gr = townGateRoads(loc, maps, blocks);
  const o = 40;   // (128 - 3 x 16) / 2
  assert.equal(gr.gates.length, 2);
  const [s, n] = gr.gates;
  const A = GATE_OPENING.along, r2 = (v) => Math.round(v * 100) / 100;
  assert.ok(Math.abs(s.x - (o + (153.6 + A) / 6.4)) < 1e-9 && Math.abs(s.y - (o + 12.8 / 6.4)) < 1e-9 && Math.abs(s.ox) < 1e-9 && s.oy === 1, `a gate in the south block, unturned - its opening west of its origin: ${JSON.stringify(s)}`);
  assert.ok(Math.abs(n.oy + 1) < 1e-9 && Math.abs(n.ox) < 1e-9, 'half turned: facing the other way');
  assert.equal(s.half, GATE_OPENING.half / 6.4, 'the opening\'s half width, in tiles');
  assert.deepEqual(blockGates(3, 3, (bx, by) => blocks.getBlock(by * 3 + bx).rmbBlock).map((g) => g.at.map(r2)), [[153.6 + A, 12.8], [153.6 - A, 294.4]].map((a) => a.map(r2)));
  const own = ringTown([[2048, 2048, 0, 1, 1, 512]]).blocks, [q] = blockGates(3, 3, (bx, by) => own.getBlock(by * 3 + bx).rmbBlock);
  assert.ok(Math.abs(q.out[0] + 1) < 1e-9 && Math.abs(q.out[1]) < 1e-9, `the model turned a quarter on its subrecord: facing west (${q.out})`);
  // the house's cells (block (1, 1), rows 20-39 and columns 20-39) its tiles hard; the flat soft
  const hard = [...gr.blocked.keys()].filter((i) => gr.blocked[i] === GATE_BLOCK.hard).map(tileOf);
  assert.ok(hard.length === 25 && hard.every(([x, y]) => x >= o + 21 && x <= o + 25 && y >= o + 22 && y <= o + 26), `the house's tiles (${hard.length})`);
  const soft = [...gr.blocked.keys()].filter((i) => gr.blocked[i] === GATE_BLOCK.soft).map(tileOf);
  assert.deepEqual(soft, [[o + 16 + 4, o + 8]], 'the flat\'s own tile');
  assert.equal(townGateRoads({ ...loc, capital: { k: 1 } }, maps, blocks), null, 'a capital: its own approaches');
  assert.equal(townGateRoads(ringTown([]).loc, ringTown([]).maps, ringTown([]).blocks), null, 'no gate, no roads');
});

test('GATE-ROADS a wall on its outline hands its gates\' openings as it stands them, and its cells hard; a wall still waiting for its roads hands none (mutants: the wall unread; the wall\'s openings unread; the fabric off the origin; the wall\'s cells unmarked; the wait ignored)', () => {
  const houses = new Uint8Array(4096);
  for (let r = 8; r < 56; r++) for (let c = 8; c < 56; c++) houses[r * 64 + c] = 5;
  const served = { 'H.RMB': { rmbBlock: { fldHeader: { autoMapData: houses }, misc3dObjectRecords: [], miscFlatObjectRecords: [], subRecords: [] } } };
  const template = ['WALLAA02.RMB', 'WALLAA10.RMB', 'WALLAA03.RMB', 'WALLAA07.RMB', 'H.RMB', 'WALLAA05.RMB', 'WALLAA00.RMB', 'WALLAA08.RMB', 'WALLAA01.RMB'];
  const make = (serial, px) => {
    const mapId = ((0xa7 << 20) | serial) >>> 0;
    return { mapTableData: { mapId, longitude: px * 128, latitude: (499 - 200) * 128 }, exterior: { exteriorData: { width: 3, height: 3, blockNames: [townWallBlockName(mapId), ...template.slice(1).map((n) => (n === 'H.RMB' ? n : TOWN_OUTLINE_BLOCK))] } }, outline: { kept: 1, left: 8, walled: true } };
  };
  const maps = { getRmbBlockName: (l, bx, by) => l.exterior.exteriorData.blockNames[by * 3 + bx] };
  const blocks = { checkName: (n) => n, getBlockIndex: (n) => (served[n] ? 0 : -1), getBlock: () => served['H.RMB'] };
  try {
    setTownWallPaths((px) => (px === 301 ? null : { roads: DIR.E | DIR.W, tracks: 0, curved: false }));
    const loc = make(610001, 300);
    const wall = standTownWall(loc, template, (n) => served[n] ?? null, townOutlineBlockJson);
    const gr = townGateRoads(loc, maps, blocks);
    const want = wall.pieces.filter((p) => p.model === WALL_MODELS.gate).map(gateOpening).map((p) => ({ x: 40 + p.at[0] / 6.4, y: 40 + p.at[1] / 6.4, ox: p.out[0], oy: p.out[1], half: GATE_OPENING.half / 6.4 }));
    assert.deepEqual(gr.gates, want, 'the wall\'s own gates\' openings, in the pixel\'s tiles');
    assert.deepEqual(townWallGatesOf(loc), wall.pieces.filter((p) => p.model === WALL_MODELS.gate).map(gateOpening), 'and the town\'s fabric its main streets off the same openings');
    const cells = townWallCells(wall, 3, 3);
    for (let cy = 0; cy < 192; cy += 3) for (let cx = 0; cx < 192; cx += 3) if (cells[cy * 192 + cx]) assert.equal(gr.blocked[40 + Math.floor(cx / 4) + (40 + Math.floor(cy / 4)) * D], GATE_BLOCK.hard, 'the wall hard');
    const waiting = make(610002, 301);
    standTownWall(waiting, template, (n) => served[n] ?? null, townOutlineBlockJson);
    assert.equal(townGateRoads(waiting, maps, blocks), null, 'its roads not known: none (its pixel is built again when they land)');
  } finally { setTownWallPaths(null); }
});

test('GATE-ROADS the wiring: the pixel\'s build hands the town\'s gates on its rect, and the kernel lays their roads after the painter and its smoothing - Basic Roads\' tiles and the ground\'s heights their own; the worker\'s reach under world/ (mutants: the gates never handed; the roads never laid; laid before the painter)', () => {
  assert.match(rd('src/scenes/pixelBuild.js'), /\n {4}if \(groundLocation\) locationRect = setLocationTiles\(groundLocation, maps, blocks, seedTilemap\);\n {4}if \(locationRect\) locationRect\.gateRoads = townGateRoads\(groundLocation, maps, blocks\);/);
  const gen = rd('src/world/terrain/terrainGen.js');
  const paint = gen.indexOf('paintRoads(tileData, tilemap'), smooth = gen.indexOf('if (roads.smooth !== false && classic) smoothRoadHeights('), lay = gen.indexOf('layGateRoads(tilemap, paths, tileData, locationRect.gateRoads, locationRect.mask, { far: true })');   // on the town's ground, every gate on to a road
  assert.ok(paint > 0 && smooth > paint && lay > smooth, 'after the painter and its smoothing');
  assert.match(gen, /\n {4}if \(hasLocation && locationRect\?\.gateRoads\) layGateRoads\(tilemap, paths, tileData, locationRect\.gateRoads, locationRect\.mask, \{ far: true \}\);/);
  assert.match(gen, /\n {4}if \(was && locationRect\?\.gateRoads\) layGateRoads\(was\.tilemap, was\.paths, was\.tileData, locationRect\.gateRoads, locationRect\.mask\);/, 'the yards\' copies keep the roads they had');
  assert.doesNotMatch(rd('src/world/road/gateRoads.js'), /from '\.\.\/\.\.\/(scenes|render|ui|systems)\//, 'the worker\'s: no scene, renderer or system');
});

// ── WITH ARENA2: the freeware's cities ──────────────────────────
const ARENA2 = process.env.ARENA2_PATH;
const HAVE = !!ARENA2 && ['BLOCKS.BSA', 'MAPS.BSA', 'WOODS.WLD'].every((f) => existsSync(join(ARENA2, f)));
test('GATE-ROADS with ARENA2: online the Bay\'s walled cities keep Beautiful Cities\' rings - every sixth one\'s gates joined to the painter\'s roads, nine in ten where one in seven were; walled on their outline (the packs off) their gates on streets where a sixth were; past the Bay every sixth city\'s every gate on the road; the gate model\'s floor its opening (mutants: the roads never laid; the slide unread)', { skip: HAVE ? false : 'ARENA2_PATH not set', timeout: 900_000 }, async () => {
  // the gate model's opening (GATE_OPENING): its floor face, every point at the ground, x -8.05 to 1.68 m of its frame
  const arch = new Arch3dFile(); arch.load(new Uint8Array(readFileSync(join(ARENA2, 'ARCH3D.BSA'))));
  const floor = arch.getMesh(arch.getRecordIndex(WALL_MODELS.gate)).subMeshes.flatMap((m) => m.planes).filter((f) => f.points.every((q) => q.y === 0));
  const xs = floor.flatMap((f) => f.points.map((q) => q.x / 40)), x0 = Math.min(...xs), x1 = Math.max(...xs);
  assert.ok(floor.length === 1 && Math.abs(x0 - (GATE_OPENING.along - GATE_OPENING.half)) < 0.01 && Math.abs(x1 - (GATE_OPENING.along + GATE_OPENING.half)) < 0.01, `one floor face, ${x0} to ${x1} m`);
  const { wallBayCity } = await import('../../src/world/townOutline.js');
  const { BlocksFile } = await import('../../src/formats/blocksFile.js');
  const { MapsFile } = await import('../../src/formats/mapsFile.js');
  const { isWallCarrier } = await import('../../src/world/townShape.js');
  const roadsB = new Uint8Array(readFileSync(new URL('../../vendor/roads-hazelnut/roadData.bytes', import.meta.url)));
  const tracksB = new Uint8Array(readFileSync(new URL('../../vendor/roads-hazelnut/trackData.bytes', import.meta.url)));
  const pixelOf = (loc) => ({ px: Math.trunc(loc.mapTableData.longitude / 128), py: 499 - Math.trunc(loc.mapTableData.latitude / 128) });
  // the packs off, first (the sweep puts both packs on the world-data door for the rest of the process): the Bay's cities
  // walled on their outline, their gates where their roads come in and onto a street
  const blocks = new BlocksFile(); blocks.load(new Uint8Array(readFileSync(join(ARENA2, 'BLOCKS.BSA'))));
  const maps = new MapsFile(); maps.load(...['MAPS.BSA', 'CLIMATE.PAK', 'POLITIC.PAK'].map((f) => new Uint8Array(readFileSync(join(ARENA2, f))))); maps.autoDiscard = false;
  const rmbOf = (n) => (isWallCarrier(n) || n === TOWN_OUTLINE_BLOCK ? null : blocks.getBlockByName(n)?.rmbBlock ?? null);
  let gates = 0, onStreet = 0, crossings = 0, crossingOnStreet = 0;
  for (let r = 0; r < 62; r++) {
    const reg = maps.getRegion(r);
    for (let l = 0; reg && l < reg.locationCount; l += 3) {
      const loc = maps.getLocation(r, l);
      if (!loc?.exterior?.exteriorData?.blockNames?.some((x) => /^WALLAA/.test(x)) || !wallBayCity(loc, maps, blocks)) continue;
      const { px, py } = pixelOf(loc), i = py * 1000 + px, ed = loc.exterior.exteriorData, w = ed.width, h = ed.height;
      const wall = townWall(loc, ed.wallTook, rmbOf, { roads: roadsB[i], tracks: tracksB[i], curved: false });
      const at = (bx, by) => rmbOf(ed.blockNames[by * w + bx]), town = { W: w * 16, H: h * 16, houses: townHouses(w, h, at), streets: townStreets(w, h, at) };
      for (const g of wall.pieces.filter((q) => q.model === WALL_MODELS.gate).map(gateOpening)) { gates++; if (opensOntoStreet(g.at, [-g.out[0], -g.out[1]], town)) onStreet++; }
      const L = wall.line;
      for (const q of wall.roads) {
        let k = 0, best = Infinity;
        L.forEach((p, j) => { const d = Math.hypot(p[0] - q[0], p[1] - q[1]); if (d < best) { best = d; k = j; } });
        const a = L[(k + L.length - 1) % L.length], c = L[(k + 1) % L.length], len = Math.hypot(c[0] - a[0], c[1] - a[1]);
        crossings++; if (opensOntoStreet(q, [-(c[1] - a[1]) / len, (c[0] - a[0]) / len], town)) crossingOnStreet++;
      }
    }
  }
  assert.ok(gates > 400 && onStreet / gates > 0.85 && crossingOnStreet / crossings < 0.25, `the packs off: ${onStreet} of ${gates} gates on a street, where ${crossingOnStreet} of ${crossings} crossings were`);
  const { openSweep, sweepClone, ROADS_EVERY_WAY } = await import('../../tools/townBoardsSweep.mjs');
  const { setLocationTiles } = await import('../../src/world/terrain/terrainTiles.js');
  const { generatePixelTerrain } = await import('../../src/world/terrain/terrainGen.js');
  const sw = await openSweep(ARENA2);
  const lay = (loc, px, py, roads, tracks, gates) => { const tm = new Uint8Array(D * D), rect = setLocationTiles(loc, sw.maps, sw.blocks, tm); if (gates) rect.gateRoads = gates; return generatePixelTerrain({ woods: sw.woodsOf(), px, py, tilemap: tm, locationRect: rect, hasLocation: true, climateType: 0, roads: { roads, tracks, smooth: true } }); };
  // a gate on the road: a road's tile just outside its opening (across its width) joined to the painter's
  const onRoad = (job, painter, g) => {
    const g2 = { tilemap: job.tilemap, paths: job.paths }, h = g.half / 2;
    for (let t = 1; t <= 3.5; t += 0.5) for (const j of [0, -h, h]) {
      const x = Math.floor(g.x + g.ox * t - g.oy * j), y = Math.floor(g.y + g.oy * t + g.ox * j);
      if (x >= 0 && y >= 0 && x < D && y < D && isRoad(g2, idx(x, y)) && joins(g2, idx(x, y), (i) => painter[i] === 1)) return true;
    }
    return false;
  };
  const tally = (cities, roadsOf) => {
    const n = { gates: 0, before: 0, after: 0 };
    for (const loc of cities) {
      const { px, py } = pixelOf(loc), [roads, tracks] = roadsOf(px, py), gr = townGateRoads(loc, sw.maps, sw.blocks);
      if (!gr) continue;
      const plain = lay(loc, px, py, roads, tracks, null), laid = lay(loc, px, py, roads, tracks, gr);
      if (!plain.paths) continue;
      for (const g of gr.gates) { n.gates++; if (onRoad(plain, plain.paths, g)) n.before++; if (onRoad(laid, plain.paths, g)) n.after++; }
    }
    return n;
  };
  // the Bay as online stands it: Beautiful Cities' rings kept, their gates the mod's
  const bay = sw.rows.filter((l) => l.exterior?.exteriorData?.blockNames?.some((x) => /^WALLAA/.test(x))).filter((_, k) => k % 6 === 0);
  for (const loc of bay) assert.equal(wallBayCity(loc, sw.maps, sw.blocks), false, `${loc.name}: Beautiful Cities' ring kept`);
  const b = tally(bay, () => [roadsB, tracksB]);
  assert.ok(b.gates > 250 && b.after > b.gates * 0.9 && b.before / b.gates < 0.2, `the Bay's gates on the road: ${b.before} of ${b.gates} before, ${b.after} now (a gate with no road in reach opens onto the land)`);
  // past the Bay: every sixth city template, walled on its outline, a road every way
  setTownWallPaths(() => ({ roads: ROADS_EVERY_WAY, tracks: 0, curved: false }));
  try {
    const past = [];
    for (let j = 0; j < sw.templates['city-state'].length; j += 6) { const loc = sweepClone(sw, 'city-state', j); if (loc.outline?.walled) past.push(loc); }
    const p = tally(past, (px, py) => { const r = new Uint8Array(1000 * 500); r[py * 1000 + px] = ROADS_EVERY_WAY; return [r, new Uint8Array(1000 * 500)]; });
    assert.ok(p.gates > 300 && p.after === p.gates && p.before / p.gates < 0.6, `past the Bay: ${p.before} of ${p.gates} before, ${p.after} now`);
  } finally { setTownWallPaths(null); }
});
