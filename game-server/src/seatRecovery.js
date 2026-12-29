// @ts-check
// Recovery on a game server's count of a seat's health (src/systems/loot/supportRules.js holds the rule): part of what
// each enemy hit took comes back over the seconds after it. A hit is judged once the seat's report has applied it, so
// the share is of what truly landed after the guards. The page heals itself; the count only credits it for the rise.
import { RecoveryDues } from '../../src/systems/loot/supportRules.js';

/** What Recovery owes the seats' counts of one room. */
export class SeatRecovery {
  constructor() {
    /** Each count's last blow judged and what it is owed. @type {WeakMap<object, { judgedWord: number, dues: RecoveryDues }>} */
    this.states = new WeakMap();
  }

  /** @param {object} ledger */
  stateOf(ledger) {
    let state = this.states.get(ledger);
    if (!state) this.states.set(ledger, (state = { judgedWord: 0, dues: new RecoveryDues() }));
    return state;
  }

  /**
   * A report applied the count's changes up to `appliedWord`: each blow it covers for the first time owes its share. One
   * that a death save turned owes nothing, as on the page (supportGuards.js recoverHurt).
   * @param {any} ledger the count (seatVitals.js) @param {number} share the record's Recovery, per cent
   * @param {number} appliedWord
   */
  judge(ledger, share, appliedWord) {
    const state = this.stateOf(ledger);
    for (const blow of ledger.blows) {
      if (blow.w <= state.judgedWord || blow.w > appliedWord) continue;
      state.judgedWord = blow.w;
      if (!(blow.raised > 0)) state.dues.add(((blow.d - (blow.back ?? 0)) * share) / 100, blow.at / 1000);
    }
  }

  /** The health that fell due on the count since this was last asked. @param {object} ledger @param {number} nowMs */
  due(ledger, nowMs) {
    return this.states.get(ledger)?.dues.take(nowMs / 1000) ?? 0;
  }

  /** The hits that still owe, for the character's next room, each on the clock `wall` gives. @param {object} ledger
   *  @param {(ms: number) => number | null} wall */
  parked(ledger, wall) {
    return (this.states.get(ledger)?.dues.hits ?? []).map((hit) => ({ ...hit, from: wall(hit.from * 1000) }));
  }

  /** The hits a character carried from its last room, on this room's clock. @param {object} ledger
   *  @param {{ points: number, given: number, from: number | null }[]} hits @param {(ms: number | null) => number} here */
  carried(ledger, hits, here) {
    this.stateOf(ledger).dues.hits = hits.map((hit) => ({ ...hit, from: here(hit.from) / 1000 }));
  }

  /** The seat died: nothing is owed. @param {object} ledger */
  drop(ledger) {
    this.states.get(ledger)?.dues.drop();
  }
}
