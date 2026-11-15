// The body of a cell under GS_CELL_PACE (game-server/src/cellPace.js, fieldBody.js): held to its character's own pace
// on what its record holds to carry it, a journey's pace counted only along the line its page named, at the pace the
// server decides (seatTrip.js, journeyGround.js; the page's `trip` word: src/scenes/gsTripTell.js), a fall the ground's, a wagon's rider carried by
// the body beside it, and a long placement standing on a cause alone: the far pixel of a journey the judge let go
// (placeCause.js journeyTo), or an anchor laid outdoors (src/scenes/gsMarkTell.js). The bots on the real wire are in
// test/tooling/playtour_cellpace.test.js.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { FieldBody, FIELD_HOLD_S, FIELD_PLACE_M, FIELD_SAY_MS, fieldMps } from '../../game-server/src/fieldBody.js';
import { CELL_PACE, CELL_PACE_LAWS, cellPaceFromEnv, carriersOf, ownCeiling, noteBoats } from '../../game-server/src/cellPace.js';
import { tripFrame, tripPace, tripActed, tripRefused, TRIP_ENDS } from '../../game-server/src/seatTrip.js';
import { PlaceCauses, JOURNEY_LAND_MS, JOURNEY_EDGE_M } from '../../game-server/src/placeCause.js';
import { carryOut, carryIn } from '../../game-server/src/seatEvents.js';
import { seatWord, SEAT_WORDS } from '../../game-server/src/seatWords.js';
import { stockSheet } from '../../game-server/src/character.js';
import { readGsTrip, TRIP_POINTS_MAX, TRIP_AHEAD_M, JOURNEY_LANE_M } from '../../src/net/gsTripLaw.js';
import { groundPace, TOWN_EDGE_M } from '../../game-server/src/journeyGround.js';
import { JOURNEY_FOE_PACE } from '../../src/systems/travel/travelThreat.js';
import { ROAD_PACE_MAX, OPEN_PACE_MAX } from '../../src/systems/travel/travelPace.js';
import { TOWN_PACE_MAX } from '../../src/systems/travel/townWalk.js';
import { LOCATION_TYPES, longitudeLatitudeToMapPixel } from '../../src/formats/mapsFile.js';
import { locationWorldRect } from '../../src/world/streamingWorld.js';
import { existsSync } from 'node:fs';
import { createTripTell } from '../../src/scenes/gsTripTell.js';
import { createMarkTell, MARK_HERE_M } from '../../src/scenes/gsMarkTell.js';
import { WORLD_CONTEXT } from '../../src/systems/teleportAnchor.js';
import { STEP_MPS, STEP_PACE_MAX, STEP_SLACK_M, STEP_UNITS_PER_M, stepCeilings } from '../../src/net/realm/stepLaw.js';
import { paceCapOf } from '../../src/net/realm/paceLaw.js';
import { paceOfSheet } from '../../src/systems/sheetPace.js';
import { TRANSPORT_HORSE_TEMPLATE } from '../../src/systems/inventorySession.js';
import { PIXEL_UNITS } from '../../src/net/wire.js';

const CELL = 'world:12,27';
const M = PIXEL_UNITS / STEP_UNITS_PER_M;
/** A pixel of the cell, and a point in it in the cell's frame (the world's metres, z against the map's rows). */
const PX = [100, 440];
const IN_PX = [PX[0] * M + 300, 0, (499 - PX[1]) * M + 300];
const TICK_S = 0.05;
const ARENA2 = process.env.ARENA2_PATH;
const ARENA2_SKIP = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;

/** The rect of the first village of the Bay's maps, in world natives. */
function villageRect(maps) {
  for (let region = 0; region < maps.regionCount; region++) {
    const rows = maps.getRegion(region)?.mapTable ?? [];
    for (let i = 0; i < rows.length; i++) {
      if (rows[i].locationType !== LOCATION_TYPES.TownVillage) continue;
      const at = longitudeLatitudeToMapPixel(rows[i].longitude, rows[i].latitude);
      const location = maps.getLocation(region, i);
      if (location?.exterior?.exteriorData) return locationWorldRect(location, at.x, at.y);
    }
  }
  return null;
}

