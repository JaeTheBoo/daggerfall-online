// @ts-check
// The game server's read of the gathering tables' versions (server-account/src/gatherTables.js), so a body's herb and
// a pile's are drawn by the tables a page's patches stand by. Pure: the game server (game-server/src/lootGround.js)
// and the service both import it. The ask is signed with the game server's grant key under its own word,
// "gs-gather-tables1" (net/gsSignedAsk.js), and names nothing past its version and its time.
import { gsSignedAsk } from './gsSignedAsk.js';

/** The only version this file writes or reads. */
export const GS_GATHER_TABLES_V = 'gs-gather-tables1';
/** The service's door, and the header the ask's signature rides. */
export const GS_GATHER_TABLES_PATH = '/v1/gs/gather-tables';
export const GS_GATHER_TABLES_SIG_HEADER = 'x-gs-gather-tables-sig';
/** The most bytes an ask's body may be: its version and its time. */
export const GS_GATHER_TABLES_MAX_BYTES = 256;
/** How old an ask may be when it arrives, ms. The game server signs each ask afresh; the rest is the clocks' skew. */
export const GS_GATHER_TABLES_AGE_MAX_MS = 5 * 60_000;

const tablesAsk = gsSignedAsk({
  version: GS_GATHER_TABLES_V,
  maxBytes: GS_GATHER_TABLES_MAX_BYTES,
  ageMaxMs: GS_GATHER_TABLES_AGE_MAX_MS,
  fieldsOf: () => ({}),
});

/**
 * The game server's half: an ask for `audience` signed at `nowMs`, its body and signature, or null with no key or an
 * audience that is no name.
 * @param {CryptoKey|null} privateKey @param {{ subtle: SubtleCrypto, nowMs: number, audience?: string | null }} env
 */
export const sealGsGatherTables = (privateKey, env) => tablesAsk.seal(privateKey, {}, env);

/**
 * The service's half: `{ ok: true }` when the signature over this `audience` holds, the body is an ask and it is young
 * enough, else `{ error }`: gs-closed, gs-shape, gs-signature, gs-stale (net/gsSignedAsk.js). Never throws.
 * @param {Uint8Array} body @param {unknown} sig64 @param {CryptoKey|null} publicKey
 * @param {{ subtle: SubtleCrypto, nowMs: number, audience?: string | null }} env
 */
export const openGsGatherTables = (body, sig64, publicKey, env) => tablesAsk.open(body, sig64, publicKey, env);
