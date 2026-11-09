// The pace of the skills the server holds (src/net/realm/practicePace.js): a checkpoint's practice claim is taken as
// far as each skill's own timer allows on the held clock since the last checkpoint, the body's states share one lane,
// the game server's uses spend the same pace, and Stealth past 100 takes the spam counter's law, the page's own rule
// run on the home's clock.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  PACE_MS,
  PACED,
  SERVED_COUNTS,
  FREE_COUNTS,
  PUPIL_FACTOR,
  newPractice,
  practiceOf,
  practiceCounts,
  practiceSpent,
  practiceClaim,
  practiceRaised,
  stealthLaw,
} from '../../src/net/realm/practicePace.js';
import { SERVER_SKILL_SLOTS } from '../../src/net/realm/saveOwners.js';
import { heldOf, newHeld, heldTicked, HELD_MINUTES_PER_REAL_MINUTE } from '../../src/net/realm/heldClock.js';
import { SKILLS } from '../../src/systems/skills.js';
import { JUMP_FLOOR_S, JUMP_CREDIT_BANK, paceJump } from '../../src/systems/skillUses.js';
import {
  overcapTallyWeight,
  SPAM_FREE_BURST,
  SPAM_HALF_LIFE_MS,
  MOVE_CREDIT_CAP,
} from '../../src/systems/skillSoftcap.js';
import { MENTOR_PUPIL_TALLY } from '../../src/systems/mentorMode.js';
import { REGAIN_HOLD_SKILL_CHECK_FREQUENCY } from '../../src/player/climbing.js';
import { SYSTEM_TIMER_UPDATES_DIVISOR } from '../../src/player/motor.js';

const { Running: RUN, Swimming: SWIM, Climbing: CLIMB, Jumping: JUMP, Stealth: STEALTH } = SKILLS;
const sheet = (value = 40, mastered = []) => ({ skills: Object.assign(new Array(35).fill(value)), mastered });

test("practice pace: the paced skills are the server's slots, and each pace is its rule's own timer", () => {
  assert.deepEqual(
    [...PACED].sort((a, b) => a - b),
    [...SERVER_SKILL_SLOTS].sort((a, b) => a - b),
  );
  assert.deepEqual(
    [...SERVED_COUNTS].sort((a, b) => a - b),
    [JUMP, STEALTH, SWIM, RUN].sort((a, b) => a - b),
  );
  assert.deepEqual(
    [...FREE_COUNTS].sort((a, b) => a - b),
    [JUMP, SWIM, RUN].sort((a, b) => a - b),
    'the motion a batch carries',
  );
  assert.equal(PUPIL_FACTOR, MENTOR_PUPIL_TALLY);
  assert.equal(MOVE_CREDIT_CAP, 2);
  assert.equal(PACE_MS[RUN], 250, "the run's quarter second");
  assert.equal(PACE_MS[JUMP], JUMP_FLOOR_S * 1000);
  const minute = 60_000 / HELD_MINUTES_PER_REAL_MINUTE;
  assert.equal(PACE_MS[SWIM], minute);
  assert.equal(PACE_MS[STEALTH], minute);
  const slip = REGAIN_HOLD_SKILL_CHECK_FREQUENCY * SYSTEM_TIMER_UPDATES_DIVISOR * 1000;
  assert.ok(PACE_MS[CLIMB] <= slip && PACE_MS[CLIMB] > slip - 1, 'the slip check, rounded down so no honest climb is cut');
});

