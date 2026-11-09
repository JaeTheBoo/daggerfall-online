// THE BIRTH LAW FOR A NEWBORN'S CLASS (src/net/realm/birthClass.js). A stock class is the career creation hands out,
// number for number (src/net/realm/stockClassTable.js); a custom class is one the class builder makes, rebuilt from its
// picks; the stats are a roll some class's creation gives; the maximum health is the class's first; the leveling is an
// online character's. The service refuses any other newborn ('realm-birth'). birthclass_creator.test.js drives the
// creator itself: everything it makes passes.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { birthClassRefusal, CLASS_NAME_MAX } from '../../src/net/realm/birthClass.js';
import { STOCK_CAREERS } from '../../src/net/realm/stockClassTable.js';
import { STOCK_CLASS_REVISIONS } from '../../src/systems/stockClasses.js';
import { CLASS_CAREERS, STAT_KEYS_ORDER, STAT_MAX_BONUS_ROLL, STAT_MAX_BONUS_POOL } from '../../src/systems/chargen.js';
import {
  HP_MIN, HP_MAX, FREE_EDIT_MIN, FREE_EDIT_MAX, DIFFICULTY_MIN, DIFFICULTY_MAX,
  buildCustomCareer, difficultyPoints, advancementMultiplier, classAffinityIndex,
} from '../../src/systems/customClass.js';
import { advDisAdjustment, parseCareerData, RAPID_HEALING_FLAGS } from '../../src/systems/specialAdvantages.js';
import { NAME_MAX_CHARACTERS } from '../../src/ui/chargen.js';
import { BLOOD_MAX } from '../../src/systems/legacy/legacyLaw.js';
import { MAX_STAT_VALUE } from '../../src/systems/statMods.js';
import { LEVELING_VIRTUE } from '../../src/systems/oblivionLeveling.js';
import { firstSaveRefusal } from '../../server-account/src/realm.js';
import { ROOT, TABLE_PATH, careersIn, tableText } from '../../tools/stockClassTable.mjs';
import { lawfulBirth } from '../../tools/lib/lawfulBirth.mjs';

const TWELVE = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
const statsAt = (career, add = () => 0) => Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, career[k] + add(k)]));
const plain = (career) => JSON.parse(JSON.stringify(career));
const every = (fn) => Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, fn(k)]));
/** The most a stat reaches from its class's attribute and its roll: a custom class's 75 plus 10. */
const REACH = FREE_EDIT_MAX + STAT_MAX_BONUS_ROLL;

/** A stock newborn of career `index`: its career, stats at its base, its first maximum health. */
const stock = (index, extra = {}) => {
  const career = plain(STOCK_CAREERS[index]);
  return { careerIndex: index, career, stats: statsAt(career), maxHealth: 25 + career.hitPointsPerLevel, ...extra };
};

/**
 * A custom newborn as the builder makes one: `hp` hit points a level, attributes 50 but `attrs`, `picks` folded on
 * and the multiplier their points give (`points` overrides the tally).
 */
function custom({ hp = 25, attrs = {}, picks = [], name = 'Wayfarer', skills = TWELVE, points = null } = {}) {
  const base = { ...Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, 50])), ...attrs };
  const adv = picks.filter((p) => p.dis !== true).reduce((n, p) => n + advDisAdjustment(p.primary, p.secondary), 0);
  const dis = picks.filter((p) => p.dis === true).reduce((n, p) => n + advDisAdjustment(p.primary, p.secondary), 0);
  const pts = points ?? difficultyPoints(hp, adv, dis);
  const career = parseCareerData(buildCustomCareer({ name, hp, skills, stats: base, points: pts }), picks);
  return { careerIndex: classAffinityIndex(skills, STOCK_CAREERS), career, stats: { ...base }, maxHealth: 25 + hp };
}

test('every stock class at birth passes: the table career, stats at its base, 25 plus its hit points', () => {
  assert.equal(STOCK_CAREERS.length, CLASS_CAREERS.length);
  for (let i = 0; i < STOCK_CAREERS.length; i++) assert.equal(birthClassRefusal(stock(i)), null, CLASS_CAREERS[i]);
});

test('the table is the revised careers: each name and skill list is the revision the game hands out', () => {
  STOCK_CAREERS.forEach((c, i) => {
    const r = STOCK_CLASS_REVISIONS[i];
    assert.equal(c.name, r.name);
    assert.deepEqual([c.primarySkills, c.majorSkills, c.minorSkills].map((g) => [...g]), [[...r.primary], [...r.major], [...r.minor]]);
  });
  assert.ok(Object.isFrozen(STOCK_CAREERS[0]) && Object.isFrozen(STOCK_CAREERS[0].primarySkills), 'no reader can change it');
});

