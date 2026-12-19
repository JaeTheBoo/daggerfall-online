// @ts-check
// Titan's Mending on a game server's count of a seat's health (src/systems/loot/titansMending.js holds the rule). The
// server judges each enemy blow it rolled at the seat once the seat's report has applied it, after the guards claimed
// on it came back, so the hit reads what truly landed. A blow that takes the power's share wakes it on the server's
// own clock, off its recovery. Its rounds fall due a magic round apart, and the room's step credits each one's heal
// and sends it in a `gain` frame (seatVitals.js healSent). The page lands what it is sent and never heals for the
// power itself, so no client can wake it, speed it up or repeat it.
import { mendingWakes, mendingRoundHeal } from '../../src/systems/loot/titansMending.js';
import { ROUND_S } from './poolCount.js';

/** A magic round in milliseconds: each of the power's rounds falls due this long after the one before it. */
export const MENDING_ROUND_MS = ROUND_S * 1000;

/**
 * One count's Titan's Mending: when it may wake again, the last blow word judged, and the rounds still to fall due.
 * @typedef {{ readyAt: number, judgedWord: number, rounds: Array<{ at: number, heal: number, round: number }> }} MendingState
 */

/** Titan's Mending for the seats' counts of one room. */
export class SeatMending {
  constructor() {
    /** Each count's state, by the count. @type {WeakMap<object, MendingState>} */
    this.states = new WeakMap();
    /** The counts with a round still to fall due. @type {Set<any>} */
    this.waking = new Set();
  }

  /** @param {object} ledger @returns {MendingState} */
  stateOf(ledger) {
    let state = this.states.get(ledger);
    if (!state) this.states.set(ledger, (state = { readyAt: -Infinity, judgedWord: 0, rounds: [] }));
    return state;
  }

  /**
   * A report of the seat of count `ledger` has applied its count's changes up to word `appliedWord`. Each enemy blow
   * it covers for the first time is judged: one that left the seat standing and took the power's share, after what
   * its claims gave back, wakes the power if it has recovered. A foe's spell is no enemy hit, and a blow a death save
   * turned wakes nothing, as on the page (lootPowers.js mendingHurt). Answers whether the power woke.
   * @param {any} ledger the seat's count (seatVitals.js): its blows, each with its word `w`, the count before it `hp`
   *   and its most `max`, the health it took `d`, what its claims gave back `back` and what a save raised `raised`
   * @param {{ hit: number, heal: number, rounds: number, recover: number }} power the record's Titan's Mending
   * @param {number} appliedWord the last word of the count the report applied
   * @param {number} nowMs
   * @returns {boolean}
   */
  judge(ledger, power, appliedWord, nowMs) {
    const state = this.stateOf(ledger);
    let woke = false;
    for (const blow of ledger.blows) {
      if (blow.w <= state.judgedWord || blow.w > appliedWord) continue;
      state.judgedWord = blow.w;
      if (blow.spell || blow.raised > 0 || nowMs < state.readyAt) continue;
      const took = blow.d - (blow.back ?? 0);
      if (!(blow.hp - took > 0) || !mendingWakes(power, took, blow.max)) continue;
      this.wake(ledger, state, power, blow.max, nowMs);
      woke = true;
    }
    return woke;
  }

  /**
   * The power wakes on `ledger` at `nowMs`: its recovery runs, and its rounds fall due a magic round apart.
   * @param {object} ledger @param {MendingState} state
   * @param {{ heal: number, rounds: number, recover: number }} power @param {number} maxHealth @param {number} nowMs
   */
  wake(ledger, state, power, maxHealth, nowMs) {
    state.readyAt = nowMs + power.recover * 1000;
    const heal = mendingRoundHeal(power, maxHealth);
    state.rounds = Array.from({ length: power.rounds }, (_, index) => ({ at: nowMs + (index + 1) * MENDING_ROUND_MS, heal, round: index + 1 }));
    this.waking.add(ledger);
  }

  /**
   * The rounds due by `nowMs`, each `{ ledger, heal, round }`, taken off their counts' states.
   * @param {number} nowMs
   * @returns {Array<{ ledger: any, heal: number, round: number }>}
   */
  due(nowMs) {
    const out = [];
    for (const ledger of this.waking) {
      const rounds = this.stateOf(ledger).rounds;
      while (rounds.length && rounds[0].at <= nowMs) {
        const { heal, round } = /** @type {{ heal: number, round: number }} */ (rounds.shift());
        out.push({ ledger, heal, round });
      }
      if (!rounds.length) this.waking.delete(ledger);
    }
    return out;
  }

  /**
   * The rounds still to come on `ledger` are dropped: its seat died or left. Its recovery stands.
   * @param {object} ledger
   */
  drop(ledger) {
    const state = this.states.get(ledger);
    if (state) state.rounds = [];
    this.waking.delete(ledger);
  }
}
