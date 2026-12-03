// The pace law (src/net/realm/paceLaw.js): how fast a journey's clock may run in each kind of room, and when one
// body is carried by another.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  paceCapOf, carriedBy, TOWN_PACE, IMPERIAL_PACE, IMPERIAL_ORDINAL, CARRY_NEAR_M, CARRY_LAG_S, CARRY_FRESH_MS,
  CARRY_SPEED_SHARE, CARRY_ALONE_MS,
} from '../../src/net/realm/paceLaw.js';
import { STEP_PACE_MAX } from '../../src/net/realm/stepLaw.js';
import { TOWN_PACE_MAX, IMPERIAL_PACE_MAX } from '../../src/systems/travel/townWalk.js';
import { MAX_TIME_SCALE } from '../../src/systems/timeScale.js';
import { ROAD_PACE_MAX } from '../../src/systems/travel/travelPace.js';
import { CAPITALS, capitalPlaceId } from '../../src/world/tamrielCapitals.js';
import { worldRoom } from '../../src/net/wire.js';

test('pace law: its numbers are the game\'s own', () => {
  assert.equal(TOWN_PACE, TOWN_PACE_MAX);
  assert.equal(IMPERIAL_PACE, IMPERIAL_PACE_MAX);
  assert.equal(STEP_PACE_MAX, MAX_TIME_SCALE);
  assert.equal(STEP_PACE_MAX, ROAD_PACE_MAX, 'the road\'s top is the clock\'s');
  assert.equal(CAPITALS[IMPERIAL_ORDINAL].key, 'imperial-city');
});

test('pace law: a journey\'s pace counts for what its room allows', () => {
  /** @type {[unknown, number, string][]} */
  const rows = [
    [worldRoom(200, 200), STEP_PACE_MAX, 'the road and the open country'],
    [worldRoom(-300, 1400), STEP_PACE_MAX, 'past the Bay as on it'],
    ['town:m9', TOWN_PACE, 'a town\'s streets'],
    ['town:5.daggerfall', TOWN_PACE, 'a town keyed by its name'],
    [`town:m${capitalPlaceId(IMPERIAL_ORDINAL, 0)}`, IMPERIAL_PACE, 'the Imperial City'],
    [`town:m${capitalPlaceId(IMPERIAL_ORDINAL, 7)}`, IMPERIAL_PACE, 'any slice of it'],
    [`town:m${capitalPlaceId(1, 0)}`, TOWN_PACE, 'another capital is a town'],
    [`town:m${capitalPlaceId(1, 3)}`, TOWN_PACE, 'any slice of it'],
    ['interior:m1.2', 1, 'no journey runs in a building'],
    [`interior:m${capitalPlaceId(IMPERIAL_ORDINAL, 0)}.5`, 1, 'nor in one of the Imperial City\'s'],
    ['dungeon:m187', 1, 'nor in a dungeon'],
    ['dungeon:m187.s', 1, 'whatever its layout'],
    ['chat:general', 1, 'a room that is no place'],
    ['', 1, 'no room'],
    [null, 1, 'no room at all'],
  ];
  for (const [key, want, name] of rows) assert.equal(paceCapOf(key), want, name);
  // every capital but the Imperial City walks at a town's pace, by its place id
  CAPITALS.forEach((c, k) => assert.equal(paceCapOf(`town:m${capitalPlaceId(k, 0)}`), c.key === 'imperial-city' ? IMPERIAL_PACE : TOWN_PACE, c.key));
});

test('pace law: a body is carried by one that moves with it, within its own pace, and carried by nobody', () => {
  const rider = { apart: 5, mps: 400, carrierMps: 400, age: 50, held: 0, pinned: false, rode: Infinity };
  assert.equal(carriedBy(rider), true, 'a wagon\'s rider');
  // two bodies say their poses at different moments: the faster they go, the further apart they may be heard
  assert.equal(carriedBy({ ...rider, apart: CARRY_NEAR_M + 400 * CARRY_LAG_S }), true);
  assert.equal(carriedBy({ ...rider, apart: CARRY_NEAR_M + 400 * CARRY_LAG_S + 1 }), false, 'too far from it');
  assert.equal(carriedBy({ ...rider, mps: 20, carrierMps: 20, apart: CARRY_NEAR_M + 11 }), false);
  // a body that stands, or strolls, carries no one fast
  assert.equal(carriedBy({ ...rider, carrierMps: 0 }), false);
  assert.equal(carriedBy({ ...rider, carrierMps: 400 * CARRY_SPEED_SHARE }), true);
  assert.equal(carriedBy({ ...rider, carrierMps: 400 * CARRY_SPEED_SHARE - 1 }), false);
  // one with a step held against it, or put back, explains nobody
  assert.equal(carriedBy({ ...rider, held: 1 }), false);
  assert.equal(carriedBy({ ...rider, pinned: true }), false);
  // nor one heard too long ago, nor one that was itself carried a moment ago: two bodies never explain each other
  assert.equal(carriedBy({ ...rider, age: CARRY_FRESH_MS }), true);
  assert.equal(carriedBy({ ...rider, age: CARRY_FRESH_MS + 1 }), false);
  assert.equal(carriedBy({ ...rider, age: -1 }), false);
  assert.equal(carriedBy({ ...rider, rode: CARRY_ALONE_MS - 1 }), false);
  assert.equal(carriedBy({ ...rider, rode: CARRY_ALONE_MS }), true);
});
