// A building's room is measured a slice a frame, so the frame the player comes in does not freeze. The room it ends
// with is the one measured at once.
import test from 'node:test';
import assert from 'node:assert/strict';
import { tavernHall } from '../../lwRoom.mjs';
import { synthMap } from '../../lwRoads.mjs';
import { TripBook, createLivingBooks } from '../../../src/scenes/livingWorld/livingBooks.js';
import { CALENDAR_MPM } from '../../../src/systems/livingWorld/trips.js';
import { createLivingIndoors, soundRoom, INDOOR_HOLD_MIN } from '../../../src/scenes/livingWorld/livingIndoors.js';
import { createRoomMeasure, ROOM_SLICE_MS } from '../../../src/scenes/livingWorld/roomMeasure.js';
import { FRAME_RATES } from '../../../src/systems/frameRates.js';
import { BUILDING_TYPES } from '../../../src/world/buildingNames.js';
import { createRelations } from '../../../src/systems/livingWorld/relations.js';
import { DAY_MIN } from '../../../src/systems/livingWorld/dayPlan.js';

const EVENING = 100 * DAY_MIN + 1200;
/** What one look at the clock moves it on in these tests (ms): a step of the walk costs about this. */
const LOOK_MS = 1;

/** Run `work` with the frame's rates on and a clock that moves LOOK_MS a look. */
function atPlaysRates(work) {
  const realNow = performance.now;
  let ms = 0;
  performance.now = () => (ms += LOOK_MS);
  FRAME_RATES.on = true;
  try { return work(); } finally { FRAME_RATES.on = false; performance.now = realNow; }
}

/** The indoor layer in `hall`, with four people in the tavern all day. */
function tavernLayer(hall, more = {}) {
  const people = Array.from({ length: 4 }, (_, index) => ({ id: `L9.${index}`, name: `R${index}`, job: 'labourer', cls: null }));
  const town = {
    insideAt: () => people.map((res) => ({ res, e: { kind: 'tavern', t0: 0, t1: 1e12 } })),
    dayOf: (minutes) => Math.floor(minutes / DAY_MIN), talkBeat: () => null, lineCtx: () => ({}), typeOf: () => BUILDING_TYPES.Tavern,
    greetingFor: () => null, o: { relations: () => createRelations() },
  };
  const layer = createLivingIndoors({
    sprites: { sync() {}, persons: () => [], batches: () => [], clear() {} },
    building: () => ({ key: 7000, town }), collider: () => hall.collider, floorAt: hall.floorAt, origin: () => hall.landing, waysIn: () => [hall.landing],
    staticFeet: () => [], clock: () => EVENING, ready: () => true, ...more,
  });
  const frame = () => layer.frame(0.016, hall.door, Math.PI, [hall.door[0], 1.6, hall.door[2]]);
  return { layer, frame };
}

test('a tavern is measured over several frames, nobody stood before it is, and the room is the one measured at once (mutants: the whole room in one frame; people in a room half measured)', () => {
  const hall = tavernHall();
  const atOnce = tavernLayer(hall);
  atOnce.frame();
  assert.ok(atOnce.layer.spots().length > 100, 'while the rates are off, one frame measures it');
  atPlaysRates(() => {
    const { layer, frame } = tavernLayer(hall);
    let frames = 0;
    while (layer.spots().length === 0 && frames < 500) {
      assert.equal(layer.size, 0);
      frame();
      frames++;
    }
    assert.ok(frames > 10 && frames < 500, `measured in ${frames} frames`);
    assert.deepEqual(layer.spots(), atOnce.layer.spots());
    assert.deepEqual(layer.tableOf(), atOnce.layer.tableOf());
    assert.ok(layer.size >= INDOOR_HOLD_MIN, 'and its people are in it the frame it is known');
    assert.deepEqual(layer.stood().map((one) => [one.id, one.at]), atOnce.layer.stood().map((one) => [one.id, one.at]));
  });
});