test('a stock class that differs from the table by one number is refused', () => {
  const forged = [
    (c) => { c.hitPointsPerLevel += 1; },
    (c) => { c.advancementMultiplier = 0.5; },
    (c) => { c.strength += 1; c.luck -= 1; },
    (c) => { c.rapidHealing = RAPID_HEALING_FLAGS.general; },
    (c) => { c.immunityFlags = 0xff; },
    (c) => { c.primarySkills = [...c.primarySkills].reverse(); },
    (c) => { c.extra = 1; },
  ];
  for (const [n, forge] of forged.entries()) {
    const save = stock(15);
    forge(save.career);
    save.maxHealth = 25 + save.career.hitPointsPerLevel;
    save.stats = statsAt(save.career);
    assert.equal(birthClassRefusal(save), 'class', `forgery ${n}`);
  }
  assert.equal(birthClassRefusal(stock(15, { careerIndex: 16 })), 'class', "the Barbarian's career at the Warrior's index");
});

test('the career index is one of the eighteen, and a career is a record', () => {
  for (const careerIndex of [-1, 18, 1.5, '3', null, undefined]) assert.equal(birthClassRefusal(stock(0, { careerIndex })), 'class');
  for (const career of [null, [], 'Mage', 7]) assert.equal(birthClassRefusal(stock(0, { career })), 'class');
  assert.equal(birthClassRefusal(null), 'class');
});

test('a custom class the builder makes passes, and its index is the class it is closest to', () => {
  const save = custom();
  assert.equal(birthClassRefusal(save), null);
  assert.equal(birthClassRefusal({ ...save, careerIndex: (save.careerIndex + 1) % 18 }), 'class', 'another index');
  assert.equal(birthClassRefusal({ ...save, careerIndex: (save.careerIndex + 1) % 18 }, { legacy: true }), null, 'an heir may carry any');
});

test('custom hit points: 4 and 30 pass, 3 and 31 are refused', () => {
  assert.equal(birthClassRefusal(custom({ hp: HP_MIN })), null);
  assert.equal(birthClassRefusal(custom({ hp: HP_MAX })), null);
  assert.equal(birthClassRefusal(custom({ hp: HP_MIN - 1 })), 'class');
  assert.equal(birthClassRefusal(custom({ hp: HP_MAX + 1 })), 'class');
});

test('custom attributes: each 10 to 75, at any sum, since the pool reset lets a class out short or over', () => {
  assert.equal(birthClassRefusal(custom({ attrs: every(() => FREE_EDIT_MAX) })), null, 'all 75');
  assert.equal(birthClassRefusal(custom({ attrs: every(() => FREE_EDIT_MIN) })), null, 'all 10');
  assert.equal(birthClassRefusal(custom({ attrs: { strength: 51 } })), null, 'a sum of 401');
  assert.equal(birthClassRefusal(custom({ attrs: { strength: FREE_EDIT_MAX + 1 } })), 'class');
  assert.equal(birthClassRefusal(custom({ attrs: { strength: FREE_EDIT_MIN - 1 } })), 'class');
  assert.equal(birthClassRefusal(custom({ attrs: { strength: 50.5 } })), 'class');
});

test('custom difficulty: the tally at -12 and 40 passes, at -13 and 41 is refused', () => {
  const top = [
    { primary: 'increasedMagery', secondary: 'intInSpellPoints3' },
    { primary: 'adrenalineRush', secondary: '' },
    { primary: 'athleticism', secondary: '' },
  ];
  const bottom = [
    { primary: 'forbiddenWeaponry', secondary: 'shortBlade', dis: true },
    { primary: 'forbiddenArmorType', secondary: 'chain', dis: true },
  ];
  assert.equal(difficultyPoints(HP_MAX, 18), DIFFICULTY_MAX);
  assert.equal(birthClassRefusal(custom({ hp: HP_MAX, picks: top })), null);
  assert.equal(birthClassRefusal(custom({ hp: HP_MAX, picks: [...top, { primary: 'acuteHearing', secondary: '' }] })), 'class');
  assert.equal(difficultyPoints(HP_MIN, 0, -4), DIFFICULTY_MIN);
  assert.equal(birthClassRefusal(custom({ hp: HP_MIN, picks: bottom })), null);
  const under = [...bottom, { primary: 'forbiddenMaterial', secondary: 'iron', dis: true }];
  assert.equal(birthClassRefusal(custom({ hp: HP_MIN, picks: under })), 'class');
});