test('practice pace: a claim takes the rise within the time since the last checkpoint, keeps the rest for later, and a count sent twice claims nothing twice (mutants: the rise; seen)', () => {
  let { p, take } = practiceClaim(newPractice(), { [RUN]: 200 }, 60_000, sheet());
  assert.deepEqual(take, { [RUN]: 200 });
  ({ p, take } = practiceClaim(p, { [RUN]: 200 }, 61_000, sheet()));
  assert.deepEqual(take, {}, 'the same count again');
  ({ p, take } = practiceClaim(p, { [RUN]: 900 }, 62_000, sheet()));
  assert.deepEqual(take, { [RUN]: 4 }, 'four a second since the last checkpoint');
  assert.equal(p.seen[RUN], 204, 'seen counts what was taken');
  ({ p, take } = practiceClaim(p, { [RUN]: 900 }, 122_000, sheet()));
  assert.deepEqual(take, { [RUN]: 240 }, "the rest is the page's, and takes time of its own");
  ({ take } = practiceClaim(p, { [RUN]: 400 }, 600_000, sheet()));
  assert.deepEqual(take, {}, 'a count below what was taken claims nothing');
});

test('practice pace: held time no claim spent goes at the checkpoint: idle hours bank nothing, and a pace starts with no room (mutants: the floor; the start)', () => {
  const H = 3_600_000;
  const climbPast = sheet(120, [CLIMB]);
  const stealthPast = sheet(120, [STEALTH]);
  // ten held hours of checkpoints that claim nothing, then a claim a second after the last
  for (const [i, past] of [
    [CLIMB, climbPast],
    [JUMP, sheet()],
    [RUN, sheet()],
    [STEALTH, stealthPast],
    [SWIM, sheet()],
  ]) {
    let p = newPractice();
    for (let t = 300_000; t <= 10 * H; t += 300_000) p = practiceClaim(p, {}, t, past).p;
    const { take } = practiceClaim(p, { [i]: 10_000_000 }, 10 * H + 1000, past);
    const bank = { [CLIMB]: MOVE_CREDIT_CAP * PACE_MS[CLIMB], [JUMP]: JUMP_CREDIT_BANK * PACE_MS[JUMP] }[i] ?? 0;
    const most = Math.floor((1000 + bank) / PACE_MS[i]);
    assert.equal(take[i] ?? 0, most, `skill ${i}: a second and its own bank`);
  }
  // Stealth runs beside the other lanes: hours of running bank it no time either
  let p = newPractice();
  for (let k = 1; k <= 60; k++) p = practiceClaim(p, { [RUN]: k * 2400 }, k * 600_000, stealthPast).p;
  assert.equal(
    practiceClaim(p, { [RUN]: 60 * 2400, [STEALTH]: 1_000_000 }, 10 * H + 5000, stealthPast).take[STEALTH],
    1,
  );
  // a pace started at a clock already run holds no room before it
  assert.deepEqual(practiceClaim(newPractice(10 * H), { [RUN]: 1_000_000 }, 10 * H, sheet()).take, {});
  assert.deepEqual(practiceClaim(null, { [RUN]: 1_000_000 }, 10 * H, sheet()).take, {}, 'nor one with no state');
});

test('practice pace: a body swims, climbs or runs one at a time, a run may jump, two jumps are banked, and Stealth runs beside them (mutants: the joint lane; the jump bank)', () => {
  // a minute held, all of it run, and jumped, and sneaked
  let { p, take } = practiceClaim(newPractice(), { [RUN]: 240, [JUMP]: 200, [STEALTH]: 50 }, 60_000, sheet());
  assert.deepEqual(
    take,
    { [JUMP]: 135, [RUN]: 240, [STEALTH]: 12 },
    'a run jumps: 133 in a minute and the bank of 2; Stealth once a game minute',
  );
  ({ p, take } = practiceClaim(
    p,
    { [RUN]: 240, [JUMP]: 200, [STEALTH]: 50, [SWIM]: 12, [CLIMB]: 100 },
    60_000,
    sheet(),
  ));
  assert.deepEqual(take, {}, 'no swim or climb in a minute run');
  // the bank alone at no time held
  assert.deepEqual(practiceClaim(newPractice(), { [JUMP]: 5 }, 0, sheet()).take, { [JUMP]: 2 });
  assert.equal(JUMP_CREDIT_BANK, 2);
  // the page's own bucket gives no more than the claim takes
  const bank = { n: JUMP_CREDIT_BANK };
  let jumps = 0;
  for (let i = 0; i < 600; i++) if (paceJump(bank, 0.1, true)) jumps++;
  assert.equal(
    practiceClaim(newPractice(), { [JUMP]: jumps }, 60_000, sheet()).take[JUMP],
    jumps,
    "the page's jumps at its fastest",
  );
  assert.deepEqual(
    practiceClaim(newPractice(), { [SWIM]: 12, [RUN]: 10 }, 60_000, sheet()).take,
    { [SWIM]: 12 },
    'no run in a minute swum',
  );
  // a climb shares the swim's lane
  ({ take } = practiceClaim(newPractice(), { [SWIM]: 6, [CLIMB]: 200 }, 60_000, sheet()));
  assert.deepEqual(take, { [CLIMB]: 200, [SWIM]: 1 }, 'the climb first: 200 checks leave 5.2 s');
});

