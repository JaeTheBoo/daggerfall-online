// @ts-check
// The affixes that help a character without adding damage: staying alive, healing, magicka, moving, finding, companions
// and gathering, and the one that holds all nine languages. Here is what each may be: its values, the gear that holds
// it, how it reads, and the most that everything worn gives together. What each does is in supportPowers.js and in the
// systems it names. The loot ladder (lootRarity.js) lays these beside its older kinds, so this file never imports it.
import { MATERIAL_FAMILY, familyOfNative, isShieldTemplate } from '../armorMaterials.js';
import { rriNativeMaterialValue } from '../roleplayRealismItems/rriItems.js';
import { SLOT_RULES } from '../../characters/equipRules.js';
import { SKILLS } from '../skills.js';
import { t } from '../textManager.js';
import { worthText } from './lineWorth.js';
import { APOTHECARY_MOST, GATHERER_MOST, HEALING_HANDS_MOST, LASTING_MOST } from './supportRules.js';

/** @typedef {{ id: string, param?: any, value: any }} AffixLine an affix, its value a number or a range in words */
/** @typedef {{ magic: readonly number[], rare: readonly number[], legendary: readonly number[] }} AffixBands */

const CLOTHING = ['MensClothing', 'WomensClothing'];
const ACCESSORIES = Object.freeze(['Jewellery']);
const ARMOUR = Object.freeze(['Armor']);
const WEAPONS = Object.freeze(['Weapons']);

/** Whether a piece is worn on the feet: Boots, or shoes, sandals and boots in clothing. @param {any} item */
export function isFootwear(item) {
  const table = item?.group === 'Armor' || CLOTHING.includes(item?.group) ? SLOT_RULES[item.group] : null;
  return table?.[item.templateIndex]?.slot === 'Feet';
}
/** @param {any} item */
const isShield = (item) => item?.group === 'Armor' && isShieldTemplate(item.templateIndex);

/** The nine languages, which one affix raises together. */
export const LANGUAGES = Object.freeze([
  SKILLS.Orcish,
  SKILLS.Harpy,
  SKILLS.Giantish,
  SKILLS.Dragonish,
  SKILLS.Nymph,
  SKILLS.Daedric,
  SKILLS.Spriggan,
  SKILLS.Centaurian,
  SKILLS.Impish,
]);
/** The elements a sworn Revenant's added damage can have. */
export const SWORN_ELEMENTS = Object.freeze(['fire', 'frost', 'shock']);

/** @returns {Readonly<AffixBands>} */
const bands = (magic, rare, legendary) => Object.freeze({ magic, rare, legendary });

/** The values each kind rolls at each rarity, in points: per cent, unless lineWorth.js pays a point otherwise. */
export const SUPPORT_RANGES = Object.freeze({
  tongues: bands([5, 10], [10, 20], [20, 30]),
  bracing: bands([5, 10], [10, 15], [15, 20]),
  spellguard: bands([2, 4], [4, 7], [7, 10]),
  tempered: bands([5, 10], [10, 15], [15, 20]),
  guarding: bands([2, 4], [4, 7], [7, 10]),
  evasive: bands([1, 2], [2, 3], [3, 4]),
  vigour: bands([1, 2], [2, 4], [4, 6]),
  recovery: bands([5, 8], [8, 12], [12, 15]),
  holdFast: bands([1, 1], [2, 2], [3, 3]),
  wearying: bands([1, 2], [2, 4], [4, 6]),
  weakening: bands([1, 1], [2, 2], [3, 3]),
  deepReserve: bands([1, 2], [2, 4], [4, 6]),
  lasting: bands([5, 10], [10, 15], [15, 20]),
  magicFind: bands([4, 8], [8, 12], [12, 18]),
  springstep: bands([10, 20], [20, 30], [30, 40]),
  longStride: bands([2, 4], [4, 7], [7, 10]),
  ward: bands([2, 3], [3, 5], [5, 8]),
  healingHands: bands([4, 8], [8, 12], [12, 18]),
  apothecary: bands([5, 10], [10, 20], [20, 30]),
  swornMight: bands([5, 10], [10, 15], [15, 25]),
  swornElement: bands([3, 5], [5, 10], [10, 15]),
  swornBond: bands([10, 15], [15, 25], [25, 35]),
  gatherer: bands([2, 4], [4, 7], [7, 10]),
});

/** The most that everything a character wears gives of each kind together, in what its points pay. Guarding has no top of
 *  its own: a shield's block has one (combat/pcaao.js). */
export const SUPPORT_MOST = Object.freeze({
  bracing: 30,
  spellguard: 25,
  tempered: 50,
  evasive: 10,
  vigour: 20,
  recovery: 30,
  holdFast: 3,
  wearying: 6,
  weakening: 15,
  deepReserve: 20,
  lasting: LASTING_MOST,
  magicFind: 40,
  springstep: 40,
  longStride: 10,
  ward: 20,
  healingHands: HEALING_HANDS_MOST,
  apothecary: APOTHECARY_MOST,
  swornMight: 60,
  swornElement: 30,
  swornBond: 60,
  gatherer: GATHERER_MOST,
});

