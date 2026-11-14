// Each class foe's own clothes: what it wears in the slots its rolled armour leaves empty, so each class reads apart
// at a glance (a mage's robe, a knight's surcoat, a ranger's hooded cloak). The armour roll and the loot are Daggerfall
// Unity's (enemyEquipment.js); only the clothes are the class's own, where DFU dresses every class alike.
import { EQUIP_SLOTS } from '../paperdoll/paperdoll.js';
import { DYE_COLORS } from '../dyes.js';
import { MOBILE_TYPES } from '../mobile/mobileTypes.js';

const { Blue, Grey, Red, DarkBrown, Purple, LightBrown, White, Aquamarine, Yellow, Green } = DYE_COLORS;
const SLOT = { chest: EQUIP_SLOTS.ChestClothes, legs: EQUIP_SLOTS.LegsClothes, feet: EQUIP_SLOTS.Feet,
  cloak: EQUIP_SLOTS.Cloak1 };

/**
 * A kit: by slot, [template, variant, dye] (itemTemplates.json; forgeWardrobe.js GARMENTS_OF_TEMPLATE names each
 * template's garments by variant). A woman's kit is her own where the templates differ.
 * @typedef {Record<string, [number, number, number]>} Kit
 */

/** @type {Readonly<Record<number, { male: Kit, female: Kit }>>} */
export const CLASS_KITS = Object.freeze({
  [MOBILE_TYPES.Mage]: {
    male: { chest: [163, 0, Blue], feet: [147, 0, DarkBrown] },
    female: { chest: [200, 1, Blue], feet: [186, 0, DarkBrown] },
  },
  [MOBILE_TYPES.Spellsword]: {
    male: { chest: [161, 0, Red], legs: [152, 0, DarkBrown], feet: [148, 0, DarkBrown], cloak: [154, 4, Red] },
    female: { chest: [210, 0, Red], legs: [190, 0, DarkBrown], feet: [187, 0, DarkBrown], cloak: [191, 4, Red] },
  },
  [MOBILE_TYPES.Battlemage]: {
    male: { chest: [157, 0, Aquamarine], legs: [152, 0, Grey], feet: [149, 0, DarkBrown] },
    female: { chest: [157, 0, Aquamarine], legs: [190, 0, Grey], feet: [188, 0, DarkBrown] },
  },
  [MOBILE_TYPES.Sorcerer]: {
    male: { chest: [164, 0, Purple], feet: [147, 0, Grey] },
    female: { chest: [201, 0, Purple], feet: [186, 0, Grey] },
  },
  [MOBILE_TYPES.Healer]: {
    male: { chest: [164, 0, White], feet: [150, 0, LightBrown] },
    female: { chest: [201, 0, White], feet: [189, 0, LightBrown] },
  },
  [MOBILE_TYPES.Nightblade]: {
    male: { chest: [171, 0, Grey], legs: [151, 0, Grey], feet: [149, 1, Grey], cloak: [154, 2, Purple] },
    female: { chest: [208, 0, Grey], legs: [190, 0, Grey], feet: [188, 1, Grey], cloak: [191, 2, Purple] },
  },
  [MOBILE_TYPES.Bard]: {
    male: { chest: [159, 0, Yellow], legs: [151, 0, Red], feet: [147, 0, DarkBrown], cloak: [155, 0, Red] },
    female: { chest: [196, 0, Yellow], feet: [186, 0, DarkBrown], cloak: [192, 0, Red] },
  },
  [MOBILE_TYPES.Burglar]: {
    male: { chest: [165, 2, DarkBrown], legs: [152, 0, DarkBrown], feet: [149, 1, DarkBrown], cloak: [154, 4, Grey] },
    female: { chest: [202, 2, DarkBrown], legs: [190, 0, DarkBrown], feet: [188, 1, DarkBrown], cloak: [191, 4, Grey] },
  },
  [MOBILE_TYPES.Rogue]: {
    male: { chest: [158, 0, Green], legs: [151, 0, LightBrown], feet: [148, 0, DarkBrown], cloak: [154, 0, DarkBrown] },
    female: { chest: [210, 0, Green], legs: [190, 0, LightBrown], feet: [187, 0, DarkBrown], cloak: [191, 0, DarkBrown] },
  },
  [MOBILE_TYPES.Acrobat]: {
    male: { chest: [169, 0, Yellow], legs: [152, 0, Red], feet: [147, 0, Red] },
    female: { chest: [206, 0, Yellow], legs: [213, 0, Red], feet: [186, 0, Red] },
  },
  [MOBILE_TYPES.Thief]: {
    male: { chest: [172, 0, DarkBrown], legs: [151, 0, DarkBrown], feet: [149, 0, DarkBrown], cloak: [154, 2, DarkBrown] },
    female: { chest: [209, 0, DarkBrown], legs: [190, 0, DarkBrown], feet: [188, 0, DarkBrown], cloak: [191, 2, DarkBrown] },
  },
  [MOBILE_TYPES.Assassin]: {
    male: { chest: [171, 0, Grey], legs: [151, 0, Grey], feet: [148, 0, Grey], cloak: [155, 1, Red] },
    female: { chest: [208, 0, Grey], legs: [213, 0, Grey], feet: [187, 0, Grey], cloak: [192, 1, Red] },
  },
  [MOBILE_TYPES.Monk]: {
    male: { chest: [143, 0, LightBrown], feet: [150, 0, DarkBrown] },
    female: { chest: [143, 0, LightBrown], feet: [189, 0, DarkBrown] },
  },
  [MOBILE_TYPES.Archer]: {
    male: { chest: [158, 0, LightBrown], legs: [152, 0, DarkBrown], feet: [148, 0, DarkBrown], cloak: [154, 2, Green] },
    female: { chest: [210, 0, LightBrown], legs: [190, 0, DarkBrown], feet: [187, 0, DarkBrown], cloak: [191, 2, Green] },
  },
  [MOBILE_TYPES.Ranger]: {
    male: { chest: [167, 0, Green], legs: [151, 0, DarkBrown], feet: [148, 0, DarkBrown], cloak: [155, 1, DarkBrown] },
    female: { chest: [204, 0, Green], legs: [190, 0, DarkBrown], feet: [187, 0, DarkBrown], cloak: [192, 1, DarkBrown] },
  },
  [MOBILE_TYPES.Barbarian]: {
    male: { chest: [177, 0, DarkBrown], legs: [162, 0, DarkBrown], feet: [149, 0, DarkBrown] },
    female: { chest: [182, 0, DarkBrown], legs: [199, 0, DarkBrown], feet: [188, 0, DarkBrown] },
  },
  [MOBILE_TYPES.Warrior]: {
    male: { chest: [166, 0, Red], legs: [152, 0, DarkBrown], feet: [149, 0, DarkBrown] },
    female: { chest: [203, 0, Red], legs: [190, 0, DarkBrown], feet: [188, 0, DarkBrown] },
  },
  [MOBILE_TYPES.Knight]: {
    male: { chest: [176, 0, Blue], legs: [152, 0, Grey], feet: [149, 0, DarkBrown], cloak: [155, 0, Blue] },
    female: { chest: [176, 0, Blue], legs: [190, 0, Grey], feet: [188, 0, DarkBrown], cloak: [192, 0, Blue] },
  },
  [MOBILE_TYPES.Knight_CityWatch]: {
    male: { chest: [157, 0, Red], legs: [152, 0, DarkBrown], feet: [149, 0, DarkBrown] },
    female: { chest: [157, 0, Red], legs: [190, 0, DarkBrown], feet: [188, 0, DarkBrown] },
  },
});

