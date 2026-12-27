// A Mastery Scroll read as law (src/systems/scrolls/masteryScroll.js): the plan worked out before a read, the read act
// the page and the judge run alike, and its shape (net/realm/actKinds.js masteryScroll). The skill goes back to 100 and
// frees its slot, the level's sum loses the climb, a path built on it is cleared, and each level the climb earned is
// taken back with its seeded health roll and five points the player chooses. Earning the levels again gives the same
// health back.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { createCharacter } from '../../../src/systems/chargen.js';
import { SKILLS } from '../../../src/systems/skills.js';
import { STAT_KEYS_ORDER } from '../../../src/systems/statMods.js';
import { earnedLevel } from '../../../src/systems/advancement.js';
import { heldSum } from '../../../src/systems/levelClimb.js';
import { LEVEL_CAP } from '../../../src/systems/levelCap.js';
import { ONLINE_BONUS_POOL } from '../../../src/systems/levelEven.js';
import { LEVELING_VIRTUE } from '../../../src/systems/oblivionLeveling.js';
import { levelOwed, levelUpAct } from '../../../src/systems/levelUpAct.js';
import { masterSkill, isMasteredSkill, masterySlots, forgetMasteryPractice } from '../../../src/systems/masterSkills.js';
import { chooseMartialPath, martialOfPair, martialPathOf } from '../../../src/systems/martialPaths.js';
import { actValid } from '../../../src/net/realm/actKinds.js';
import { scrollsHeld } from '../../../src/net/scrollLaw.js';
import { giveScroll } from '../../../src/systems/scrolls/scrolls.js';
import { runActRule } from '../../../src/systems/realmActRules.js';
import {
  MASTERY_GIVE_BACK_MOST,
  MASTERY_LEVELS_MOST,
  attributeFloors,
  giveBackRefusal,
  masteryReadPlan,
  masteryReadText,
  masteryScrollRefusal,
  readMasteryScroll,
} from '../../../src/systems/scrolls/masteryScroll.js';

const { LongBlade: LB, Axe: AX, Dodging: DG } = SKILLS;
const ACT_ID = '0123456789abcdef';
const career = {
  name: 'W', hitPointsPerLevel: 12, advancementMultiplier: 1.0,
  strength: 60, intelligence: 40, willpower: 45, agility: 55,
  endurance: 60, personality: 40, speed: 50, luck: 50,
  primarySkills: [LB, AX, SKILLS.CriticalStrike],
  majorSkills: [SKILLS.BluntWeapon, DG, SKILLS.Jumping],
  minorSkills: [SKILLS.ShortBlade, SKILLS.Archery, SKILLS.Running, SKILLS.Swimming, SKILLS.Climbing, SKILLS.Medical],
};
/** Each level's five points on Strength, so no level-up moves the Endurance a health roll reads. */
const ON_STRENGTH = [5, 0, 0, 0, 0, 0, 0, 0];
const seq = (...v) => { let i = 0; return () => v[Math.min(i++, v.length - 1)]; };

/** Every level the sums owe, taken through the level-up act with `spread`. @param {any} p */
function takeOwedLevels(p, spread = ON_STRENGTH) {
  while (levelOwed(p)) assert.equal(levelUpAct(p, { s: spread, to: p.level + 1 }).ok, true);
}

/** An online character with `id` mastered at 100 and its levels taken; then the skill climbed to `climb` and the
 *  levels that climb earned taken too, each one's points on Strength. Answers the sheet and where it stood at 100. */
function climber({ id = LB, climb = 170, scrolls = 1 } = {}) {
  const p = { isPlayer: true, reflexes: 2, items: [] };
  createCharacter(p, career, 16, { rolls: seq(0) });
  Object.assign(p, { _online: true, characterId: 'r-mastery' });
  p.skills[id] = 100;
  assert.equal(masterSkill(p, id).ok, true);
  takeOwedLevels(p);
  const at100 = { level: p.level, maxHealth: p.maxHealth, stats: { ...p.stats }, sum: heldSum(p) };
  p.skills[id] = climb;
  takeOwedLevels(p);
  for (let n = 0; n < scrolls; n++) giveScroll(p.items, 'mastery');
  return { p, at100 };
}

/** The read's arguments for `plan`, its points taken from Strength. @param {any} plan */
const fromStrength = (plan) => ({ id: plan.id, n: plan.lost, s: [plan.pool, 0, 0, 0, 0, 0, 0, 0] });