test('every slice is taken with the doors shut, and each door is as it stood between them (mutant: a slice through an open door)', () => {
  const hall = tavernHall({ partition: 3, doorway: [1.0, 2.0], tables: false, stair: false, door: true });
  const [doorKey] = hall.actions.objects.keys();
  hall.actions.restoreSaveData([{ key: doorKey, state: 'end', t: 1 }]);
  const isDoorwayOpen = () => hall.collider.raycast([2, 1, 1.5], [1, 0, 0], 3) === Infinity;
  atPlaysRates(() => {
    const { layer, frame } = tavernLayer(hall, { doorsShut: (work) => hall.actions.withDoorsShut(work) });
    for (let frames = 0; layer.spots().length === 0 && frames < 500; frames++) {
      frame();
      assert.ok(isDoorwayOpen(), 'open to the player between the slices');
    }
    assert.ok(layer.spots().length > 50 && layer.spots().every((spot) => spot[0] < 3), 'the near side of the door alone');
  });
});

test('a room left half measured is let go, and the next visit measures its own (mutants: the half room unheld by the host; the last visit\'s walk gone on with)', () => {
  const hall = tavernHall(), small = tavernHall({ w: 10, d: 8, tables: false, stair: false });
  atPlaysRates(() => {
    let here = hall;
    const { layer, frame } = tavernLayer(hall, { collider: () => here.collider, floorAt: (...point) => here.floorAt(...point), origin: () => here.landing, waysIn: () => [here.landing] });
    assert.equal(layer.holdsRoom, false);
    frame();
    assert.equal(layer.holdsRoom, true, 'the host sees a room to let go of');
    layer.clear();
    assert.equal(layer.holdsRoom, false);
    frame();
    here = small;   // the same building's key, another visit's collider
    for (let frames = 0; layer.spots().length === 0 && frames < 500; frames++) frame();
    assert.deepEqual(layer.spots(), soundRoom(small.landing, small.collider, small.floorAt, [], [small.landing]));
  });
});

test('the day\'s trips are asked in the same slices, before the room\'s people are read (mutant: the trips left to the first look inside)', () => {
  const map = synthMap({ dives: true, n: 9 });
  const town = map.towns[Math.floor(map.towns.length / 2)];
  const book = new TripBook();
  createLivingBooks({ book, world: map.world, townOfId: (id) => map.towns.find((one) => one.mapId === id) ?? null, relations: () => createRelations(), mpm: () => CALENDAR_MPM, fresh: () => {} });
  const hall = tavernHall({ w: 10, d: 8, tables: false, stair: false });
  const today = Math.floor(EVENING / DAY_MIN), isAsked = () => book.has(`town:${town.mapId}:${today}`);
  let wasAskedByThen = null;
  const living = { o: { town }, dayOf: () => today, talkBeat: () => null, typeOf: () => BUILDING_TYPES.Tavern, insideAt: () => { wasAskedByThen ??= isAsked(); return []; } };
  atPlaysRates(() => {
    const { layer, frame } = tavernLayer(hall, { building: () => ({ key: 7001, town: living }) });
    frame();
    assert.equal(isAsked(), false, 'not in the frame the player came in');
    for (let frames = 0; layer.spots().length === 0 && frames < 2000; frames++) frame();
  });
  assert.equal(wasAskedByThen, true);
});

test('a slice ends once its time is spent, and a step that throws ends the measure', () => {
  let ms = 0;
  const measure = createRoomMeasure({ now: () => ms });
  const collider = {};
  function* walk() { for (let step = 0; step < 5; step++) { ms += ROOM_SLICE_MS / 2; yield; } return 'room'; }
  assert.equal(measure.advance(), null, 'nothing begun');
  FRAME_RATES.on = true;
  try {
    measure.begin(1, collider, walk());
    assert.ok(measure.isOf(1, collider) && !measure.isOf(2, collider) && !measure.isOf(1, {}));
    assert.deepEqual([measure.advance(), measure.advance(), measure.advance()], [null, null, 'room'], 'two steps a slice');
    assert.equal(measure.underWay, false);
  } finally { FRAME_RATES.on = false; }
  // eslint-disable-next-line require-yield
  measure.begin(1, collider, (function* () { throw new Error('no floor'); })());
  assert.throws(() => measure.advance(), /no floor/);
  assert.equal(measure.underWay, false, 'the next frame begins it again');
});