/**
 * A class foe's own clothes as worn items (equip slot, template, variant, dye), or null for a foe with no kit.
 * @param {number} mobileType @param {string} gender 'male' or 'female' (the look's body)
 */
export function classKitItems(mobileType, gender) {
  const kit = CLASS_KITS[mobileType]?.[gender === 'female' ? 'female' : 'male'];
  if (!kit) return null;
  return Object.entries(kit).map(([slot, [templateIndex, variant, dye]]) => ({
    templateIndex, variant, dye, equipSlot: SLOT[slot],
    group: templateIndex >= 182 ? 'WomensClothing' : 'MensClothing',
  }));
}

/** `items` (what is worn) with a kit's clothes in each slot nothing fills. @param {any[]} items @param {any[]} kit */
export function kitUnder(items, kit) {
  const has = new Set(items.map((it) => it.equipSlot));
  return [...items, ...kit.filter((it) => !has.has(it.equipSlot))];
}

// Each of Daggerfall's class archives (enemyBasics.js `maleTexture`, `femaleTexture`) drawn as one class sharing it
// wears: its look when nothing is worn over it (a posted watchman, a foe whose dress is not drawn in every move), the
// class's kit over the armour named here, by [template, material]. A class look is never Daggerfall's own outfit.
const STEEL = 513, CHAIN = 256, LEATHER = 0;
const HELM = 107, CUIRASS = 102, GAUNTLETS = 103, GREAVES = 104, BOOTS = 108;
const TYPES = MOBILE_TYPES;
const ARMOUR_SLOT = { [HELM]: EQUIP_SLOTS.Head, [CUIRASS]: EQUIP_SLOTS.ChestArmor, [GAUNTLETS]: EQUIP_SLOTS.Gloves,
  [GREAVES]: EQUIP_SLOTS.LegsArmor, [BOOTS]: EQUIP_SLOTS.Feet };
