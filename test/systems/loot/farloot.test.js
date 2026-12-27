// The loot of a dungeon far from a city (systems/loot/farLoot.js): its piles, its bodies and a delve's vault hold more,
// likelier rare and with more gold, by the dungeon's far grade and the level the loot is rolled at.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { FAR_LOOT, farLootAt } from '../../../src/systems/loot/farLoot.js';
import { FAR_GRADE_MAX } from '../../../src/systems/dungeon/farDungeon.js';
import { FAR_FOES_FROM_LEVEL, FAR_FOES_FULL_LEVEL } from '../../../src/characters/farFoes.js';
import { eliteLootOptions, lootPlace, rollContainerBase, rollPileLoot } from '../../../src/scenes/roomBaseRoll.js';
import { spawnEnemyLoot } from '../../../src/scenes/hostCombat.js';
import { rollVault, vaultPiece, vaultSource } from '../../../src/systems/delve/delveVault.js';
import { SUPER_LOOT_OPTS } from '../../../src/world/superDungeon/sdDungeon.js';
import { ELITE_LOOT_DROP_MULT, ELITE_LOOT_QUALITY_MULT } from '../../../src/world/spawnedDungeons.js';
import { ENEMY_BASICS } from '../../../src/characters/enemy/enemyBasics.js';
import { MOBILE_TYPES } from '../../../src/characters/mobile/mobileTypes.js';
import { DUNGEON_TYPES } from '../../../src/formats/mapsFile.js';
import { isGoldPieces } from '../../../src/systems/inventory.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { seededRng } from '../../../src/systems/wind/wind.js';

setPref('lootRarity', true);
/** Rolls enough that two grades' averages stand well apart. */
const ROLLS = 700;
/** A dungeon whose piles hold many pieces that may be Magic or better. */
const NEST = Object.freeze({ mapTableData: { dungeonType: DUNGEON_TYPES.SpiderNest } });
const placeOf = (farGrade, more = {}) => lootPlace({ location: NEST, farGrade, ...more });
const goldIn = (items) => items.filter(isGoldPieces).reduce((sum, stack) => sum + stack.stackCount, 0);

/** The pieces, the gold and the Magic or better pieces of ROLLS piles of a place at `level`. */
function pilesOf(place, level) {
  const rolls = seededRng(17);
  const total = { pieces: 0, gold: 0, better: 0 };
  for (let n = 0; n < ROLLS; n++) {
    const items = rollPileLoot(place, { rolls, level, gender: 'male', luck: 50, quarters: 1, find: 1 });
    total.gold += goldIn(items);
    total.pieces += items.filter((item) => !isGoldPieces(item)).length;
    total.better += items.filter((item) => ['magic', 'rare', 'legendary'].includes(item.rarity)).length;
  }
  return total;
}

test('each grade pays more than the one before, nothing near a city, and by the share the far foes stand by', () => {
  assert.equal(FAR_LOOT.length, FAR_GRADE_MAX + 1);
  assert.equal(FAR_LOOT[0], 1);
  for (let grade = 1; grade <= FAR_GRADE_MAX; grade++) {
    assert.ok(FAR_LOOT[grade] > FAR_LOOT[grade - 1], `grade ${grade}`);
    assert.equal(farLootAt(grade, FAR_FOES_FROM_LEVEL - 1), 1, 'nothing under the first level');
    assert.equal(farLootAt(grade, FAR_FOES_FULL_LEVEL), FAR_LOOT[grade]);
    assert.equal(farLootAt(grade, 90), FAR_LOOT[grade], 'and no more past the last');
    const half = farLootAt(grade, (FAR_FOES_FROM_LEVEL + FAR_FOES_FULL_LEVEL) / 2);
    assert.ok(half > 1 && half < FAR_LOOT[grade]);
  }
  for (const ungraded of [0, undefined, 9]) assert.equal(farLootAt(/** @type {any} */ (ungraded), undefined), 1, `grade ${ungraded}`);
});

test('a far pile holds more pieces, more gold and more Magic or better ones, a grade 3 more than a grade 1', () => {
  const [near, first, last] = [0, 1, FAR_GRADE_MAX].map((grade) => pilesOf(placeOf(grade), FAR_FOES_FULL_LEVEL));
  const said = JSON.stringify({ near, first, last });
  for (const key of ['pieces', 'gold', 'better']) assert.ok(near[key] < first[key] && first[key] < last[key], `${key} ${said}`);
  assert.ok(last.gold > near.gold * 1.3 && last.gold < near.gold * 1.7, said);
  assert.ok(last.better / last.pieces > (near.better / near.pieces) * 1.2, `likelier rare, not only more ${said}`);
});

