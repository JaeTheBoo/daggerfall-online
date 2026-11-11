// @ts-check
// Paints a new item's own picture from its row in the table (itemArtTable.js): the painter by name, its words, and the
// template index as its seed unless the words name one.
import * as materials from './itemArtMaterials.js';
import * as gems from './itemArtGems.js';
import * as goods from './itemArtGoods.js';
import { ITEM_ART } from './itemArtTable.js';

/** Every painter by its name in the table. */
export const PAINTERS = Object.freeze({ ...materials, ...gems, ...goods });

/**
 * Template `index`'s picture, `{ width, height, colors }` (RGBA rows, its ground clear), or null for a template with
 * no row.
 * @param {number} index
 */
export function paintItemArt(index) {
  const row = ITEM_ART[index];
  if (!row) return null;
  const [name, words] = row;
  const painter = PAINTERS[name];
  if (typeof painter !== 'function') throw new Error(`item art: ${index} names no painter "${name}"`);
  return painter({ seed: index, ...words });
}
