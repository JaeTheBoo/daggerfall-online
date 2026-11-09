// A newborn realm character's skills at its first save (src/net/realm/birthMakeup.js birthSkillsRefusal): every roll
// and pool the creator gives passes, by hand or spent lowest-first, and an heir's hearth on its realm parent's primary
// and major skills. A skill no roll gives, a hearth past 3 or on another skill, a skill clock out of creation's reach,
// progress past 100, or more uses than the pace allows since creation is refused. Customs stays closed, so a crossing
// with every skill at 100 never lands.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { birthSkillsRefusal, OWN_MINUTE_MS } from '../../src/net/realm/birthMakeup.js';
import { firstSaveRefusal } from '../../server-account/src/realm.js';
import { rollSkills, spendPoolLowest } from '../../src/systems/chargen.js';
import { skillUp } from '../../src/ui/chargen.js';
import { bornValues, familyRng, hearthOf } from '../../src/systems/legacy/family.js';
import { HEARTH_MAX } from '../../src/systems/legacy/legacyLaw.js';
import { levelUpSkillSum, SKILLS } from '../../src/systems/skills.js';
import { PACE_MS } from '../../src/net/realm/practicePace.js';
import { ONLINE_MINUTES_PER_MS } from '../../src/net/wire.js';
import { lawfulBirth, firstSaveFor } from '../../tools/lib/lawfulBirth.mjs';
import { freshSave } from '../realmSeat.mjs';

const { Running: RUN, Jumping: JUMP, Climbing: CLIMB, Stealth: STEALTH, Swimming: SWIM, Mercantile: MERC } = SKILLS;
const BORN_AT = 600_000;
const GROUPS = /** @type {const} */ (['primary', 'major', 'minor']);

/** A newborn of the fixture's class with `skills`, its sums agreeing, stamped as the page stamps one. */
function newborn(skills, extra = {}) {
  const birth = lawfulBirth();
  const sum = levelUpSkillSum({ career: birth.career, skills });
  return {
    ...birth,
    skills,
    startingLevelUpSkillSum: sum,
    currentLevelUpSkillSum: sum,
    classicMinutes: BORN_AT + 1,
    lastSkillCheckTime: BORN_AT,
    skillUses: new Array(35).fill(0),
    skillProgress: null,
    ...extra,
  };
}
/** The wizard's roll with each group's pool spent by hand, one point at a time on a skill `rng` picks. */
function handSpent(career, rng) {
  const { skills, groupPools } = rollSkills(career, rng);
  for (const g of GROUPS) {
    const ids = career[`${g}Skills`];
    let pool = groupPools[g];
    while (pool > 0) {
      const id = ids[Math.floor(rng() * ids.length)];
      ({ working: skills[id], pool } = skillUp(skills[id], pool));
    }
  }
  return skills;
}

test('birth skills: every roll creation gives passes - by hand, lowest-first, the top and the bottom of each roll', () => {
  const { career } = lawfulBirth();
  const rng = familyRng(31);
  for (let k = 0; k < 2_000; k++) assert.equal(birthSkillsRefusal(newborn(handSpent(career, rng))), null, `hand ${k}`);
  for (let k = 0; k < 500; k++) {
    const { skills, groupPools } = rollSkills(career, rng);
    for (const g of GROUPS) spendPoolLowest(skills, career[`${g}Skills`], groupPools[g]);
    assert.equal(birthSkillsRefusal(newborn(skills)), null, `lowest-first ${k}`);
  }
  for (const roll of [0, 0.999999]) {
    const { skills } = rollSkills(career, () => roll);
    for (const g of GROUPS) skills[career[`${g}Skills`][0]] += 6;
    assert.equal(birthSkillsRefusal(newborn(skills)), null, `every roll at ${roll}, each pool on one skill`);
  }
  assert.equal(birthSkillsRefusal(freshSave()), null, "the fixtures' newborn");
  assert.equal(firstSaveRefusal(firstSaveFor(JSON.stringify(newborn(handSpent(career, rng))), 'r1'), { id: 'r1' }), null);
});

