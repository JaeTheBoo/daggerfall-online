// @ts-check
// The game server's read of the chapter sheet (server-account/src/gsChapters.js), for its judge. Pure: the game server
// (game-server/src/chapterPull.js) and the service both import it.
//
// The ask is signed with the game server's grant key under its own word, "gs-chapters1" (net/gsSignedAsk.js), and is
// good for GS_CHAPTERS_AGE_MAX_MS. The sheet is the one every player reads.
import { gsSignedAsk } from './gsSignedAsk.js';

/** The only version this file writes or reads. */
export const GS_CHAPTERS_V = 'gs-chapters1';
/** The service's door, and the header the ask's signature rides. */
export const GS_CHAPTERS_PATH = '/v1/gs/chapters';
export const GS_CHAPTERS_SIG_HEADER = 'x-gs-chapters-sig';
/** The most bytes an ask's body may be: its version and its time. */
export const GS_CHAPTERS_MAX_BYTES = 256;
/** How old an ask may be when it arrives, ms. The game server signs each ask afresh; the rest is the clocks' skew. */
export const GS_CHAPTERS_AGE_MAX_MS = 5 * 60_000;

/** The door's law: an ask names nothing past its version and its time. */
const chaptersAsk = gsSignedAsk({ version: GS_CHAPTERS_V, maxBytes: GS_CHAPTERS_MAX_BYTES, ageMaxMs: GS_CHAPTERS_AGE_MAX_MS, fieldsOf: () => ({}) });

/**
 * The game server's half: an ask for `audience` signed at `nowMs`, its body and signature, or null with no key or an
 * audience that is no name.
 * @param {CryptoKey|null} privateKey @param {{ subtle: SubtleCrypto, nowMs: number, audience?: string | null }} env
 */
export const sealGsChapters = (privateKey, env) => chaptersAsk.seal(privateKey, {}, env);

/**
 * The service's half: `{ ok: true }` when the signature over this `audience` holds, the body is an ask and it is young
 * enough, else `{ error }`: gs-closed (no key or no audience here), gs-shape, gs-signature, gs-stale. Never throws.
 * @param {Uint8Array} body @param {unknown} sig64 @param {CryptoKey|null} publicKey
 * @param {{ subtle: SubtleCrypto, nowMs: number, audience?: string | null }} env
 */
export const openGsChapters = (body, sig64, publicKey, env) => chaptersAsk.open(body, sig64, publicKey, env);
