// @ts-check
// THE TEST GROUND'S WARDROBE: every weapon in every metal it is made in, the shields, the left hand's other choices,
// the armour sets, the forge's garments with their cuts and dyes, the races and the faces. Each choice is minted by the
// game's own constructors and worn through the game's own equip door, so what the test ground shows is what a found
// piece would show; what it gives it takes back (createGifts). Pure lists and mints, so node can check them against the
// game's tables.
import { WEAPONS_ENUM, ARROW_TEMPLATE, createWeapon } from '../../combat/enemyEquipment.js';
import { MATERIAL_NAMES } from '../../systems/item/itemInfo.js';
import { ARMOR_MATERIAL } from '../../systems/armorMaterials.js';
import { DYE_COLORS } from '../../characters/dyes.js';
import { SLOT_RULES } from '../../characters/equipRules.js';
import { GARMENTS_OF_TEMPLATE } from '../../systems/studioArt/forgeWardrobe.js';
import { FORGE_RACES } from '../../systems/studioArt/forgeRaces.js';
import { FACES, FACE_HAIR } from '../../systems/studioArt/forgeHair.js';
import { RACES } from '../../systems/races.js';
import { CROSSBOW_TEMPLATE, CROSSBOW_METALS } from '../../characters/crossbowIds.js';
import { THUNDERLOCK_TEMPLATE, PISTOLET_TEMPLATE } from '../../characters/thunderlockIds.js';
import { templateByIndex, mintCondition, setItemFields } from '../../systems/item/itemTemplates.js';
import { createCrossbow, createBolts } from '../../systems/crossbow.js';
import { createThunderlock, createPellets } from '../../systems/thunderlock.js';
import { createPistolet } from '../../systems/pistolet.js';
import { EQUIP_SLOTS, equipItem, unequipItem, unequipSlot, equipTableOf } from '../../systems/equip.js';
import { addItem } from '../../systems/inventory.js';

/** The torch a left hand carries lit (itemKinds.js Torch). */
export const TORCH_TEMPLATE = 247;
const nameOf = (/** @type {number} */ template) =>
  templateByIndex(template)?.name ?? { [CROSSBOW_TEMPLATE]: 'Crossbow', [THUNDERLOCK_TEMPLATE]: 'Thunderlock', [PISTOLET_TEMPLATE]: 'Pistolet' }[template] ?? `#${template}`;
const allMetals = () => MATERIAL_NAMES.map((name, material) => ({ name, material }));

/** Every weapon the right hand can hold, each in each metal it is made in. Guns come in one make. */
export const TG_WEAPONS = Object.freeze([
  ...Object.values(/** @type {Record<string, number>} */ (WEAPONS_ENUM))
    .filter((template) => template !== ARROW_TEMPLATE)
    .map((template) => ({ templateIndex: template, name: nameOf(template), materials: allMetals() })),
  { templateIndex: CROSSBOW_TEMPLATE, name: nameOf(CROSSBOW_TEMPLATE),
    materials: Object.entries(CROSSBOW_METALS).map(([name, material]) => ({ name, material })) },
  { templateIndex: THUNDERLOCK_TEMPLATE, name: nameOf(THUNDERLOCK_TEMPLATE), materials: [{ name: 'Dwarven', material: 0 }] },
  { templateIndex: PISTOLET_TEMPLATE, name: nameOf(PISTOLET_TEMPLATE), materials: [{ name: 'Dwarven', material: 0 }] },
]);

/** An armour piece's or a shield's sets: leather, chain, then each plate metal. */
export const TG_ARMOUR_SETS = Object.freeze([
  { name: 'Leather', material: ARMOR_MATERIAL.Leather },
  { name: 'Chain', material: ARMOR_MATERIAL.Chain },
  ...MATERIAL_NAMES.map((name, i) => ({ name, material: ARMOR_MATERIAL.Iron | i })),
]);
/** The four shields, each in every set. */
export const TG_SHIELDS = Object.freeze([109, 110, 111, 112].map((template) => ({ templateIndex: template, name: nameOf(template) })));
/** The armour's pieces: each template and the slot it is worn in. */
export const TG_ARMOUR = Object.freeze([['Helm', 107], ['Cuirass', 102], ['Right pauldron', 106], ['Left pauldron', 105],
  ['Gauntlets', 103], ['Greaves', 104], ['Boots', 108]].map(([name, template]) => ({ name: String(name), templateIndex: Number(template) })));

