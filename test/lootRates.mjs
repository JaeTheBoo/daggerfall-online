// Made-up loot rates for tests. The real rates are kept out of the repository, in the account service's loot_rates
// table, so a test that needs the level gate on installs these. They hold Rare and Legendary well back at level 1 and
// let both go whole by level 11, so a test can compare a young roller with a grown one.
import { setLootRates } from '../src/systems/loot/lootLevelGate.js';

export const STAND_IN_LOOT_RATES = Object.freeze({
  rare: Object.freeze({ floor: 0.1, holdTo: 4, step: null, fullAt: 8 }),
  legendary: Object.freeze({ floor: 0.03, holdTo: 5, step: 0.3, fullAt: 11 }),
  droughtFrom: 8,
});

/** Installs the stand-in rates on this thread. */
export function useStandInLootRates() {
  setLootRates(STAND_IN_LOOT_RATES);
}

/** Takes the rates away, so nothing on this thread is gated. */
export function clearLootRates() {
  setLootRates(null);
}
