// Online only a caster's body holds a potion: 30 in 100 plain, 45 an elite, 60 a champion or a boss with two. Its grade
// is its level's, an elite one up and a champion two, never past Expert; its effect drawn by its family's weights.
// Rolled with a body's own finds, so the room's roll the game server and every page share carries it.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  CASTER_FAMILY,
  CASTER_POTIONS,
  CASTER_POTION_CHANCE,
  casterGrade,
  casterRank,
  rollCasterPotions,
  mintCasterPotions,
} from '../../src/systems/loot/casterPotions.js';
import { gradedPotion, TOP_GRADE } from '../../src/net/potionGrades.js';
import { carryFoeFinds } from '../../src/systems/loot/foeParts.js';
import { mixKeyOf } from '../../src/net/mixLaw.js';
import { MIX_EFFECTS } from '../../src/net/mixTables.js';
import { MOBILE_TYPES as M } from '../../src/characters/mobile/mobileTypes.js';
import { EXPANSION_KINDS as X } from '../../src/systems/foeLoreNames.js';
import { rollContainerBase, lootPlace } from '../../src/scenes/roomBaseRoll.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { makeEnemyEntity } from '../../src/characters/enemy/enemyEntity.js';
import { DUNGEON_LOOT_KEYS } from '../../src/systems/loot/loot.js';
import { REGIONAL_DEFAULTS } from '../../src/net/regionalNodes.js';

/** Dice that throw `throws` in turn, then the last again, counting each throw in `drawn`. */
const dice = (throws, drawn = { n: 0 }) => () => throws[Math.min(drawn.n++, throws.length - 1)];
const career = () => ({ strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50, attackModifierFlags: 0 });

/** Runs `run` as an online page. @template T @param {() => T} run @returns {T} */
function online(run) {
  const had = Object.getOwnPropertyDescriptor(globalThis, 'location');
  Object.defineProperty(globalThis, 'location', { value: { search: '?online' }, configurable: true, writable: true });
  try {
    return run();
  } finally {
    if (had) Object.defineProperty(globalThis, 'location', had);
    else delete globalThis.location;
  }
}

test("the casters are the design's six families, and nothing else carries a potion (mutants: a caster dropped; a family moved)", () => {
  const families = (types) => types.map((type) => CASTER_FAMILY.get(type));
  assert.deepEqual(families([M.Mage, M.Spellsword, M.Battlemage, M.Sorcerer, X.SpellswordRider]), Array(5).fill('wizards'));
  assert.deepEqual(families([M.Nightblade, M.Healer, M.Lich, M.AncientLich, M.OrcShaman]), ['nightblades', 'healers', 'liches', 'liches', 'wiseFolk']);
  assert.deepEqual(families([X.NecromancerAcolyte, X.NecromancerGlaivier, X.NecromancerAssassin]), Array(3).fill('necromancers'));
  assert.deepEqual(families([X.Druid, X.RogueDruid, X.WitchDefender]), Array(3).fill('wiseFolk'));
  assert.equal(CASTER_FAMILY.size, 16);
  const drawn = { n: 0 };
  assert.deepEqual(rollCasterPotions(M.Warrior, { level: 30, champion: 'x' }, dice([0], drawn)), []);
  assert.equal(drawn.n, 0, 'a foe that is no caster draws no die');
});

test('every family potion is a helpful potion effect, the first its most common; liches carry Restore Health (mutants: a weight moved)', () => {
  const helpful = new Set(MIX_EFFECTS.filter((e) => e.potion && !e.harmful).map((e) => e.id));
  for (const [family, potions] of Object.entries(CASTER_POTIONS)) {
    assert.ok(potions.every(([effect]) => helpful.has(effect)), family);
    assert.ok(potions.every(([, weight]) => weight <= potions[0][1]), `${family}: the first most common`);
  }
  assert.deepEqual(CASTER_POTIONS.liches.slice(0, 2), [['restoreMagicka', 4], ['restoreHealth', 2]]);
  assert.deepEqual(CASTER_POTIONS.healers[0], ['restoreHealth', 5]);
});

test("a caster's chance: 30 plain, 45 an elite, 60 a champion or a boss with two potions (mutants: a chance unread; the champion's one potion; the boss plain)", () => {
  assert.deepEqual({ ...CASTER_POTION_CHANCE }, { plain: 30, elite: 45, champion: 60 });
  assert.deepEqual([casterRank(M.Mage, {}), casterRank(M.Mage, { eliteFoe: true }), casterRank(M.Mage, { champion: 'warded' }), casterRank(M.AncientLich, {})], ['plain', 'elite', 'champion', 'champion']);
  const count = (type, foe, u) => rollCasterPotions(type, { level: 5, ...foe }, dice([u, 0])).length;
  assert.deepEqual([count(M.Mage, {}, 0.2999), count(M.Mage, {}, 0.3)], [1, 0]);
  assert.deepEqual([count(M.Mage, { eliteFoe: true }, 0.4499), count(M.Mage, { eliteFoe: true }, 0.45)], [1, 0]);
  assert.deepEqual([count(M.Mage, { champion: 'warded' }, 0.5999), count(M.Mage, { champion: 'warded' }, 0.6)], [2, 0]);
  assert.equal(count(M.AncientLich, {}, 0.5999), 2, 'the Ancient Lich rolls as a champion');
});

