// @ts-check
// The page's side of a theft the server judges (net/realm/theftLaw.js). Where the server counts Pickpocket
// (practiceDoor.js serverCounts) and stocks the building (stockLists.js), a counter's basket and a stranger's cupboard
// are rolled on the server, and the window acts its answer out: the page rolls none of it, and with no answer nothing
// happens. Elsewhere the page rolls as it always did.
import { stockAskOf } from '../net/realm/stockBook.js';
import { stockOriginOf, stockSession } from './stockLists.js';
import { serverCounts } from './practiceDoor.js';
import { packRead, PACK_WATCH_MS } from './packWatch.js';
import { t } from './textManager.js';
import { SKILLS } from './skills.js';

/** How many times a cupboard's theft is asked while its pieces have not reached the home yet. */
export const THEFT_TRIES = 3;

/** What a thief who got no answer from the server is told: nothing moved. */
export const theftUnheardText = () => t('shop.theft.unheard', 'You hesitate, and take nothing.');

/** Whether the server judges a theft of `basket`. @param {any[]} basket */
export function theftServed(basket) {
  return serverCounts(SKILLS.Pickpocket) && !!stockSession() && Array.isArray(basket) && basket.length > 0;
}

const later = (/** @type {number} */ ms) => new Promise((resolve) => setTimeout(resolve, ms));

/**
 * The server's word on a theft of `basket`: `{ caught }`, or null when it gave none. A counter's basket is asked as it
 * stands; a cupboard's pieces are asked once the pack's read carried them to the home.
 * @param {any[]} basket @param {'shop' | 'house'} k @returns {Promise<{ caught: boolean } | null>}
 */
export async function askTheft(basket, k) {
  const session = stockSession();
  if (!session) return null;
  const ps = basket.map((it) => {
    const at = stockOriginOf(it);
    return { ...stockAskOf(it), ...(at ? { at } : {}) };
  });
  for (let n = 0; n < (k === 'house' ? THEFT_TRIES : 1); n++) {
    if (k === 'house') await packRead();
    const a = await session.steal(k, ps);
    if (a?.ok) return { caught: a.caught === true };
    if (a?.why !== 'untaken') return null;
    await later(PACK_WATCH_MS);
  }
  return null;
}
