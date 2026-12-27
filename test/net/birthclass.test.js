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
import { STOCK_CLASS_REVISIONS, reviseStockCareer } from '../../src/systems/stockClasses.js';
import { canonical } from '../../src/net/realm/saveOwners.js';
import { CLASS_CAREERS, STAT_KEYS_ORDER, STAT_MAX_BONUS_ROLL, STAT_MAX_BONUS_POOL } from '../../src/systems/chargen.js';
import {
  HP_MIN, HP_MAX, FREE_EDIT_MIN, FREE_EDIT_MAX, DIFFICULTY_MIN, DIFFICULTY_MAX,
  buildCustomCareer, difficultyPoints, advancementMultiplier, classAffinityIndex,
} from '../../src/systems/customClass.js';
import { advDisAdjustment, parseCareerData, RAPID_HEALING_FLAGS } from '../../src/systems/specialAdvantages.js';
import { NAME_MAX_CHARACTERS } from '../../src/ui/chargen.js';
import { BLOOD_MAX, bloodGift } from '../../src/systems/legacy/legacyLaw.js';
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
/** A realm parent's kept stats that hand each child BLOOD_MAX on every stat (legacyLaw.js bloodGift). */
const HIGH_BORN = every(() => 80);
/** What the server holds of a realm parent who played the Mage (server-account/src/realm.js realmParentOf). */
const MAGE_PARENT = { career: plain(STOCK_CAREERS[0]), careerIndex: 0, stats: HIGH_BORN };
/** Twelve skills other than a class's own: a swap's lists. */
const SWAPPED_LISTS = { primarySkills: [0, 1, 2], majorSkills: [3, 4, 5], minorSkills: [6, 7, 8, 9, 10, 11] };
/** The Burglar's career as builds before the class revision kept it: CLASS07's armour bits, 0x1ec0. */
const RAW_BURGLAR = { ...plain(STOCK_CAREERS[7]), weaponArmorShieldsBitfield: 0x1ec0 };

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

test('a new class pays 14 points for Immunity to Paralysis: leveling reckoned at the old 10 is refused', () => {
  const picks = [{ primary: 'immunity', secondary: 'toParalysis' }];
  assert.equal(birthClassRefusal(custom({ picks })), null, 'the builder\'s own price');
  assert.equal(birthClassRefusal(custom({ picks, points: difficultyPoints(25, 14) })), null);
  assert.equal(birthClassRefusal(custom({ picks, points: difficultyPoints(25, 10) })), 'class');
  const poison = [{ primary: 'immunity', secondary: 'toPoison' }];
  assert.equal(birthClassRefusal(custom({ picks: poison, points: difficultyPoints(25, 10) })), null, 'Poison stays at 10');
});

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

