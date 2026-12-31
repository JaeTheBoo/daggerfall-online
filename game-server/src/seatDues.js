// @ts-check
// The health a seat owes by its own trade-offs (src/systems/loot/tradeoffs.js): the part of a blow Long Fuse holds
// back, due a second at a time, and what Blood Casting pays for a spell. The page takes each off its player, and the
// fall its report shows pays the oldest debt. A heal in the same report may hide the fall, so a debt that has come due
// is paid out of the count's credit too, and a fall that comes later gives that credit back. What nothing paid in
// TRADEOFF_DUE_S comes off the count and is cut from the page (seatVitals.js), so no page may skip a debt.
import { TRADEOFF_DUE_S, fuseParts } from '../../src/systems/loot/tradeoffs.js';

/** How long after its moment a debt waits for the page to pay it, in milliseconds. */
export const HEALTH_DUE_MS = TRADEOFF_DUE_S * 1000;
/** How long a fall that no debt explains may pay for a spell told after it: a page pays as the cast begins. */
export const HEALTH_PREPAID_MS = 2000;

/** Points of health and the moment they belong to, on the room's clock. @typedef {{ at: number, points: number }} Timed */
/**
 * What one count owes: the debts by their moments, what its credit paid of them, and the falls no debt explained.
 * @typedef {{ debts: Timed[], lent: Timed[], falls: Timed[] }} DueState
 */

const sumOf = (/** @type {Timed[]} */ entries) => entries.reduce((total, entry) => total + entry.points, 0);

/**
 * Takes up to `points` out of `entries`, the oldest first, and drops the ones it empties.
 * @param {Timed[]} entries @param {number} points @returns {number} what it took
 */
function takeOldest(entries, points) {
  let left = points;
  while (left > 0 && entries.length) {
    const taken = Math.min(left, entries[0].points);
    entries[0].points -= taken;
    left -= taken;
    if (!(entries[0].points > 0)) entries.shift();
  }
  return points - left;
}

/** The entries of `entries` no older than `kept` milliseconds. @param {Timed[]} entries @param {number} nowMs @param {number} kept */
const recent = (entries, nowMs, kept) => entries.filter((entry) => nowMs - entry.at <= kept);

/** The health the seats of one room owe, by their counts (seatVitals.js). */
export class SeatDues {
  constructor() {
    /** @type {WeakMap<object, DueState>} */
    this.states = new WeakMap();
    /** The counts with a debt still to pay. @type {Set<any>} */
    this.owing = new Set();
  }

  /** @param {object} ledger @returns {DueState} */
  stateOf(ledger) {
    let state = this.states.get(ledger);
    if (!state) this.states.set(ledger, (state = { debts: [], lent: [], falls: [] }));
    return state;
  }

  /** Adds `parts` to what `ledger` owes, the ones due first in front. @param {any} ledger @param {Timed[]} parts */
  owe(ledger, parts) {
    const debts = parts.filter((part) => part.points > 0);
    if (!debts.length) return;
    const state = this.stateOf(ledger);
    state.debts = [...state.debts, ...debts].sort((one, other) => one.at - other.at);
    this.owing.add(ledger);
  }

  /** `held` points of a blow Long Fuse held back come due, a part each second. @param {any} ledger @param {number} held @param {number} nowMs */
  fuse(ledger, held, nowMs) {
    this.owe(
      ledger,
      fuseParts(held).map((points, index) => ({ at: nowMs + (index + 1) * 1000, points })),
    );
  }

  /** A spell took `points` of health: due now, less the fall its page reported before it told the cast. @param {any} ledger @param {number} points @param {number} nowMs */
  spell(ledger, points, nowMs) {
    this.owe(ledger, [{ at: nowMs, points: points - this.prepaid(ledger, points, nowMs) }]);
  }

  /** The health the page lost in the last moments that no debt explained. @param {any} ledger @param {number} nowMs */
  fallen(ledger, nowMs) {
    const state = this.states.get(ledger);
    return state ? sumOf(recent(state.falls, nowMs, HEALTH_PREPAID_MS)) : 0;
  }

  /** Up to `points` of that loss, spent on what it paid for. @param {any} ledger @param {number} points @param {number} nowMs @returns {number} */
  prepaid(ledger, points, nowMs) {
    const state = this.stateOf(ledger);
    state.falls = recent(state.falls, nowMs, HEALTH_PREPAID_MS);
    return takeOldest(state.falls, points);
  }

  /**
   * A report settled: `fell` is the health it lost of its own. It pays the debts, then gives back the credit that paid
   * some, and what is left may be a spell's. The debts whose moment has come and still stand are paid by the credit.
   * @param {any} ledger the count, its `credit` settled by the report @param {number} fell @param {number} nowMs
   */
  settle(ledger, fell, nowMs) {
    if (!this.states.has(ledger) && !(fell > 0)) return;
    const state = this.stateOf(ledger);
    state.lent = recent(state.lent, nowMs, HEALTH_DUE_MS);
    state.falls = recent(state.falls, nowMs, HEALTH_PREPAID_MS);
    const unpaid = fell - takeOldest(state.debts, fell);
    const back = takeOldest(state.lent, unpaid);
    if (back > 0) {
      ledger.credit += back;
      ledger.creditAt = nowMs;
    }
    if (unpaid > back) state.falls.push({ at: nowMs, points: unpaid - back });
    const come = sumOf(state.debts.filter((debt) => debt.at <= nowMs));
    const lent = takeOldest(state.debts, Math.min(come, Math.max(0, ledger.credit)));
    if (lent > 0) {
      ledger.credit -= lent;
      state.lent.push({ at: nowMs, points: lent });
    }
    if (!state.debts.length) this.owing.delete(ledger);
  }

  /**
   * The debts nothing paid in time, taken off their counts' states.
   * @param {number} nowMs @returns {Array<{ ledger: any, points: number }>}
   */
  overdue(nowMs) {
    const out = [];
    for (const ledger of this.owing) {
      const { debts } = this.stateOf(ledger);
      const late = debts.filter((debt) => nowMs - debt.at > HEALTH_DUE_MS);
      if (late.length) out.push({ ledger, points: takeOldest(debts, sumOf(late)) });
      if (!debts.length) this.owing.delete(ledger);
    }
    return out;
  }

  /** The count died, or its page was loaded again: it owes nothing. @param {any} ledger */
  drop(ledger) {
    this.states.delete(ledger);
    this.owing.delete(ledger);
  }
}
