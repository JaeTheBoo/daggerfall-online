// @ts-check
// The game server's read of a rerolled dungeon's roll for a day (server-account/src/dungeonDays.js gsDungeonDay), so
// it lays the room a page names as the page laid it. Pure: the game server (game-server/src/dayRollReads.js) and the
// service both import it. The ask is signed with the game server's grant key under its own word, "gs-day-roll1"
// (net/gsSignedAsk.js). It reads a roll already drawn and never draws one: a page names a day's room only after the
// service gave it that day's roll.
import { gsSignedAsk } from './gsSignedAsk.js';
import { isRerollingId } from './madeDungeonIds.js';

/** The only version this file writes or reads. */
export const GS_DAY_ROLL_V = 'gs-day-roll1';
/** The service's door, and the header the ask's signature rides. */
export const GS_DAY_ROLL_PATH = '/v1/gs/dungeon-day';
export const GS_DAY_ROLL_SIG_HEADER = 'x-gs-day-roll-sig';
/** The most bytes an ask's body may be: its version, its time, one map id and one day. */
export const GS_DAY_ROLL_MAX_BYTES = 256;
/** How old an ask may be when it arrives, ms. The game server signs each ask afresh; the rest is the clocks' skew. */
export const GS_DAY_ROLL_AGE_MAX_MS = 5 * 60_000;

/**
 * The ask's own fields, or null: a dungeon drawn again each day and a day after 1 January 1970.
 * @param {any} ask
 * @returns {{ id: number, day: number } | null}
 */
const dayRollFieldsOf = (ask) =>
  typeof ask?.id === 'number' && isRerollingId(ask.id) && Number.isSafeInteger(ask.day) && ask.day > 0 ? { id: ask.id, day: ask.day } : null;

const dayRollAsk = gsSignedAsk({ version: GS_DAY_ROLL_V, maxBytes: GS_DAY_ROLL_MAX_BYTES, ageMaxMs: GS_DAY_ROLL_AGE_MAX_MS, fieldsOf: dayRollFieldsOf });

/**
 * The game server's half: an ask for dungeon `id`'s roll on `day`, signed for `audience` at `nowMs`, or null with no
 * key, an audience that is no name, or a dungeon that is not drawn again each day.
 * @param {CryptoKey|null} privateKey @param {{ id: number, day: number }} fields
 * @param {{ subtle: SubtleCrypto, nowMs: number, audience?: string | null }} env
 */
export const sealGsDayRoll = (privateKey, fields, env) => dayRollAsk.seal(privateKey, fields, env);

/**
 * The service's half: `{ ok: true, id, day }` when the signature over this `audience` holds, the body is an ask and it
 * is young enough, else `{ error }`: gs-closed, gs-shape, gs-signature, gs-stale (net/gsSignedAsk.js). Never throws.
 * @param {Uint8Array} body @param {unknown} sig64 @param {CryptoKey|null} publicKey
 * @param {{ subtle: SubtleCrypto, nowMs: number, audience?: string | null }} env
 */
export const openGsDayRoll = (body, sig64, publicKey, env) => dayRollAsk.open(body, sig64, publicKey, env);