/** A cell's body under law `law`, its sheet `sheet`, with causes and a line log, at the cell's point `at`. */
function body({ law = 'own', sheet = null, at = IN_PX, causes = true, trip = () => 1, peers = () => [] } = {}) {
  const b = new FieldBody({ level: { roomKey: CELL, field: true } });
  const lines = [];
  Object.assign(b, { cellPace: law, sheetOf: () => sheet, tripOf: trip, peersOf: peers, said: (l) => lines.push(l), placeLaw: 'on' });
  if (causes) b.causes = new PlaceCauses({ level: { roomKey: CELL, field: true }, room: CELL, carry: {} });
  b.lines = lines;
  b.t = 1000;
  b.push({ frames: [[TICK_S, 0, 0, 1, 0, 0]], pos: [...at], anchor: true, at: b.t });
  b.step(b.t);
  return b;
}
/** `secs` of batches each SIM tick, the page's body moving `mps` metres a second along x and `dy` down a batch. */
function run(b, mps, secs, { dy = 0, dz = 0 } = {}) {
  const from = b.motor.pos.slice();
  let page = b.told.pos.slice();
  for (let s = 0; s < secs; s += TICK_S) {
    b.t += TICK_S * 1000;
    page = [page[0] + mps * TICK_S, page[1] + dy, page[2] + dz];
    b.push({ frames: [[TICK_S / 3, 0, 0, 1, 0, 0], [TICK_S / 3, 0, 0, 1, 0, 0], [TICK_S / 3, 0, 0, 1, 0, 0]], pos: page.slice(), at: b.t });
    b.step(b.t);
  }
  return { went: b.motor.pos[0] - from[0], page, short: Math.hypot(page[0] - b.motor.pos[0], page[2] - b.motor.pos[2]) };
}

test('cell pace: the law is named by GS_CELL_PACE, journey unset; own reads the character’s pace on the carriers its record holds', () => {
  assert.deepEqual([[...CELL_PACE_LAWS], CELL_PACE], [['journey', 'log', 'own'], cellPaceFromEnv(process.env.GS_CELL_PACE)]);
  assert.equal(cellPaceFromEnv(undefined), 'journey', 'the default is today’s law');
  assert.throws(() => cellPaceFromEnv('fast'));
  const sheet = stockSheet();
  const top = stepCeilings(paceOfSheet(sheet));
  assert.deepEqual(carriersOf(sheet), { ride: false, wing: false });
  assert.deepEqual(ownCeiling(sheet), { mps: top.foot, up: top.up });
  // a horse in its pack rides
  sheet.items.push({ group: 'Transportation', templateIndex: TRANSPORT_HORSE_TEMPLATE, name: 'Horse' });
  assert.equal(ownCeiling(sheet).mps, top.ride);
  // a boat its save placed flies, as the relay's law judges a deck
  const sailor = stockSheet();
  noteBoats(sailor, { modData: { 'come-sail-away': { placedBoats: [{ id: 1 }] } } });
  assert.equal(ownCeiling(sailor).mps, STEP_MPS.wing);
  assert.equal(ownCeiling(null).mps, STEP_MPS.foot, 'no sheet: the game’s top on foot');
});

