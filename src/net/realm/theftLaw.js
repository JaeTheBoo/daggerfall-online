// @ts-check
// A theft the server judges where it counts every skill (saveOwners.js holdAllSkills): the page names the pieces of
// a counter's basket (`shop`) or of a stranger's cupboard it took (`house`), the home asks the stock that holds the
// character's own copy of each list (game-server/src/stockTheft.js), and the stock rolls the theft by the game's own
// law (systems/theft.js) on its own dice. The page then acts out what the server answered, and earns its Pickpocket.
import { stockAskOk, STOCK_ASKS_MAX } from './stockBook.js';

/** The lists each kind of theft takes from, by the page's name of the list a piece came off. */
const THEFT_AT = Object.freeze({ shop: /^(?:shelf|guild):/, house: /^house:/ });

/** The kinds of theft the server judges. @param {unknown} k @returns {k is 'shop' | 'house'} */
export const theftKindOk = (k) => typeof k === 'string' && Object.hasOwn(THEFT_AT, k);

/**
 * Whether `m` is a theft the home can ask judged: its kind, and the pieces of it as a list's asks, each off a list of
 * that kind where the page names one. A theft pays nothing, so no piece names a price.
 * @param {any} m
 */
export function theftFrameOk(m) {
  if (!m || typeof m !== 'object' || !theftKindOk(m.k) || !Array.isArray(m.ps)) return false;
  const at = THEFT_AT[m.k];
  return (
    m.ps.length > 0 &&
    m.ps.length <= STOCK_ASKS_MAX &&
    m.ps.every((/** @type {any} */ a) => stockAskOk(a) && a.pay === undefined && (a.at === undefined || at.test(a.at)))
  );
}

/** Whether `name` is a list a theft of kind `k` takes from, as the stock keys its lists (`shelf|seat|...`). @param {'shop' | 'house'} k @param {string} name */
export const theftListOk = (k, name) => THEFT_AT[k].test(name.replace('|', ':'));

/** The home's answer to a theft: whether the stock saw the character caught. Null when it is none. @param {any} f */
export function readTheftAnswer(f) {
  if (!f || typeof f !== 'object' || f.t !== 'stole' || !Number.isSafeInteger(f.q)) return null;
  if (f.ok === true && typeof f.caught === 'boolean') return { q: f.q, ok: true, caught: f.caught };
  return { q: f.q, ok: false, why: typeof f.why === 'string' ? f.why : 'refused' };
}
