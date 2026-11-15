// The body of a cell under GS_CELL_PACE (game-server/src/cellPace.js, fieldBody.js): held to its character's own pace
// on what its record holds to carry it, a journey's pace counted only while one the server let go runs
// (seatTrip.js, the page's `trip` word: src/scenes/gsTripTell.js), a fall the ground's, a wagon's rider carried by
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
import { tripPaceOf, readGsTrip, TRIP_SAY_MS, TRIP_HOLD_MS } from '../../src/net/gsTripLaw.js';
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

test('cell pace: the page’s trip word counts in a cell for a seat alive and free, until it says 1, its while ends, or it fights', () => {
  assert.deepEqual([tripPaceOf(1), tripPaceOf(59.5), tripPaceOf(500), tripPaceOf(NaN)], [1, 60, STEP_PACE_MAX, 1]);
  assert.deepEqual([readGsTrip({ t: 'trip', r: 60 }), readGsTrip({ t: 'trip', r: 0 }), readGsTrip({ t: 'trip', r: 1.5 }), readGsTrip({ t: 'trip', r: 101 })], [{ r: 60 }, null, null, null]);
  const lines = [];
  const carry = carryIn({});
  const seat = { name: 'Rae', roomKey: CELL, events: { carry }, vitals: { dead: false }, shadow: { held: () => false }, log: (l) => lines.push(l) };
  const rooms = new Map([[CELL, { level: { field: true } }], ['dungeon:m1', { level: {} }]]);
  assert.equal(tripFrame(rooms, seat, { t: 'trip', r: 60 }, 0), true);
  assert.deepEqual([tripPace(seat, 1000), carry.walk.r], [60, 60], 'kept on the character’s carries');
  assert.equal(tripPace(seat, TRIP_HOLD_MS + 1), 1, 'its while is over unless said again');
  tripFrame(rooms, seat, { t: 'trip', r: 60 }, 20_000);
  assert.equal(tripPace(seat, 20_001), 60);
  tripFrame(rooms, seat, { t: 'trip', r: 1 }, 21_000);
  assert.equal(tripPace(seat, 21_001), 1, 'the page said it ended');
  // a fight's frame ends it
  for (const kind of TRIP_ENDS) {
    tripFrame(rooms, seat, { t: 'trip', r: 60 }, 22_000);
    tripActed(seat, kind);
    assert.equal(tripPace(seat, 22_001), 1, kind);
  }
  tripFrame(rooms, seat, { t: 'trip', r: 60 }, 22_000);
  tripActed(seat, 'in');
  assert.equal(tripPace(seat, 22_001), 60, 'a step is no fight');
  // past the room's most, a dead seat, a held one and a room with walls
  assert.equal(tripPace({ ...seat, roomKey: 'interior:m1.1' }, 22_001), paceCapOf('interior:m1.1'));
  seat.vitals.dead = true;
  assert.equal(tripPace(seat, 22_001), 1);
  assert.equal(tripRefused(rooms.get(CELL), seat, 0), 'dead');
  seat.vitals.dead = false;
  seat.shadow.held = () => true;
  assert.equal(tripRefused(rooms.get(CELL), seat, 0), 'held');
  seat.shadow.held = () => false;
  assert.equal(tripRefused(rooms.get('dungeon:m1'), { ...seat, roomKey: 'dungeon:m1' }, 0), 'room');
  tripFrame(rooms, { ...seat, roomKey: 'dungeon:m1', events: { carry: {} } }, { t: 'trip', r: 60 }, 0);
  tripFrame(rooms, { ...seat, roomKey: 'dungeon:m1', events: { carry: {} } }, { t: 'trip', r: 60 }, 0);
  assert.deepEqual(lines, ['trip: Rae in dungeon:m1 said a journey at x60: refused, room', 'trip: Rae in dungeon:m1 said a journey at x60: refused, room'], 'once a journey, on each holder');
  assert.equal(tripFrame(rooms, seat, { t: 'trip', r: 'x' }, 0), false, 'a malformed frame');
  // it goes with the character over a cell's edge, on the thread's clock
  tripFrame(rooms, seat, { t: 'trip', r: 60 }, 30_000);
  const moved = carryIn(JSON.parse(JSON.stringify(carryOut(carry, 500))), 700);
  assert.deepEqual(moved.walk, { r: 60, until: 30_000 + TRIP_HOLD_MS - 200 });
});

test('cell pace: the page tells its journey’s pace at once as it rises, again each while, the top of a while, and 1 the moment it is over', () => {
  let t = 0;
  let scale = 1;
  const tell = createTripTell({ now: () => t, scale: () => scale });
  const sent = [];
  const send = (f) => (sent.push(f.r), true);
  tell.pump(send);
  assert.deepEqual(sent, [], 'no journey, nothing said');
  scale = 60;
  tell.pump(send);
  t = 100;
  tell.pump(send);
  assert.deepEqual(sent, [60], 'at once, and once');
  scale = 5;
  t = 2000;
  tell.pump(send);
  t = TRIP_SAY_MS + 1;
  tell.pump(send);
  assert.deepEqual(sent, [60, 5], 'again each while, as it runs then');
  scale = 1;
  t += 100;
  tell.pump(send);
  assert.equal(sent.at(-1), 1, 'the end at once');
  t += TRIP_SAY_MS;
  tell.pump(send);
  t += TRIP_SAY_MS;
  tell.pump(send);
  assert.deepEqual(sent, [60, 5, 1], 'over: said once');
  // a new room's seat hears a journey that runs at once
  scale = 100;
  tell.pump(send);
  tell.welcome();
  tell.pump(send);
  assert.deepEqual(sent, [60, 5, 1, 100, 100]);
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