test('cell pace: under own a walk is taken whole, a motor three times its pace is held to it, and a fall costs nothing', () => {
  const sheet = stockSheet();
  const mps = ownCeiling(sheet).mps;
  const walk = body({ sheet });
  const w = run(walk, mps * 0.95, 4);
  assert.ok(w.short < 0.5, `a walk at its pace stands where it says: ${w.short}`);
  assert.equal(walk.far, 0);
  // the speed-cell motor: three times as far as its frames carry a body of its pace
  const fast = body({ sheet });
  const f = run(fast, mps * 3, 4);
  assert.ok(f.went <= mps * 4 + mps * FIELD_HOLD_S + STEP_SLACK_M + 1, `held to its own pace: ${f.went.toFixed(1)} m in 4 s at ${mps.toFixed(2)} m/s`);
  assert.ok(f.short > mps * 4, 'and stands well short of the page');
  assert.ok(fast.far > 0);
  // the journey law believes the same motor whole
  const old = body({ law: 'journey', sheet });
  assert.ok(run(old, mps * 3, 4).short < 1, 'today’s law');
  // a fall off a cliff: 40 m down in two seconds, walking on
  const fall = body({ sheet, at: [IN_PX[0], 40, IN_PX[2]] });
  const d = run(fall, mps * 0.9, 2, { dy: -40 / (2 / TICK_S) });
  assert.ok(d.short < 0.5 && Math.abs(fall.motor.pos[1] - d.page[1]) < 1e-6, `the fall is the ground's: ${fall.motor.pos} against ${d.page}`);
  // a body that stood still a while has the seconds the network held its frames back, as a replayed one has
  const still = body({ sheet });
  still.t += 2000;
  still.step(still.t);
  assert.ok(run(still, mps, 1).short < 0.5);
  // a page whose frames say a second went by each tick is held to the seconds the clock let go
  const liar = body({ sheet });
  let p = liar.told.pos.slice();
  for (let k = 0; k < 40; k++) {
    liar.t += TICK_S * 1000;
    p = [p[0] + mps, p[1], p[2]];
    liar.push({ frames: [[1, 0, 0, 1, 0, 0]], pos: p.slice(), at: liar.t });
    liar.step(liar.t);
  }
  assert.ok(liar.motor.pos[0] - IN_PX[0] < mps * 3 + STEP_SLACK_M, `held to the clock: ${liar.motor.pos[0] - IN_PX[0]}`);
});

test('cell pace: a journey the server let go counts its pace, and none past it; the log law moves as journey and says what own would hold', () => {
  const sheet = stockSheet();
  const mps = ownCeiling(sheet).mps;
  let pace = 60;
  const on = body({ sheet, trip: () => pace });
  assert.ok(run(on, mps * 55, 3).short < 1, 'a journey at x60');
  pace = 1;
  const after = run(on, mps * 55, 1);
  assert.ok(after.went < mps * 55 * 0.1, `the journey over, its pace is gone: ${after.went.toFixed(1)} m`);
  // the log law: the body as journey moves it, and a line said at most each FIELD_SAY_MS
  const log = body({ law: 'log', sheet });
  assert.ok(run(log, mps * 3, 12).short < 1, 'moved as the journey law moves it');
  assert.ok(log.dry.held > 0 && log.far === 0);
  const said = log.lines.filter((l) => /^its own pace would hold it: a step of [\d.]+ m with [\d.]+ m allowed at [\d.]+ m\/s, \d+ batches so far$/.test(l));
  assert.ok(said.length >= 1 && said.length <= Math.ceil(12_000 / FIELD_SAY_MS) + 1, log.lines.join('\n'));
  assert.match(log.summary(), /, \d+ its own pace would hold$/);
  assert.equal(fieldMps(null, CELL), STEP_MPS.wing * STEP_PACE_MAX, 'the journey law’s bound is unchanged');
});

test('cell pace: a wagon’s rider is carried by the body it sits beside; a mate on a journey elsewhere carries nobody', () => {
  const sheet = stockSheet();
  const mps = ownCeiling(sheet).mps;
  const peers = [];
  const driver = body({ sheet, trip: () => 60, peers: () => peers });
  const rider = body({ sheet, at: [IN_PX[0], 0, IN_PX[2] + 2], peers: () => peers });
  const far = body({ sheet, at: [IN_PX[0], 0, IN_PX[2] + 200], peers: () => peers });
  driver.trail = rider.trail = far.trail = null;
  const trailOf = (b) => {
    const seen = [];
    b.trail = { note: (at, pos) => seen.push({ at, feet: [pos[0], pos[1], pos[2]] }), seen: (at) => seen.findLast((s) => s.at <= at) ?? seen[0] ?? null };
  };
  for (const b of [driver, rider, far]) trailOf(b);
  peers.push({ shadow: driver }, { shadow: rider }, { shadow: far });
  const start = [driver.motor.pos[0], rider.motor.pos[0], far.motor.pos[0]];
  for (let s = 0; s < 3; s += TICK_S) {
    const t = driver.t + TICK_S * 1000;
    for (const b of [driver, rider, far]) {
      b.t = t;
      const p = b.told.pos;
      b.push({ frames: [[TICK_S, 0, 0, 1, 0, 0]], pos: [p[0] + mps * 50 * TICK_S, p[1], p[2]], at: t });
      b.step(t);
    }
  }
  const went = [driver.motor.pos[0] - start[0], rider.motor.pos[0] - start[1], far.motor.pos[0] - start[2]];
  assert.ok(went[0] > mps * 50 * 2.9, `the driver on its journey: ${went[0]}`);
  assert.ok(went[1] > mps * 50 * 2.9, `its rider beside it, carried: ${went[1]}`);
  assert.ok(went[2] < mps * 3 + mps * FIELD_HOLD_S + STEP_SLACK_M + 1, `a mate 200 m off at the journey's pace is held to its own: ${went[2]}`);
});

