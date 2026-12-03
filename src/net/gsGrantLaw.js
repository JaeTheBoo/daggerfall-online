// @ts-check
// The game server's grants: each piece and purse the server gave a seat out of a dungeon's loot, carried to the
// account service so a save that brings a granted piece is believed. Pure: the game server (game-server/src/grantFeed.js)
// and the service (server-account/src/gsGrants.js) both import it.
//
// A batch is signed with the game server's Ed25519 key over "gs-grant1\n", the service's environment (beta or live)
// and "\n", then the body, in GS_GRANT_SIG_HEADER: a key shared by mistake signs nothing the other takes. The service
// checks it with the public half and writes each grant once, by its uid, so a batch sent twice writes nothing new.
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
/** The audience a batch names when GS_GRANT_AUDIENCE is not set: the live service's. */
export const GS_GRANT_AUDIENCE_LIVE = 'live';
const AUDIENCE_RE = /^[a-z0-9-]{1,32}$/;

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

/** Whether a parsed batch is one: its version, its signing time and 1 to GS_GRANT_BATCH_MAX grants. The service judges
 *  each grant alone (gsGrantValid), so one bad grant costs itself and never its batch. */
export function gsGrantBatchValid(/** @type {any} */ batch) {
  if (!record(batch) || batch.v !== GS_GRANT_V || !whole(batch.at) || batch.at === 0) return false;
  const list = batch.grants;
  return Array.isArray(list) && list.length >= 1 && list.length <= GS_GRANT_BATCH_MAX;
}

/** The audience an environment names (GS_GRANT_AUDIENCE, live when unset), or null for one that is no name. */
export const gsGrantAudienceOf = (/** @type {Record<string, unknown> | null | undefined} */ env) => {
  const name = String(env?.GS_GRANT_AUDIENCE ?? '') || GS_GRANT_AUDIENCE_LIVE;
  return AUDIENCE_RE.test(name) ? name : null;
};

const enc = new TextEncoder();
const signedBytes = (/** @type {Uint8Array} */ body, /** @type {string} */ audience) => {
  const head = enc.encode(`${GS_GRANT_V}\n${audience}\n`);
  const out = new Uint8Array(head.length + body.length);
  out.set(head, 0);
  out.set(body, head.length);
  return out;
};

/**
 * The game server's half: a batch of `grants` for `audience` signed at `nowMs` - its body and signature - or null
 * with no key, an audience that is no name, a batch that is no batch or holds a grant that is none, or one past
 * GS_GRANT_MAX_BYTES.
 * @param {any[]} grants @param {CryptoKey|null} privateKey
 * @param {{ subtle: SubtleCrypto, nowMs: number, audience?: string | null }} env
 */
export async function sealGsGrants(grants, privateKey, { subtle, nowMs, audience = GS_GRANT_AUDIENCE_LIVE }) {
  const batch = { v: GS_GRANT_V, at: nowMs, grants };
  if (!privateKey || !AUDIENCE_RE.test(audience ?? '') || !gsGrantBatchValid(batch) || !grants.every(gsGrantValid))
    return null;
  const body = enc.encode(JSON.stringify(batch));
  if (body.length > GS_GRANT_MAX_BYTES) return null;
  const sig = new Uint8Array(
    await subtle.sign({ name: 'Ed25519' }, privateKey, signedBytes(body, /** @type {string} */ (audience))),
  );
  return { body, sig: _b64url.encode(sig) };
}

/**
 * The service's half: the batch, when its signature over this `audience` holds, it is a batch, and it is young
 * enough - or `{ error }`: gs-closed (no key or no audience here), gs-shape, gs-signature, gs-stale. Never throws.
 * @param {Uint8Array} body @param {unknown} sig64 @param {CryptoKey|null} publicKey
 * @param {{ subtle: SubtleCrypto, nowMs: number, audience?: string | null }} env
 */
export async function openGsGrants(body, sig64, publicKey, { subtle, nowMs, audience = GS_GRANT_AUDIENCE_LIVE }) {
  if (!publicKey || !AUDIENCE_RE.test(audience ?? '')) return { error: 'gs-closed' };
  if (!(body instanceof Uint8Array) || !body.length || body.length > GS_GRANT_MAX_BYTES) return { error: 'gs-shape' };
  const sig = typeof sig64 === 'string' ? _b64url.decode(sig64) : null;
  if (!sig || sig.length !== SIG_BYTES) return { error: 'gs-signature' };
  let good = false;
  try {
    good = await subtle.verify({ name: 'Ed25519' }, publicKey, sig, signedBytes(body, /** @type {string} */ (audience)));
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
