// @ts-check
// A served foe's blow at a seat is rolled at that seat's own hero accuracy, not the accuracy of the seat its room was
// built for (game-server/src/seatRolls.js rollAtSeat, seatChallenge.js answersSeatHero and seatThreatOf).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { rollAtSeat } from '../../game-server/src/seatRolls.js';
import { answersSeatHero, seatThreatOf } from '../../game-server/src/seatChallenge.js';
import { heroThreat } from '../../src/systems/heroThreat.js';

/** A seat whose record is still being read: its own level and Renown stand in. */
const seatAt = (/** @type {number} */ level, renown = null) => ({ level, renown });
/** The accuracy a level-12 seat's build gives a foe. */
const BUILDER_ACCURACY = heroThreat(12, null).accuracy;

test('served foe: each seat\'s page copy reads its own hero where the server\'s build reads a seat\'s, never an ally\'s or a named level\'s', () => {
  assert.equal(answersSeatHero({}, false), true, 'a room\'s layout foe');
  assert.equal(answersSeatHero({ encounter: true }, false), true, 'a rest\'s encounter, a puppet on every page');
  assert.equal(answersSeatHero({ level: 9 }, false), false, 'a record that names its level');
  assert.equal(answersSeatHero({ allied: true }, false), false, 'a layout ally');
  assert.equal(answersSeatHero({ ally: 1, street: { dungeon: {} } }, true), false, 'an asked ally');
  assert.equal(answersSeatHero({ street: { dungeon: {} } }, true), true, 'a led foe its asker\'s dungeon scales');
  assert.equal(answersSeatHero({ street: { wilds: {} } }, true), true, 'a led foe of the wilds');
  assert.equal(answersSeatHero({ street: { eliteFoe: true } }, true), false, 'a led foe no terms scale');
  assert.equal(answersSeatHero({}, true), false, 'a plain led foe');
  assert.equal(answersSeatHero(null, false), false);
});

test('served foe: a seat\'s threat is its own level and Renown, the mentored level and no Renown while mentoring', () => {
  assert.deepEqual(seatThreatOf(seatAt(25, 40)), heroThreat(25, 40));
  const mentored = { level: 30, renown: 50, events: { tally: { level: 30, _mentor: { worldLevel: 12 } } } };
  assert.deepEqual(seatThreatOf(mentored), heroThreat(12, null));
});

test('served foe: the blow is rolled at the struck seat\'s accuracy with the scale held out, and both are put back', () => {
  const foe = { damageScale: 1.5, heroAccuracy: BUILDER_ACCURACY, answersHero: true };
  /** @type {any[]} */
  const seen = [];
  const roll = () => {
    seen.push([foe.damageScale, foe.heroAccuracy]);
    return 7;
  };
  assert.equal(rollAtSeat(foe, seatAt(30), roll), 7);
  assert.equal(rollAtSeat(foe, seatAt(5), roll), 7);
  assert.deepEqual(seen, [[1, heroThreat(30, null).accuracy], [1, 0]], 'a level-30 seat at +40, a level-5 seat at none');
  assert.deepEqual([foe.damageScale, foe.heroAccuracy], [1.5, BUILDER_ACCURACY]);
});

test('served foe: a foe that answers no hero strikes every seat at none, and a roll that throws puts the foe back', () => {
  const ally = { damageScale: 2 };
  /** @type {any[]} */
  const seen = [];
  rollAtSeat(ally, seatAt(30), () => {
    seen.push(/** @type {any} */ (ally).heroAccuracy);
    return 0;
  });
  assert.deepEqual(seen, [0]);
  assert.deepEqual(ally, { damageScale: 2 }, 'nothing left on it');

  const plain = {};
  rollAtSeat(plain, seatAt(30), () => 0);
  assert.deepEqual(plain, {}, 'an unscaled foe that answers no hero is never touched');

  const foe = { damageScale: 3, heroAccuracy: BUILDER_ACCURACY, answersHero: true };
  assert.throws(() =>
    rollAtSeat(foe, seatAt(30), () => {
      throw new Error('the roll failed');
    }),
  );
  assert.deepEqual(foe, { damageScale: 3, heroAccuracy: BUILDER_ACCURACY, answersHero: true });
});
