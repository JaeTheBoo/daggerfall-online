// @ts-check
// The Orc: a playable race Daggerfall lacks, with its own id, its borrowed classic records and its four gifts.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { RACES, RACE_TEMPLATES, DFU_RACE_KEYS, raceByKey, raceById, classicRaceId } from '../../src/systems/races.js';
import { racialModifiers } from '../../src/combat/formulas.js';
import { pcaaoRacialModifiers } from '../../src/combat/pcaao.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { RACE_TEMP } from '../../src/systems/survival/temperature.js';
import { savingChance, EFFECT_FLAGS, ELEMENTS } from '../../src/systems/spellcast.js';
import { qualityMargin } from '../../src/net/recipeLaw.js';
import { raceDescriptionRows } from '../../src/systems/raceDescription.js';
import { raceFullName } from '../../src/characters/personNames.js';
import { GENDERS } from '../../src/characters/nameHelper.js';
import { homeProvinceName } from '../../src/systems/biography.js';

const AXE = { group: 'Weapons', templateIndex: WEAPONS.Battle_Axe, material: 1 };
const MACE = { group: 'Weapons', templateIndex: WEAPONS.Mace, material: 1 };
const SWORD = { group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 1 };

const attributes = (overrides = {}) => ({
  strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50, ...overrides,
});
/** A player of a race, as the combat and spell laws read one. */
const playerOf = (raceId, overrides = {}) => ({
  isPlayer: true, level: 9, raceId, stats: attributes(), skills: {}, career: {}, activeEffects: [], items: [], ...overrides,
});

test('the Orc is a ninth playable race on an id past DFU\'s own, and the eight stay first', () => {
  assert.equal(RACES.Orc, 12, 'past the Vampire, Werewolf and Wereboar ids a classic save uses');
  assert.equal(RACE_TEMPLATES.length, 9);
  assert.equal(RACE_TEMPLATES[RACE_TEMPLATES.length - 1].key, 'Orc', 'the Orc is last, so record % 8 still reads the eight');
  assert.deepEqual(RACE_TEMPLATES.slice(0, 8).map((race) => race.key).sort(), [...DFU_RACE_KEYS].sort());
  assert.ok(!DFU_RACE_KEYS.includes('Orc'));
  assert.equal(raceById(12), raceByKey('Orc'));
});

test('the Orc borrows the Redguard\'s classic records, and every other race keeps its own', () => {
  assert.equal(classicRaceId(RACES.Orc), RACES.Redguard);
  for (const key of DFU_RACE_KEYS) assert.equal(classicRaceId(RACES[key]), RACES[key], key);
  assert.equal(classicRaceId(99), 99, 'an id no race has is left alone');
  assert.equal(raceByKey('Orc')?.background, 'SCBG02I0.IMG', 'the mountain backdrop');
});

test('Orc Might: an axe or a blunt weapon gains a third of the level, and nothing else does', () => {
  const orc = { raceId: RACES.Orc, level: 9 };
  assert.deepEqual(racialModifiers(orc, AXE), { damageMod: 3, toHitMod: 3 });
  assert.deepEqual(racialModifiers(orc, MACE), { damageMod: 3, toHitMod: 3 });
  assert.deepEqual(racialModifiers({ raceId: RACES.Orc, level: 11 }, AXE), { damageMod: 3, toHitMod: 3 }, 'rounded down');
  assert.deepEqual(racialModifiers(orc, SWORD), { damageMod: 0, toHitMod: 0 });
  assert.deepEqual(racialModifiers(orc, null), { damageMod: 0, toHitMod: 0 }, 'no bonus to bare hands');
  assert.deepEqual(racialModifiers({ raceId: RACES.Redguard, level: 9 }, AXE), { damageMod: 3, toHitMod: 3 }, 'the Redguard\'s own arm is unchanged');
});

