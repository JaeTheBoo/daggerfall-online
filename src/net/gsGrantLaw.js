// @ts-check
// The game server's grants: each piece and purse the server gave a seat out of a dungeon's loot, carried to the
// account service so a save that brings a granted piece is believed. Pure: the game server (game-server/src/grantFeed.js)
// and the service (server-account/src/gsGrants.js) both import it.
//
// A batch is signed with the game server's own Ed25519 key over "gs-grant1\n" and the body's bytes, in
// GS_GRANT_SIG_HEADER. The service checks it with the public half and writes each grant once, by its uid, so a batch
// sent twice writes nothing new.
import { _b64url, SIG_BYTES, ID_RE, REALM_CHARACTER_RE } from './identityToken.js';
import { ITEM_UID_RE, GOLD_INT_MAX } from '../systems/item/itemLaw.js';

/** The only version this file writes or reads. */
export const GS_GRANT_V = 'gs-grant1';
/** The service's door, and the header the batch's signature rides. */
export const GS_GRANT_PATH = '/v1/gs/grant';
export const GS_GRANT_SIG_HEADER = 'x-gs-grant-sig';
/** The most grants one batch holds. */
export const GS_GRANT_BATCH_MAX = 64;
/** The most bytes one grant may be, its item and all; the game server drops a grant past it. */
export const GS_GRANT_ITEM_MAX_BYTES = 8 * 1024;
/** The most bytes a batch's body may be: a whole batch of large items fits. */
export const GS_GRANT_MAX_BYTES = 128 * 1024;
/** How old a batch may be when it arrives, ms. The game server signs each try afresh, so only a replay is this old. */
export const GS_GRANT_AGE_MAX_MS = 10 * 60_000;

const ROOM_RE = /^[A-Za-z0-9_.,:+-]{1,80}$/;
const CANON_RE = /^[a-z]{1,16}:[A-Za-z0-9_.-]{1,40}$/;
const PLACE_RE = /^[A-Za-z0-9_.,:+-]{1,40}$/;

const whole = (/** @type {unknown} */ value, most = Number.MAX_SAFE_INTEGER) =>
  Number.isSafeInteger(value) && /** @type {number} */ (value) >= 0 && /** @type {number} */ (value) <= most;
const record = (/** @type {unknown} */ value) => !!value && typeof value === 'object' && !Array.isArray(value);

/**
 * Whether one grant is one: a piece's uid, the account and its realm character, the room, the container and its
 * generation, the place in it, whether it is the player's own bonus layer, then either an item record (gold 0) or gold
 * past 0 (no item), its worth, and the take's wall time.
 * @param {any} grant
 */
export function gsGrantValid(grant) {
  if (!record(grant)) return false;
  if (typeof grant.uid !== 'string' || !ITEM_UID_RE.test(grant.uid)) return false;
  if (typeof grant.account !== 'string' || !ID_RE.test(grant.account)) return false;
  if (typeof grant.ci !== 'string' || !REALM_CHARACTER_RE.test(grant.ci)) return false;
  if (typeof grant.room !== 'string' || !ROOM_RE.test(grant.room)) return false;
  if (typeof grant.canon !== 'string' || !CANON_RE.test(grant.canon)) return false;
  if (!whole(grant.g) || !(whole(grant.p) || (typeof grant.p === 'string' && PLACE_RE.test(grant.p)))) return false;
  if (typeof grant.bonus !== 'boolean' || !whole(grant.worth, GOLD_INT_MAX) || !whole(grant.at) || grant.at === 0)
    return false;
  if (!whole(grant.gold, GOLD_INT_MAX)) return false;
  return grant.item == null ? grant.gold > 0 : record(grant.item) && grant.gold === 0;
}

/** Whether a parsed batch is one: its version, its signing time and 1 to GS_GRANT_BATCH_MAX grants, each one. */
export function gsGrantBatchValid(/** @type {any} */ batch) {
  if (!record(batch) || batch.v !== GS_GRANT_V || !whole(batch.at) || batch.at === 0) return false;
  const list = batch.grants;
  return Array.isArray(list) && list.length >= 1 && list.length <= GS_GRANT_BATCH_MAX && list.every(gsGrantValid);
}

const enc = new TextEncoder();
const signedBytes = (/** @type {Uint8Array} */ body) => {
  const head = enc.encode(`${GS_GRANT_V}\n`);
  const out = new Uint8Array(head.length + body.length);
  out.set(head, 0);
  out.set(body, head.length);
  return out;
};

/**
 * The game server's half: a batch of `grants` signed at `nowMs` - its body and signature - or null with no key, a
 * batch that is no batch, or one past GS_GRANT_MAX_BYTES.
 * @param {any[]} grants @param {CryptoKey|null} privateKey @param {{ subtle: SubtleCrypto, nowMs: number }} env
 */