test("the table is what the page hands out: each row revised again is itself, and every row has the same 27 career keys", () => {
  // without the game's files, CI cannot rebuild the table; a revision changed without a rerun of the tool leaves rows
  // the page no longer hands out, and the service would refuse every honest newborn of that class
  const keys = Object.keys(STOCK_CAREERS[0]).sort();
  assert.equal(keys.length, 27);
  STOCK_CAREERS.forEach((row, i) => {
    assert.deepEqual(Object.keys(row).sort(), keys, `${CLASS_CAREERS[i]}'s keys`);
    assert.equal(canonical(reviseStockCareer(i, structuredClone(row))), canonical(row), CLASS_CAREERS[i]);
  });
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

test("an heir's index is one of the eighteen too: 18, -1, 999, '7' and 7.5 answer 'class', a swapped heir's without a throw", () => {
  const burglar = { career: plain(STOCK_CAREERS[7]), careerIndex: 7 };
  const swapped = { ...plain(STOCK_CAREERS[7]), ...SWAPPED_LISTS, swapped: true };
  const swappedParent = { career: plain(swapped), careerIndex: 7 };
  for (const careerIndex of [18, -1, 999, '7', 7.5]) {
    assert.equal(birthClassRefusal(stock(7, { careerIndex }), { heir: burglar }), 'class', `the Burglar at ${careerIndex}`);
    const heir = stock(7, { careerIndex, career: plain(swapped) });
    assert.doesNotThrow(() => birthClassRefusal(heir, { heir: swappedParent }));
    assert.equal(birthClassRefusal(heir, { heir: swappedParent }), 'class', `swapped at ${careerIndex}`);
  }
  assert.equal(birthClassRefusal(stock(7, { career: plain(swapped) }), { heir: swappedParent }), null, 'at 7');
});

test("an heir's twelve skills are whole skill ids: 10.5 is none", () => {
  const lists = { ...SWAPPED_LISTS, minorSkills: [6, 7, 8, 9, 10.5, 11] };
  const career = { ...plain(STOCK_CAREERS[0]), ...lists, swapped: true };
  assert.equal(birthClassRefusal(stock(0, { career }), { heir: { career: plain(career), careerIndex: 0 } }), 'class');
  const whole = { ...career, minorSkills: [6, 7, 8, 9, 10, 11] };
  assert.equal(birthClassRefusal(stock(0, { career: whole }), { heir: { career: plain(whole), careerIndex: 0 } }), null);
});

test('a custom class the builder makes passes, and its index is the class it is closest to', () => {
  const save = custom();
  assert.equal(birthClassRefusal(save), null);
  const off = { ...save, careerIndex: (save.careerIndex + 1) % 18 };
  assert.equal(birthClassRefusal(off), 'class', 'another index');
  assert.equal(birthClassRefusal(off, { heir: MAGE_PARENT }), 'class', 'an heir of another class too');
  assert.equal(birthClassRefusal(off, { heir: { career: off.career, careerIndex: off.careerIndex } }), null, "an heir carries its parent's at its parent's index");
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
  assert.equal(birthClassRefusal(stock(0, { stats: every(() => blood) }), { heir: MAGE_PARENT }), null);
  assert.equal(birthClassRefusal(stock(0, { stats: every(() => blood) })), 'stats', 'no blood without a realm parent');
  const top = every((k) => (k === 'strength' ? MAX_STAT_VALUE : blood));
  assert.ok(MAX_STAT_VALUE - blood <= STAT_MAX_BONUS_POOL);
  assert.equal(birthClassRefusal(stock(0, { stats: top }), { heir: MAGE_PARENT }), null);
  const over = every((k) => (k === 'strength' ? MAX_STAT_VALUE + 1 : blood));
  assert.equal(birthClassRefusal(stock(0, { stats: over }), { heir: MAGE_PARENT }), 'stats');
  assert.equal(birthClassRefusal(stock(0, { stats: every(() => blood + 2) }), { heir: MAGE_PARENT }), 'stats', 'a pool of 16');
});

test("an heir's blood on each stat is what its realm parent's kept stat hands down, never a flat BLOOD_MAX", () => {
  assert.deepEqual([50, 54, 55, 64, 65, 75, 80, 100, null, 'x'].map(bloodGift), [0, 0, 1, 1, 2, 3, 3, 3, 0, 0]);
  const blooded = stock(0, { stats: every(() => REACH + BLOOD_MAX) });
  const parentOf = (/** @type {any} */ stats) => ({ ...MAGE_PARENT, stats });
  assert.equal(birthClassRefusal(blooded, { heir: parentOf(every(() => 50)) }), 'stats', 'a parent of 50 hands down none');
  assert.equal(birthClassRefusal(blooded, { heir: parentOf(undefined) }), 'stats', 'nor one whose stats the server lacks');
  // the pool takes 14 points past the reach: four stats a parent of 50 left bare are 12, five are 15
  const highOn = (/** @type {number} */ n) => every((k) => (STAT_KEYS_ORDER.indexOf(k) < n ? 80 : 50));
  assert.equal(birthClassRefusal(blooded, { heir: parentOf(highOn(4)) }), null, 'twelve points past the blood');
  assert.equal(birthClassRefusal(blooded, { heir: parentOf(highOn(3)) }), 'stats', 'fifteen');
});

test('a newborn has given up no skill lists: none, or an empty list', () => {
  const lists = [[0, 1, 2], [3, 4, 5], [6, 7, 8, 9, 10, 11]];
  assert.equal(birthClassRefusal(stock(0, { swappedFrom: [] })), null);
  assert.equal(birthClassRefusal(stock(0, { swappedFrom: null })), null);
  assert.equal(birthClassRefusal(stock(0, { swappedFrom: [lists] })), 'class');
  assert.equal(birthClassRefusal(stock(0, { swappedFrom: [lists] }), { heir: MAGE_PARENT }), 'class', 'an heir neither');
  assert.equal(birthClassRefusal(stock(0, { swappedFrom: 'none' })), 'class');
});

test("an heir carries its realm parent's swapped class; nobody else carries a swap", () => {
  const save = stock(0);
  save.career = { ...save.career, ...SWAPPED_LISTS, swapped: true };
  const parent = { career: plain(save.career), careerIndex: 0 };
  assert.equal(birthClassRefusal(save, { heir: parent }), null);
  assert.equal(birthClassRefusal(save), 'class', 'a newborn with no realm parent');
  assert.equal(birthClassRefusal(save, { heir: MAGE_PARENT }), 'class', 'a parent who never swapped hands down no swap');
  const flagged = stock(0, { career: { ...plain(STOCK_CAREERS[0]), swapped: true } });
  assert.equal(birthClassRefusal(flagged), 'class', 'a swap flag on the stock lists');
  assert.equal(birthClassRefusal(flagged, { heir: MAGE_PARENT }), 'class', 'nor that flag');
  const wayfarer = custom();
  assert.equal(birthClassRefusal({ ...wayfarer, career: { ...wayfarer.career, swapped: true } }), 'class', 'nor on a class the builder made');
  assert.equal(birthClassRefusal({ ...save, career: { ...save.career, swapped: 'yes' } }, { heir: parent }), 'class');
  const doubled = { ...save, career: { ...save.career, minorSkills: [6, 7, 8, 9, 10, 0] } };
  assert.equal(birthClassRefusal(doubled, { heir: { career: plain(doubled.career), careerIndex: 0 } }), 'class', 'still twelve different skills');
  const other = { ...save, career: { ...save.career, hitPointsPerLevel: save.career.hitPointsPerLevel + 1 } };
  other.maxHealth += 1;
  assert.equal(birthClassRefusal(other, { heir: parent }), 'class', "one number off the parent's");
});

test("an heir's class is its realm parent's whole: the index the line records for it, every field, and the parent's lists or ones its swaps gave up", () => {
  const swapped = { ...RAW_BURGLAR, ...SWAPPED_LISTS, swapped: true };
  const heir = stock(7, { career: plain(swapped) });
  assert.equal(birthClassRefusal(heir), 'class', 'the raw Burglar is no class creation makes now');
  assert.equal(birthClassRefusal(heir, { heir: { career: plain(swapped), careerIndex: 7 } }), null, 'swapped, its parent kept it whole');
  // a DOS import's career is at -1; the line records the first index for it (family.js careerFields)
  const dos = { career: plain(RAW_BURGLAR), careerIndex: -1 };
  assert.equal(birthClassRefusal(stock(7, { careerIndex: 0, career: plain(RAW_BURGLAR) }), { heir: dos }), null, 'a ClassFile career at -1, inherited at 0');
  assert.equal(birthClassRefusal(stock(7, { career: plain(RAW_BURGLAR) }), { heir: dos }), 'class', 'at the index the line records alone');
  // a parent who swapped after the heir was recorded: the heir carries the lists the parent's swap gave up
  const wayfarer = custom();
  const handed = plain([wayfarer.career.primarySkills, wayfarer.career.majorSkills, wayfarer.career.minorSkills]);
  const other = [[20, 21, 22], [23, 24, 25], [26, 27, 28, 29, 30, 31]];
  const later = { career: { ...plain(wayfarer.career), primarySkills: [12, 13, 14], swapped: true }, careerIndex: 9, swappedFrom: [other, handed] };
  const kept = { ...wayfarer, careerIndex: 9 };
  assert.equal(birthClassRefusal(kept), 'class', 'off its affinity, as an older build made it');
  assert.equal(birthClassRefusal(kept, { heir: later }), null);
  assert.equal(birthClassRefusal(kept, { heir: { ...later, swappedFrom: [other] } }), 'class', 'lists no swap of its gave up');
  assert.equal(birthClassRefusal(kept, { heir: { ...later, swappedFrom: undefined } }), 'class', 'a parent that kept none');
  const unswapped = { career: { ...plain(wayfarer.career), primarySkills: [12, 13, 14] }, careerIndex: 9 };
  assert.equal(birthClassRefusal(kept, { heir: unswapped }), 'class', 'a parent who never swapped holds the heir to its lists');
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
  for (const banked of [{ levelProgress: 3 }, { levelRollUp: 1 }]) {
    assert.equal(birthClassRefusal(stock(0, banked), { heir: MAGE_PARENT }), 'leveling', `an heir banks nothing: ${Object.keys(banked)}`);
  }
});

test("the service's first save: a newborn with a forged class is 'realm-birth', an heir's blood is not, a line's alone is", () => {
  const born = { name: 'Newborn', goldPieces: 100, items: [], ...lawfulBirth(), characterId: 'r1' };
  const row = { id: 'r1' };
  assert.equal(firstSaveRefusal(JSON.stringify(born), row), null);
  const forged = { ...born, maxHealth: born.maxHealth + 1 };
  assert.deepEqual(firstSaveRefusal(JSON.stringify(forged), row), { error: 'realm-birth' });
  const blooded = { ...born, stats: every(() => REACH + BLOOD_MAX) };
  assert.deepEqual(firstSaveRefusal(JSON.stringify(blooded), row), { error: 'realm-birth' });
  const parent = { career: born.career, careerIndex: born.careerIndex, stats: HIGH_BORN };
  assert.equal(firstSaveRefusal(JSON.stringify(blooded), row, { heir: parent }), null);
  assert.deepEqual(firstSaveRefusal(JSON.stringify(blooded), row, { heir: { ...parent, stats: born.stats } }), { error: 'realm-birth' }, "a parent whose stats hand down less");
  assert.deepEqual(firstSaveRefusal(JSON.stringify(blooded), { ...row, lineage_id: 'line-1' }), { error: 'realm-birth' }, 'a line with no realm parent');
});

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(join(ARENA2, 'CLASS00.CFG')) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;

test('the table is what the game files give: loadCareers over CLASS00..17.CFG, number for number', { skip }, async () => {
  const careers = await careersIn(/** @type {string} */ (ARENA2));
  assert.deepEqual(STOCK_CAREERS.map(plain), careers.map((c) => plain(c.career)));
  const onDisk = readFileSync(join(ROOT, TABLE_PATH), 'utf8').replace(/\r\n/g, '\n');
  assert.equal(onDisk, await tableText(careers), 'node tools/stockClassTable.mjs $ARENA2_PATH writes it again');
});
