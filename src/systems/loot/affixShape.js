// @ts-check
// What the files of the newer affixes share (supportAffixes.js, damageAffixes.js): the gear each kind can name, how a
// kind is written for the loot ladder, and the words a piece takes from an attribute. The ladder (lootRarity.js) lays
// those kinds beside its older ones, so this file never imports it.
import { SLOT_RULES } from '../../characters/equipRules.js';
import { isGunTemplate } from '../../characters/thunderlockIds.js';
import { weaponSkillUsed } from '../../characters/weapons.js';
import { isShieldTemplate } from '../armorMaterials.js';
import { RRI_CLASSES } from '../roleplayRealismItems/rriItems.js';
import { SKILLS } from '../skills.js';

/** @typedef {{ id: string, param?: any, value: any }} AffixLine an affix, its value a number or a range in words */
/** @typedef {{ magic: readonly number[], rare: readonly number[], legendary: readonly number[] }} AffixBands */

export const CLOTHING_GEAR = Object.freeze(['MensClothing', 'WomensClothing']);
export const ACCESSORY_GEAR = Object.freeze(['Jewellery']);
export const ARMOUR_GEAR = Object.freeze(['Armor']);
export const WEAPON_GEAR = Object.freeze(['Weapons']);

/**
 * The body slot a piece of armour or clothing is worn in, by its name in the equip rules; undefined for any other piece.
 * An armour class of Roleplay & Realism keeps its slot with that mod switched off, as its techniques do.
 * @param {any} item @returns {string | undefined}
 */
function wornSlot(item) {
  if (item?.group === 'Armor')
    return RRI_CLASSES[item.templateIndex]?.equipSlot ?? SLOT_RULES.Armor[item.templateIndex]?.slot;
  return CLOTHING_GEAR.includes(item?.group) ? SLOT_RULES[item.group][item.templateIndex]?.slot : undefined;
}
/** Whether a piece is worn on the feet: Boots or Sollerets, or shoes, sandals and boots in clothing. @param {any} item */
export const isFootwear = (item) => wornSlot(item) === 'Feet';
/** Whether a piece of armour is worn on the hands: Gauntlets or Gloves. @param {any} item */
export const isHandwear = (item) => item?.group === 'Armor' && wornSlot(item) === 'Gloves';
/** @param {any} item */
export const isShieldPiece = (item) => item?.group === 'Armor' && isShieldTemplate(item.templateIndex);
/** Whether a piece is a bow. A gun shoots with the same skill and is none. @param {any} item */
export const isBow = (item) =>
  item?.group === 'Weapons' &&
  !isGunTemplate(item.templateIndex) &&
  weaponSkillUsed(item.templateIndex) === SKILLS.Archery;

/** @param {number[]} magic @param {number[]} rare @param {number[]} legendary @returns {Readonly<AffixBands>} */
export const affixBands = (magic, rare, legendary) => Object.freeze({ magic, rare, legendary });

/**
 * A special affix as the ladder holds one (lootRarity.js AFFIX_KINDS): it rolls in a door's last pass and never names a
 * piece. `extra` says where a kind differs.
 * @param {readonly string[]} groups @param {(line: AffixLine) => string} label @param {Record<string, any>} [extra]
 */
export const specialKind = (groups, label, extra = {}) =>
  Object.freeze({ slot: null, groups, params: null, proc: true, word: () => '', label, ...extra });

/** The words a piece takes from an affix of each attribute, by the piece's rarity. */
export const ATTRIBUTE_SUFFIXES = Object.freeze({
  strength: ['of the Ox', 'of the Bear', 'of the Titan'],
  intelligence: ['of the Owl', 'of the Sage', 'of the Archmage'],
  willpower: ['of the Oak', 'of Iron Will', 'of the Unbroken'],
  agility: ['of the Cat', 'of the Falcon', 'of the Wind'],
  endurance: ['of the Boar', 'of the Mountain', 'of the Ageless'],
  personality: ['of the Peacock', 'of the Silver Tongue', 'of Kings'],
  speed: ['of the Hare', 'of the Stag', 'of Lightning'],
  luck: ['of the Fox', 'of Fortune', 'of the Gods'],
});
