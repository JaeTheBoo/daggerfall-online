// How a home takes uses into its owned copy (src/net/realm/ownUses.js through ownedFields.js applyOwn): one swing bank
// a character across its seats and the relay, on each batch's send time, and the relay's credits weighed past 100 by
// their targets' levels as the page's skillUseGain weighs a use.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ownOf, applyOwn, ownShift, ownEventValid } from '../../src/net/realm/ownedFields.js';
import { ownUsesOf, ownTallyOf } from '../../src/net/realm/ownUses.js';
import { HOME_SWING_BANK, SWING_PAIR_FLOOR_S, REFEREE_CREDITS_MAX } from '../../src/net/refereeUses.js';
import { SKILLS, skillUseGain } from '../../src/systems/skills.js';
import { challengeTier, SPAM_FREE_BURST } from '../../src/systems/skillSoftcap.js';

const CI = 'r00000000000000000a01';
const NOW = 1_800_000_000_000;
const SEAT = '0123456789abcdef';
const LB = SKILLS.LongBlade;
const CS = SKILLS.CriticalStrike;

/** A copy of a save whose skills are `vals` (slot -> value), the slots `ma` mastered. */
function copyOf(vals = {}, ma = []) {
  const skills = new Array(35).fill(40);
  for (const [s, v] of Object.entries(vals)) skills[Number(s)] = v;
  return ownOf({ skills, skillUses: new Array(35).fill(0), masteredSkills: ma });
}
const seatUses = (u, sw, m = NOW) => ({ ci: CI, k: 'use', u, n: SEAT, m, ...(sw ? { sw } : {}) });
const relayUses = (c, m = NOW) => {
  /** @type {Record<string, number>} */
  const u = { [CS]: c.length };
  for (const [s] of c) if (s >= 0) u[s] = (u[s] ?? 0) + 1;
  return { ci: CI, k: 'use', u, r: 1, m, c };
};

test("own uses: a copy keeps its save's masteries, and an act's change of them", () => {
  const own = copyOf({}, [29, 34, 29, 99, -1, 1.5]);
  assert.deepEqual(own.skills.ma, [29, 34], 'each slot once, in order');
  const before = copyOf({}, [29]);
  const after = copyOf({}, [29, 31]);
  ownShift(own, before, after);
  assert.deepEqual(own.skills.ma, [29, 31, 34]);
  ownShift(own, after, copyOf({}, [31]));
  assert.deepEqual(own.skills.ma, [31, 34]);
});

test("own uses: the seats' swings draw one bank a character on their send time; past it their swing skills shrink to what it gave", () => {
  const own = copyOf();
  assert.deepEqual(ownUsesOf(own, seatUses({ [LB]: 10, [CS]: 10, [SKILLS.Dodging]: 4 }, 10), NOW), { [LB]: 10, [CS]: 10, [SKILLS.Dodging]: 4 });
  // another seat's batch at the same time: the bank holds what is left of HOME_SWING_BANK
  const left = HOME_SWING_BANK - 10;
  assert.deepEqual(
    ownUsesOf(own, seatUses({ [LB]: 12, [CS]: 12, [SKILLS.Dodging]: 4 }, 12), NOW),
    { [LB]: Math.floor((12 * left) / 12), [CS]: Math.floor((12 * left) / 12), [SKILLS.Dodging]: 4 },
    'the swings past the bank earn nothing, and Dodging is no swing',
  );
  assert.deepEqual(ownUsesOf(own, seatUses({ [LB]: 3, [CS]: 3 }, 3), NOW), {}, 'a spent bank gives nothing');
  const later = NOW + 3000;
  const back = Math.floor(3 / SWING_PAIR_FLOOR_S);
  assert.deepEqual(ownUsesOf(own, seatUses({ [LB]: 20, [CS]: 20 }, 20, later), later), { [LB]: back, [CS]: back }, 'one back a pair floor');
  assert.deepEqual(ownUsesOf(own, seatUses({ [SKILLS.Running]: 9 }, 0, later), later), { [SKILLS.Running]: 9 }, 'a batch with no swings draws nothing');
});

test("own uses: the relay's credits draw the same bank, whole, and a send time ahead of the home's clock is held to it", () => {
  const own = copyOf();
  assert.deepEqual(ownUsesOf(own, seatUses({ [LB]: HOME_SWING_BANK - 2, [CS]: HOME_SWING_BANK - 2 }, HOME_SWING_BANK - 2), NOW), {
    [LB]: HOME_SWING_BANK - 2,
    [CS]: HOME_SWING_BANK - 2,
  });
  const ev = relayUses([[LB, 10], [SKILLS.Axe, 10], [-1, 10], [LB, 10]]);
  assert.ok(ownEventValid(ev));
  assert.deepEqual(ownUsesOf(own, ev, NOW), { [LB]: 1, [SKILLS.Axe]: 1, [CS]: 2 }, 'two credits left: the first two');
  const ahead = relayUses([[LB, 10]], NOW + 60_000);
  assert.deepEqual(ownUsesOf(own, ahead, NOW), {}, 'a batch from the future refills nothing');
  assert.equal(ownTallyOf(own).swing.at, NOW);
  assert.deepEqual(ownUsesOf(own, relayUses([[-1, 10]], NOW + 1000), NOW + 1000), { [CS]: 1 }, 'an unnamed weapon trains Critical Strike alone');
});