test("practice pace: the game server's uses spend the same pace, and a run and a swim it counts at once take the time once (mutants: the server spends nothing; the overlap)", () => {
  const p = practiceSpent(newPractice(), { [RUN]: 200, [SKILLS.LongBlade]: 9 }, sheet(), 60_000);
  assert.equal(p?.r, 200 * PACE_MS[RUN]);
  assert.deepEqual(practiceClaim(p, { [RUN]: 100 }, 60_000, sheet()).take, { [RUN]: 40 });
  assert.equal(practiceSpent(null, { [SKILLS.LongBlade]: 9 }, sheet(), 0), null, 'an unpaced use moves nothing');
  // a minute run in water in a served room: the server counts 240 runs and 12 swims, a minute of body time
  const served = practiceSpent(newPractice(), { [RUN]: 240, [SWIM]: 12 }, sheet(), 60_000);
  assert.equal(served?.r + served?.b, 60_000, 'the lanes hold no more than the time held');
  const climb = practiceClaim(served, { [CLIMB]: 100 }, 90_000, sheet());
  assert.deepEqual(climb.take, { [CLIMB]: 100 }, 'thirty seconds of climbing after it');
  assert.deepEqual(
    practiceClaim(climb.p, { [CLIMB]: 100, [RUN]: 240 }, 150_000, sheet()).take,
    { [RUN]: 240 },
    'and a minute run outdoors',
  );
});

test('practice pace: a seated hour is spent as it goes, so a claim after the seat left takes only the time since (mutants: seated claims wait)', () => {
  let p = newPractice();
  // checkpoints each ten minutes, the game server's 40 runs a checkpoint folding, and a page claiming runs beside them
  for (let k = 1; k <= 6; k++) {
    p = /** @type {any} */ (practiceSpent(p, { [RUN]: 40 }, sheet(), k * 600_000));
    p = practiceClaim(p, { [RUN]: k * 2400 }, k * 600_000, sheet()).p;
  }
  const { take } = practiceClaim(p, { [RUN]: 6 * 2400 + 10_000 }, 3_601_000, sheet());
  assert.ok((take[RUN] ?? 0) <= 4 + 6 * 40, `runs taken at the leave: ${take[RUN]}`);
});

