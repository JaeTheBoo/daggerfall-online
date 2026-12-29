// @ts-check
// The affixes that make a character hit harder or faster: a share of an attribute, attack speed, critical hits, wounds
// that go on hurting, arrows that explode or poison, and the damage of one element. Here is what each may be: its
// values, the gear that holds it, how it reads, and the most that everything worn gives together. What each does is in
// damagePowers.js and in the systems it names. The loot ladder (lootRarity.js) lays these beside its older kinds.
import { techniqueFamily } from '../../combat/technique/techniqueRoster.js';
import { STAT_KEYS_ORDER } from '../statMods.js';
import { t } from '../textManager.js';
import {
  ACCESSORY_GEAR,
  ARMOUR_GEAR,
  ATTRIBUTE_SUFFIXES,
  CLOTHING_GEAR,
  WEAPON_GEAR,
  affixBands,
  isBow,
  isHandwear,
  isShieldPiece,
  specialKind,
} from './affixShape.js';
import { ATTUNEMENT_MOST, blastReach } from './damageRules.js';
import { worthText } from './lineWorth.js';

/** @typedef {import('./affixShape.js').AffixLine} AffixLine */

/** The elements an affix can raise the damage of. */
export const DAMAGE_ELEMENTS = Object.freeze(['fire', 'frost', 'shock', 'poison', 'magic']);

/** The values each kind rolls at each rarity, in points: per cent, unless lineWorth.js pays a point otherwise. */
export const DAMAGE_RANGES = Object.freeze({
  statPct: affixBands([2, 3], [4, 7], [8, 11]),
  flurry: affixBands([2, 3], [3, 5], [5, 8]),
  venomStrike: affixBands([3, 5], [5, 10], [10, 15]),
  openWound: affixBands([8, 12], [12, 20], [20, 30]),
  brawn: affixBands([1, 1], [2, 2], [3, 3]),
  ruthless: affixBands([10, 15], [15, 30], [30, 50]),
  shieldCounter: affixBands([10, 15], [15, 25], [25, 40]),
  swiftTechnique: affixBands([5, 8], [8, 12], [12, 18]),
  thriftyQuiver: affixBands([5, 10], [10, 20], [20, 30]),
  blastArrows: affixBands([10, 15], [15, 20], [20, 30]),
  poisonArrows: affixBands([10, 15], [15, 25], [25, 35]),
  outnumbered: affixBands([1, 1], [2, 2], [3, 3]),
  elementPower: affixBands([4, 8], [8, 12], [12, 18]),
});

/** The most that everything a character wears gives of each kind together, in what its points pay. Brawn has no top of its
 *  own: what loot adds to a blow has one (powerCeiling.js). Magic has a lower top than the other elements (mostOf). */
export const DAMAGE_MOST = Object.freeze({
  statPct: 25,
  flurry: 20,
  venomStrike: 20,
  openWound: 40,
  ruthless: 75,
  shieldCounter: 40,
  swiftTechnique: 40,
  thriftyQuiver: 50,
  blastArrows: 30,
  poisonArrows: 35,
  outnumbered: 4,
  elementPower: 40,
});
/**
 * The most worn gear gives of a kind together: an attribute's share and an element each on their own.
 * @param {string} id @param {string} [param] @returns {number}
 */
export function mostDamageOf(id, param) {
  if (id === 'elementPower' && param === 'magic') return ATTUNEMENT_MOST;
  return /** @type {Record<string, number>} */ (DAMAGE_MOST)[id] ?? Infinity;
}

/** Gold for each point of a kind, so that a Rare one is worth about what the older special affixes are. */
export const DAMAGE_WORTH = Object.freeze({
  statPct: 120,
  flurry: 100,
  venomStrike: 55,
  openWound: 25,
  brawn: 200,
  ruthless: 18,
  shieldCounter: 20,
  swiftTechnique: 40,
  thriftyQuiver: 28,
  blastArrows: 24,
  poisonArrows: 20,
  outnumbered: 200,
  elementPower: 40,
});

/** How likely a line of a number kind is beside another number's: a share of an attribute, half as likely as its points. */
const LINE_SHARE = Object.freeze({ statPct: 0.5 });
/** @param {string} id @returns {number} */
export const lineShare = (id) => /** @type {Record<string, number>} */ (LINE_SHARE)[id] ?? 1;

