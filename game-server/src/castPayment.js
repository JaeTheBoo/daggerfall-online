// @ts-check
// How a seat pays for a spell on the server's count of it: its magicka, and under Blood Casting its health for what the
// magicka does not cover, by the page's own law on the seat's record (src/systems/spell/bloodCasting.js). The page has
// taken the health off its player already, so the count owes it as a debt the page's report pays (seatDues.js).
import { bloodPriceOf } from '../../src/systems/spell/bloodCasting.js';

/**
 * How long a fall of the magicka a page reports stands as the payment of the cast that follows it, in milliseconds.
 * A page spends a cast's magicka as the cast begins and tells the server of the release some frames later, so the
 * report in between already shows the cost paid. Without this the server took the cost a second time, and judged
 * the cast against what was left after the first.
 */
export const CAST_PREPAID_MS = 2_000;

/** What a cast takes: its magicka, and the health that pays the rest. @typedef {{ magicka: number, health: number }} CastPayment */

/**
 * What `spell` takes from the seat at a cost of `cost`, or null when the seat cannot pay it.
 * @param {any} vitals the room's counts (seatVitals.js) @param {any} seat @param {any} spell @param {number} cost
 * @param {number} nowMs @returns {CastPayment | null}
 */
export function castPayment(vitals, seat, spell, cost, nowMs) {
  if (vitals.affords(seat, 'm', cost, nowMs)) return { magicka: cost, health: 0 };
  const magicka = vitals.magickaHeld(seat, nowMs);
  const health = bloodPriceOf(seat.sheet, spell, cost - magicka);
  return health != null && health < vitals.healthHeld(seat, nowMs) ? { magicka, health } : null;
}

/**
 * Takes a cast's payment off the seat's count. The whole cost stands as the last cast's, as on the page.
 * @param {any} vitals @param {any} seat @param {number} cost @param {CastPayment} payment @param {number} nowMs
 */
export function payCast(vitals, seat, cost, payment, nowMs) {
  vitals.spent(seat, 'm', payment.magicka, nowMs);
  const ledger = vitals.ledger(seat, nowMs);
  ledger.m.lastCost = cost;
  if (payment.health > 0) vitals.dues.spell(ledger, payment.health, nowMs);
}
