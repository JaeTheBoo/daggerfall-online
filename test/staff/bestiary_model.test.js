// The Bestiary tab's numbers (staff/app/bestiaryModel.js) over the build's own file: what a place, Luck, level and
// Renown do to an enemy's drops, and what a place and the modifiers do to its strength.
import test from 'node:test';
import assert from 'node:assert/strict';

import data from '../../server-account/src/staffBestiaryData.json' with { type: 'json' };
import {
  formatPercent, risingFit, placeRates, lootAt, metalDropMetals, metalDropChance, statsAt, renownStageOf, groupOfEnemy, GROUP_NAMES, mithrilOrBetter,
  qualityAcross, qualityLevels, qualityLucks,
} from '../../staff/app/bestiaryModel.js';

const monster = (id) => data.monsters.find((entry) => entry.id === id);
const row = (id) => data.stats.find((entry) => entry.id === id);
const DAEDRA_LORD = 31, KNIGHT = 145, RAT = 0, CITY_WATCH = 146, SKELETAL_WARRIOR = 15;
const OFFLINE = { luck: 50, level: 15, online: false, renown: 25 };
const STANDING = { level: 15, online: false, renown: 25, place: 'town', ring: 4, eliteDungeon: false, elite: false, champion: 'none' };

test('shares are written whole above ten, to a tenth below, and marked under a tenth', () => {
  assert.deepEqual([0, 0.05, 1, 1.25, 12.4, null].map(formatPercent), ['0%', '<0.1%', '1%', '1.3%', '12%', '–']);
});

test('a measured series is fitted so it never falls, keeping its mean', () => {
  assert.deepEqual(risingFit([1, 3, 2, 4]), [1, 2.5, 2.5, 4]);
  assert.deepEqual(risingFit([5, 4, 3]), [4, 4, 4]);
});

test('every enemy stands in one of the groups, and each loot family is a group', () => {
  for (const entry of data.monsters) assert.ok(GROUP_NAMES[entry.group], entry.name);
  assert.equal(groupOfEnemy(282, null), 'brute');
  assert.equal(groupOfEnemy(31, 'daedra'), 'daedra');
});

test("an online dungeon's quality is the outdoors', and an Elite Dungeon's metals are an online dungeon's at level 15", () => {
  const lord = monster(DAEDRA_LORD);
  const online = placeRates(data, lord, 'server25');
  assert.equal(online.magicOrBetter, lord.places.outdoors.magicOrBetter);
  assert.equal('magicOrBetter' in lord.places.server25, false, 'the build leaves the gated quality out');
  assert.deepEqual(placeRates(data, monster(KNIGHT), 'elite').weaponMetals, placeRates(data, monster(KNIGHT), 'server15').weaponMetals);
});

test('Luck never lowers a rarity chance, and offline is the Renown stage offline plays as', () => {
  const skeleton = monster(SKELETAL_WARRIOR);
  let before = -1;
  for (let luck = 0; luck <= 100; luck += 5) {
    const rates = lootAt(data, skeleton, { ...OFFLINE, luck });
    assert.ok(rates.magicOrBetter >= before - 1e-9, `Luck ${luck}`);
    before = rates.magicOrBetter;
  }
  const brightRenown = data.rules.renownStages[data.rules.offlineStageIndex].from;
  assert.deepEqual(lootAt(data, skeleton, { ...OFFLINE, online: true, renown: brightRenown }), lootAt(data, skeleton, OFFLINE));
  assert.equal(renownStageOf(data.rules, 1), 0);
  assert.equal(renownStageOf(data.rules, 50), data.rules.renownStages.length - 1);
});

test("a metal drop's metal climbs with the player's level, and its chance with Luck", () => {
  const drop = data.rules.metalDrops[DAEDRA_LORD];
  assert.equal(drop.metal, 'Ebony', 'Daedric is made at the forge: a Daedra drops Ebony');
  assert.deepEqual(metalDropMetals(data.rules, 'Ebony', data.rules.metalRamp.full), { Ebony: 100 });
  const young = metalDropMetals(data.rules, 'Ebony', 1);
  assert.ok(young.Ebony < 10 && young.Elven > 90, JSON.stringify(young));
  assert.ok(metalDropChance(data.rules, DAEDRA_LORD, 90) > metalDropChance(data.rules, DAEDRA_LORD, 10));
  const lord = monster(DAEDRA_LORD);
  assert.ok(mithrilOrBetter(lootAt(data, lord, { ...OFFLINE, level: 30 }).weaponMetals) > mithrilOrBetter(lootAt(data, lord, { ...OFFLINE, level: 1 }).weaponMetals));
});

