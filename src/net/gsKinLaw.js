// @ts-check
// The game server's ask of the relay about the partners its seats stand beside (server/src/gsKin.js). For each seat it
// names the account, the realm character, the level its skills owe (advancement.js raisePriceLevel) and the accounts
// that stand in its room, each with its owed level, and the pupil state the seat's home last took (`pu`). The relay
// answers which of them share the seat's party on the hub, and tells the seat's home the pupil state it verified when
// that differs. The ask is sealed (gsSeal.js). Pure: the relay holds it too.
import { GS_ASK_V, openGsAsk, sealGsAsk } from './gsSeal.js';
import { REALM_CHARACTER_RE } from './identityToken.js';

/** The relay's door for the ask. */
export const GS_KIN_PATH = '/v1/gs/kin';
/** The header that carries the ask's seal, 64 hex digits. */
export const GS_KIN_SIG_HEADER = 'x-gs-kin';
/** The largest ask the door reads. */
export const GS_KIN_MAX_BYTES = 16 * 1024;
/** The seats one ask names, and the partners one seat names. */
export const GS_KIN_ASKS_MAX = 32;
export const GS_KIN_NEAR_MAX = 16;
/** How far an ask's time may stand from the relay's. */
export const GS_KIN_STALE_MS = 60_000;
const SUB_MAX = 128;
const LEVEL_MAX = 1000;
/** What the seal covers first, so no other HMAC under the key (a seat's pass) reads as an ask. */
const DOMAIN = 'gs-kin1.';

const level = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 1 && /** @type {number} */ (v) <= LEVEL_MAX;
const sub = (/** @type {unknown} */ v) => typeof v === 'string' && v.length > 0 && v.length <= SUB_MAX;

/** Whether `pu` is a pupil state: `[the pupil's owed level, its mentor's]`, 0 for no mentor. @param {unknown} pu */
export const gsKinPupilOk = (pu) =>
  Array.isArray(pu) && pu.length === 2 && level(pu[0]) && Number.isSafeInteger(pu[1]) && pu[1] >= 0 && pu[1] <= LEVEL_MAX;

/**
 * Whether a parsed ask is one: its version, its time, and 1 to GS_KIN_ASKS_MAX seats, each with its account (`s`), its
 * realm character (`ci`), its owed level (`pl`), up to GS_KIN_NEAR_MAX partners `[account, owed level]`, and the pupil
 * state its home last took, if any (`pu`).
 * @param {any} b
 */
export function gsKinValid(b) {
  if (!b || typeof b !== 'object' || b.v !== GS_ASK_V || !Number.isSafeInteger(b.at)) return false;
  if (!Array.isArray(b.asks) || b.asks.length < 1 || b.asks.length > GS_KIN_ASKS_MAX) return false;
  return b.asks.every(
    (/** @type {any} */ k) =>
      !!k &&
      sub(k.s) &&
      typeof k.ci === 'string' &&
      REALM_CHARACTER_RE.test(k.ci) &&
      level(k.pl) &&
      Array.isArray(k.near) &&
      k.near.length <= GS_KIN_NEAR_MAX &&
      k.near.every((/** @type {any} */ n) => Array.isArray(n) && n.length === 2 && sub(n[0]) && level(n[1])) &&
      (k.pu === undefined || gsKinPupilOk(k.pu)),
  );
}

/**
 * The ask's body for `asks` at `nowMs`, and its seal under `key` (importGsPassKey).
 * @param {CryptoKey} key @param {any[]} asks @param {number} nowMs
 */
export const sealGsKin = (key, asks, nowMs, subtle = globalThis.crypto.subtle) => sealGsAsk(key, DOMAIN, { asks }, nowMs, subtle);

/**
 * The ask, when its seal holds under `key`, it is one, and its time stands within GS_KIN_STALE_MS of `nowMs`; else null.
 * Never throws.
 * @param {CryptoKey|null} key @param {Uint8Array} body @param {unknown} sig @param {number} nowMs
 */
export const openGsKin = (key, body, sig, nowMs, subtle = globalThis.crypto.subtle) =>
  openGsAsk(key, DOMAIN, body, sig, { nowMs, staleMs: GS_KIN_STALE_MS, valid: gsKinValid }, subtle);
