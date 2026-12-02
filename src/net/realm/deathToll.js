// @ts-check
// What a death costs a realm character, one rule for the page and the home. Offline the page takes it at the respawn
// (systems/deathPenalty.js). Online the game server calls the death and tells the character's home (`death`), and
// the home takes the toll off the purse it holds at once, as a numbered change the page places (homeChange.js): a
// page that skips it keeps nothing, since the home's count is the purse. A Resurrect the server heard (`raised`)
// gives the last death's toll back, once. A leaf: the relay's home and the page both import it.
import { isCasual } from '../../systems/legacy/casual.js';
import { GOLD_CHANGE_MOST } from './homeChange.js';

/** The share as a divisor: `g / 10` is exact for every whole purse, where `g * 0.1` rounds a coin up past 3 x 2^51. */
export const DEATH_GOLD_DIVISOR = 10;

/** What a purse of `gold` loses to a death, rounded down. Any input that is not a usable count loses nothing. */
export function deathGoldLoss(/** @type {unknown} */ gold) {
  const g = typeof gold === 'number' && Number.isFinite(gold) ? Math.max(0, Math.floor(gold)) : 0;
  return Math.floor(g / DEATH_GOLD_DIVISOR);
}

const count = (/** @type {unknown} */ v) =>
  Number.isSafeInteger(v) && /** @type {number} */ (v) > 0 ? /** @type {number} */ (v) : 0;

/**
 * The purse a home holds: the save's, with the coin that waits to be folded in (`waiting`) and less the gold paid
 * out that the save does not show yet (`paid`). Coin piles and letters are no purse, as on the page.
 * @param {any} save @param {unknown} waiting @param {unknown} paid
 */
export const heldPurse = (save, waiting, paid) => Math.max(0, count(save?.goldPieces) + count(waiting) - count(paid));

/** The toll a death the server called takes of a purse of `purse` gold: none for a Casual character, and never more
 *  than one change carries. @param {any} save @param {number} purse */
export const deathTollOf = (save, purse) => (isCasual(save) ? 0 : Math.min(GOLD_CHANGE_MOST, deathGoldLoss(purse)));

/** The gold a told change says a death took (`dl`), or 0. @param {any} ch */
export const tollTold = (ch) => (count(ch?.dl) && ch.c === -ch.dl ? ch.dl : 0);
/** The gold a told change says a Resurrect gave back (`dr`), or 0. @param {any} ch */
export const refundTold = (ch) => (count(ch?.dr) && ch.c === ch.dr ? ch.dr : 0);