test("a class foe's rarity follows the player's level, with no blending across the level it turns boss", () => {
  const knight = monster(KNIGHT);
  const at = (level) => lootAt(data, knight, { ...OFFLINE, level }).magicOrBetter;
  const bossFrom = data.rules.bossLevel;
  assert.ok(at(30) > at(1));
  assert.equal(at(bossFrom - 1), at(16), 'the level below the boss line reads the grid level under it');
  assert.ok(at(bossFrom) > at(bossFrom - 1) * 2, 'a boss rolls the full rarity table');
});

test("the modifiers' multipliers are the rules', and a foe that can be neither an elite nor a champion stays itself", () => {
  const rules = data.rules;
  const lord = row(DAEDRA_LORD);
  const elite = statsAt(data, lord, { ...STANDING, elite: true });
  assert.deepEqual([elite.healthTimes, elite.damageTimes], [rules.elite.health, rules.elite.damage]);
  const inEliteDungeon = statsAt(data, lord, { ...STANDING, place: 'dungeon16', elite: true, eliteDungeon: true, level: 1 });
  assert.equal(inEliteDungeon.multipliers[0].health, rules.elite.eliteDungeonHealth);
  const stalwart = statsAt(data, lord, { ...STANDING, champion: 'stalwart' });
  assert.equal(stalwart.healthTimes, rules.champion.health * 1.5);
  assert.equal(statsAt(data, lord, { ...STANDING, champion: 'swift' }).speed, 100, 'a Swift champion is held to 100 Speed');
  assert.equal(statsAt(data, row(RAT), { ...STANDING, champion: 'mighty' }).champion, null, 'a level 1 foe is never a champion');
  assert.equal(statsAt(data, row(CITY_WATCH), { ...STANDING, elite: true, level: 30 }).elite, false, 'the watch is never an elite');
});

test('a foe grows with the player in dungeons and the wilds, never in a town', () => {
  const lord = row(DAEDRA_LORD);
  assert.deepEqual(statsAt(data, lord, { ...STANDING, level: 30 }).multipliers, []);
  const deep = statsAt(data, lord, { ...STANDING, place: 'dungeon16', level: 30 });
  assert.deepEqual(deep.multipliers.map((entry) => entry.label.split(':')[0]), ['Place threat', 'Hero threat']);
  assert.ok(deep.health.average > statsAt(data, lord, { ...STANDING, place: 'dungeon16', level: 10 }).health.average);
  const knight = row(KNIGHT);
  assert.ok(statsAt(data, knight, { ...STANDING, level: 30 }).health.average > statsAt(data, knight, { ...STANDING, level: 1 }).health.average, "a class foe's health is its level's");
});

test("the quality tables walk Luck and the character's level, each holding the member's own choice once, in order", () => {
  assert.deepEqual(qualityLevels(15), [1, 5, 10, 15, 20, 25, 30, 35, 40, 45]);
  assert.deepEqual(qualityLevels(17), [1, 5, 10, 15, 17, 20, 25, 30, 35, 40, 45]);
  assert.deepEqual(qualityLucks(55), [0, 20, 40, 50, 55, 60, 80, 100]);
  const across = qualityAcross(data, monster(KNIGHT), OFFLINE);
  assert.deepEqual(across.byLuck.map((entry) => entry.luck), qualityLucks(OFFLINE.luck));
  assert.deepEqual(across.byLevel.map((entry) => entry.level), qualityLevels(OFFLINE.level));
  const chosen = lootAt(data, monster(KNIGHT), OFFLINE);
  const atChoice = across.byLuck.find((entry) => entry.luck === OFFLINE.luck);
  assert.deepEqual([atChoice.magicOrBetter, atChoice.rareOrBetter, atChoice.legendary], [chosen.magicOrBetter, chosen.rareOrBetter, chosen.legendary]);
  for (const key of ['magicOrBetter', 'rareOrBetter', 'legendary']) {
    assert.ok(across.byLuck.every((entry, index) => index === 0 || entry[key] >= across.byLuck[index - 1][key] - 1e-9), `Luck never lowers ${key}`);
  }
});