test('birth skills: a skill no roll gives is refused - outside the class past 6 or under 3, under its floor, a pool past 6 (mutants: each bound)', () => {
  const { career } = lawfulBirth();
  const { skills } = rollSkills(career, () => 0.999999);
  for (const g of GROUPS) skills[career[`${g}Skills`][0]] += 6;
  const at = (/** @type {number} */ id, /** @type {number} */ v) => birthSkillsRefusal(newborn(skills.map((x, i) => (i === id ? v : x))));
  const outside = [...Array(35).keys()].find((i) => !Object.values(career).flat().includes(i) && i !== 5);
  assert.equal(at(outside, 6), null);
  assert.equal(at(outside, 7), 'skills', 'a skill outside the class past 6');
  assert.equal(at(outside, 2), 'skills', 'and under 3');
  for (const [g, floor] of [['primary', 28], ['major', 18], ['minor', 13]]) {
    const ids = career[`${g}Skills`];
    assert.equal(at(ids[1], floor), null, `${g} on its floor`);
    assert.equal(at(ids[1], floor - 1), 'skills', `${g} under its floor`);
    assert.equal(at(ids[1], floor + 3), null, `${g}: the top roll, the pool spent on another`);
    assert.equal(at(ids[1], floor + 4), 'skills', `${g}: one past the group's pool`);
  }
  assert.equal(at(outside, 4.5), 'skills', 'a skill is a whole number');
  assert.equal(birthSkillsRefusal(newborn(skills.slice(0, 34))), 'skills', 'all 35');
  assert.equal(birthSkillsRefusal(newborn(new Array(35).fill(100))), 'skills');
});

test("birth skills: an heir carries up to 3 on each of its realm parent's primary and major skills, now or before a swap, and on no other (mutants: the hearth; the swapped lists)", () => {
  const { career } = lawfulBirth();
  const rng = familyRng(32);
  // the parent the line recorded: another class, so its six land in any of the heir's groups and outside them
  const parentGroups = { primary: [career.primarySkills[0], career.majorSkills[0], career.minorSkills[0]], major: [20, 22, 23] };
  const parent = { skills: new Array(35).fill(95), groups: parentGroups };
  const hearth = hearthOf(parent);
  assert.deepEqual(Object.values(hearth), new Array(6).fill(HEARTH_MAX));
  const kept = {
    career: { primarySkills: parentGroups.primary, majorSkills: parentGroups.major, minorSkills: [] },
    skills: parent.skills,
  };
  for (let k = 0; k < 500; k++) {
    const { skills } = bornValues({ blood: {}, hearth }, { stats: {}, skills: handSpent(career, rng) });
    assert.equal(birthSkillsRefusal(newborn(skills), { heir: kept }), null, `heir ${k}`);
  }
  const { skills: top } = bornValues({ blood: {}, hearth }, { stats: {}, skills: handSpent(career, () => 0.999999) });
  assert.equal(birthSkillsRefusal(newborn(top)), 'skills', 'no realm parent, no hearth');
  assert.equal(
    birthSkillsRefusal(newborn(top), { heir: { career: { primarySkills: [0, 1, 2], majorSkills: [3, 4, 6] } } }),
    'skills',
    "another parent's skills",
  );
  const swapped = {
    career: { primarySkills: [30, 31, 32], majorSkills: [33, 34, 29] },
    skills: parent.skills,
    swappedFrom: [[parentGroups.primary, parentGroups.major, [7, 8, 9, 10, 11, 12]]],
  };
  assert.equal(
    birthSkillsRefusal(newborn(top), { heir: swapped }),
    null,
    'lists the parent gave up since the line recorded them',
  );
  const over = [...top];
  over[20] += 1;
  assert.equal(birthSkillsRefusal(newborn(over), { heir: kept }), 'skills', 'a hearth past 3');
});

test("birth skills: an heir's hearth is one career's six at the parent's own floor(value / 20), never the union of its kept careers (mutants: the parent's value; one career)", () => {
  const born = lawfulBirth();
  const cls = new Set([...born.career.primarySkills, ...born.career.majorSkills, ...born.career.minorSkills]);
  const misc = Array.from({ length: 35 }, (_, i) => i).filter((i) => !cls.has(i));
  const at = (/** @type {Record<number, number>} */ plus, /** @type {any} */ heir) => {
    const skills = [...born.skills];
    for (const [i, n] of Object.entries(plus)) skills[Number(i)] = 6 + n;
    return birthSkillsRefusal(newborn(skills), { heir });
  };
  const [a, b, c, d] = misc;
  const lists = (/** @type {number[]} */ six) => [six.slice(0, 3), six.slice(3, 6), [24, 25, 26, 27, 28, 29]];
  const one = [a, b, 20, 21, 22, 23];
  const two = [c, d, 30, 31, 32, 33];
  const skillsAt = (/** @type {number} */ v) => new Array(35).fill(v);
  const heir = (/** @type {number} */ v, /** @type {number[][]} */ kept) => ({
    career: born.career,
    skills: skillsAt(v),
    swappedFrom: kept.map(lists),
  });
  assert.equal(at({ [a]: 3, [b]: 3 }, heir(60, [one])), null, 'one kept career, the parent at 60');
  assert.equal(at({ [a]: 3, [b]: 3 }, heir(0, [one])), 'skills', 'a parent at 0 hands nothing down');
  assert.equal(at({ [a]: 2 }, heir(40, [one])), null, 'a parent at 40 hands 2');
  assert.equal(at({ [a]: 3 }, heir(59, [one])), 'skills', 'and at 59 no more');
  assert.equal(at({ [a]: 3, [c]: 3 }, heir(100, [one, two])), 'skills', 'the union of two kept careers');
  assert.equal(at({ [c]: 3, [d]: 3 }, heir(100, [one, two])), null, 'either one of them');
});

