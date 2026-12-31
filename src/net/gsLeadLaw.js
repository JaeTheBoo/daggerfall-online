// @ts-check
// The game server's ask of the relay for the level a party's packs grow by (server/src/gsLead.js). It names the account
// of the first player into a dungeon, and the relay answers the level its party's leader says of itself on the hub and
// those of the other members, since a leader who mentors them has their world. The ask is sealed (gsSeal.js). Pure: the
// relay holds it too.
import { GS_ASK_V, openGsAsk, sealGsAsk } from './gsSeal.js';

/** The relay's door for the ask. */
export const GS_LEAD_PATH = '/v1/gs/lead';
/** The header that carries the ask's seal, 64 hex digits. */
export const GS_LEAD_SIG_HEADER = 'x-gs-lead';
/** The largest ask the door reads. */
export const GS_LEAD_MAX_BYTES = 512;
/** How far an ask's time may stand from the relay's. */
const STALE_MS = 60_000;
const ACCOUNT_MAX = 128;
const DOMAIN = 'gs-lead1.';

/** Whether a parsed ask is one: its version, its time and an account (`s`). @param {any} ask */
export const gsLeadValid = (ask) =>
  ask?.v === GS_ASK_V &&
  Number.isSafeInteger(ask.at) &&
  typeof ask.s === 'string' &&
  ask.s.length > 0 &&
  ask.s.length <= ACCOUNT_MAX;

/**
 * The ask for `account` at `nowMs`, and its seal under `key` (importGsPassKey).
 * @param {CryptoKey} key @param {string} account @param {number} nowMs
 */
export const sealGsLead = (key, account, nowMs) => sealGsAsk(key, DOMAIN, { s: account }, nowMs);

/**
 * The ask, when its seal holds under `key` and it is one of now, else null. Never throws.
 * @param {CryptoKey | null} key @param {Uint8Array} body @param {unknown} sig @param {number} nowMs
 * @returns {Promise<{ s: string } | null>}
 */
export const openGsLead = (key, body, sig, nowMs) =>
  openGsAsk(key, DOMAIN, body, sig, { nowMs, staleMs: STALE_MS, valid: gsLeadValid });