export async function sealGsGrants(grants, privateKey, { subtle, nowMs }) {
  const batch = { v: GS_GRANT_V, at: nowMs, grants };
  if (!privateKey || !gsGrantBatchValid(batch)) return null;
  const body = enc.encode(JSON.stringify(batch));
  if (body.length > GS_GRANT_MAX_BYTES) return null;
  const sig = new Uint8Array(await subtle.sign({ name: 'Ed25519' }, privateKey, signedBytes(body)));
  return { body, sig: _b64url.encode(sig) };
}

/**
 * The service's half: the batch, when its signature holds, it is a batch, and it is young enough - or `{ error }`:
 * gs-closed (no key here), gs-shape, gs-signature, gs-stale. Never throws.
 * @param {Uint8Array} body @param {unknown} sig64 @param {CryptoKey|null} publicKey @param {{ subtle: SubtleCrypto, nowMs: number }} env
 */
export async function openGsGrants(body, sig64, publicKey, { subtle, nowMs }) {
  if (!publicKey) return { error: 'gs-closed' };
  if (!(body instanceof Uint8Array) || !body.length || body.length > GS_GRANT_MAX_BYTES) return { error: 'gs-shape' };
  const sig = typeof sig64 === 'string' ? _b64url.decode(sig64) : null;
  if (!sig || sig.length !== SIG_BYTES) return { error: 'gs-signature' };
  let good = false;
  try {
    good = await subtle.verify({ name: 'Ed25519' }, publicKey, sig, signedBytes(body));
  } catch {
    good = false;
  }
  if (!good) return { error: 'gs-signature' };
  let batch = null;
  try {
    batch = JSON.parse(new TextDecoder().decode(body));
  } catch {
    return { error: 'gs-shape' };
  }
  if (!gsGrantBatchValid(batch)) return { error: 'gs-shape' };
  if (Math.abs(nowMs - batch.at) > GS_GRANT_AGE_MAX_MS) return { error: 'gs-stale' };
  return { ok: true, batch };
}

/** JSON with every object's keys sorted and undefined left out, so one record has one text however it was built. */
const canonical = (/** @type {unknown} */ value) => {
  if (Array.isArray(value)) return `[${value.map((it) => (it === undefined ? 'null' : canonical(it))).join(',')}]`;
  if (record(value)) {
    const obj = /** @type {Record<string, unknown>} */ (value);
    const keys = Object.keys(obj)
      .filter((key) => obj[key] !== undefined)
      .sort();
    return `{${keys.map((key) => `${JSON.stringify(key)}:${canonical(obj[key])}`).join(',')}}`;
  }
  return JSON.stringify(value ?? null);
};
const hex16 = async (/** @type {SubtleCrypto} */ subtle, /** @type {string} */ text) =>
  [...new Uint8Array(await subtle.digest('SHA-256', enc.encode(text))).slice(0, 8)]
    .map((byte) => byte.toString(16).padStart(2, '0'))
    .join('');

/** The smith's work a piece has taken: its reforges (an old piece's one line is one), its hones, and an Imbue. */
export const workOf = (/** @type {any} */ it) =>
  (whole(it?.reforges) ? it.reforges : whole(it?.reforged) ? 1 : 0) +
  (whole(it?.honed) ? it.honed : 0) +
  (it?.imbued === true ? 1 : 0);

/**
 * A GRANTED PIECE'S PRINT: `core.work.roll`. The core is the piece itself (its template, material and named record);
 * the roll is what the loot rolled on it (its tier, lines and enchantments); the work is workOf. Wear, price, marks and
 * gems are left out: play changes them. Null for no item.
 * @param {any} item @param {{ subtle: SubtleCrypto }} env
 */
export async function grantPrintOf(item, { subtle }) {
  if (!record(item)) return null;
  const core = canonical([
    item.templateIndex,
    item.material,
    item.legendary,
    item.aetheric,
    item.gilded,
    item.artifact === true,
  ]);
  const roll = canonical([item.rarity, item.exalted === true, item.affixes, item.enchantments]);
  return `${await hex16(subtle, core)}.${workOf(item)}.${await hex16(subtle, roll)}`;
}

/**
 * Whether a save's piece is still the granted one: the same core, and the same roll unless the piece has taken more of
 * the smith's work since (a reforge or an Imbue rolls lines again). Pure.
 * @param {string|null|undefined} granted @param {string|null|undefined} shown
 */
export function printsAgree(granted, shown) {
  if (typeof granted !== 'string' || typeof shown !== 'string') return false;
  const [core, work, roll] = granted.split('.');
  const [coreNow, workNow, rollNow] = shown.split('.');
  if (core !== coreNow || rollNow === undefined) return false;
  return Number(workNow) > Number(work) || roll === rollNow;
}
