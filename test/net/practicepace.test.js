// The pace of the skills the server holds (src/net/realm/practicePace.js): a checkpoint's practice claim is taken as
// far as each skill's own timer allows on the held clock, the body's states share one lane, the game server's uses
// spend the same pace, and Stealth past 100 takes the spam counter's law, the page's own rule run on the home's clock.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  PACE_MS, PACED, SERVED_COUNTS, newPractice, practiceOf, practiceCounts, practiceSpent, practiceClaim, stealthLaw,
} from '../../src/net/realm/practicePace.js';
import { SERVER_SKILL_SLOTS } from '../../src/net/realm/saveOwners.js';
import { heldOf, newHeld, heldTicked, HELD_MINUTES_PER_REAL_MINUTE } from '../../src/net/realm/heldClock.js';
import { SKILLS } from '../../src/systems/skills.js';
import { JUMP_FLOOR_S, JUMP_CREDIT_BANK, paceJump } from '../../src/systems/skillUses.js';
import { overcapTallyWeight, SPAM_FREE_BURST, SPAM_HALF_LIFE_MS } from '../../src/systems/skillSoftcap.js';
import { REGAIN_HOLD_SKILL_CHECK_FREQUENCY } from '../../src/player/climbing.js';
import { SYSTEM_TIMER_UPDATES_DIVISOR } from '../../src/player/motor.js';

const { Running: RUN, Swimming: SWIM, Climbing: CLIMB, Jumping: JUMP, Stealth: STEALTH } = SKILLS;
const sheet = (value = 40, mastered = []) => ({ skills: Object.assign(new Array(35).fill(value)), mastered });

test('practice pace: the paced skills are the server\'s slots, and each pace is its rule\'s own timer', () => {
  assert.deepEqual([...PACED].sort((a, b) => a - b), [...SERVER_SKILL_SLOTS].sort((a, b) => a - b));
  assert.deepEqual([...SERVED_COUNTS].sort((a, b) => a - b), [JUMP, STEALTH, SWIM, RUN].sort((a, b) => a - b));
  assert.equal(PACE_MS[RUN], 250, 'the run\'s quarter second');
  assert.equal(PACE_MS[JUMP], JUMP_FLOOR_S * 1000);
  const minute = 60_000 / HELD_MINUTES_PER_REAL_MINUTE;
  assert.equal(PACE_MS[SWIM], minute);
  assert.equal(PACE_MS[STEALTH], minute);
  const slip = REGAIN_HOLD_SKILL_CHECK_FREQUENCY * SYSTEM_TIMER_UPDATES_DIVISOR * 1000;
  assert.ok(PACE_MS[CLIMB] <= slip && PACE_MS[CLIMB] > slip - 1, 'the slip check, rounded down so no honest climb is cut');
});

test('practice pace: a claim takes the rise within the pace, gives up the rest, and a count sent twice claims nothing twice (mutants: the rise; seen)', () => {
  let { p, take } = practiceClaim(null, { [RUN]: 200 }, 60_000, sheet());
  assert.deepEqual(take, { [RUN]: 200 });
  ({ p, take } = practiceClaim(p, { [RUN]: 200 }, 61_000, sheet()));
  assert.deepEqual(take, {}, 'the same count again');
  ({ p, take } = practiceClaim(p, { [RUN]: 900 }, 61_000, sheet()));
  assert.deepEqual(take, { [RUN]: 44 }, 'four a second held: 244 in all');
  assert.equal(p?.seen[RUN], 900, 'the rest is given up');
  ({ take } = practiceClaim(p, { [RUN]: 900 }, 120_000, sheet()));
  assert.deepEqual(take, {}, 'and never claimed again');
  ({ take } = practiceClaim(p, { [RUN]: 800 }, 120_000, sheet()));
  assert.deepEqual(take, {}, 'a count that fell claims nothing');
  ({ take } = practiceClaim(p, { [RUN]: 905 }, 600_000, sheet()));
  assert.deepEqual(take, { [RUN]: 5 }, 'only the rise since the count last seen, however long the time held');
});

test('practice pace: a body swims, climbs or runs one at a time, a run may jump, two jumps are banked, and Stealth runs beside them (mutants: the joint lane; the jump bank)', () => {
  // a minute held, all of it run
  let { p, take } = practiceClaim(null, { [RUN]: 240 }, 60_000, sheet());
  assert.deepEqual(take, { [RUN]: 240 });
  ({ p, take } = practiceClaim(p, { [SWIM]: 12, [CLIMB]: 100 }, 60_000, sheet()));
  assert.deepEqual(take, {}, 'no swim or climb in a minute run');
  ({ p, take } = practiceClaim(p, { [JUMP]: 200, [STEALTH]: 50 }, 60_000, sheet()));
  assert.deepEqual(take, { [JUMP]: 135, [STEALTH]: 12 }, 'a run jumps: 133 in a minute and the bank of 2; Stealth once a game minute');
  // the bank alone at no time held
  assert.deepEqual(practiceClaim(null, { [JUMP]: 5 }, 0, sheet()).take, { [JUMP]: 2 });
  assert.equal(JUMP_CREDIT_BANK, 2);
  // the page's own bucket gives no more than the claim takes
  const bank = { n: JUMP_CREDIT_BANK };
  let jumps = 0;
  for (let i = 0; i < 600; i++) if (paceJump(bank, 0.1, true)) jumps++;
  assert.equal(practiceClaim(null, { [JUMP]: jumps }, 60_000, sheet()).take[JUMP], jumps, 'the page\'s jumps at its fastest');
  assert.deepEqual(practiceClaim(null, { [SWIM]: 12, [RUN]: 10 }, 60_000, sheet()).take, { [SWIM]: 12 }, 'no run in a minute swum');
  // a climb shares the swim's lane
  ({ take } = practiceClaim(null, { [SWIM]: 6, [CLIMB]: 200 }, 60_000, sheet()));
  assert.deepEqual(take, { [CLIMB]: 200, [SWIM]: 1 }, 'the climb first: 200 checks leave 5.2 s');
});