test('cell pace: a long placement stands on a cause: the far pixel of a journey the judge let go, once; under on one with none is held', () => {
  const sheet = stockSheet();
  const b = body({ sheet });
  const there = [PX[0] * M + 700, 0, (499 - PX[1]) * M + 700];
  b.t += 100;
  b.push({ frames: [[TICK_S, 0, 0, 0, 0, 0]], pos: there, anchor: true, at: b.t });
  b.step(b.t);
  assert.ok(Math.hypot(b.motor.pos[0] - there[0], b.motor.pos[2] - there[2]) > FIELD_PLACE_M, 'no cause: held');
  assert.equal(b.uncaused, 1);
  // the judge let a journey go to this pixel: the landing is its end
  const c = body({ sheet });
  assert.equal(c.causes.journeyTo(PX, c.t), true);
  c.t += 100;
  c.push({ frames: [[TICK_S, 0, 0, 0, 0, 0]], pos: there, anchor: true, at: c.t });
  c.step(c.t);
  assert.deepEqual([Math.round(c.motor.pos[0]), Math.round(c.motor.pos[2]), c.uncaused, c.caused], [Math.round(there[0]), Math.round(there[2]), 0, 1]);
  // once, in its pixel and its edge, within its while; a room with walls takes none
  const p = new PlaceCauses({ level: { roomKey: CELL, field: true }, room: CELL });
  p.journeyTo(PX, 0);
  assert.equal(p.of([PX[0] * M - JOURNEY_EDGE_M - 1, 0, there[2]], 0, 1), null, 'past its edge');
  assert.equal(p.of([PX[0] * M - 400, 0, there[2]], 0, 1), null, 'nor in the next pixel');
  assert.equal(p.of(there, 0, JOURNEY_LAND_MS + 1), null, 'past its while');
  assert.equal(p.of(there, 0, 1), 'journey');
  assert.equal(p.of(there, 0, 2), null, 'once');
  assert.equal(new PlaceCauses({ level: { roomKey: 'dungeon:m1' } }).journeyTo(PX, 0), false);
});