test('mastery scroll, the plan: the levels the climb earned, five points each, their health, and nothing written (mutants: the climb kept in the sum; the levels never taken back)', () => {
  const { p, at100 } = climber();
  assert.ok(p.level > at100.level, 'the climb past 100 earned levels');
  const before = JSON.stringify({ skills: p.skills, masteredSkills: p.masteredSkills, level: p.level, sum: p.currentLevelUpSkillSum });
  const plan = /** @type {any} */ (masteryReadPlan(p, LB));
  assert.equal(JSON.stringify({ skills: p.skills, masteredSkills: p.masteredSkills, level: p.level, sum: p.currentLevelUpSkillSum }), before, 'a plan writes nothing');
  assert.equal(plan.lost, p.level - at100.level);
  assert.equal(plan.level, at100.level);
  assert.equal(plan.pool, plan.lost * ONLINE_BONUS_POOL);
  assert.equal(plan.sum, at100.sum, 'the stored sum loses the climb, and only the climb');
  assert.equal(plan.health, p.maxHealth - at100.maxHealth, 'each level\'s own seeded roll');
  assert.deepEqual(plan.paths, []);
  assert.deepEqual(plan.floors, STAT_KEYS_ORDER.map((k) => career[k]), 'the class\'s own base for each attribute');
});

test('mastery scroll, the read: the skill back at 100 and its slot free, the levels, points and health taken back, one scroll gone (mutants: the scroll kept; the skill left above 100; the slot kept; the stats untouched)', () => {
  const { p, at100 } = climber({ scrolls: 2 });
  p.skillUses[LB] = 77;
  const plan = /** @type {any} */ (masteryReadPlan(p, LB));
  const strength = p.stats.strength;
  const r = readMasteryScroll(p, fromStrength(plan));
  assert.equal(r.ok, true, r.text);
  assert.equal(r.text, masteryReadText(plan));
  assert.equal(isMasteredSkill(p, LB), false);
  assert.equal(masterySlots(p, 'primary').used, 0, 'its slot free for another primary skill');
  assert.equal(p.skills[LB], 100);
  assert.equal(p.skillUses[LB], 0, 'its climb\'s practice gone');
  assert.equal(p.level, at100.level);
  assert.equal(p.stats.strength, strength - plan.pool);
  assert.equal(p.maxHealth, at100.maxHealth);
  assert.equal(p.currentLevelUpSkillSum, at100.sum);
  assert.equal(earnedLevel(p), p.level, 'no level owed, none above what the sums earn');
  assert.equal(p.readyToLevelUp, false);
  assert.equal(scrollsHeld(p.items, 'mastery'), 1, 'one of the two scrolls');
});

test('mastery scroll, earned again: mastering the skill again and climbing as far gives the same levels and health back (mutants: the roll read at another level)', () => {
  const { p } = climber();
  const after = { level: p.level, maxHealth: p.maxHealth };
  const plan = /** @type {any} */ (masteryReadPlan(p, LB));
  assert.equal(readMasteryScroll(p, fromStrength(plan)).ok, true);
  assert.equal(masterSkill(p, LB).ok, true);
  p.skills[LB] = 170;
  takeOwedLevels(p);
  assert.deepEqual({ level: p.level, maxHealth: p.maxHealth }, after);
});

test('mastery scroll, no climb: a skill mastered at 100 takes no level and gives back no points', () => {
  const { p } = climber({ climb: 100 });
  const level = p.level;
  const plan = /** @type {any} */ (masteryReadPlan(p, LB));
  assert.deepEqual([plan.lost, plan.pool, plan.health], [0, 0, 0]);
  assert.equal(readMasteryScroll(p, { id: LB, n: 0, s: [0, 0, 0, 0, 0, 0, 0, 0] }).ok, true);
  assert.equal(p.level, level);
  assert.equal(isMasteredSkill(p, LB), false);
});

test('mastery scroll, a path built on the skill is cleared with it, and no other (mutants: the path kept)', () => {
  const { p } = climber({ climb: 100 });
  p.skills[AX] = 100;
  assert.equal(masterSkill(p, AX).ok, true);
  const path = /** @type {any} */ (martialOfPair(LB, AX));
  assert.equal(chooseMartialPath(p, path.id).ok, true);
  p.arcanePath = null;
  const plan = /** @type {any} */ (masteryReadPlan(p, LB));
  assert.deepEqual(plan.paths, [{ family: 'martial', name: path.name }]);
  const r = readMasteryScroll(p, { id: LB, n: plan.lost, s: [plan.pool, 0, 0, 0, 0, 0, 0, 0] });
  assert.equal(r.ok, true);
  assert.equal(martialPathOf(p), null);
  assert.match(r.text, new RegExp(path.name));
  assert.equal(isMasteredSkill(p, AX), true, 'the pair\'s other skill stays mastered');
});