/** Gold for each point of a kind, so that a Rare one is worth about what the older special affixes are. */
export const SUPPORT_WORTH = Object.freeze({
  tongues: 25,
  bracing: 35,
  spellguard: 70,
  tempered: 35,
  guarding: 70,
  evasive: 160,
  vigour: 140,
  recovery: 40,
  holdFast: 200,
  wearying: 140,
  weakening: 200,
  deepReserve: 140,
  lasting: 35,
  magicFind: 40,
  springstep: 16,
  longStride: 70,
  ward: 100,
  healingHands: 40,
  apothecary: 28,
  swornMight: 35,
  swornElement: 60,
  swornBond: 20,
  gatherer: 70,
});

/** How many times as often a piece's own family rolls the affix that suits it. */
const MOSTLY = 3;
/** The armour families that roll a kind {@link MOSTLY} times as often as the others. */
/** @type {Readonly<Record<string, readonly any[]>>} */
const MOSTLY_ON = Object.freeze({
  bracing: Object.freeze([MATERIAL_FAMILY.Plate]),
  spellguard: Object.freeze([MATERIAL_FAMILY.Chain]),
  tempered: Object.freeze([MATERIAL_FAMILY.Plate, MATERIAL_FAMILY.Chain]),
  evasive: Object.freeze([MATERIAL_FAMILY.Leather]),
});
/**
 * How likely a piece is to roll a special affix beside the others its gear can hold.
 * @param {string} id @param {any} item @returns {number}
 */
export function specialWeight(id, item) {
  const families = Object.hasOwn(MOSTLY_ON, id) ? MOSTLY_ON[id] : null;
  if (!families || item?.group !== 'Armor') return 1;
  return families.includes(familyOfNative(rriNativeMaterialValue(item))) ? MOSTLY : 1;
}

/** What a list of affixes calls each kind, such as the Market's search. */
export const SUPPORT_NAMES = Object.freeze({
  tongues: () => t('loot.name.tongues', 'All languages'),
  bracing: () => t('loot.name.bracing', 'Bracing'),
  spellguard: () => t('loot.name.spellguard', 'Spellguard'),
  tempered: () => t('loot.name.tempered', 'Tempered'),
  guarding: () => t('loot.name.guarding', 'Guarding'),
  evasive: () => t('loot.name.evasive', 'Evasive'),
  vigour: () => t('loot.name.vigour', 'Vigour'),
  recovery: () => t('loot.name.recovery', 'Recovery'),
  holdFast: () => t('loot.name.holdFast', 'Hold Fast'),
  wearying: () => t('loot.name.wearying', 'Wearying'),
  weakening: () => t('loot.name.weakening', 'Weakening'),
  deepReserve: () => t('loot.name.deepReserve', 'Deep Reserve'),
  lasting: () => t('loot.name.lasting', 'Lasting'),
  magicFind: () => t('loot.name.magicFind', 'Magic Find'),
  springstep: () => t('loot.name.springstep', 'Springstep'),
  longStride: () => t('loot.name.longStride', 'Long Stride'),
  ward: () => t('loot.name.ward', 'Ward'),
  healingHands: () => t('loot.name.healingHands', 'Healing Hands'),
  apothecary: () => t('loot.name.apothecary', 'Apothecary'),
  swornMight: () => t('loot.name.swornMight', 'Sworn Might'),
  swornElement: (/** @type {string} */ element) => SWORN_ELEMENT_NAMES[element](),
  swornBond: () => t('loot.name.swornBond', 'Sworn Bond'),
  gatherer: () => t('loot.name.gatherer', 'Gatherer'),
});
/** @type {Readonly<Record<string, () => string>>} */
const SWORN_ELEMENT_NAMES = Object.freeze({
  fire: () => t('loot.name.swornElement.fire', 'Sworn Element: fire'),
  frost: () => t('loot.name.swornElement.frost', 'Sworn Element: frost'),
  shock: () => t('loot.name.swornElement.shock', 'Sworn Element: shock'),
});

/** A sworn Revenant's added damage in words, by its element. */
const SWORN_ELEMENT_WORDS = Object.freeze({
  fire: (share) => t('loot.line.swornElement.fire', '+{share}% fire damage from your sworn Revenants', { share }),
  frost: (share) => t('loot.line.swornElement.frost', '+{share}% frost damage from your sworn Revenants', { share }),
  shock: (share) => t('loot.line.swornElement.shock', '+{share}% shock damage from your sworn Revenants', { share }),
});

/** The name a piece takes from the nine languages, by its rarity. */
const TONGUES_SUFFIX = Object.freeze(['of Speech', 'of Tongues', 'of Every Tongue']);

/**
 * A kind as the ladder holds one (lootRarity.js AFFIX_KINDS). All but the languages are special affixes, which roll in a
 * door's last pass and never name a piece.
 * @param {readonly string[]} groups @param {(line: AffixLine) => string} label @param {Record<string, any>} [extra]
 */
