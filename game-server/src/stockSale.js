// @ts-check
// What a building's counter pays a character for the pieces it sold, priced by the stock: at the terms of the newest
// shelf it rolled there (the shop's quality that day and the region's price index), or the middle ones where it
// rolled none, with the haggle the character's home names. The home pays a sale out of these alone
// (server/src/homeCounter.js), and the page's trade window shows the same price at the terms the roll handed it.
import { counterPriceOf, COUNTER_QUALITY_MID, COUNTER_INDEX_MID } from '../../src/systems/counterPrice.js';
import { HAGGLE_MOST, STOCK_ASKS_MAX } from '../../src/net/realm/stockBook.js';

/** Whether `hg` is a haggle a home names: `[mercantile, personality]`, each within the bounds a sheet holds. @param {unknown} hg */
export const haggleOk = (hg) =>
  Array.isArray(hg) && hg.length === 2 && hg.every((v) => Number.isSafeInteger(v) && v >= 0 && v <= HAGGLE_MOST);

/** The terms `[quality, priceIndex]` of the newest of a building's `lists` that carries them, or the middle ones. @param {Map<string, any>} lists */
export function termsAt(lists) {
  let best = null;
  for (const l of lists.values()) if (Array.isArray(l?.entry?.terms) && (!best || l.day > best.day)) best = l;
  return best ? best.entry.terms : [COUNTER_QUALITY_MID, COUNTER_INDEX_MID];
}

/**
 * The prices of a home's sale ask `{ sell, hg }` at a building whose lists are `lists`: what the counter pays for
 * each piece, its whole stack. Null for a shape no home sends.
 * @param {any} m @param {Map<string, any>} lists @returns {number[] | null}
 */
export function salePrices(m, lists) {
  const pieces = Array.isArray(m?.sell) ? m.sell : [];
  if (!pieces.length || pieces.length > STOCK_ASKS_MAX || !haggleOk(m.hg)) return null;
  if (!pieces.every((/** @type {unknown} */ it) => !!it && typeof it === 'object' && !Array.isArray(it))) return null;
  const [quality, priceAdjustment] = termsAt(lists);
  return pieces.map((/** @type {any} */ it) => {
    let p = 0;
    try {
      p = counterPriceOf('Sell', it, { quality, priceAdjustment, mercantile: m.hg[0], personality: m.hg[1] });
    } catch {
      p = 0;
    }
    return Number.isSafeInteger(p) && p > 0 ? p : 0;
  });
}
