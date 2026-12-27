// @ts-check
// What a seat's record casts on its own character: the spells of its book, each spell a piece of its pack casts when
// used, and each effect its worn pieces cast while held. A saved effect is the page's word, so the server holds one
// to these (seatMagic.js, seatBuffs.js, spells.js).
import { itemEnchantments, ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { equipTableOf } from '../../src/systems/equip.js';

/** SPELLS.STD by index, or nothing where the server has no magic files. @typedef {Map<number, any> | null | undefined} StockSpells */

/** Every roll at its top: an effect at its most, so the count never holds less than an honest page's own roll. */
export const MOST = () => 1 - 1e-9;

/** The stock spells the pieces of the record's pack cast when used. @param {any} sheet @param {StockSpells} std */
function usedSpells(sheet, std) {
  const out = [];
  for (const item of Array.isArray(sheet?.items) ? sheet.items : []) {
    for (const e of (item && itemEnchantments(item)) ?? []) {
      const spell = e?.type === ENCHANTMENT_TYPES.CastWhenUsed ? std?.get(e.param) : null;
      if (spell) out.push(spell);
    }
  }
  return out;
}

/**
 * Every spell the record casts on itself: its book's, and each its pieces cast when used, which land on the user as
 * its own cast (hostMagic.js castByItemSelf).
 * @param {any} sheet @param {StockSpells} std @returns {any[]}
 */
export function ownCasts(sheet, std) {
  return [...(Array.isArray(sheet?.spells) ? sheet.spells : []), ...usedSpells(sheet, std)];
}

/**
 * Every effect the record's worn pieces cast while held. A broken piece casts none, as on the page (effects.js
 * tickActiveEffects).
 * @param {any} sheet @param {StockSpells} std @returns {any[]}
 */
export function heldEffects(sheet, std) {
  const out = [];
  for (const item of sheet?.equip ? equipTableOf(sheet) : []) {
    if (!item || (item.currentCondition ?? 1) <= 0) continue;
    for (const e of itemEnchantments(item) ?? []) {
      if (e?.type !== ENCHANTMENT_TYPES.CastWhenHeld) continue;
      for (const effect of std?.get(e.param)?.effects ?? []) if (effect) out.push(effect);
    }
  }
  return out;
}