test('the custom multiplier is the formula over the picks: one point either way is refused', () => {
  const picks = [{ primary: 'increasedMagery', secondary: 'intInSpellPoints' }];
  const points = difficultyPoints(25, 2);
  assert.equal(birthClassRefusal(custom({ picks, points })), null);
  assert.equal(birthClassRefusal(custom({ picks, points: points + 1 })), 'class');
  assert.equal(birthClassRefusal(custom({ picks, points: points - 1 })), 'class');
  const save = custom({ picks });
  save.career.advancementMultiplier = advancementMultiplier(points) + 1e-9;
  assert.equal(birthClassRefusal(save), 'class', 'not near it: the number itself');
});

test('a pick written over leaves its cost: any set of the other choices of its kind counts, no other', () => {
  const picks = [{ primary: 'rapidHealing', secondary: 'inLight' }];
  const cost = (s) => advDisAdjustment('rapidHealing', s);
  assert.equal(birthClassRefusal(custom({ picks, points: difficultyPoints(25, cost('inLight') + cost('general')) })), null);
  const all = cost('inLight') + cost('general') + cost('inDarkness');
  assert.equal(birthClassRefusal(custom({ picks, points: difficultyPoints(25, all) })), null);
  assert.equal(birthClassRefusal(custom({ picks, points: difficultyPoints(25, all + 1) })), 'class');
});

test('a custom career with anything the builder does not write is refused', () => {
  const forged = [
    (c) => { c.rapidHealing = 9; },
    (c) => { c.immunityFlags = 0x80000; },
    (c) => { c.advancementMultiplierRaw = 65536; },
    (c) => { c.unknown1 = 1; },
    (c) => { c.minorSkills = [6, 7, 8, 9, 10, 10]; },
    (c) => { c.minorSkills = [6, 7, 8, 9, 10, 35]; },
    (c) => { c.primarySkills = [0, 1, 2, 12]; },
    (c) => { c.name = ''; },
    (c) => { c.name = 7; },
  ];
  for (const [n, forge] of forged.entries()) {
    const save = custom();
    forge(save.career);
    assert.equal(birthClassRefusal(save), 'class', `forgery ${n}`);
  }
});

test("a custom class's name: the builder's box holds 31 characters, the last up to two units", () => {
  assert.equal(CLASS_NAME_MAX, NAME_MAX_CHARACTERS + 1);
  assert.equal(birthClassRefusal(custom({ name: 'x'.repeat(CLASS_NAME_MAX) })), null);
  assert.equal(birthClassRefusal(custom({ name: 'x'.repeat(CLASS_NAME_MAX + 1) })), 'class');
});

test('stats: 10 to 85 each, the reach of a roll on a 75, and a pool of up to 14 past it; 15 past it is no roll', () => {
  const pooled = (a, b) => every((k) => REACH + (k === 'strength' ? a : k === 'luck' ? b : 0));
  assert.equal(birthClassRefusal(stock(0, { stats: pooled(STAT_MAX_BONUS_POOL, 0) })), null);
  assert.equal(birthClassRefusal(stock(0, { stats: pooled(7, 7) })), null, 'the pool across two');
  assert.equal(birthClassRefusal(stock(0, { stats: pooled(STAT_MAX_BONUS_POOL + 1, 0) })), 'stats');
  assert.equal(birthClassRefusal(stock(0, { stats: pooled(8, 7) })), 'stats', '15 across two');
  assert.equal(birthClassRefusal(stock(0, { stats: every(() => FREE_EDIT_MIN) })), null, "a custom class's lowest");
  assert.equal(birthClassRefusal(stock(0, { stats: every((k) => (k === 'speed' ? FREE_EDIT_MIN - 1 : 50)) })), 'stats');
  assert.equal(birthClassRefusal(stock(0, { stats: every((k) => (k === 'speed' ? 50.5 : 50)) })), 'stats');
  const career = STOCK_CAREERS[0];
  const { luck, ...seven } = statsAt(career);
  assert.equal(birthClassRefusal(stock(0, { stats: seven })), 'stats', `no luck (${luck})`);
  assert.equal(birthClassRefusal(stock(0, { stats: { ...seven, luck, fame: 1 } })), 'stats');
  assert.equal(birthClassRefusal(stock(0, { stats: null })), 'stats');
});