test('cell pace: a journey named in a cell runs from the body along its line, and ends at the page’s word, a fight or a death', () => {
  const line = [[IN_PX[0] + 500, IN_PX[2]]];
  assert.deepEqual(readGsTrip({ t: 'trip', w: line }), { w: line, f: JOURNEY_FOE_PACE }, 'the near-enemies pace its default');
  assert.deepEqual(readGsTrip({ t: 'trip' }), { w: null, f: JOURNEY_FOE_PACE }, 'a frame with no line ends it');
  const bad = [{ w: [] }, { w: [[1, NaN]] }, { w: [[1, 2, 3]] }, { w: Array(TRIP_POINTS_MAX + 1).fill([1, 2]) }, { w: line, f: 7 }, { w: [[1e8, 0]] }, { w: 'x' }];
  assert.deepEqual(bad.map((f) => readGsTrip({ t: 'trip', ...f })), bad.map(() => null));
  const lines = [];
  const carry = carryIn({});
  const shadow = { held: () => false, anchored: true, motor: { pos: [...IN_PX] } };
  const seat = { name: 'Rae', roomKey: CELL, events: { carry }, vitals: { dead: false }, shadow, log: (l) => lines.push(l) };
  const room = { level: { field: true, maps: null } };
  const rooms = new Map([[CELL, room], ['dungeon:m1', { level: {} }]]);
  assert.equal(tripFrame(rooms, seat, { t: 'trip', w: line, f: 20 }), true);
  assert.deepEqual(carry.walk, { line: [[IN_PX[0], IN_PX[2]], ...line], f: 20 }, 'from where the server’s body stands, on the character’s carries');
  const on = [IN_PX[0] + 100, 0, IN_PX[2] + 10];
  const pace = (to = on, from = IN_PX) => tripPace(seat, room, 0, from, to);
  assert.equal(pace(), groundPace(null, [on[0], on[2]]), 'on its line, at the ground’s pace');
  assert.equal(pace([IN_PX[0] + 100, 0, IN_PX[2] + JOURNEY_LANE_M + 1]), 1, 'a step that ends off its line is the character’s own');
  assert.equal(pace([IN_PX[0] + 500 + JOURNEY_LANE_M + 1, 0, IN_PX[2]]), 1, 'and one past its end');
  // the page's end, a fight's frame, a death and a hold
  tripFrame(rooms, seat, { t: 'trip' });
  assert.equal(pace(), 1, 'the page said it ended');
  for (const kind of TRIP_ENDS) {
    tripFrame(rooms, seat, { t: 'trip', w: line });
    tripActed(seat, kind);
    assert.equal(pace(), 1, kind);
  }
  tripFrame(rooms, seat, { t: 'trip', w: line });
  tripActed(seat, 'in');
  assert.ok(pace() > 1, 'a step is no fight');
  shadow.held = () => true;
  assert.equal(pace(), 1, 'a body the server holds paralysed walks at no pace');
  shadow.held = () => false;
  seat.vitals.dead = true;
  assert.deepEqual([pace(), tripRefused(room, seat)], [1, 'dead']);
  seat.vitals.dead = false;
  assert.equal(tripPace({ ...seat, roomKey: 'interior:m1.1' }, room, 0, IN_PX, on), Math.min(groundPace(null, [on[0], on[2]]), paceCapOf('interior:m1.1')), 'no more than the room’s most');
  // a room with walls takes none, said once a journey on each holder; a malformed frame closes the socket
  const walled = { ...seat, roomKey: 'dungeon:m1', events: { carry: {} } };
  tripFrame(rooms, walled, { t: 'trip', w: line });
  tripFrame(rooms, walled, { t: 'trip', w: line });
  assert.deepEqual([walled.events.carry.walk, lines], [null, ['trip: Rae in dungeon:m1 named a journey: refused, room']]);
  assert.equal(tripFrame(rooms, seat, { t: 'trip', w: 'x' }), false);
  // it goes with the character over a cell's edge
  tripFrame(rooms, seat, { t: 'trip', w: line, f: 60 });
  assert.deepEqual(carryIn(JSON.parse(JSON.stringify(carryOut(carry, 500))), 700).walk, carry.walk);
});

