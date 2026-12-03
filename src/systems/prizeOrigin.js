// @ts-check
// Coin a sea fight's prize gave: a taken ship's hold, a sunk ship's cask, a cache's lots. No server sees the sea fight
// (the page that stands a sea sails its ships, net/naval/navalWire.js), so this coin is the page's word, claimed as the
// kind `prize` (net/realm/claimBook.js) and held by the stock's law word `prizes`, apart from coin off a container
// (`take`). Its own module, with no imports, so the purse's door can read it.

/** The coin a prize handed. @type {WeakSet<object>} */
const prizes = new WeakSet();
/** The claim kind of a prize's coin. */
export const PRIZE_COIN_KIND = 'prize';

/** `items` with each gold stack among them marked as a prize's. Answers `items`. @param {any[]} items */
export function prizeMarked(items) {
  for (const it of items ?? []) if (it && typeof it === 'object' && it.group === 'Currency') prizes.add(it);
  return items;
}
/** The claim kind of coin taken off `it`: a prize's, or null. @param {unknown} it */
export const prizeCoinOf = (it) => (it && typeof it === 'object' && prizes.has(it) ? PRIZE_COIN_KIND : null);