/** What the left hand can hold besides nothing: a shield, a torch, or a one-handed weapon for a pair or a brace. */
export const TG_OFF_HANDS = Object.freeze([
  ...TG_SHIELDS.map((shield) => ({ kind: 'shield', templateIndex: shield.templateIndex, name: shield.name })),
  { kind: 'torch', templateIndex: TORCH_TEMPLATE, name: 'Torch, lit' },
  ...TG_WEAPONS.filter((w) => [113, 114, 116, 117, 118, 119, 120, 121, 124, PISTOLET_TEMPLATE].includes(w.templateIndex))
    .map((w) => ({ kind: 'weapon', templateIndex: w.templateIndex, name: w.name })),
]);

/** The clothing slots a person dresses, in the panel's order. */
export const TG_CLOTHING_SLOTS = Object.freeze(['ChestClothes', 'LegsClothes', 'Feet', 'Cloak1']);
/** Each sex's garments by slot: the forge's garments, each with its cuts. A cloak has no slot rule: it is worn as a cloak. */
export const TG_CLOTHING = Object.freeze((() => {
  /** @type {Record<string, Record<string, Array<{ templateIndex: number, name: string, variants: number }>>>} */
  const out = { male: {}, female: {} };
  for (const [template, cuts] of Object.entries(GARMENTS_OF_TEMPLATE)) {
    const female = Number(template) >= 182;
    const rules = /** @type {any} */ (SLOT_RULES)[female ? 'WomensClothing' : 'MensClothing'];
    const slot = rules?.[template]?.slot ?? 'Cloak1';
    (out[female ? 'female' : 'male'][slot] ??= []).push({ templateIndex: Number(template), name: nameOf(Number(template)), variants: cuts.length });
  }
  return out;
})());
/** The clothing dyes, each once. */
export const TG_DYES = Object.freeze(Object.entries(DYE_COLORS).filter(([, value]) => value < 15).map(([name, value]) => ({ name, value })));
/** The races the forge draws, by the game's race name. */
export const TG_RACES = Object.freeze(Object.entries(RACES).filter(([, id]) => FORGE_RACES[id]).map(([name, id]) => ({ name, id, forge: FORGE_RACES[id] })));
/** A face's hair as the forge draws it, for the panel's list. @param {string} gender @param {string} race the forge's name */
export const faceHair = (gender, race, face) => /** @type {any} */ (FACE_HAIR)[gender === 'female' ? 'female' : 'male']?.[race]?.[face] || 'bald';
export const TG_FACES = FACES;

/**
 * A weapon minted as a find is: the template's own constructor, in `material`. Null for a template it does not know.
 * @param {number} template @param {number} material
 */
export function mintWeapon(template, material) {
  if (template === CROSSBOW_TEMPLATE) return createCrossbow({ material: /** @type {any} */ (material) });
  if (template === THUNDERLOCK_TEMPLATE) return createThunderlock();
  if (template === PISTOLET_TEMPLATE) return createPistolet();
  return TG_WEAPONS.some((w) => w.templateIndex === template) ? createWeapon(template, material) : null;
}
/** The ammunition a weapon shoots, minted as a stack, or null for one that shoots none. @param {number} template */
export function mintAmmo(template) {
  if (template === CROSSBOW_TEMPLATE) return createBolts(60);
  if (template === THUNDERLOCK_TEMPLATE || template === PISTOLET_TEMPLATE) return createPellets(60);
  if (template === WEAPONS_ENUM['Short Bow'] || template === WEAPONS_ENUM['Long Bow']) return { ...createWeapon(ARROW_TEMPLATE, 0), stackCount: 60 };
  return null;
}
/** An armour piece or a shield, minted as a corpse's is. @param {number} template @param {number} material */
export const mintArmour = (template, material) =>
  mintCondition(setItemFields({ group: 'Armor', templateIndex: template, material, name: nameOf(template), flags: 0 }));