test('cell pace: the server decides a journey’s pace: a road’s, the open ground’s, a village’s streets’, past the Bay a road’s; the held foes alerted to the seat slow it to the pace its player set', { skip: ARENA2_SKIP }, async () => {
  const { loadGameFiles } = await import('../../game-server/src/levels.js');
  const maps = loadGameFiles(ARENA2).maps;
  // a straight run of road three pixels long in world:12,27 (vendor/roads-hazelnut), and 200 m off it
  const road = [(203 * PIXEL_UNITS + PIXEL_UNITS / 2) / STEP_UNITS_PER_M, ((499 - 442) * PIXEL_UNITS + PIXEL_UNITS / 2) / STEP_UNITS_PER_M];
  assert.equal(groundPace(maps, road), ROAD_PACE_MAX);
  assert.equal(groundPace(maps, [road[0] + 1500, road[1]]), ROAD_PACE_MAX);
  assert.equal(groundPace(maps, [road[0], road[1] + 200]), OPEN_PACE_MAX);
  assert.equal(groundPace(maps, [-100_000, 50]), ROAD_PACE_MAX, 'past the Bay the server holds no roads');
  // a village's own ground: its streets' pace inside its edge, the ground's at it
  const town = villageRect(maps);
  const mid = [(town.minX + town.maxX) / 2 / STEP_UNITS_PER_M, (town.minZ + town.maxZ) / 2 / STEP_UNITS_PER_M];
  assert.equal(groundPace(maps, mid), TOWN_PACE_MAX);
  assert.notEqual(groundPace(maps, [town.minX / STEP_UNITS_PER_M + TOWN_EDGE_M - 1, mid[1]]), TOWN_PACE_MAX, 'at its edge, the ground’s');
  // a journey along the road, a foe of the server's alerted to the seat 30 m ahead within its sight
  const seat = { name: 'Rae', roomKey: CELL, events: { carry: carryIn({}) }, vitals: { dead: false }, shadow: { held: () => false, anchored: true, motor: { pos: [road[0], 0, road[1]] } }, sheet: stockSheet() };
  const foe = { dead: false, target: seat, ai: { feet: [road[0] + 30, 0, road[1]], isHostile: true, detected: true, giveUpTimer: 0, sightRadius: 60 } };
  const room = { level: { field: true, maps }, foes: { foes: [foe] } };
  const rooms = new Map([[CELL, room]]);
  const from = [road[0], 0, road[1]];
  const step = [road[0] + 1, 0, road[1]];
  const ahead = [[road[0] + 1500, road[1]]];
  tripFrame(rooms, seat, { t: 'trip', w: ahead });
  assert.equal(tripPace(seat, room, 0, from, step), JOURNEY_FOE_PACE, 'held to the near-enemies pace');
  tripFrame(rooms, seat, { t: 'trip', w: ahead, f: 100 });
  assert.equal(tripPace(seat, room, 0, from, step), Math.min(ROAD_PACE_MAX, paceCapOf(CELL)), 'its player set x100 near enemies, on a road');
  tripFrame(rooms, seat, { t: 'trip', w: ahead });
  foe.target = { name: 'another' };
  assert.equal(tripPace(seat, room, 0, from, step), ROAD_PACE_MAX, 'a foe on another seat holds nothing');
  foe.target = seat;
  foe.ai.detected = false;
  assert.equal(tripPace(seat, room, 0, from, step), ROAD_PACE_MAX, 'nor one that has not noticed it');
  foe.ai.detected = true;
  foe.ai.feet = [road[0] - 400, 0, road[1]];
  assert.equal(tripPace(seat, room, 0, from, step), ROAD_PACE_MAX, 'nor one behind, the way leading off');
  foe.ai.feet = [road[0] + 300, 0, road[1]];
  const eased = tripPace(seat, room, 0, from, step);
  assert.ok(eased > JOURNEY_FOE_PACE && eased < ROAD_PACE_MAX, `one farther ahead eases it down: x${eased}`);
});

test('cell pace: a body follows its journey’s line at the server’s pace; a step off it, or past its pace, is held to its own', () => {
  const sheet = stockSheet();
  const mps = ownCeiling(sheet).mps;
  const seat = { name: 'Rae', roomKey: CELL, events: { carry: carryIn({}) }, vitals: { dead: false }, sheet };
  const room = { level: { field: true, maps: null } };
  const rooms = new Map([[CELL, room]]);
  const walker = (line) => {
    const b = body({ sheet, trip: (at, from, to) => tripPace(seat, room, at, from, to) });
    seat.shadow = b;
    b.held = () => false;
    tripFrame(rooms, seat, { t: 'trip', w: line(b.motor.pos) });
    return b;
  };
  const pace = groundPace(null, [IN_PX[0], IN_PX[2]]);
  // along its line, at the ground's pace and a little under it
  const on = walker((p) => [[p[0] + 10_000, p[2]]]);
  assert.ok(run(on, mps * pace * 0.9, 2).short < 1, `along its line at x${pace}`);
  // the same line, its body faster than the ground lets it
  const past = walker((p) => [[p[0] + 100_000, p[2]]]);
  const r = run(past, mps * pace * 1.6, 2);
  assert.ok(r.short > mps * pace * 0.4, `past the server's pace it is held: ${r.short.toFixed(1)} m short`);
  // a line named one way, its body gone another: off the line is the character's own
  const off = walker((p) => [[p[0], p[2] + 10_000]]);
  const o = run(off, mps * pace * 0.5, 2);
  assert.ok(o.went < mps * 2 + JOURNEY_LANE_M + mps * FIELD_HOLD_S + STEP_SLACK_M + 1, `off its line: ${o.went.toFixed(1)} m`);
});