const kind = (groups, label, extra = {}) =>
  Object.freeze({ slot: null, groups, params: null, proc: true, word: () => '', label, ...extra });

/** Every kind of this file, as the ladder's table holds them. */
export const SUPPORT_KINDS = Object.freeze({
  tongues: kind(ACCESSORIES, (a) => t('loot.line.tongues', '+{value} to all nine languages', { value: a.value }), {
    slot: 'suffix',
    proc: false,
    word: (/** @type {number} */ band) => TONGUES_SUFFIX[band],
  }),
  bracing: kind(ARMOUR, (a) =>
    t('loot.line.bracing', '-{share}% from the part of a hit above a quarter of your health', { share: a.value }),
  ),
  spellguard: kind(ARMOUR, (a) => t('loot.line.spellguard', '-{share}% enemy spell damage', { share: a.value })),
  tempered: kind(ARMOUR, (a) =>
    t('loot.line.tempered', '{chance}% chance that a critical hit on you is a normal one', { chance: a.value }),
  ),
  guarding: kind(ARMOUR, (a) => t('loot.line.guarding', '+{chance}% shield block chance', { chance: a.value }), {
    fits: isShield,
  }),
  evasive: kind(ARMOUR, (a) =>
    t('loot.line.evasive', '+{chance}% chance that a hit only grazes you', { chance: a.value }),
  ),
  vigour: kind(Object.freeze([...ACCESSORIES, ...ARMOUR]), (a) =>
    t('loot.line.vigour', '+{share}% maximum health', { share: a.value }),
  ),
  recovery: kind(ACCESSORIES, (a) =>
    t('loot.line.recovery', '{share}% of each hit healed over 10 seconds', { share: a.value }),
  ),
  holdFast: kind(ACCESSORIES, (a) =>
    t('loot.line.holdFast', '-{share}% damage taken for each enemy that fights you nearby', {
      share: worthText('holdFast', null, a.value),
    }),
  ),
  wearying: kind(WEAPONS, (a) =>
    t('loot.line.wearying', 'Each hit drains {points} of the enemy’s fatigue', { points: a.value }),
  ),
  weakening: kind(WEAPONS, (a) =>
    t('loot.line.weakening', 'Each hit lowers the enemy’s damage by {share}%, up to 5 times', { share: a.value }),
  ),
  deepReserve: kind(Object.freeze([...ACCESSORIES, ...CLOTHING]), (a) =>
    t('loot.line.deepReserve', '+{share}% maximum magicka', { share: a.value }),
  ),
  lasting: kind(ACCESSORIES, (a) =>
    t('loot.line.lasting', 'Your helpful spells last {share}% longer', { share: a.value }),
  ),
  magicFind: kind(Object.freeze([...ACCESSORIES, ...CLOTHING]), (a) =>
    t('loot.line.magicFind', '+{share}% magic find', { share: a.value }),
  ),
  springstep: kind(
    Object.freeze([...ARMOUR, ...CLOTHING]),
    (a) => t('loot.line.springstep', '+{share}% jump height', { share: a.value }),
    { fits: isFootwear },
  ),
  longStride: kind(
    Object.freeze([...ARMOUR, ...CLOTHING]),
    (a) => t('loot.line.longStride', '+{share}% speed on foot', { share: a.value }),
    { fits: isFootwear },
  ),
  ward: kind(ARMOUR, (a) => t('loot.line.ward', 'A ward worth {share}% of your health', { share: a.value })),
  healingHands: kind(ACCESSORIES, (a) =>
    t('loot.line.healingHands', 'Your healing spells restore {share}% more', { share: a.value }),
  ),
  apothecary: kind(Object.freeze([...ACCESSORIES, ...CLOTHING]), (a) =>
    t('loot.line.apothecary', 'Potions heal {share}% more and last {share}% longer', { share: a.value }),
  ),
  swornMight: kind(ACCESSORIES, (a) =>
    t('loot.line.swornMight', '+{share}% health and damage for your sworn Revenants', { share: a.value }),
  ),
  swornElement: kind(
    ACCESSORIES,
    (a) => SWORN_ELEMENT_WORDS[/** @type {keyof typeof SWORN_ELEMENT_WORDS} */ (a.param)](a.value),
    { params: SWORN_ELEMENTS },
  ),
  swornBond: kind(ACCESSORIES, (a) =>
    t('loot.line.swornBond', 'Your sworn Revenants get up {share}% faster and lose {share}% less loyalty', {
      share: a.value,
    }),
  ),
  gatherer: kind(Object.freeze(CLOTHING), (a) =>
    t('loot.line.gatherer', '{chance}% chance of one more material when you gather', { chance: a.value }),
  ),
});

/** Whether an affix kind is one of this file's, which the switch `newAffixes` stops new gear rolling. @param {string} id */
export const isSupportKind = (id) => Object.hasOwn(SUPPORT_KINDS, id);
/** Their ids, in the ladder's order. */
export const SUPPORT_IDS = Object.freeze(Object.keys(SUPPORT_KINDS));
