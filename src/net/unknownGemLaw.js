// @ts-check
// The four Unknown Gems as items: what a gem vein or an Amber Tree sometimes hides. Each is one of a kind. The account
// service keeps a record of it (gem_records) and the item carries that record's id as its `provenance`, so the ledger
// follows it as it follows a crafted piece, and a copy names a record that can be spent once. The game server's mint
// and the item law read this as well as the page.
import { UNKNOWN_GEM_TYPES } from './gemVeins.js';
import { GEM_PICTURE_ARCHIVE, unknownGemPictureRecord } from '../systems/loot/gemPicture.js';

/** The first of the four templates, after the graded gems' (loot/gemGrades.js): a type each, in UNKNOWN_GEM_TYPES' order. */
export const UNKNOWN_GEM_TEMPLATE_BASE = 1932;
/** Each type's name, as the item's. @type {Readonly<Record<string, string>>} */
const NAMES = Object.freeze({
  weapon: 'Unknown Weapon Gem',
  technique: 'Unknown Technique Gem',
  armour: 'Unknown Armour Gem',
  accessory: 'Unknown Accessory Gem',
});

/** A type's name, or undefined for no type of ours. @param {string} type */
export const unknownGemName = (type) => NAMES[type];

/** The four rows: no weight, no price, no stack, and too rare for a shelf or a chest to roll. */
export const UNKNOWN_GEM_ROWS = Object.freeze(
  UNKNOWN_GEM_TYPES.map((type, index) =>
    Object.freeze({
      index: UNKNOWN_GEM_TEMPLATE_BASE + index,
      name: NAMES[type],
      baseWeight: 0,
      hitPoints: 1,
      basePrice: 0,
      enchantmentPoints: 0,
      rarity: 20,
      isIngredient: false,
      stackable: false,
      worldTextureArchive: GEM_PICTURE_ARCHIVE,
      worldTextureRecord: unknownGemPictureRecord(type),
    }),
  ),
);

/** An Unknown Gem's type by its item, or null for any other item. @param {any} item @returns {string | null} */
export const unknownGemTypeOf = (item) => UNKNOWN_GEM_TYPES[item?.templateIndex - UNKNOWN_GEM_TEMPLATE_BASE] ?? null;

/** Whether an item is an Unknown Gem. @param {any} item */
export const isUnknownGem = (item) => unknownGemTypeOf(item) !== null;
