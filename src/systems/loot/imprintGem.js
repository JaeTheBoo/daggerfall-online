// @ts-check
// The imprint gem as an item: a Legendary's power in a stone, for a socket of a Rare or a Master's work
// (lootImprint.js makes and sets it). Its `imprint` field names the Legendary's record, as an imprinted piece's does. A
// leaf: the ladder, the item law and the ledger's ids read it.
import { GEM_PICTURE_ARCHIVE, imprintGemPictureRecord } from './gemPicture.js';

/** Its template, after the made leathers' (net/professionLaw.js): the numbers below it are taken. */
export const IMPRINT_GEM_TEMPLATE = 1946;

/** Its row: no weight, no price, no stack, and too rare for a shelf or a chest to roll. */
export const IMPRINT_GEM_ROW = Object.freeze({
  index: IMPRINT_GEM_TEMPLATE,
  name: 'Imprint Gem',
  baseWeight: 0,
  hitPoints: 1,
  basePrice: 0,
  enchantmentPoints: 0,
  rarity: 20,
  isIngredient: false,
  stackable: false,
  worldTextureArchive: GEM_PICTURE_ARCHIVE,
  worldTextureRecord: imprintGemPictureRecord(null),
});

/** Whether an item is an imprint gem. @param {any} item */
export const isImprintGem = (item) => item?.templateIndex === IMPRINT_GEM_TEMPLATE;
