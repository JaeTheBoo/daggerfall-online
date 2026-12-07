// The measure of the page's own skills against their paces (src/net/realm/skillPace.js): each timed skill's lane has
// room for the time since the last checkpoint and its bank, what passes it is counted, and nothing is ever cut.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  SKILL_PACE_MS,
  SKILL_PACE_BANK,
  SKILL_TIMED,
  SKILL_UNTIMED,
  SKILL_SLOTS,
  SCHOOL_SKILLS,
  SCHOOL_USES_A_CAST,
  skillPaceOf,
  skillPaceMeasured,
} from '../../src/net/realm/skillPace.js';
import { PACED, PUPIL_FACTOR } from '../../src/net/realm/practicePace.js';
import { SWING_PAIR_FLOOR_S, HOME_SWING_BANK, CAST_CREDIT_FLOOR_S } from '../../src/net/refereeUses.js';
import { SKILLS } from '../../src/systems/skills.js';
import { MAX_EFFECTS_PER_SPELL } from '../../src/systems/spell/spellMaker.js';
import { heldOf, newHeld } from '../../src/net/realm/heldClock.js';
import { notePractice, practiceSaved, setPracticeHome } from '../../src/systems/practiceDoor.js';

const LONG_BLADE = SKILLS.LongBlade;
const SWING_MS = SKILL_PACE_MS[LONG_BLADE];

test('skill pace: the ids and the limits it reads are the game\'s own', () => {
  assert.equal(Object.keys(SKILLS).length, SKILL_SLOTS);
  assert.deepEqual(SCHOOL_SKILLS, [SKILLS.Destruction, SKILLS.Restoration, SKILLS.Illusion, SKILLS.Alteration, SKILLS.Thaumaturgy, SKILLS.Mysticism]);
  assert.equal(SCHOOL_USES_A_CAST, MAX_EFFECTS_PER_SPELL);
  const swings = ['ShortBlade', 'LongBlade', 'HandToHand', 'Axe', 'BluntWeapon', 'Archery', 'CriticalStrike'].map((n) => SKILLS[n]);
  for (const skill of swings) assert.equal(SKILL_PACE_MS[skill], SWING_PAIR_FLOOR_S * 1000, `skill ${skill}`);
  for (const school of SCHOOL_SKILLS) assert.equal(SKILL_PACE_MS[school], (CAST_CREDIT_FLOOR_S * 1000) / MAX_EFFECTS_PER_SPELL);
  assert.equal(SKILL_PACE_BANK, HOME_SWING_BANK);
});

test('skill pace: every skill is paced once - the five motion skills there, thirteen timed here, the rest only counted', () => {
  assert.equal(SKILL_TIMED.length, 13);
  assert.equal(SKILL_UNTIMED.length, 17);
  const all = [...PACED, ...SKILL_TIMED, ...SKILL_UNTIMED].sort((a, b) => a - b);
  assert.deepEqual(all, Array.from({ length: SKILL_SLOTS }, (_, i) => i));
  for (const untimed of ['Medical', 'Etiquette', 'Streetwise', 'Lockpicking', 'Mercantile', 'Pickpocket', 'Backstabbing', 'Dodging'])
    assert.ok(SKILL_UNTIMED.includes(SKILLS[untimed]), untimed);
});

test('skill pace: a fresh measure sees the counts and holds back nothing', () => {
  const { state, rise, over } = skillPaceMeasured(null, { [LONG_BLADE]: 500, [SKILLS.Mercantile]: 9 }, 1_000);
  assert.deepEqual(state, { seen: { [LONG_BLADE]: 500, [SKILLS.Mercantile]: 9 }, pt: 1_000, at: {} });
  assert.deepEqual(rise, {});
  assert.deepEqual(over, {});
});