/** What a list calls a share of an attribute, such as the Market's search. */
const ATTRIBUTE_SHARE_NAMES = Object.freeze({
  strength: () => t('loot.name.statPct.strength', 'Percent Strength'),
  intelligence: () => t('loot.name.statPct.intelligence', 'Percent Intelligence'),
  willpower: () => t('loot.name.statPct.willpower', 'Percent Willpower'),
  agility: () => t('loot.name.statPct.agility', 'Percent Agility'),
  endurance: () => t('loot.name.statPct.endurance', 'Percent Endurance'),
  personality: () => t('loot.name.statPct.personality', 'Percent Personality'),
  speed: () => t('loot.name.statPct.speed', 'Percent Speed'),
  luck: () => t('loot.name.statPct.luck', 'Percent Luck'),
});
/** An affix that raises a share of an attribute, in words. */
const ATTRIBUTE_SHARE_WORDS = Object.freeze({
  strength: (share) => t('loot.line.statPct.strength', '+{share}% Strength', { share }),
  intelligence: (share) => t('loot.line.statPct.intelligence', '+{share}% Intelligence', { share }),
  willpower: (share) => t('loot.line.statPct.willpower', '+{share}% Willpower', { share }),
  agility: (share) => t('loot.line.statPct.agility', '+{share}% Agility', { share }),
  endurance: (share) => t('loot.line.statPct.endurance', '+{share}% Endurance', { share }),
  personality: (share) => t('loot.line.statPct.personality', '+{share}% Personality', { share }),
  speed: (share) => t('loot.line.statPct.speed', '+{share}% Speed', { share }),
  luck: (share) => t('loot.line.statPct.luck', '+{share}% Luck', { share }),
});
/** The name of each element's affix. */
const ELEMENT_NAMES = Object.freeze({
  fire: () => t('loot.name.elementPower.fire', 'Kindling'),
  frost: () => t('loot.name.elementPower.frost', 'Hoarfrost'),
  shock: () => t('loot.name.elementPower.shock', 'Stormcharge'),
  poison: () => t('loot.name.elementPower.poison', 'Virulence'),
  magic: () => t('loot.name.elementPower.magic', 'Attunement'),
});
/** More damage of one element, in words. */
const ELEMENT_WORDS = Object.freeze({
  fire: (share) => t('loot.line.elementPower.fire', '+{share}% fire damage from spells and weapons', { share }),
  frost: (share) => t('loot.line.elementPower.frost', '+{share}% frost damage from spells and weapons', { share }),
  shock: (share) => t('loot.line.elementPower.shock', '+{share}% shock damage from spells and weapons', { share }),
  poison: (share) => t('loot.line.elementPower.poison', '+{share}% poison damage from spells and weapons', { share }),
  magic: (share) => t('loot.line.elementPower.magic', '+{share}% magic damage from spells and weapons', { share }),
});

/** What a list of affixes calls each kind. */
export const DAMAGE_NAMES = Object.freeze({
  statPct: (/** @type {keyof typeof ATTRIBUTE_SHARE_NAMES} */ attribute) => ATTRIBUTE_SHARE_NAMES[attribute](),
  flurry: () => t('loot.name.flurry', 'Flurry'),
  venomStrike: () => t('loot.name.venomStrike', 'Venom Strike'),
  openWound: () => t('loot.name.openWound', 'Open Wound'),
  brawn: () => t('loot.name.brawn', 'Brawn'),
  ruthless: () => t('loot.name.ruthless', 'Ruthless'),
  shieldCounter: () => t('loot.name.shieldCounter', 'Shield Counter'),
  swiftTechnique: () => t('loot.name.swiftTechnique', 'Swift Technique'),
  thriftyQuiver: () => t('loot.name.thriftyQuiver', 'Thrifty Quiver'),
  blastArrows: () => t('loot.name.blastArrows', 'Blast Arrows'),
  poisonArrows: () => t('loot.name.poisonArrows', 'Poison Arrows'),
  outnumbered: () => t('loot.name.outnumbered', 'Outnumbered'),
  elementPower: (/** @type {keyof typeof ELEMENT_NAMES} */ element) => ELEMENT_NAMES[element](),
});

/** The gauntlets that hold a technique's own affix (technique/techniqueRoster.js). @param {any} item */
const holdsTechnique = (item) => item?.group !== 'Armor' || techniqueFamily(item) !== null;
/** @param {any} item */
const isArmourHandwear = (item) => item?.group !== 'Armor' || isHandwear(item);

