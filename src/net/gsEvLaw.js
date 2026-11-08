// @ts-check
// The game server's events for the characters' homes: what it saw a seated realm character do (a loot take, the skill
// uses its rooms counted, a kill it credited, a death it called), signed for the relay's door, which hands each event
// to its character's home (server/src/characterHome.js). Pure: the game server's feed (game-server/src/homeFeed.js) and
// the relay both import it.
//
// A batch is signed with the game server's grant key over "gs-ev1\n", the environment and "\n", then the body. A grant
// batch is signed over "gs-grant1", so neither passes for the other. Each event carries its producer's sequence, and a
// home applies an event only past the last sequence it applied from that producer, so a batch sent twice applies once.
import { _b64url, SIG_BYTES, REALM_CHARACTER_RE } from './identityToken.js';
import { GS_GRANT_AUDIENCE_LIVE } from './gsGrantLaw.js';
import { ownEventValid } from './realm/ownedFields.js';

/** The only version this file writes or reads. */
export const GS_EV_V = 'gs-ev1';
/** The relay's door, and the header the batch's signature rides. */
export const GS_EV_PATH = '/v1/gs/ev';
export const GS_EV_SIG_HEADER = 'x-gs-ev-sig';
/** The most events one batch holds. */
export const GS_EV_BATCH_MAX = 128;
/** The most bytes one event may be, a looted piece and all; the game server drops an event past it. */
export const GS_EV_ITEM_MAX_BYTES = 8 * 1024;
/** The most bytes a batch's body may be. */
export const GS_EV_MAX_BYTES = 256 * 1024;
/** How old a batch may be when it arrives, ms. The game server signs each try afresh, so only a replay is this old. */
export const GS_EV_AGE_MAX_MS = 10 * 60_000;
/** A producer's name: a game server's feed mints one and keeps it with its queue. */
export const GS_EV_PRODUCER_RE = /^[a-f0-9]{16}$/;
const AUDIENCE_RE = /^[a-z0-9-]{1,32}$/;

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const seqOk = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) > 0;

/** Whether one event is one: its sequence, its realm character and what it says (ownedFields.js ownEventValid). @param {any} ev */
export const gsEvValid = (ev) =>
  record(ev) && seqOk(ev.s) && typeof ev.ci === 'string' && REALM_CHARACTER_RE.test(ev.ci) && ownEventValid(ev);

/** Whether a parsed batch is one: its version, its signing time, its producer, and 1 to GS_EV_BATCH_MAX events whose
 *  sequences rise. The door judges each event alone, so one bad event costs itself and never its batch. @param {any} batch */
export function gsEvBatchValid(batch) {
  if (!record(batch) || batch.v !== GS_EV_V || !seqOk(batch.at)) return false;
  if (typeof batch.p !== 'string' || !GS_EV_PRODUCER_RE.test(batch.p)) return false;
  const list = batch.evs;
  if (!Array.isArray(list) || list.length < 1 || list.length > GS_EV_BATCH_MAX) return false;
  for (let i = 0; i < list.length; i++) if (!seqOk(list[i]?.s) || (i > 0 && list[i].s <= list[i - 1].s)) return false;
  return true;
}

const enc = new TextEncoder();
const signedBytes = (/** @type {Uint8Array} */ body, /** @type {string} */ audience) => {
  const head = enc.encode(`${GS_EV_V}\n${audience}\n`);
  const out = new Uint8Array(head.length + body.length);
  out.set(head, 0);
  out.set(body, head.length);
  return out;
};

/**
 * The game server's half: `evs` from `producer` for `audience`, signed at `nowMs` (its body and signature), or null
 * with no key, an audience that is no name, a batch that is no batch or holds an event that is none, or one past
 * GS_EV_MAX_BYTES.
 * @param {any[]} evs @param {CryptoKey|null} privateKey
 * @param {{ subtle: SubtleCrypto, nowMs: number, producer: string, audience?: string | null }} env
 */
export async function sealGsEvs(evs, privateKey, { subtle, nowMs, producer, audience = GS_GRANT_AUDIENCE_LIVE }) {
  const batch = { v: GS_EV_V, at: nowMs, p: producer, evs };
  if (!privateKey || !AUDIENCE_RE.test(audience ?? '') || !gsEvBatchValid(batch) || !evs.every(gsEvValid)) return null;
  const body = enc.encode(JSON.stringify(batch));
  if (body.length > GS_EV_MAX_BYTES) return null;
  const sig = new Uint8Array(await subtle.sign({ name: 'Ed25519' }, privateKey, signedBytes(body, /** @type {string} */ (audience))));
  return { body, sig: _b64url.encode(sig) };
}

/**
 * The relay's half: the batch, when its signature over this `audience` holds, it is a batch, and it is young enough;
 * else `{ error }`: gs-closed (no key or no audience here), gs-shape, gs-signature, gs-stale. Never throws.
 * @param {Uint8Array} body @param {unknown} sig64 @param {CryptoKey|null} publicKey
 * @param {{ subtle: SubtleCrypto, nowMs: number, audience?: string | null }} env
 */
export async function openGsEvs(body, sig64, publicKey, { subtle, nowMs, audience = GS_GRANT_AUDIENCE_LIVE }) {
  if (!publicKey || !AUDIENCE_RE.test(audience ?? '')) return { error: 'gs-closed' };
  if (!(body instanceof Uint8Array) || !body.length || body.length > GS_EV_MAX_BYTES) return { error: 'gs-shape' };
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
  if (!gsEvBatchValid(batch)) return { error: 'gs-shape' };
  if (Math.abs(nowMs - batch.at) > GS_EV_AGE_MAX_MS) return { error: 'gs-stale' };
  return { ok: true, batch };
}