test('practice pace: the game server\'s uses spend the same pace (mutants: the server spends nothing)', () => {
  const p = practiceSpent(null, { [RUN]: 200, [SKILLS.LongBlade]: 9 }, sheet());
  assert.equal(p?.r, 200 * PACE_MS[RUN]);
  assert.deepEqual(practiceClaim(p, { [RUN]: 100 }, 60_000, sheet()).take, { [RUN]: 40 });
  assert.equal(practiceSpent(null, { [SKILLS.LongBlade]: 9 }, sheet()), null, 'an unpaced use moves nothing');
});

test('practice pace: while a seat holds the character, the skills the game server counts wait and the climb goes (mutants: seated)', () => {
  const { p, take } = practiceClaim(null, { [RUN]: 40, [CLIMB]: 30, [STEALTH]: 3 }, 60_000, sheet(), { seated: true });
  assert.deepEqual(take, { [CLIMB]: 30 });
  assert.equal(p?.seen[RUN], undefined, 'the run waits, unseen');
  assert.deepEqual(practiceClaim(p, { [RUN]: 40, [CLIMB]: 30, [STEALTH]: 3 }, 61_000, sheet()).take, { [RUN]: 40, [STEALTH]: 3 });
});

test('practice pace: past 100 a mastered Stealth takes the spam counter\'s law, the page\'s own weights on the home\'s clock (mutants: the law)', () => {
  // the page sneaks once a game minute for two minutes: its weights, one by one
  const entity = {};
  let page = 0;
  for (let k = 1; k <= 24; k++) page += overcapTallyWeight(entity, STEALTH, 1, 120, k * 5000);
  const law = stealthLaw(newPractice(), 120_000);
  assert.ok(Math.abs(law.w - page) < 1e-9, `the law ${law.w}, the page ${page}`);
  assert.equal(SPAM_FREE_BURST.utility, 6);
  assert.equal(SPAM_HALF_LIFE_MS, 60_000);
  const past = sheet(120, [STEALTH]);
  const { p, take } = practiceClaim(null, { [STEALTH]: 24 }, 120_000, past);
  assert.equal(take[STEALTH], Math.floor(page), 'the claim is cut to the law');
  assert.ok(p && p.sw >= 0 && p.sw < 1, 'the fraction is carried');
  // an hour sneaked: about 4 a minute once the counter settles, and the free burst before it
  const hour = stealthLaw(newPractice(), 3_600_000).w;
  const ten = stealthLaw(newPractice(), 600_000).w;
  const steady = (hour - ten) / 50;
  assert.ok(steady > 4 && steady < 4.1, `${steady} a minute`);
  assert.ok(ten - 10 * steady > 6 && ten - 10 * steady < 12, 'the burst');
  // unmastered at 120, Stealth keeps the plain pace
  assert.deepEqual(practiceClaim(null, { [STEALTH]: 24 }, 120_000, sheet(120)).take, { [STEALTH]: 24 });
  // the game server's uses past 100 spend the law's weight
  const spent = practiceSpent(null, { [STEALTH]: 5 }, past);
  assert.equal(spent?.sw, -5);
  assert.equal(practiceClaim(spent, { [STEALTH]: 24 }, 120_000, past).take[STEALTH], Math.floor(page) - 5);
});

test('practice pace: the state rides the held clock, and a bad one is none', () => {
  const { p } = practiceClaim(null, { [RUN]: 10 }, 60_000, sheet());
  const held = heldTicked({ ...newHeld(), pr: p ?? undefined }, 5);
  assert.deepEqual(heldOf(JSON.parse(JSON.stringify(held)))?.pr, p);
  assert.equal(heldOf({ ...newHeld(), pr: { ...p, r: -1 } })?.pr, undefined, 'a lane below 0');
  assert.equal(heldOf({ ...newHeld(), pr: { ...p, sw: 2 } })?.pr, undefined, 'more than a fraction carried');
  assert.notEqual(heldOf({ ...newHeld(), pr: { ...p, r: -1 } }), null, 'and the clock still reads');
  assert.deepEqual(practiceOf({ ...p, seen: { [RUN]: 3, 9: 4, [CLIMB]: -1 } })?.seen, { [RUN]: 3 }, 'a seen count of no paced skill goes');
  assert.deepEqual(practiceCounts({ [RUN]: 3, [SKILLS.LongBlade]: 4, [JUMP]: 1.5 }), { [RUN]: 3 });
  assert.deepEqual(practiceCounts([1, 2]), {});
});