test('under the first level a far pile is a near one, piece for piece', () => {
  const level = FAR_FOES_FROM_LEVEL - 1;
  assert.deepEqual(pilesOf(placeOf(FAR_GRADE_MAX), level), pilesOf(placeOf(0), level));
});

test('a far body\'s factors are the grade\'s, over an elite dungeon\'s own; an Abyss Dungeon\'s and an open zone\'s are theirs alone', () => {
  const far = FAR_LOOT[FAR_GRADE_MAX];
  const level = FAR_FOES_FULL_LEVEL;
  assert.deepEqual(eliteLootOptions({}, placeOf(FAR_GRADE_MAX), level), { lootDropMult: far, lootQualityMult: far, goldMult: far });
  assert.deepEqual(eliteLootOptions({ elite: true }, placeOf(FAR_GRADE_MAX), level), {
    lootDropMult: ELITE_LOOT_DROP_MULT * far,
    lootQualityMult: ELITE_LOOT_QUALITY_MULT * far,
    goldMult: far,
  });
  assert.deepEqual(eliteLootOptions({}, placeOf(0), level), {}, 'near a city: a plain body');
  assert.deepEqual(eliteLootOptions({}, placeOf(FAR_GRADE_MAX), FAR_FOES_FROM_LEVEL - 1), {});
  assert.equal(eliteLootOptions({ superTier: true }, placeOf(FAR_GRADE_MAX), level), SUPER_LOOT_OPTS);
  const zone = eliteLootOptions({}, placeOf(0, { wild: true, ring: 1 }), level);
  assert.deepEqual(eliteLootOptions({}, placeOf(FAR_GRADE_MAX, { wild: true, ring: 1 }), level), zone);
});

test('a body\'s gold is multiplied and every other piece is as it rolled', () => {
  const type = MOBILE_TYPES.OrcWarlord;
  const bodyOf = (goldMult) => {
    const entity = { mobileType: type, level: 19, items: [] };
    spawnEnemyLoot(entity, type, ENEMY_BASICS[type], { level: 30, gender: 'male' }, { rolls: seededRng(5), luck: 50, quarters: 0, find: 1, goldMult });
    return entity.items;
  };
  const [plain, richer] = [bodyOf(1), bodyOf(2)];
  assert.ok(goldIn(plain) > 0, 'the body carries gold (guard)');
  assert.equal(goldIn(richer), goldIn(plain) * 2);
  assert.deepEqual(richer.map((item) => item.templateIndex), plain.map((item) => item.templateIndex));
});

test('a room\'s body is rolled at the room\'s level, never the reader\'s', () => {
  const asked = [];
  const place = { ...placeOf(FAR_GRADE_MAX), lootOptions: (record, level) => (asked.push(level), eliteLootOptions(record, placeOf(FAR_GRADE_MAX), level)) };
  const type = MOBILE_TYPES.OrcWarlord;
  const holder = () => ({ foe: { entity: { mobileType: type, level: 19, items: [] }, mobileType: type, src: {} } });
  const terms = { g: 1, lv: FAR_FOES_FULL_LEVEL, n: 1, tm: 0 };
  const wrapped = rollContainerBase(place, holder(), 'corpse:1', terms);
  assert.deepEqual(asked, [FAR_FOES_FULL_LEVEL]);
  assert.equal(rollContainerBase(placeOf(FAR_GRADE_MAX), holder(), 'corpse:1', terms).h, wrapped.h, 'the server\'s own place rolls the same list');
});

test('a far vault holds more gold and a likelier rare piece, and so does an Elite dungeon\'s piece', () => {
  const level = FAR_FOES_FULL_LEVEL;
  const source = (far) => vaultSource(DUNGEON_TYPES.Crypt, false, level, far);
  const goldOf = (far) => goldIn(rollVault(() => [], level, source(far), seededRng(3)));
  assert.ok(Math.abs(goldOf(1.5) - goldOf(1) * 1.5) <= 1, `${goldOf(1)} and ${goldOf(1.5)}`);
  const better = (from) => Array.from({ length: ROLLS }, (_, seed) => vaultPiece(level, from, seededRng(seed + 1))).filter((piece) => piece.rarity !== 'magic').length;
  const [near, far, elite] = [source(1), source(1.5), vaultSource(DUNGEON_TYPES.Crypt, true, level)].map(better);
  assert.ok(far > near * 1.2 && elite > near * 1.05 && far > elite, `Rare or better: ${near} near, ${elite} Elite, ${far} far`);
});