test('birth skills: the skill check stamped at creation and a session trained then, at most six hours back; no progress past 100 (mutants: the clock; progress)', () => {
  const skills = lawfulBirth().skills;
  const at = (/** @type {any} */ extra) => birthSkillsRefusal(newborn([...skills], extra));
  assert.equal(at({ classicMinutes: BORN_AT + 360 }), null);
  assert.equal(at({ classicMinutes: BORN_AT + 361 }), 'clock', 'past six hours');
  assert.equal(at({ classicMinutes: BORN_AT - 1 }), 'clock', 'a check after the save');
  assert.equal(at({ lastSkillCheckTime: undefined }), 'clock', 'a newborn was stamped');
  assert.equal(at({ classicMinutes: undefined }), 'clock');
  assert.equal(at({ timeOfLastSkillTraining: BORN_AT }), null);
  assert.equal(at({ timeOfLastSkillTraining: 0 }), 'clock', 'a session long before the birth');
  assert.equal(at({ timeOfLastSkillTraining: BORN_AT + 2 }), 'clock', 'one after the save');
  assert.equal(at({ skillProgress: new Array(35).fill(0) }), 'progress');
});

test("birth skills: the server's five at their pace since creation, the page's own whole within the tally's clamp (mutants: the pace; the page's slots)", () => {
  assert.equal(OWN_MINUTE_MS, 1 / ONLINE_MINUTES_PER_MS, 'the own clock online');
  const skills = lawfulBirth().skills;
  const uses = (/** @type {Record<number, number>} */ by, minutes = 2) => {
    const u = new Array(35).fill(0);
    for (const [i, n] of Object.entries(by)) u[Number(i)] = n;
    return birthSkillsRefusal(newborn([...skills], { skillUses: u, classicMinutes: BORN_AT + minutes }));
  };
  // two minutes on the clock, and the floored stamp's minute: 15 seconds
  const ms = 3 * OWN_MINUTE_MS;
  assert.equal(uses({ [RUN]: ms / PACE_MS[RUN] }), null, 'a run the whole time');
  assert.equal(uses({ [RUN]: ms / PACE_MS[RUN] + 1 }), 'uses');
  assert.equal(uses({ [JUMP]: Math.floor(ms / PACE_MS[JUMP]) + 2 }), null, 'a jump the whole time, two banked');
  assert.equal(uses({ [JUMP]: Math.floor(ms / PACE_MS[JUMP]) + 3 }), 'uses');
  assert.equal(uses({ [STEALTH]: 3 }), null);
  assert.equal(uses({ [STEALTH]: 4 }), 'uses');
  assert.equal(uses({ [SWIM]: 3, [RUN]: 1 }), 'uses', 'a body swims or runs, one at a time');
  assert.equal(uses({ [CLIMB]: 1, [RUN]: 60 }), 'uses');
  assert.equal(uses({ [RUN]: 7_200 }, 360), null, 'six hours of running');
  assert.equal(uses({ [MERC]: 20_000 }), null, "the page's own skill is its word at every save");
  assert.equal(uses({ [MERC]: 20_001 }), 'uses');
  assert.equal(uses({ [MERC]: 1.5 }), 'uses');
  assert.equal(birthSkillsRefusal(newborn([...skills], { skillUses: undefined })), null, 'none kept is none used');
  assert.equal(birthSkillsRefusal(newborn([...skills], { skillUses: [0] })), 'uses');
});

test('customs stays closed: a crossing with every skill at 100 is refused before its save is read, and a newborn so is no birth', () => {
  const maxed = freshSave({ characterId: 'r1', skills: new Array(35).fill(100), startingLevelUpSkillSum: 600, currentLevelUpSkillSum: 600 });
  const text = JSON.stringify(maxed);
  assert.deepEqual(firstSaveRefusal(text, { id: 'r1', origin_id: 'offline-1', summary: '{"level":1}' }), { error: 'customs-closed' });
  assert.deepEqual(firstSaveRefusal(text, { id: 'r1', origin_id: null }), { error: 'realm-birth' });
  const misc = freshSave({ characterId: 'r1' });
  misc.skills = misc.skills.map((v) => (v === 3 ? 100 : v));
  assert.deepEqual(firstSaveRefusal(JSON.stringify(misc), { id: 'r1', origin_id: null }), { error: 'realm-birth' }, 'every skill outside the class at 100');
  const toml = readFileSync(new URL('../../server-account/wrangler.toml', import.meta.url), 'utf8');
  assert.doesNotMatch(toml, /^\s*REALM_CUSTOMS\s*=/m, 'no deploy opens customs');
});