test('skill pace: an honest minute of swings and a bank\'s burst pass; a page past that is counted, and stays past until its lane catches up', () => {
  let m = skillPaceMeasured(null, { [LONG_BLADE]: 0 }, 0);
  const minute = Math.floor(60_000 / SWING_MS) + SKILL_PACE_BANK;
  m = skillPaceMeasured(m.state, { [LONG_BLADE]: minute }, 60_000);
  assert.deepEqual(m.rise, { [LONG_BLADE]: minute });
  assert.deepEqual(m.over, {}, 'a minute swung at the pair\'s floor, and the bank');
  m = skillPaceMeasured(m.state, { [LONG_BLADE]: minute + 400 }, 70_000);
  assert.ok(m.over[LONG_BLADE] > 360, `four hundred in ten seconds: ${m.over[LONG_BLADE]}`);
  // the next ten seconds of honest swings still find the lane ahead
  m = skillPaceMeasured(m.state, { [LONG_BLADE]: minute + 420 }, 80_000);
  assert.equal(m.over[LONG_BLADE], 20);
});

test('skill pace: a pupil goes at its factor, an untimed skill is only counted, and a count that falls is seen again', () => {
  let m = skillPaceMeasured(null, { [LONG_BLADE]: 0, [SKILLS.Etiquette]: 0 }, 0);
  const asPupil = Math.floor((60_000 * PUPIL_FACTOR) / SWING_MS) + SKILL_PACE_BANK;
  const pupil = skillPaceMeasured(m.state, { [LONG_BLADE]: asPupil }, 60_000, { pupil: true });
  assert.deepEqual(pupil.over, {});
  assert.ok(skillPaceMeasured(m.state, { [LONG_BLADE]: asPupil }, 60_000).over[LONG_BLADE] > 0, 'past a body without one');
  m = skillPaceMeasured(m.state, { [SKILLS.Etiquette]: 5_000 }, 1_000);
  assert.deepEqual(m.rise, { [SKILLS.Etiquette]: 5_000 });
  assert.deepEqual(m.over, {});
  m = skillPaceMeasured(m.state, { [SKILLS.Etiquette]: 10 }, 2_000);
  assert.equal(m.state.seen[SKILLS.Etiquette], 10, 'a new device starts its count again');
  assert.deepEqual(m.rise, {});
});

test('skill pace: the measure rides the held clock, and one the home cannot read is dropped, never the clock', () => {
  const state = { seen: { [LONG_BLADE]: 3, [PACED[0]]: 9 }, pt: 5_000, at: { [LONG_BLADE]: 4_000, [SKILLS.Etiquette]: 1 } };
  assert.deepEqual(skillPaceOf(state), { seen: { [LONG_BLADE]: 3 }, pt: 5_000, at: { [LONG_BLADE]: 4_000 } });
  for (const bad of [null, [], { seen: {}, at: {} }, { seen: [], pt: 0, at: {} }]) assert.equal(skillPaceOf(bad), null);
  assert.deepEqual(heldOf({ ...newHeld(), sp: state })?.sp, skillPaceOf(state));
  assert.equal(heldOf({ ...newHeld(), sp: 'x' })?.sp, undefined);
});

test('skill pace: a page playing through its home counts every slot in its practice, and its save keeps them all', () => {
  const entity = {};
  setPracticeHome(false);
  notePractice(entity, LONG_BLADE, 2);
  assert.equal(/** @type {any} */ (entity).practice, undefined, 'no home, no practice');
  setPracticeHome(true);
  try {
    notePractice(entity, LONG_BLADE, 2);
    notePractice(entity, SKILLS.Mercantile, 1);
    notePractice(entity, PACED[0], 3);
    notePractice(entity, 99, 1);
    assert.deepEqual(/** @type {any} */ (entity).practice, { [LONG_BLADE]: 2, [SKILLS.Mercantile]: 1, [PACED[0]]: 3 });
    assert.deepEqual(practiceSaved({ [LONG_BLADE]: 2, 35: 1, 0: -1, 1: 1.5, 2: 4 }), { [LONG_BLADE]: 2, 2: 4 });
  } finally {
    setPracticeHome(false);
  }
});
