// @ts-check
// A counter's price for one lot, as the trade window walks and haggles it (tradeModes.js tradeCost, getTradePrice),
// online, at terms the stock names: the shop's quality on its day and the region's price index that day. The stock
// prices a shelf's piece by it and the character's home a sold one, with the character's Mercantile and Personality
// as the home holds them, so the price a page is charged or paid is the server's.
import { tradeCost, getTradePrice } from './tradeModes.js';
import { isOnlinePage } from './online/onlineLane.js';
import { HOLIDAYS } from './holidayTables.js';

/** The terms a counter trades at where the stock names none: a shop's middle quality, and Daggerfall's middle index. */
export const COUNTER_QUALITY_MID = 10;
export const COUNTER_INDEX_MID = 1000;

/**
 * What a counter asks for `it` (`Buy`) or pays for it (`Sell`), its whole stack, at `terms`: the holiday the region
 * keeps that day and the guild whose hall the counter stands in are read as the window reads them.
 * @param {'Buy' | 'Sell'} mode @param {any} it
 * @param {{ quality: number, priceAdjustment?: number, mercantile: number, personality: number, holidayId?: number, guildFactionId?: number | null }} terms
 */
export function counterPriceOf(mode, it, { quality, priceAdjustment = COUNTER_INDEX_MID, mercantile, personality, holidayId = HOLIDAYS.None, guildFactionId = null }) {
  return asOnline(() => {
    // tradeCost's holiday is typed off its default (None); any of the calendar's ids is lawful there
    const lot = tradeCost(mode, [it], { quality, priceAdjustment, holidayId: /** @type {any} */ (holidayId), guildFactionId, online: true });
    return getTradePrice(mode, lot.cost, quality, { mercantile, personality }, lot.pieces, lot.resale);
  });
}

/** `fn` run under an online page's rules wherever it runs: the haggle reads them off the page's address. @template T @param {() => T} fn @returns {T} */
function asOnline(fn) {
  if (isOnlinePage()) return fn();
  const had = Object.getOwnPropertyDescriptor(globalThis, 'location');
  Object.defineProperty(globalThis, 'location', { value: { search: '?online' }, configurable: true, writable: true });
  try {
    return fn();
  } finally {
    if (had) Object.defineProperty(globalThis, 'location', had);
    else delete (/** @type {any} */ (globalThis).location);
  }
}
