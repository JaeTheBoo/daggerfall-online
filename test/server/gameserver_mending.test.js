// @ts-check
// Titan's Mending on a game server's count (game-server/src/seatMending.js): which blows the server judges wake it,
// when its rounds fall due and what each heals, and its recovery. The page's half is in test/systems/loot5_powers.test.js
// and the round trip with a page in test/server/gameserver_guards.test.js.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SeatMending, MENDING_ROUND_MS } from '../../game-server/src/seatMending.js';
import { mendingWakes, mendingRoundHeal } from '../../src/systems/loot/titansMending.js';
import { powerOf } from '../../src/systems/loot/lootRarity.js';

const POWER = /** @type {{ hit: number, heal: number, rounds: number, recover: number }} */ (powerOf('titanheart'));
const RECOVER_MS = POWER.recover * 1000;

/** A count of 100 health whose blows are those given, each a foe's blow of 40 at 100 unless it says otherwise. */
function countOf(...blows) {
  return { blows: blows.map((blow, index) => ({ w: index + 1, d: 40, hp: 100, max: 100, back: 0, raised: 0, spell: false, ...blow })) };
}

test('mending: the record\'s numbers - a hit of 30% wakes it, two rounds heal 15% each, then 30 s to recover', () => {
  assert.deepEqual([POWER.hit, POWER.heal, POWER.rounds, POWER.recover], [30, 30, 2, 30]);
  assert.deepEqual([mendingWakes(POWER, 29, 100), mendingWakes(POWER, 30, 100), mendingWakes(POWER, 30, 0)], [false, true, false]);
  assert.deepEqual([mendingRoundHeal(POWER, 100), mendingRoundHeal(POWER, 37), mendingRoundHeal(POWER, 0)], [15, 6, 0], 'whole points, up');
});

test('mending: a blow wakes it only once its report applied it, on what it took after the claims gave back', () => {
  const mending = new SeatMending();
  const count = countOf({ d: 40, back: 15 }, { d: 40 });
  assert.equal(mending.judge(count, POWER, 0, 0), false, 'no report has applied a blow yet');
  assert.equal(mending.judge(count, POWER, 1, 1000), false, 'the guards kept 15 of 40: 25 is under 30%');
  assert.equal(mending.judge(count, POWER, 2, 2000), true, 'a blow that took 40');
  assert.equal(mending.judge(count, POWER, 2, 3000), false, 'a blow is judged once');
  assert.deepEqual(mending.due(2000 + MENDING_ROUND_MS - 1), [], 'nothing before a magic round');
  assert.deepEqual(mending.due(2000 + MENDING_ROUND_MS), [{ ledger: count, heal: 15, round: 1 }]);
  assert.deepEqual(mending.due(2000 + 3 * MENDING_ROUND_MS), [{ ledger: count, heal: 15, round: 2 }]);
  assert.deepEqual(mending.due(2000 + 9 * MENDING_ROUND_MS), [], 'two rounds, no more');
});

test('mending: a foe\'s spell, a blow a death save turned and a killing blow wake nothing', () => {
  for (const blow of [{ spell: true }, { raised: 1, d: 100 }, { hp: 40, d: 40 }]) {
    const mending = new SeatMending();
    assert.equal(mending.judge(countOf(blow), POWER, 1, 1000), false, JSON.stringify(blow));
  }
});

test('mending: it recovers 30 s from waking, whatever the blows meanwhile', () => {
  const mending = new SeatMending();
  const count = countOf({}, {}, {});
  assert.equal(mending.judge(count, POWER, 1, 1000), true);
  assert.equal(mending.judge(count, POWER, 2, 1000 + RECOVER_MS - 1), false, 'recovering');
  assert.equal(mending.judge(count, POWER, 3, 1000 + RECOVER_MS), true, 'recovered');
});

test('mending: a seat that died or left has its rounds dropped, and its recovery stands', () => {
  const mending = new SeatMending();
  const count = countOf({}, {});
  mending.judge(count, POWER, 1, 1000);
  mending.drop(count);
  assert.deepEqual(mending.due(1000 + 2 * MENDING_ROUND_MS), []);
  assert.equal(mending.judge(count, POWER, 2, 2000), false, 'still recovering');
});

test('mending: each count runs its own', () => {
  const mending = new SeatMending();
  const first = countOf({});
  const second = countOf({ d: 20, hp: 50, max: 50 });
  mending.judge(first, POWER, 1, 0);
  mending.judge(second, POWER, 1, 1000);
  assert.deepEqual(mending.due(1000 + MENDING_ROUND_MS), [{ ledger: first, heal: 15, round: 1 }, { ledger: second, heal: 8, round: 1 }]);
});