test('cell pace: the page names its autopilot’s way, or the heading its body moves along, again when it changes, and the end the moment its clock runs at 1', () => {
  let scale = 1;
  let pos = [1000, 0, 2000];
  let way = null;
  let foe = 5;
  const tell = createTripTell({ at: () => pos, scale: () => scale, line: () => way, foe: () => foe });
  const sent = [];
  const send = (f) => (sent.push(f), true);
  tell.pump(send);
  scale = 60;
  tell.pump(send);
  assert.deepEqual(sent, [], 'no journey, or one that has not moved and names no way: nothing said');
  // the autopilot's way, in world natives, named in the cell's metres
  way = [[48_000, 80_000], [52_000, 80_000]];
  tell.pump(send);
  tell.pump(send);
  assert.deepEqual(sent, [{ t: 'trip', w: [[1200, 2000], [1300, 2000]], f: 5 }], 'at once, and once');
  way = [[52_000, 80_000]];
  tell.pump(send);
  foe = 20;
  tell.pump(send);
  assert.deepEqual(sent.slice(1).map((f) => [f.w.length, f.f]), [[1, 5], [1, 20]], 'again as its way or its pace near enemies changes');
  // no autopilot: the heading it moves along, TRIP_AHEAD_M ahead
  way = null;
  pos = [1010, 0, 2000];
  tell.pump(send);
  assert.deepEqual(sent.at(-1).w, [[1010 + TRIP_AHEAD_M, 2000]]);
  const n = sent.length;
  pos = [1100, 0, 2001];
  tell.pump(send);
  assert.equal(sent.length, n, 'a heading kept is not said again');
  pos = [1150, 0, 2030];
  tell.pump(send);
  assert.equal(sent.length, n + 1, 'a heading turned is');
  // the clock at 1: the end, once; a new room's seat hears a journey that runs
  scale = 1;
  tell.pump(send);
  tell.pump(send);
  assert.deepEqual(sent.slice(n + 1), [{ t: 'trip' }]);
  scale = 60;
  way = [[48_000, 80_000]];
  tell.pump(send);
  tell.welcome();
  tell.pump(send);
  assert.equal(sent.length, n + 4);
  // out of a cell, the journey is over
  pos = null;
  tell.pump(send);
  assert.deepEqual(sent.at(-1), { t: 'trip' });
});

test('cell pace: an anchor laid outdoors where the body stands is told, as a dungeon’s is, and a judged journey reaches the seat’s room as a word', () => {
  const entity = { anchorPosition: null };
  const motor = { pos: [10, 0, 10] };
  const toWorld = (p) => [p[0] * STEP_UNITS_PER_M + 4_000_000, p[1], p[2] * STEP_UNITS_PER_M + 2_000_000];
  const sent = [];
  const tell = createMarkTell({ entity, motor, toWorld });
  const w = toWorld(motor.pos);
  entity.anchorPosition = { worldContext: WORLD_CONTEXT.Exterior, insideDungeon: false, insideBuilding: false, nativeX: w[0] + (MARK_HERE_M - 0.1) * STEP_UNITS_PER_M, nativeZ: w[2], y: 0 };
  tell.pump((f) => (sent.push(f), true));
  entity.anchorPosition = { worldContext: WORLD_CONTEXT.Exterior, insideDungeon: false, insideBuilding: false, nativeX: w[0] + 5 * STEP_UNITS_PER_M, nativeZ: w[2], y: 0 };
  tell.pump((f) => (sent.push(f), true));
  entity.anchorPosition = { worldContext: WORLD_CONTEXT.Interior, insideDungeon: false, insideBuilding: true, nativeX: w[0], nativeZ: w[2], y: 0 };
  tell.pump((f) => (sent.push(f), true));
  assert.deepEqual(sent, [{ t: 'mark' }], 'the one laid here, outdoors');
  // the main thread's word of a journey the judge let go
  assert.ok(SEAT_WORDS.includes('journey'));
  const causes = new PlaceCauses({ level: { roomKey: CELL, field: true }, room: CELL });
  const seat = { roomKey: CELL, shadow: { causes, clock: () => 5 } };
  assert.equal(seatWord(new Map(), seat, { k: 'journey', to: PX }), true);
  assert.equal(causes.journey.until, 5 + JOURNEY_LAND_MS);
  assert.equal(seatWord(new Map(), { ...seat, left: true }, { k: 'journey', to: PX }), false);
});
