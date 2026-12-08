// @ts-check
// The game server's read of the loot rates (server-account/src/lootRates.js), for its rooms and its judge. The ask is
// signed with the game server's grant key (gsSignedAsk.js), never a session, because the rates are kept from players.
// Pure: the game server (game-server/src/lootRatesPull.js) and the service both import it.
import { gsSignedAsk } from './gsSignedAsk.js';

/** The only version this file writes or reads. */
export const GS_LOOT_RATES_V = 'gs-loot-rates1';
/** The service's door, and the header the ask's signature rides. */
export const GS_LOOT_RATES_PATH = '/v1/gs/loot-rates';
export const GS_LOOT_RATES_SIG_HEADER = 'x-gs-loot-rates-sig';
/** The most bytes an ask's body may be: its version and its time. */
export const GS_LOOT_RATES_MAX_BYTES = 256;
/** How old an ask may be when it arrives, ms. The game server signs each ask afresh; the rest is the clocks' skew. */
export const GS_LOOT_RATES_AGE_MAX_MS = 5 * 60_000;

const lootRatesAsk = gsSignedAsk({
  version: GS_LOOT_RATES_V,
  maxBytes: GS_LOOT_RATES_MAX_BYTES,
  ageMaxMs: GS_LOOT_RATES_AGE_MAX_MS,
});

/** The game server's half: a signed ask, or null with no key. */
export const sealGsLootRates = lootRatesAsk.seal;
/** The service's half: `{ ok: true }`, or `{ error }` (gs-closed, gs-shape, gs-signature, gs-stale). */
export const openGsLootRates = lootRatesAsk.open;