test("the grade is the foe's level's, an elite one up and a champion two, never past Expert (mutants: the cap gone; the step unread; a level band moved)", () => {
  assert.deepEqual([1, 9, 10, 19, 20, 29, 30, 60].map((level) => casterGrade(level, 'plain')), [0, 0, 1, 1, 2, 2, 3, 3]);
  assert.deepEqual([1, 10, 20, 30].map((level) => casterGrade(level, 'elite')), [1, 2, 3, 3]);
  assert.deepEqual([1, 10, 20].map((level) => casterGrade(level, 'champion')), [2, 3, 3]);
  assert.equal(casterGrade(0, 'plain'), 0);
  assert.equal(casterGrade(undefined, 'plain'), 0);
  const [potion] = rollCasterPotions(M.Healer, { level: 25, eliteFoe: true }, dice([0, 0]));
  assert.deepEqual(potion, { effect: 'restoreHealth', grade: TOP_GRADE });
});

test("each potion's effect is drawn by its family's weights, one die a potion (mutants: the weights unread)", () => {
  const effect = (type, u) => rollCasterPotions(type, { level: 15 }, dice([0, u]))[0]?.effect;
  assert.deepEqual([0, 5 / 12 - 0.001, 5 / 12, 8 / 12, 11 / 12].map((u) => effect(M.Mage, u)), ['restoreMagicka', 'restoreMagicka', 'restoreHealth', 'fortifyIntelligence', 'fortifyWillpower']);
  assert.equal(effect(M.Nightblade, 0.999), 'nightEye');
  const drawn = { n: 0 };
  rollCasterPotions(M.AncientLich, { level: 25 }, dice([0, 0, 0.99], drawn));
  assert.equal(drawn.n, 3, 'the chance and two potions');
});

test("a caster's potion is minted a mixed potion of its one effect at its grade, worth the grade's gold (mutants: the worth unread)", () => {
  const [item] = mintCasterPotions(M.Mage, { level: 12 }, dice([0, 0.5]));
  const graded = gradedPotion('restoreHealth', 1);
  assert.deepEqual(item.mix, graded?.record);
  assert.equal(item.potionRecipeKey, mixKeyOf(/** @type {any} */ (graded).record));
  assert.equal(item.name, 'Potion of Restore Health');
  assert.equal(item.value, 20);
  assert.deepEqual(mintCasterPotions(M.Mage, { level: 12 }, dice([0.9])), []);
});

test("a body carries its caster's potions with its own finds, and its cap grows by them (mutants: not carried; the cap left)", () => {
  const entity = { items: [], lootCap: 3, level: 30, champion: 'warded' };
  const added = carryFoeFinds(entity, M.Sorcerer, null, dice([0]));
  const potions = added.filter((item) => item.mix);
  assert.equal(potions.length, 2);
  assert.equal(entity.lootCap, 3 + added.length);
  assert.deepEqual(potions.map((item) => item.value), [104, 104], 'Expert');
});

/** Every item of `count` bodies of `kind` rolled as a level-20 room. @param {number} kind @param {number} count */
function bodies(kind, count) {
  const place = { ...lootPlace({ location: { mapTableData: { dungeonType: DUNGEON_LOOT_KEYS.indexOf('N') } } }), ground: null, tablesAt: () => REGIONAL_DEFAULTS };
  const items = [];
  for (let i = 0; i < count; i++) {
    const entity = makeEnemyEntity(kind, ENEMY_BASICS[kind], career(), 20, () => 0.5);
    items.push(...rollContainerBase(place, { foe: { entity, mobileType: kind, src: {} } }, `body:${kind}:${i}`, { g: 1, lv: 20, n: 1, tm: 1_800_000_000_000 }).items);
  }
  return items;
}

test("online a room's Mage bodies hold graded potions and a Warrior's none; offline a Mage keeps Daggerfall Unity's (mutants: the potions offline)", () => {
  const mixed = (items) => items.filter((item) => item.mix);
  const mages = online(() => bodies(M.Mage, 40));
  assert.ok(mixed(mages).length >= 6, `${mixed(mages).length} graded potions on 40 Mages`);
  assert.ok(mixed(mages).every((item) => item.value === 61), 'a level-20 Mage brews as a Journeyman');
  assert.equal(mixed(online(() => bodies(M.Warrior, 40))).length, 0);
  assert.equal(mixed(bodies(M.Mage, 40)).length, 0, 'offline');
});