/** A garment in a cut and a dye. @param {number} template @param {number} variant @param {number} dye */
export const mintGarment = (template, variant, dye) =>
  mintCondition({ group: template >= 182 ? 'WomensClothing' : 'MensClothing', templateIndex: template, dye, variant, name: nameOf(template), flags: 0 });
/** A torch, as a shop's shelf mints one. */
export const mintTorch = () => mintCondition({ group: 'UselessItems2', templateIndex: TORCH_TEMPLATE, name: nameOf(TORCH_TEMPLATE), flags: 0 });

/**
 * Put `item` in the pack and wear it through the game's equip door, in `hand` when given. Answers whether it is worn.
 * @param {any} entity @param {any} item @param {number | null} [hand]
 */
export function wearItem(entity, item, hand = null) {
  if (!entity || !item) return false;
  addItem(entity.items, item);
  equipItem(entity, item, hand);
  return item.equipSlot != null;
}
/** Take off what a slot holds, through the game's door. @param {any} entity @param {keyof typeof EQUIP_SLOTS} slot */
export const bareSlot = (entity, slot) => unequipSlot(entity, EQUIP_SLOTS[slot]);
/** What a slot holds now, or null. @param {any} entity @param {keyof typeof EQUIP_SLOTS} slot */
export const wornIn = (entity, slot) => equipTableOf(entity)?.[EQUIP_SLOTS[slot]] ?? null;

/**
 * What the panel puts in the pack, by kind (a weapon and its ammunition, the left hand, the armour, a garment's slot):
 * `give` puts an item in and wears it as `wearItem` does, `hold` puts one in unworn, and `takeBack` takes a kind's out
 * again, off the body first - before the next of that kind is given, and every kind as the page goes. A stack merged
 * into one the pack held gives back its count. So the pack and its weight stay the player's own, however much is
 * tried on. @param {any} entity
 */
export function createGifts(entity) {
  /** @type {Map<string, Array<{ item: any, held: any, count: number }>>} */
  const given = new Map();
  const record = (/** @type {string} */ kind, /** @type {any} */ item, /** @type {any} */ held) => {
    let list = given.get(kind);
    if (!list) given.set(kind, (list = []));
    list.push({ item, held, count: item.stackCount ?? 1 });
  };
  /** @param {string} kind */
  function takeBack(kind) {
    for (const { item, held, count } of given.get(kind) ?? []) {
      unequipItem(entity, item);
      const at = entity.items.indexOf(held);
      if (at < 0) continue;
      if (held !== item) held.stackCount = (held.stackCount ?? 1) - count;
      if (held === item || held.stackCount <= 0) entity.items.splice(at, 1);
    }
    given.delete(kind);
  }
  return {
    /** @param {string} kind @param {any} item @param {number | null} [hand] */
    give(kind, item, hand = null) {
      if (!entity || !item) return false;
      record(kind, item, addItem(entity.items, item));
      equipItem(entity, item, hand);
      return item.equipSlot != null;
    },
    /** In the pack as it is, never stacked and never worn (a lit torch is the light in hand). @param {string} kind @param {any} item */
    hold(kind, item) {
      if (!entity || !item) return false;
      entity.items.push(item);
      record(kind, item, item);
      return true;
    },
    /** One the game put in the pack for the panel (the Test Room's horse). @param {string} kind @param {any} item */
    note(kind, item) {
      if (item) record(kind, item, item);
    },
    takeBack,
    takeBackAll() {
      for (const kind of [...given.keys()]) takeBack(kind);
    },
    /** Whether `item` is one the panel gave. @param {any} item */
    gave: (item) => [...given.values()].some((list) => list.some((gift) => gift.item === item)),
  };
}