/** How far an explosion of `value` per cent reaches, in words: one distance, or two for a range. @param {number | string} value */
function blastReachText(value) {
  const reaches = String(value).match(/\d+/g) ?? [];
  return [...new Set(reaches.map((share) => blastReach(Number(share))))].join('-');
}

/** Every kind of this file, as the ladder's table holds them. */
export const DAMAGE_KINDS = Object.freeze({
  statPct: specialKind(
    Object.freeze([...WEAPON_GEAR, ...ARMOUR_GEAR, ...ACCESSORY_GEAR, ...CLOTHING_GEAR]),
    (a) => ATTRIBUTE_SHARE_WORDS[/** @type {keyof typeof ATTRIBUTE_SHARE_WORDS} */ (a.param)](a.value),
    {
      slot: 'suffix',
      proc: false,
      params: STAT_KEYS_ORDER,
      word: (/** @type {number} */ band, /** @type {keyof typeof ATTRIBUTE_SUFFIXES} */ attribute) =>
        ATTRIBUTE_SUFFIXES[attribute][band],
    },
  ),
  flurry: specialKind(
    Object.freeze([...WEAPON_GEAR, ...ARMOUR_GEAR]),
    (a) => t('loot.line.flurry', '+{share}% attack speed', { share: a.value }),
    { fits: isArmourHandwear },
  ),
  venomStrike: specialKind(WEAPON_GEAR, (a) =>
    t('loot.line.venomStrike', '{share}% of each hit again as poison over 6 seconds', { share: a.value }),
  ),
  openWound: specialKind(WEAPON_GEAR, (a) =>
    t('loot.line.openWound', 'A hit from behind bleeds for {share}% of its damage over 5 seconds', { share: a.value }),
  ),
  brawn: specialKind(WEAPON_GEAR, (a) =>
    t('loot.line.brawn', '+1% damage for every {points} Strength', { points: worthText('brawn', null, a.value) }),
  ),
  ruthless: specialKind(Object.freeze([...WEAPON_GEAR, ...ACCESSORY_GEAR]), (a) =>
    t('loot.line.ruthless', '+{share}% critical hit damage', { share: a.value }),
  ),
  shieldCounter: specialKind(
    ARMOUR_GEAR,
    (a) => t('loot.line.shieldCounter', '+{share}% damage on your next hit after a block', { share: a.value }),
    { fits: isShieldPiece },
  ),
  swiftTechnique: specialKind(
    Object.freeze([...WEAPON_GEAR, ...ARMOUR_GEAR, ...ACCESSORY_GEAR]),
    (a) => t('loot.line.swiftTechnique', 'Weapon techniques recharge {share}% faster', { share: a.value }),
    { fits: holdsTechnique },
  ),
  thriftyQuiver: specialKind(
    WEAPON_GEAR,
    (a) => t('loot.line.thriftyQuiver', '{chance}% chance that a shot uses no arrow', { chance: a.value }),
    { fits: isBow },
  ),
  blastArrows: specialKind(
    WEAPON_GEAR,
    (a) =>
      t(
        'loot.line.blastArrows',
        'An arrow that hits explodes: {share}% of the hit as fire to enemies within {reach} metres of the target',
        { share: a.value, reach: blastReachText(a.value) },
      ),
    { fits: isBow },
  ),
  poisonArrows: specialKind(
    WEAPON_GEAR,
    (a) =>
      t('loot.line.poisonArrows', '{chance}% chance that an arrow poisons for 60% of the hit over 6 seconds', {
        chance: a.value,
      }),
    { fits: isBow },
  ),
  outnumbered: specialKind(ACCESSORY_GEAR, (a) =>
    t('loot.line.outnumbered', '+{share}% damage for each enemy that fights you nearby', { share: a.value }),
  ),
  elementPower: specialKind(
    ACCESSORY_GEAR,
    (a) =>
      ELEMENT_WORDS[/** @type {keyof typeof ELEMENT_WORDS} */ (a.param)](worthText('elementPower', a.param, a.value)),
    { params: DAMAGE_ELEMENTS },
  ),
});

/** Whether an affix kind is one of this file's. @param {string} id */
export const isDamageKind = (id) => Object.hasOwn(DAMAGE_KINDS, id);
/** Their ids, in the ladder's order. */
export const DAMAGE_IDS = Object.freeze(Object.keys(DAMAGE_KINDS));