test("practice pace: a pupil's skills below 100 go at its factor, and past 100 at the plain pace (mutants: the factor unread)", () => {
  assert.deepEqual(practiceClaim(newPractice(), { [RUN]: 1000 }, 60_000, sheet(), { pupil: true }).take, {
    [RUN]: 288,
  });
  assert.deepEqual(practiceClaim(newPractice(), { [RUN]: 1000 }, 60_000, sheet()).take, { [RUN]: 240 });
  assert.deepEqual(
    practiceClaim(newPractice(), { [RUN]: 1000 }, 60_000, sheet(120, [RUN]), { pupil: true }).take,
    { [RUN]: 242 },
    'past 100, the plain pace and its bank',
  );
  const spent = practiceSpent(newPractice(), { [RUN]: 288 }, sheet(), 60_000, { pupil: true });
  assert.equal(spent?.r, 60_000, "the game server's pupil uses spend the pupil's pace");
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
  const { p, take } = practiceClaim(newPractice(), { [STEALTH]: 24 }, 120_000, past);
  assert.equal(take[STEALTH], Math.floor(page), 'the claim is cut to the law');
  assert.ok(p && p.sw >= 0 && p.sw < 1, 'the fraction is carried');
  // an hour sneaked: about 4 a minute once the counter settles, and the free burst before it
  const hour = stealthLaw(newPractice(), 3_600_000).w;
  const ten = stealthLaw(newPractice(), 600_000).w;
  const steady = (hour - ten) / 50;
  assert.ok(steady > 4 && steady < 4.1, `${steady} a minute`);
  assert.ok(ten - 10 * steady > 6 && ten - 10 * steady < 12, 'the burst');
  // unmastered at 120, Stealth keeps the plain pace
  assert.deepEqual(practiceClaim(newPractice(), { [STEALTH]: 24 }, 120_000, sheet(120)).take, { [STEALTH]: 24 });
  // the game server's uses past 100 spend the law's weight
  const spent = practiceSpent(newPractice(), { [STEALTH]: 5 }, past, 120_000);
  assert.equal(spent?.sw, -5);
  assert.equal(practiceClaim(spent, { [STEALTH]: 24 }, 120_000, past).take[STEALTH], Math.floor(page) - 5);
});

test("practice pace: past 100 a quiet sneak keeps the free burst of 6 for the checks after it (mutants: the carry's cap)", () => {
  const past = sheet(110, [STEALTH]);
  // ten quiet minutes, one check, a checkpoint; then six checks in thirty seconds, one a game minute
  const first = practiceClaim(newPractice(), { [STEALTH]: 1 }, 600_000, past);
  assert.equal(first.take[STEALTH], 1);
  assert.equal(practiceClaim(first.p, { [STEALTH]: 7 }, 630_000, past).take[STEALTH], 6, 'the page earned 6');
  // five minutes of checks: the law's weight, and no more than the burst carried
  const after = practiceClaim(first.p, { [STEALTH]: 1000 }, 900_000, past).take[STEALTH];
  assert.equal(after, Math.floor(stealthLaw(first.p, 900_000).w) + 6);
});

test("practice pace: an act that spends a skill's uses spends its lane to the act, so practice held back past it counts only the time after (mutants: the act spends nothing)", () => {
  const p = practiceRaised(newPractice(), [RUN, SKILLS.LongBlade], 60_000);
  assert.deepEqual(practiceClaim(p, { [RUN]: 400 }, 70_000, sheet()).take, { [RUN]: 40 });
  assert.equal(practiceRaised(p, [SKILLS.LongBlade], 60_000), p, 'no paced slot moves nothing');
});

test('practice pace: the state rides the held clock, and a bad one is none', () => {
  const { p } = practiceClaim(newPractice(), { [RUN]: 10 }, 60_000, sheet());
  const held = heldTicked({ ...newHeld(), pr: p ?? undefined }, 5);
  assert.deepEqual(heldOf(JSON.parse(JSON.stringify(held)))?.pr, p);
  assert.equal(heldOf({ ...newHeld(), pr: { ...p, r: -1 } })?.pr, undefined, 'a lane below 0');
  assert.equal(heldOf({ ...newHeld(), pr: { ...p, sw: 7 } })?.pr, undefined, 'more than the free burst carried');
  assert.notEqual(heldOf({ ...newHeld(), pr: { ...p, r: -1 } }), null, 'and the clock still reads');
  const { pt: _pt, ...old } = p;
  assert.equal(practiceOf(old)?.pt, 10 * PACE_MS[RUN], 'a state with no mark spent no time past its lanes');
  assert.deepEqual(
    practiceOf({ ...p, seen: { [RUN]: 3, 9: 4, [CLIMB]: -1 } })?.seen,
    { [RUN]: 3 },
    'a seen count of no paced skill goes',
  );
  assert.deepEqual(practiceCounts({ [RUN]: 3, [SKILLS.LongBlade]: 4, [JUMP]: 1.5 }), { [RUN]: 3 });
  assert.deepEqual(practiceCounts([1, 2]), {});
});