test('mastery scroll, refusals: no scroll, a skill not mastered, another leveling, a plan that moved, points that do not add up or go below the class (mutants: each check dropped)', () => {
  const none = climber({ scrolls: 0 }).p;
  assert.match(/** @type {string} */ (masteryScrollRefusal(none, LB)), /Mastery Scroll/);
  assert.equal(masteryReadPlan(none, LB), null);
  const { p } = climber();
  assert.match(/** @type {string} */ (masteryScrollRefusal(p, DG)), /not mastered/);
  assert.equal(masteryScrollRefusal(p, LB), null);
  assert.match(/** @type {string} */ (masteryScrollRefusal({ ...p, levelingSystem: LEVELING_VIRTUE }, LB)), /another way/);
  const plan = /** @type {any} */ (masteryReadPlan(p, LB));
  const unchanged = JSON.stringify(p);
  assert.match(readMasteryScroll(p, { ...fromStrength(plan), n: plan.lost + 1 }).text, /levels changed/);
  assert.match(readMasteryScroll(p, { ...fromStrength(plan), s: [plan.pool - 1, 0, 0, 0, 0, 0, 0, 0] }).text, /to give back/);
  const tooMuch = [0, 0, 0, 0, 0, 0, 0, 0];
  tooMuch[1] = plan.pool;   // Intelligence never rose above the class's base
  assert.match(readMasteryScroll(p, { id: LB, n: plan.lost, s: tooMuch }).text, /starting value/);
  assert.match(readMasteryScroll(p, { id: LB, n: plan.lost, s: [1, 2, 3] }).text, /do not add up/);
  assert.equal(JSON.stringify(p), unchanged, 'a refused read changes nothing');
  assert.equal(giveBackRefusal(p, plan, fromStrength(plan).s), null);
});

test('mastery scroll, a pool the attributes cannot hold: fewer points, only those above the floors', () => {
  const { p } = climber();
  const floors = attributeFloors(p);
  STAT_KEYS_ORDER.forEach((k, i) => { p.stats[k] = floors[i]; });
  p.stats.luck += 3;
  const plan = /** @type {any} */ (masteryReadPlan(p, LB));
  assert.ok(plan.lost * ONLINE_BONUS_POOL > 3);
  assert.equal(plan.pool, 3);
  assert.equal(readMasteryScroll(p, { id: LB, n: plan.lost, s: [0, 0, 0, 0, 0, 0, 0, 3] }).ok, true);
  assert.equal(p.stats.luck, floors[7]);
});

test('mastery scroll, the act: its shape bounds the levels and points, the judge\'s rule is the law\'s, and no rule draws from Math.random (mutants: the bounds; the rule unregistered)', () => {
  assert.equal(MASTERY_LEVELS_MOST, LEVEL_CAP - 1);
  assert.equal(MASTERY_GIVE_BACK_MOST, MASTERY_LEVELS_MOST * ONLINE_BONUS_POOL);
  const most = { id: LB, n: MASTERY_LEVELS_MOST, s: [MASTERY_GIVE_BACK_MOST, 0, 0, 0, 0, 0, 0, 0], i: ACT_ID };
  assert.equal(actValid({ k: 'masteryScroll', a: most }), true);
  assert.equal(actValid({ k: 'masteryScroll', a: { ...most, n: MASTERY_LEVELS_MOST + 1 } }), false);
  assert.equal(actValid({ k: 'masteryScroll', a: { ...most, s: [MASTERY_GIVE_BACK_MOST + 1, 0, 0, 0, 0, 0, 0, 0] } }), false);
  assert.equal(actValid({ k: 'masteryScroll', a: { ...most, id: 35 } }), false);
  assert.equal(actValid({ k: 'masteryScroll', a: { ...most, i: undefined } }), false, 'a money act carries its id');
  const { p } = climber();
  const plan = /** @type {any} */ (masteryReadPlan(p, LB));
  const real = Math.random;
  Math.random = () => { throw new Error('a rule drew from Math.random'); };
  try {
    assert.equal(runActRule(p, 'masteryScroll', fromStrength(plan)).ok, true);
  } finally {
    Math.random = real;
  }
  assert.equal(isMasteredSkill(p, LB), false);
});

test('mastery scroll, the page\'s own fields: the practice set aside and the use fraction go with the mastery', () => {
  const p = { skillUseFrac: [0.5, 0.25], masterPracticeHeld: { 0: 40, 1: 9 } };
  forgetMasteryPractice(p, 0);
  assert.deepEqual(p.skillUseFrac, [0, 0.25]);
  assert.deepEqual(p.masterPracticeHeld, { 1: 9 });
  forgetMasteryPractice(p, 1);
  assert.equal(p.masterPracticeHeld, null);
});
