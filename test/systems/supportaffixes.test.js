// @ts-check
// The affixes that add no damage as the loot ladder holds them (src/systems/loot/supportAffixes.js): each kind's values
// and gear, the one that holds all nine languages, what a piece's own family rolls more often, the five affixes of a
// Legendary, and the switch that stops new gear rolling them.
import { afterEach, beforeEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { armorOfMaterial, createWeapon } from '../../src/combat/enemyEquipment.js';
import { setNewAffixBook } from '../../src/net/newAffixSwitch.js';
import { masterOptions } from '../../src/net/masterLaw.js';
import { RECIPES } from '../../src/net/recipeLaw.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';
import { equipTableOf } from '../../src/systems/equip.js';
import { computeEntityMods, entitySkillMod, entitySupport } from '../../src/systems/entityMods.js';
import { itemFindings } from '../../src/systems/item/itemLaw.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { openGemLists } from '../../src/systems/loot/gemAffixes.js';
import * as LR from '../../src/systems/loot/lootRarity.js';
import {
  LANGUAGES,
  SUPPORT_IDS,
  SUPPORT_MOST,
  SUPPORT_NAMES,
  SUPPORT_RANGES,
  SUPPORT_WORTH,
  isSupportKind,
  specialWeight,
} from '../../src/systems/loot/supportAffixes.js';
import '../../src/systems/loot/supportPowers.js';
import { SKILL_COUNT } from '../../src/systems/skills.js';
import { _resetForTests, setPref } from '../../src/systems/uiPrefs.js';
import { seededRng } from '../../src/systems/wind/wind.js';
import { affix, supportPiece } from '../supportPieces.mjs';
import { plainPlayer } from '../tradeoffPieces.mjs';

const TIERS = /** @type {const} */ (['magic', 'rare', 'legendary']);
const ring = () => mintCondition({ group: 'Jewellery', templateIndex: 135, name: 'Ring', flags: 0 });
const garment = (templateIndex = 160) =>
  mintCondition({ group: 'MensClothing', templateIndex, name: 'Robe', flags: 0 });
const armour = (templateIndex = 102, material = ARMOR_MATERIAL.Steel) => armorOfMaterial(templateIndex, material);
const sword = () => createWeapon(120, 1, () => 0.5);
/** Boots of armour, and shoes. */
const BOOTS = 108;
const SHOES = 148;
/** The kinds that a list of minted pieces carries. @param {any[]} pieces */
const kindsOn = (pieces) => new Set(pieces.flatMap((piece) => piece.affixes.map((/** @type {any} */ line) => line.id)));
/** `count` pieces of a rarity as a door mints them, their last pass included. @param {() => any} make @param {string} rarity */
function found(make, rarity, count = 300) {
  return Array.from({ length: count }, (_, seed) => {
    const rolls = seededRng(seed + 1);
    const piece = LR.applyRarity(make(), rarity, rolls);
    LR.lastPass([piece], rolls);
    return piece;
  });
}

beforeEach(() => {
  _resetForTests();
  setPref('lootRarity', true);
});
afterEach(() => {
  setNewAffixBook(null);
  LR._setProcForTests(null);
  _resetForTests();
});

test('each kind is a lawful affix of the ladder at every value of its three ranges, and of no value past them', () => {
  assert.equal(SUPPORT_IDS.length, 23);
  for (const id of SUPPORT_IDS) {
    const { params } = LR.AFFIX_KINDS[id];
    const [param] = params ?? [undefined];
    const [low] = SUPPORT_RANGES[id].magic;
    const [, high] = SUPPORT_RANGES[id].legendary;
    for (let value = low; value <= high; value++) {
      assert.ok(LR.validAffix(affix(id, value, param)), `${id} ${value}`);
      const words = LR.affixLabel(affix(id, value, param));
      assert.ok(words.length > 5 && !words.includes('{') && !words.includes('undefined'), `${id}: ${words}`);
    }
    assert.equal(LR.validAffix(affix(id, 0, param)), false, id);
    assert.equal(LR.validAffix(affix(id, high + 1, param)), false, id);
    for (const [lower, higher] of [
      ['magic', 'rare'],
      ['rare', 'legendary'],
    ])
      assert.ok(SUPPORT_RANGES[id][lower][1] <= SUPPORT_RANGES[id][higher][1], id);
    assert.ok(SUPPORT_WORTH[id] > 0 && SUPPORT_NAMES[id](param).length > 2, id);
    assert.ok(id === 'guarding' || id === 'tongues' || SUPPORT_MOST[id] > 0, id);
  }
});

test('each kind goes on its own gear alone: footwear, shields, armour, clothing, accessories or weapons', () => {
  const gear = {
    armour: armour(),
    shield: armour(111),
    boots: armour(BOOTS),
    shoes: garment(SHOES),
    robe: garment(),
    ring: ring(),
    sword: sword(),
  };
  const goesOn = (/** @type {string} */ id) =>
    Object.entries(gear)
      .filter(([, piece]) => LR.kindGoesOn(id, piece))
      .map(([name]) => name)
      .join(' ');
  const wanted = {
    tongues: 'ring',
    bracing: 'armour shield boots',
    spellguard: 'armour shield boots',
    tempered: 'armour shield boots',
    guarding: 'shield',
    evasive: 'armour shield boots',
    vigour: 'armour shield boots ring',
    recovery: 'ring',
    holdFast: 'ring',
    wearying: 'sword',
    weakening: 'sword',
    deepReserve: 'shoes robe ring',
    lasting: 'ring',
    magicFind: 'shoes robe ring',
    springstep: 'boots shoes',
    longStride: 'boots shoes',
    ward: 'armour shield boots',
    healingHands: 'ring',
    apothecary: 'shoes robe ring',
    swornMight: 'ring',
    swornElement: 'ring',
    swornBond: 'ring',
    gatherer: 'shoes robe',
  };
  assert.deepEqual(Object.fromEntries(SUPPORT_IDS.map((id) => [id, goesOn(id)])), wanted);
});

test("the mail and leather sets' own footwear takes the footwear affixes, with their mod on or off", () => {
  const SOLLERETS = 519;
  const LEATHER_BOOTS = 523;
  for (const template of [BOOTS, SOLLERETS, LEATHER_BOOTS])
    for (const id of ['springstep', 'longStride']) assert.ok(LR.kindGoesOn(id, armour(template)), `${id} ${template}`);
  const [CUIRASS, GAUNTLETS] = [102, 103];
  for (const template of [CUIRASS, GAUNTLETS]) assert.equal(LR.kindGoesOn('springstep', armour(template)), false);
});

test('found gear rolls every kind it can hold, each piece lawful, and a language alone never', () => {
  LR._setProcForTests({ magic: 1000, rare: 1000 });
  for (const make of [ring, garment, armour, sword, () => armour(111), () => armour(BOOTS), () => garment(SHOES)]) {
    const pieces = [...found(make, 'magic'), ...found(make, 'rare')];
    for (const piece of pieces) {
      assert.deepEqual(itemFindings(piece), [], JSON.stringify(piece.affixes));
      for (const line of piece.affixes)
        assert.ok(line.id !== 'skill' || !LANGUAGES.includes(line.param), 'no one language');
    }
    const rolled = kindsOn(pieces);
    const holds = SUPPORT_IDS.filter((id) => LR.kindGoesOn(id, make()));
    assert.deepEqual(
      holds.filter((id) => !rolled.has(id)),
      [],
      make().name,
    );
    assert.deepEqual(
      [...rolled].filter((id) => isSupportKind(id) && !holds.includes(id)),
      [],
    );
  }
});

test('one affix raises all nine languages, and the 26 other skills stay affixes of their own', () => {
  assert.equal(LANGUAGES.length, 9);
  const wearer = plainPlayer();
  equipTableOf(wearer)[0] = supportPiece([affix('tongues', 20)]);
  computeEntityMods(wearer);
  for (let skill = 0; skill < SKILL_COUNT; skill++)
    assert.equal(entitySkillMod(wearer, skill), LANGUAGES.includes(skill) ? 20 : 0, `skill ${skill}`);
  const named = LR.rarityName(ring(), 'legendary', [affix('tongues', 25)]);
  assert.match(named, /of Every Tongue$/);
  const skills = new Set(
    found(ring, 'rare', 900)
      .flatMap((piece) => piece.affixes)
      .filter((line) => line.id === 'skill')
      .map((line) => line.param),
  );
  assert.equal(skills.size, SKILL_COUNT - LANGUAGES.length);
});

test('plate, chain and leather roll the affixes that suit them three times as often', () => {
  const plate = armour(102, ARMOR_MATERIAL.Steel);
  const chain = armour(102, ARMOR_MATERIAL.Chain);
  const leather = armour(102, ARMOR_MATERIAL.Leather);
  const weights = (/** @type {string} */ id) => [plate, chain, leather].map((piece) => specialWeight(id, piece));
  assert.deepEqual(weights('bracing'), [3, 1, 1]);
  assert.deepEqual(weights('spellguard'), [1, 3, 1]);
  assert.deepEqual(weights('tempered'), [3, 3, 1]);
  assert.deepEqual(weights('evasive'), [1, 1, 3]);
  assert.deepEqual(weights('thorns'), [1, 1, 1]);
  assert.equal(specialWeight('bracing', ring()), 1);
});

test('a Legendary holds five affixes: the numbers it rolled, then special ones of its gear, all at the Legendary range', () => {
  for (const record of [LR.legendaryById('foxglove'), LR.legendaryById('wyrmbane')]) {
    const base = record.group === 'Weapons' ? createWeapon(record.templates?.[0] ?? 120, 1, () => 0.5) : ring();
    for (let seed = 1; seed <= 60; seed++) {
      const piece = LR.applyRarity({ ...base }, 'legendary', seededRng(seed), [record]);
      assert.equal(piece.affixes.length, LR.LEGENDARY_AFFIXES);
      const special = piece.affixes.findIndex(LR.isProcAffix);
      assert.ok(special >= LR.AFFIX_COUNTS.legendary[0] && special <= LR.AFFIX_COUNTS.legendary[1], `${special} numbers`);
      assert.ok(piece.affixes.slice(special).every(LR.isProcAffix), 'the special ones after them');
      for (const line of piece.affixes) {
        const [low, high] = LR.AFFIX_RANGES[line.id].legendary;
        assert.ok(line.value >= low && line.value <= high, JSON.stringify(line));
      }
      assert.equal(
        new Set(piece.affixes.map((line) => `${line.id}:${line.param}`)).size,
        piece.affixes.length,
        'none twice',
      );
      assert.deepEqual(itemFindings(piece), [], JSON.stringify(piece));
    }
  }
});

test('with the switch off new gear rolls none of them, by any way, and gear that has one keeps it at work', () => {
  LR._setProcForTests({ magic: 1000, rare: 1000 });
  const jewel = RECIPES.find((recipe) => recipe.kind === 'jewel');
  const closed = { newAffixesOpen: () => false };
  const listed = () =>
    Object.values(openGemLists(ring(), closed.newAffixesOpen()) ?? {})
      .flatMap((lists) => Object.values(lists).flat())
      .filter((row) => isSupportKind(row?.id));
  setNewAffixBook(closed);
  for (const rarity of TIERS)
    for (const make of [ring, garment, armour, sword])
      for (const piece of found(make, rarity, 80))
        assert.deepEqual(
          piece.affixes.filter((/** @type {any} */ line) => isSupportKind(line.id)),
          [],
        );
  assert.deepEqual(listed(), []);
  for (const gem of ['ruby', 'sapphire', 'emerald', 'topaz', 'amethyst', 'diamond', 'jade', 'amber'])
    assert.deepEqual(
      masterOptions(jewel, `perfect-${gem}`).filter((option) => isSupportKind(option.id)),
      [],
      gem,
    );
  const wearer = plainPlayer();
  equipTableOf(wearer)[0] = supportPiece([affix('vigour', 5)]);
  computeEntityMods(wearer);
  assert.equal(entitySupport(wearer, 'vigour'), 5);
  setNewAffixBook(null);
  assert.ok(kindsOn(found(ring, 'rare')).has('vigour'), 'and on again');
});