test("own uses: past 100 a mastered skill's credit is weighed by its target's level, as the page weighs a use; below 100, or not mastered, whole", () => {
  const page = (val, ma, lv, n) => {
    const e = { skills: copyOf({ [LB]: val, [CS]: val }, ma).skills.val, masteredSkills: ma, _online: true };
    let sum = 0;
    for (let i = 0; i < n; i++) {
      e._skillChallenge = { tier: challengeTier({ level: lv }), at: NOW + i * 1000 };
      sum += skillUseGain(e, LB, 1, false, NOW + i * 1000);
    }
    return sum;
  };
  const home = (val, ma, lv, n) => {
    const own = copyOf({ [LB]: val, [CS]: val }, ma);
    let sum = 0;
    for (let i = 0; i < n; i++) sum += ownUsesOf(own, relayUses([[LB, lv]], NOW + i * 1000), NOW + i * 1000)[LB] ?? 0;
    return sum;
  };
  for (const [val, ma, lv] of [[60, [], 1], [150, [LB, CS], 1], [150, [LB, CS], 16], [150, [LB, CS], 30], [150, [LB, CS], 60], [150, [], 1], [200, [LB, CS], 60]])
    assert.equal(home(val, ma, lv, 12), page(val, ma, lv, 12), `value ${val}, mastered ${ma.length > 0}, target level ${lv}`);
  assert.equal(home(150, [LB, CS], 16, 12), 0, 'a mastered 150 learns nothing of a level 16 partner');
  assert.equal(home(60, [], 1, 12), 12, 'below 100 each credit is a use');
  assert.equal(home(150, [LB, CS], 60, 12), 18, 'a tough target weighs half again');
  assert.equal(home(200, [LB, CS], 60, 12), 0, 'nothing at 200');
});

test("own uses: past 100 the home's spam counter damps a long run of credits, and a copy's tallies go on across events", () => {
  const own = copyOf({ [LB]: 150 }, [LB]);
  let n = 0;
  const ticks = 600;
  for (let i = 0; i < ticks; i++) n += ownUsesOf(own, relayUses([[LB, 30]], NOW + i * 400), NOW + i * 400)[LB] ?? 0;
  assert.ok(n < ticks * 0.5, `${n} of ${ticks} at a tie: the spam counter damps past ${SPAM_FREE_BURST.combat}`);
  assert.ok(Object.keys(ownTallyOf(own).spam).length > 0);
  own.tally = { swing: 'x' };
  assert.deepEqual(ownTallyOf(own), { swing: { n: HOME_SWING_BANK, at: 0 }, spam: {}, frac: [] }, 'a stored tally that is none starts over');
});

test('own uses: applyOwn adds what the bank and the weight give, and an event with no send time as it comes', () => {
  const own = copyOf();
  applyOwn(own, { ci: CI, k: 'use', u: { [LB]: 99, [CS]: 99 } }, NOW);
  assert.equal(own.skills.uses[LB], 99, 'no send time: as it comes');
  applyOwn(own, seatUses({ [LB]: 99, [CS]: 99 }, 99), NOW);
  assert.equal(own.skills.uses[LB], 99 + HOME_SWING_BANK);
  assert.deepEqual(applyOwn(own, seatUses({ [LB]: 5 }, 5), NOW), ['skills']);
  assert.equal(own.skills.uses[LB], 99 + HOME_SWING_BANK, 'a spent bank adds nothing');
});

test("own uses: a relay batch's credits are each a weapon's skill or none and a level, sent with its time; a seat's swings ride its nonce", () => {
  const ok = relayUses([[LB, 10]]);
  assert.ok(ownEventValid(ok));
  for (const bad of [
    { ...ok, m: undefined },
    { ...ok, c: [] },
    { ...ok, c: [[CS, 10]] },
    { ...ok, c: [[SKILLS.Dodging, 10]] },
    { ...ok, c: [[LB, -1]] },
    { ...ok, c: [[LB, 1001]] },
    { ...ok, c: [[LB]] },
    { ...ok, c: new Array(REFEREE_CREDITS_MAX + 1).fill([LB, 1]) },
    { ...ok, r: undefined, n: SEAT },
  ])
    assert.equal(ownEventValid(bad), false, JSON.stringify(bad).slice(0, 80));
  assert.ok(ownEventValid({ ...ok, c: new Array(REFEREE_CREDITS_MAX).fill([LB, 1]) }));
  assert.ok(ownEventValid({ ci: CI, k: 'use', u: { [LB]: 1 }, r: 1, m: NOW }), 'a relay batch with its time and no credits');
  assert.ok(ownEventValid(seatUses({ [LB]: 1 }, 1)));
  for (const sw of [0, -1, 1.5, '1', 10_001]) assert.equal(ownEventValid({ ...seatUses({ [LB]: 1 }), sw }), false, `sw ${sw}`);
  assert.equal(ownEventValid({ ci: CI, k: 'use', u: { [LB]: 1 }, r: 1, sw: 1 }), false, 'swings are a seat\'s');
});