/** @type {Readonly<Record<number, { type: number, body: 'male' | 'female', armour: [number, number][] }>>} */
export const CLASS_ARCHIVES = Object.freeze({
  399: { type: TYPES.Knight_CityWatch, body: 'male',
    armour: [[HELM, STEEL], [CUIRASS, STEEL], [GAUNTLETS, STEEL], [GREAVES, STEEL], [BOOTS, STEEL]] },
  488: { type: TYPES.Warrior, body: 'male', armour: [[HELM, CHAIN], [CUIRASS, CHAIN]] },
  487: { type: TYPES.Warrior, body: 'female', armour: [[HELM, CHAIN], [CUIRASS, CHAIN]] },
  482: { type: TYPES.Archer, body: 'male', armour: [[CUIRASS, LEATHER]] },
  481: { type: TYPES.Archer, body: 'female', armour: [[CUIRASS, LEATHER]] },
  486: { type: TYPES.Mage, body: 'male', armour: [] },
  485: { type: TYPES.Mage, body: 'female', armour: [] },
  476: { type: TYPES.Spellsword, body: 'male', armour: [[CUIRASS, CHAIN]] },
  475: { type: TYPES.Spellsword, body: 'female', armour: [[CUIRASS, CHAIN]] },
  478: { type: TYPES.Sorcerer, body: 'male', armour: [] },
  477: { type: TYPES.Sorcerer, body: 'female', armour: [] },
  480: { type: TYPES.Rogue, body: 'male', armour: [[CUIRASS, LEATHER]] },
  479: { type: TYPES.Rogue, body: 'female', armour: [[CUIRASS, LEATHER]] },
  484: { type: TYPES.Thief, body: 'male', armour: [] },
  483: { type: TYPES.Thief, body: 'female', armour: [] },
  490: { type: TYPES.Battlemage, body: 'male', armour: [[CUIRASS, STEEL]] },
  489: { type: TYPES.Battlemage, body: 'female', armour: [[CUIRASS, STEEL]] },
});

/** What class archive `archive`'s look wears, as equip-table slots (its armour, then its kit where that leaves room),
 *  or null for an archive with none. @param {number} archive */
export function classArchiveSlots(archive) {
  const own = CLASS_ARCHIVES[archive];
  if (!own) return null;
  const armour = own.armour.map(([templateIndex, material]) => ({ templateIndex, material,
    equipSlot: ARMOUR_SLOT[templateIndex] }));
  /** @type {any[]} */
  const slots = [];
  for (const item of kitUnder(armour, classKitItems(own.type, own.body) ?? [])) slots[item.equipSlot] = item;
  return slots;
}