test('Orc Might under the combat overhaul: axe and blunt rows read Strength and Endurance', () => {
  const orc = playerOf(RACES.Orc, { stats: attributes({ strength: 64, endurance: 66 }) });
  assert.deepEqual(pcaaoRacialModifiers(orc, AXE, orc), { damageMod: 4 + 2, toHitMod: 1 + 2 + 1 }, 'str/16 + end/33; str/33 + end/33 + luck/33');
  assert.deepEqual(pcaaoRacialModifiers(orc, MACE, orc), { damageMod: 2 + 2, toHitMod: 2 + 2 + 1 }, 'str/25 + end/25; str/25 + end/33 + luck/33');
  assert.deepEqual(pcaaoRacialModifiers(orc, SWORD, orc), { damageMod: 0, toHitMod: 0 });
  assert.deepEqual(pcaaoRacialModifiers(orc, null, orc), { damageMod: 0, toHitMod: 0 }, 'no bonus to bare hands');
});

test('Stalwart: an Orc saves 30 better against poison and disease, and no better against fire', () => {
  const save = (raceId, element, flag) => savingChance(element, flag, playerOf(raceId)).chance;
  const gain = (element, flag) => save(RACES.Orc, element, flag) - save(RACES.Redguard, element, flag);
  assert.equal(gain(ELEMENTS.DiseaseOrPoison, EFFECT_FLAGS.Poison), 30);
  assert.equal(gain(ELEMENTS.DiseaseOrPoison, EFFECT_FLAGS.Disease), 30);
  assert.equal(gain(ELEMENTS.Fire, EFFECT_FLAGS.Fire), 0);
  assert.equal(gain(ELEMENTS.Magic, EFFECT_FLAGS.Magic), 0, 'no resistance to magic');
});

test('the Orc bears the cold as a Nord does', () => {
  assert.equal(RACE_TEMP[RACES.Orc], 5);
  assert.equal(RACE_TEMP[RACES.Orc], RACE_TEMP[RACES.Nord]);
});

test('an Orc smith rolls quality 5 ranks higher, at the anvil only', () => {
  const sword = { rank: 4, profession: 'smithing' };
  const coat = { rank: 4, profession: 'outfitting' };
  assert.equal(qualityMargin(sword, 6, 'Orc'), 2 + 5);
  assert.equal(qualityMargin(sword, 6, 'Redguard'), 2);
  assert.equal(qualityMargin(sword, 6, null), 2, 'a crafter of no known race rolls as anyone');
  assert.equal(qualityMargin(coat, 6, 'Orc'), 2, 'not at the loom');
});

test('the race screen describes the Orc in its own words, and the others in Daggerfall\'s', () => {
  const rows = raceDescriptionRows(raceByKey('Orc'), null);
  assert.ok(rows.length >= 3 && rows.every((row) => row.center && row.text.length <= 50), 'centred rows no wider than the records\'');
  assert.equal(rows[rows.length - 1].text, 'Is your character to be an Orc?');
  assert.match(rows.map((row) => row.text).join(' '), /Orsinium/);
  const breton = raceByKey('Breton');
  const records = { linesById: (id) => [{ text: `record ${id}`, center: true }] };
  assert.deepEqual(raceDescriptionRows(breton, records), [{ text: `record ${breton?.descriptionId}`, center: true }]);
  assert.deepEqual(raceDescriptionRows(breton, null), [], 'no records, no words');
  assert.deepEqual(raceDescriptionRows(null, records), []);
});

test('an Orc is named by its own customs and comes from Orsinium', () => {
  for (let draw = 0; draw < 20; draw++) {
    assert.match(raceFullName('Orc', GENDERS.Male), /^\S+ gro-\S+$/);
    assert.match(raceFullName('Orc', GENDERS.Female), /^\S+ gra-\S+$/);
  }
  assert.ok(raceFullName('Breton', GENDERS.Male).length > 0);
  assert.equal(homeProvinceName('Orc'), 'Orsinium');
  assert.equal(homeProvinceName('Breton'), 'High Rock');
});
