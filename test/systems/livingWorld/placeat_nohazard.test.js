// @ts-check
// A slot the road never takes (its job has no hazard) reads only the cycles its turns name for its place, so a reading
// on a calendar twenty thousand cycles old costs no walk back through every cycle. Each answer is the same as the walk's.
import test from 'node:test';
import assert from 'node:assert/strict';
import { placeAt, deathCounted, hazardOf, turnKey } from '../../../src/systems/livingWorld/lives.js';

/** The place's last counted death before cycle `k`, walked back one cycle at a time: the law's reference reading. */
function walkedLastDeath(resident, k, turns) {
  for (let cycle = k - 1; cycle >= 0; cycle--) if (deathCounted(resident, cycle, turns)) return cycle;
  return null;
}

/** A small seeded stream, so each case is the same on every run. @param {number} seed */
function seededStream(seed) {
  let state = seed >>> 0;
  return () => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    return state / 4294967296;
  };
}

/** A character's turns over a few places and cycles, some of them on other places that share a prefix. */
function randomTurns(random, places, maxCycle) {
  const turns = { spared: new Set(), fallen: new Set(), slain: new Map(), died: new Map(), killed: new Map() };
  const someKey = () => `${places[Math.floor(random() * places.length)]}@${Math.floor(random() * maxCycle)}`;
  for (let i = 0; i < 6; i++) {
    if (random() < 0.5) turns.spared.add(someKey());
    if (random() < 0.5) turns.fallen.add(someKey());
    if (random() < 0.4) turns.slain.set(someKey(), { t: Math.floor(random() * 10000) });
    if (random() < 0.3) turns.died.set(someKey(), { t: Math.floor(random() * 10000) });
    if (random() < 0.3) turns.killed.set(someKey(), { t: Math.floor(random() * 10000) });
  }
  return turns;
}

test('a slot with no hazard reads the same place as the walk back through every cycle', () => {
  const resident = { id: 'L42.t3', town: 42, slot: 3, job: 'smith' };
  assert.equal(hazardOf(resident.job), 0, 'a townsperson the road never takes');
  const random = seededStream(7);
  const places = ['L42.t3', 'L42.t30', 'L42.t3x', 'L4.t3', 'L42.t4'];
  for (let round = 0; round < 300; round++) {
    const turns = randomTurns(random, places, 60);
    for (const k of [0, 1, 3, 4, 17, 40, 59, 60, 61]) {
      const walked = walkedLastDeath(resident, k, turns);
      const place = placeAt(resident, k, turns);
      const expectedVacant = walked != null && k - walked <= 3;
      assert.equal(place.vacant, expectedVacant, `round ${round} cycle ${k}: vacant`);
      if (!expectedVacant) assert.equal(place.holder, walked, `round ${round} cycle ${k}: the holder's generation`);
      else assert.equal(place.since, walked, `round ${round} cycle ${k}: empty since`);
    }
  }
});

test('a slot with no hazard and no turns is the census own holder at once, however old the calendar', () => {
  const resident = { id: 'L9.t1~120', town: 9, slot: 1, job: 'smith' };
  const empty = { spared: new Set(), fallen: new Set(), slain: new Map(), died: new Map(), killed: new Map() };
  const started = performance.now();
  for (let slot = 0; slot < 200; slot++) {
    const place = placeAt({ ...resident, slot, id: `L9.t${slot}` }, 20857, empty);
    assert.deepEqual([place.vacant, place.holder, place.dies, place.diced], [false, null, false, false]);
  }
  assert.ok(performance.now() - started < 1000, 'two hundred slots read without a walk through the calendar');
});

test('a hand death or one fallen beside the player empties the place of a slot with no hazard, as the walk said', () => {
  const resident = { id: 'L9.t1~120', town: 9, slot: 1, job: 'smith' };
  const k = 20857;
  const slain = { slain: new Map([[turnKey(resident, k - 2), { t: 5 }]]) };
  assert.deepEqual([placeAt(resident, k, slain).vacant, placeAt(resident, k, slain).since], [true, k - 2]);
  const fallen = { fallen: new Set([turnKey(resident, k - 10)]) };
  assert.deepEqual([placeAt(resident, k, fallen).vacant, placeAt(resident, k, fallen).holder], [false, k - 10]);
  const later = { fallen: new Set([turnKey(resident, k)]), slain: new Map([[turnKey(resident, k + 4), { t: 1 }]]) };
  assert.equal(placeAt(resident, k, later).holder, null, 'a turn at or after the cycle is not a death before it');
  const spared = { spared: new Set([turnKey(resident, k - 1)]) };
  assert.equal(placeAt(resident, k, spared).holder, null, 'a spare is no death');
  const noMinute = { slain: new Map([[turnKey(resident, k - 6), /** @type {any} */ ({})]]) };
  assert.equal(placeAt(resident, k, noMinute).holder, null, 'a hand with no minute is no death, as the walk reads it');
});

test('a slot the road may take still walks back to its last counted death', () => {
  const resident = { id: 'L7.t1', town: 7, slot: 1, job: 'adventurer' };
  for (const k of [10, 37, 38, 120, 400]) {
    const walked = walkedLastDeath(resident, k, {});
    const place = placeAt(resident, k, {});
    assert.equal(place.vacant ? place.since : place.holder, walked, `cycle ${k}`);
  }
});