test("a roll saved under one class may be loaded under another, so no class's own attributes bound it", () => {
  const [mage, barbarian] = [STOCK_CAREERS[0], STOCK_CAREERS[15]];
  const most = barbarian.strength + STAT_MAX_BONUS_ROLL;
  assert.ok(most > mage.strength + STAT_MAX_BONUS_ROLL + STAT_MAX_BONUS_POOL, "past all a mage's own roll reaches");
  assert.equal(birthClassRefusal(stock(0, { stats: statsAt(barbarian, () => STAT_MAX_BONUS_ROLL) })), null, "a barbarian's roll");
  assert.ok(mage.strength < barbarian.strength, "under a barbarian's base");
  assert.equal(birthClassRefusal(stock(15, { stats: statsAt(mage) })), null, "a mage's roll");
});

test("an heir's blood rides its stats, up to BLOOD_MAX a stat and never past 100", () => {
  const blood = REACH + BLOOD_MAX;
  assert.equal(birthClassRefusal(stock(0, { stats: every(() => blood) }), { legacy: true }), null);
  assert.equal(birthClassRefusal(stock(0, { stats: every(() => blood) })), 'stats', 'no blood without a lineage');
  const top = every((k) => (k === 'strength' ? MAX_STAT_VALUE : blood));
  assert.ok(MAX_STAT_VALUE - blood <= STAT_MAX_BONUS_POOL);
  assert.equal(birthClassRefusal(stock(0, { stats: top }), { legacy: true }), null);
  const over = every((k) => (k === 'strength' ? MAX_STAT_VALUE + 1 : blood));
  assert.equal(birthClassRefusal(stock(0, { stats: over }), { legacy: true }), 'stats');
  assert.equal(birthClassRefusal(stock(0, { stats: every(() => blood + 2) }), { legacy: true }), 'stats', 'a pool of 16');
});

test("an heir's inherited class may have its skills swapped; nobody else's", () => {
  const save = stock(0);
  save.career = { ...save.career, primarySkills: [0, 1, 2], majorSkills: [3, 4, 5], minorSkills: [6, 7, 8, 9, 10, 11], swapped: true };
  assert.equal(birthClassRefusal(save, { legacy: true }), null);
  assert.equal(birthClassRefusal(save), 'class');
  assert.equal(birthClassRefusal({ ...save, career: { ...save.career, swapped: 'yes' } }, { legacy: true }), 'class');
  const doubled = { ...save, career: { ...save.career, minorSkills: [6, 7, 8, 9, 10, 0] } };
  assert.equal(birthClassRefusal(doubled, { legacy: true }), 'class', 'still twelve different skills');
});

test("the maximum health is the class's first: 25 plus its hit points a level", () => {
  assert.equal(birthClassRefusal(stock(15, { maxHealth: 50 })), null);
  for (const maxHealth of [49, 51, undefined, '50']) assert.equal(birthClassRefusal(stock(15, { maxHealth })), 'health');
});

test("the leveling is an online character's: classic, nothing banked", () => {
  assert.equal(birthClassRefusal(stock(0, { levelingSystem: 'classic', levelProgress: 0, levelRollUp: 0 })), null);
  assert.equal(birthClassRefusal(stock(0, { levelingSystem: LEVELING_VIRTUE })), 'leveling');
  assert.equal(birthClassRefusal(stock(0, { levelProgress: 3 })), 'leveling');
  assert.equal(birthClassRefusal(stock(0, { levelRollUp: 1 })), 'leveling');
});

test("the service's first save: a newborn with a forged class is 'realm-birth', an heir's blood is not", () => {
  const born = { name: 'Newborn', goldPieces: 100, items: [], ...lawfulBirth() };
  assert.equal(firstSaveRefusal(JSON.stringify(born), {}), null);
  const forged = { ...born, maxHealth: born.maxHealth + 1 };
  assert.deepEqual(firstSaveRefusal(JSON.stringify(forged), {}), { error: 'realm-birth' });
  const blooded = { ...born, stats: every(() => REACH + BLOOD_MAX) };
  assert.deepEqual(firstSaveRefusal(JSON.stringify(blooded), {}), { error: 'realm-birth' });
  assert.equal(firstSaveRefusal(JSON.stringify(blooded), { lineage_id: 'line-1' }), null);
});

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(join(ARENA2, 'CLASS00.CFG')) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;

test('the table is what the game files give: loadCareers over CLASS00..17.CFG, number for number', { skip }, async () => {
  const careers = await careersIn(/** @type {string} */ (ARENA2));
  assert.deepEqual(STOCK_CAREERS.map(plain), careers.map((c) => plain(c.career)));
  const onDisk = readFileSync(join(ROOT, TABLE_PATH), 'utf8').replace(/\r\n/g, '\n');
  assert.equal(onDisk, await tableText(careers), 'node tools/stockClassTable.mjs $ARENA2_PATH writes it again');
});
