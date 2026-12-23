// @ts-check
// A seat's life steal as the server counts it, held to the page's own limit (src/systems/lifeSteal.js). The page heals
// its blows' leech itself, which the server credits. A Vampiric Effect's heal is the server's to send, so it takes only
// what the same blows' leech left of the limit.
import { createHealthRate } from '../../src/systems/healthRate.js';
import { LIFE_STEAL_SHARE_A_SECOND } from '../../src/systems/lifeSteal.js';

/** How long a leech's credit counts (milliseconds): less than the page's second, since the line brings blows the page
 *  struck a second apart closer together, and an honest page's heal is never cut. */
const CREDIT_WINDOW_MS = 750;

/** What the page's leech was credited lately, by the seat's count. */
const credited = createHealthRate({ share: LIFE_STEAL_SHARE_A_SECOND, windowMs: CREDIT_WINDOW_MS });
/** What life steal gave lately, the page's leech and the server's Vampiric Effect together, by the seat's count. */
const given = createHealthRate({ share: LIFE_STEAL_SHARE_A_SECOND });

/**
 * The credit for a leech of `amount` on the seat's count `ledger`.
 * @param {{ max: number }} ledger @param {number} amount @param {number} nowMs
 * @returns {number}
 */
export const leechCredit = (ledger, amount, nowMs) => credited.take(ledger, amount, nowMs, ledger.max);

/**
 * What a blow's Vampiric Effect heals now, past the blow's own leech, which its page heals. Only health the count
 * lacks spends the limit, as on the page; a count that has heard no report may lack all of it.
 * @param {{ max: number, hp: number, heard: boolean }} ledger the seat's count
 * @param {{ leeched: number, drained: number }} blow what the blow's leech and its Vampiric Effect come to
 * @param {number} nowMs
 * @returns {number}
 */
export function vampiricGift(ledger, { leeched, drained }, nowMs) {
  const lacking = ledger.heard ? Math.max(0, ledger.max - ledger.hp) : ledger.max;
  const byLeech = given.take(ledger, Math.min(leeched, lacking), nowMs, ledger.max);
  return given.take(ledger, Math.min(drained, lacking - byLeech), nowMs, ledger.max);
}
