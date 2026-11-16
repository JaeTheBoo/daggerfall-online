// @ts-check
// Web push: telling an account's own browsers that something of theirs changed, when no page is open. The message
// is encrypted for the one browser that subscribed (RFC 8291, over RFC 8188's aes128gcm), and the push service is
// shown who sends it by a signed token (RFC 8292, VAPID). The service keeps a browser's subscription, and only
// sends to the push services browsers use.
import { toBase64Url, fromBase64Url } from './siteKeys.js';
import { siteUrl } from './siteSwitches.js';
import { switchOn, switchWarning } from './siteSwitches.js';

/** The push services a subscription may name. A subscription is a web address a browser hands over; the service posts to no other. */
export const PUSH_HOSTS = Object.freeze(['fcm.googleapis.com', 'updates.push.services.mozilla.com', 'web.push.apple.com']);
export const PUSH_HOST_TAILS = Object.freeze(['.notify.windows.com', '.push.apple.com']);
/** The browsers one account is told on, and the answered appeals one firing tells. */
export const PUSH_SUBS_MAX = 5;
export const PUSH_A_STEP = 3;
/** How long a push service keeps a message for a browser that is off, and how long a token stands, seconds. */
export const PUSH_TTL_S = 86400;
export const VAPID_TOKEN_S = 12 * 3600;
/** A send's wait, ms. */
export const PUSH_WAIT_MS = 8000;
/** The sends in a row a push service may fail for one browser before its subscription is forgotten. */
export const PUSH_FAILS_MAX = 5;

const utf8 = (/** @type {string} */ text) => new TextEncoder().encode(text);
const joined = (/** @type {Uint8Array[]} */ ...parts) => {
  const out = new Uint8Array(parts.reduce((sum, part) => sum + part.length, 0));
  let at = 0;
  for (const part of parts) {
    out.set(part, at);
    at += part.length;
  }
  return out;
};

/** Whether the service sends pushes: the `WEB_PUSH` switch, and the two halves of its key, each of its own size. @param {any} env */
export function pushOn(env) {
  if (!switchOn(env, 'WEB_PUSH')) return false;
  if (fromBase64Url(env?.VAPID_PUBLIC_KEY, 100)?.length === 65 && fromBase64Url(env?.VAPID_PRIVATE_KEY, 60)?.length === 32) return true;
  switchWarning('WEB_PUSH', 'it needs VAPID_PUBLIC_KEY (65 bytes, base64url) and the VAPID_PRIVATE_KEY secret (32 bytes, base64url)');
  return false;
}

/** The last pair of halves that was tried, and whether they are one pair. */
let tried = { halves: '', paired: Promise.resolve(false) };

/** Tests stand fresh isolates. */
export function _resetPushKeyForTests() {
  tried = { halves: '', paired: Promise.resolve(false) };
}

/**
 * Whether what the private half signs, the public half checks. A runtime may read a private half beside a public
 * half that is not its own without complaint, so reading the key proves nothing: a signature is made and checked.
 * @param {any} env @param {SubtleCrypto} subtle @returns {Promise<boolean>}
 */
async function halvesPair(env, subtle) {
  const point = fromBase64Url(env?.VAPID_PUBLIC_KEY, 100);
  if (point?.length !== 65) return false;
  try {
    const curve = { name: 'ECDSA', namedCurve: 'P-256' };
    const signs = await subtle.importKey('jwk', { ...publicJwk(point), d: String(env.VAPID_PRIVATE_KEY) }, curve, false, ['sign']);
    const checks = await subtle.importKey('jwk', publicJwk(point), curve, false, ['verify']);
    const words = utf8('the two halves of one key');
    const how = { name: 'ECDSA', hash: 'SHA-256' };
    return await subtle.verify(how, checks, await subtle.sign(how, signs, words), words);
  } catch {
    return false;
  }
}

/**
 * Whether the two halves of the key are one pair, tried once for the halves an isolate holds. Each half can be well
 * made and still be half of another pair; a token signed with such a key is refused by every push service.
 * @param {any} env @param {SubtleCrypto} subtle @returns {Promise<boolean>}
 */
export function pushKeyPaired(env, subtle) {
  if (!pushOn(env)) return Promise.resolve(false);
  const halves = `${env.VAPID_PUBLIC_KEY}.${env.VAPID_PRIVATE_KEY}`;
  if (tried.halves === halves) return tried.paired;
  const paired = halvesPair(env, subtle).then((pair) => {
    if (!pair) switchWarning('WEB_PUSH', 'VAPID_PUBLIC_KEY is not the public half of the VAPID_PRIVATE_KEY secret');
    return pair;
  });
  tried = { halves, paired };
  return paired;
}

/** Whether an address is a push service's. @param {unknown} endpoint */
export function pushEndpointOk(endpoint) {
  try {
    const url = new URL(String(endpoint));
    return url.protocol === 'https:' && String(endpoint).length <= 1024 && (PUSH_HOSTS.includes(url.hostname) || PUSH_HOST_TAILS.some((tail) => url.hostname.endsWith(tail)));
  } catch {
    return false;
  }
}

/** A P-256 public key's bytes as the key WebCrypto reads. */
const publicJwk = (/** @type {Uint8Array} */ point) => ({ kty: 'EC', crv: 'P-256', x: toBase64Url(point.subarray(1, 33)), y: toBase64Url(point.subarray(33, 65)) });

/**
 * Encrypt a message for one subscription (RFC 8291). `made` hands in the sender's one-use key pair and the salt, for
 * a pin that knows the answer; left out, both are drawn fresh, as every real send's are.
 * @param {{ p256dh: string, auth: string }} sub @param {Uint8Array} plain @param {SubtleCrypto} subtle
 * @param {{ pair?: { privateKey: CryptoKey, point: Uint8Array }, salt?: Uint8Array, rand?: (bytes: Uint8Array) => Uint8Array }} [made]
 * @returns {Promise<Uint8Array|null>} the body to post, or null for a subscription whose keys cannot be read
 */
export async function encryptPush(sub, plain, subtle, { pair, salt, rand = (bytes) => crypto.getRandomValues(bytes) } = {}) {
  const theirs = fromBase64Url(sub?.p256dh, 100);
  const auth = fromBase64Url(sub?.auth, 40);
  if (theirs?.length !== 65 || theirs[0] !== 4 || !auth || auth.length < 16) return null;
  try {
    let mine = pair;
    if (!mine) {
      const fresh = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'ECDH', namedCurve: 'P-256' }, true, ['deriveBits']));
      mine = { privateKey: fresh.privateKey, point: new Uint8Array(await subtle.exportKey('raw', fresh.publicKey)) };
    }
    const theirKey = await subtle.importKey('jwk', publicJwk(theirs), { name: 'ECDH', namedCurve: 'P-256' }, false, []);
    const shared = await subtle.importKey('raw', await subtle.deriveBits({ name: 'ECDH', public: theirKey }, mine.privateKey, 256), 'HKDF', false, ['deriveBits']);
    const keyInfo = joined(utf8('WebPush: info\0'), theirs, mine.point);
    const material = await subtle.importKey('raw', await subtle.deriveBits({ name: 'HKDF', hash: 'SHA-256', salt: auth, info: keyInfo }, shared, 256), 'HKDF', false, ['deriveBits']);
    const seed = salt ?? rand(new Uint8Array(16));
    const derive = (/** @type {string} */ info, /** @type {number} */ bits) => subtle.deriveBits({ name: 'HKDF', hash: 'SHA-256', salt: seed, info: utf8(info) }, material, bits);
    const key = await subtle.importKey('raw', await derive('Content-Encoding: aes128gcm\0', 128), 'AES-GCM', false, ['encrypt']);
    const nonce = new Uint8Array(await derive('Content-Encoding: nonce\0', 96));
    // one record: the message, then the mark that says it is the last
    const sealed = new Uint8Array(await subtle.encrypt({ name: 'AES-GCM', iv: nonce }, key, joined(plain, Uint8Array.of(2))));
    return joined(seed, Uint8Array.of(0, 0, 16, 0), Uint8Array.of(mine.point.length), mine.point, sealed);
  } catch {
    return null;
  }
}

/**
 * The token that tells a push service who sends: signed with the service's own key, good for half a day, for that
 * push service alone. Null where the key cannot be read.
 * @param {any} env @param {string} audience the push service's origin @param {number} nowS @param {SubtleCrypto} subtle
 */
export async function vapidToken(env, audience, nowS, subtle) {
  const point = fromBase64Url(env?.VAPID_PUBLIC_KEY, 100);
  if (point?.length !== 65) return null;
  try {
    const key = await subtle.importKey('jwk', { ...publicJwk(point), d: String(env.VAPID_PRIVATE_KEY) }, { name: 'ECDSA', namedCurve: 'P-256' }, false, ['sign']);
    const part = (/** @type {object} */ value) => toBase64Url(utf8(JSON.stringify(value)));
    const signed = `${part({ typ: 'JWT', alg: 'ES256' })}.${part({ aud: audience, exp: nowS + VAPID_TOKEN_S, sub: siteUrl(env) ?? 'https://daggerfallonline.com' })}`;
    return `${signed}.${toBase64Url(new Uint8Array(await subtle.sign({ name: 'ECDSA', hash: 'SHA-256' }, key, utf8(signed))))}`;
  } catch {
    return null;
  }
}

/** The status a send answers for a subscription that can never be sent to: counted as the browser's own failure. */
export const PUSH_UNSENDABLE = 400;

/**
 * Send one message to one subscription. Answers the push service's status: 0 where it could not be reached, or the
 * service's own key could not sign, and PUSH_UNSENDABLE for a subscription no send can ever reach (an address that
 * is no push service's, keys that cannot be read).
 * @param {any} env @param {{ endpoint: string, p256dh: string, auth: string }} sub @param {object} message
 * @param {{ subtle: SubtleCrypto, nowS: number, fetchFn?: (url: string, init?: any) => Promise<any> }} via
 */
export async function sendPush(env, sub, message, { subtle, nowS, fetchFn = (url, init) => globalThis.fetch(url, init) }) {
  if (!pushOn(env)) return 0;
  if (!pushEndpointOk(sub.endpoint)) return PUSH_UNSENDABLE;
  const body = await encryptPush(sub, utf8(JSON.stringify(message)), subtle);
  if (!body) return PUSH_UNSENDABLE;
  const token = await vapidToken(env, new URL(sub.endpoint).origin, nowS, subtle);
  if (!token) return 0;
  try {
    const answer = await fetchFn(sub.endpoint, {
      method: 'POST',
      headers: { 'content-encoding': 'aes128gcm', 'content-type': 'application/octet-stream', ttl: String(PUSH_TTL_S), authorization: `vapid t=${token}, k=${env.VAPID_PUBLIC_KEY}` },
      body,
      signal: AbortSignal.timeout(PUSH_WAIT_MS),
    });
    return answer.status;
  } catch {
    return 0;
  }
}

const hashOf = async (/** @type {SubtleCrypto} */ subtle, /** @type {string} */ text) => toBase64Url(new Uint8Array(await subtle.digest('SHA-256', utf8(text))));

/**
 * An account's push door: with nothing, whether push is on, the key a browser subscribes with, and how many of its
 * browsers are subscribed; with `sub`, a browser's subscription kept; with `remove`, one forgotten. An account that
 * already holds PUSH_SUBS_MAX is answered `push-full` for one more: nothing was kept, and the answer says so.
 * @param {any} ctx @param {any} env @param {any} player @param {{ sub?: any, remove?: unknown }} body
 */
export async function pushDoor(ctx, env, player, body) {
  const { db, nowS, subtle } = ctx;
  if (!(await pushKeyPaired(env, subtle))) return { on: false, key: null, count: 0 };
  if (typeof body?.remove === 'string') {
    await db.prepare('DELETE FROM push_subs WHERE endpoint_hash = ? AND player_id = ?').bind(await hashOf(subtle, body.remove), player.id).run();
  } else if (body?.sub) {
    const { endpoint, keys } = body.sub;
    const point = fromBase64Url(keys?.p256dh, 100);
    const auth = fromBase64Url(keys?.auth, 40);
    if (!pushEndpointOk(endpoint) || point?.length !== 65 || !auth || auth.length < 16) return { error: 'push-sub' };
    // a browser the account already keeps is kept again whatever the count; a new one only while it has room
    const kept = await db
      .prepare(
        `INSERT INTO push_subs (endpoint_hash, player_id, endpoint, p256dh, auth, made_at) SELECT ?1, ?2, ?3, ?4, ?5, ?6
         WHERE (SELECT COUNT(*) FROM push_subs WHERE player_id = ?2) < ?7 OR EXISTS (SELECT 1 FROM push_subs WHERE endpoint_hash = ?1 AND player_id = ?2)
         ON CONFLICT(endpoint_hash) DO UPDATE SET player_id = ?2, p256dh = ?4, auth = ?5, fails = 0`,
      )
      .bind(await hashOf(subtle, endpoint), player.id, endpoint, keys.p256dh, keys.auth, nowS, PUSH_SUBS_MAX)
      .run();
    if (!kept?.meta?.changes) return { error: 'push-full' };
  }
  const held = await db.prepare('SELECT COUNT(*) AS n FROM push_subs WHERE player_id = ?').bind(player.id).first();
  return { on: true, key: String(env.VAPID_PUBLIC_KEY), count: Number(held?.n ?? 0) };
}

/** Whether a send's status is the browser's own failure: a refusal of the request, but not of the service's token
 *  (401, 403), nor a push service that asks for less (429). One that is down or out of reach says nothing of it. */
export const pushFailCounts = (/** @type {number} */ status) => status >= 400 && status < 500 && status !== 401 && status !== 403 && status !== 429;

/**
 * Tell one account's browsers. A subscription its push service says is gone is deleted. One a send fails for by
 * the browser's own fault (`pushFailCounts`) is counted, and deleted at PUSH_FAILS_MAX fails in a row; a send that
 * gets through starts its count again. A push service that is down, out of reach, busy, or refuses the service's
 * own token counts against no browser. Answers how many were told.
 * @param {any} ctx @param {any} env @param {string} playerId @param {object} message @param {any} [fetchFn]
 */
export async function pushToAccount(ctx, env, playerId, message, fetchFn) {
  const { db } = ctx;
  const subs = (await db.prepare('SELECT endpoint_hash, endpoint, p256dh, auth, fails FROM push_subs WHERE player_id = ? LIMIT ?').bind(playerId, PUSH_SUBS_MAX).all())?.results ?? [];
  let told = 0;
  for (const sub of subs) {
    const status = await sendPush(env, sub, message, { subtle: ctx.subtle ?? crypto.subtle, nowS: ctx.nowS, ...(fetchFn ? { fetchFn } : {}) });
    const sent = status >= 200 && status < 300;
    const before = Number(sub.fails) || 0;
    let fails = before;
    if (sent) fails = 0;
    else if (pushFailCounts(status)) fails += 1;
    if (sent) told += 1;
    if (status === 404 || status === 410 || fails >= PUSH_FAILS_MAX) await db.prepare('DELETE FROM push_subs WHERE endpoint_hash = ?').bind(sub.endpoint_hash).run();
    else if (fails !== before) await db.prepare('UPDATE push_subs SET fails = ? WHERE endpoint_hash = ?').bind(fails, sub.endpoint_hash).run();
  }
  return told;
}

/**
 * The clock's step: an appeal that was answered is told to its account's browsers, once, a few a firing. Each appeal
 * is claimed before anything is sent, in a write only one firing wins, so a firing that runs long and the next one
 * never both tell of it. A telling that throws gives its claim back, so the notice is not lost: a later firing
 * tells it. The rest of the firing's appeals are still told, and the step then throws what it caught.
 * @param {any} ctx @param {any} env @param {any} [fetchFn]
 */
export async function pushAppealsStep(ctx, env, fetchFn) {
  if (!(await pushKeyPaired(env, ctx.subtle ?? crypto.subtle))) return 0;
  const rows = (await ctx.db.prepare('SELECT id, player_id FROM appeals WHERE pushed = 0 AND answered_at IS NOT NULL ORDER BY answered_at LIMIT ?').bind(PUSH_A_STEP).all())?.results ?? [];
  let told = 0;
  /** @type {unknown} */
  let failed = null;
  for (const row of rows) {
    const claimed = await ctx.db.prepare('UPDATE appeals SET pushed = 1 WHERE id = ? AND pushed = 0').bind(row.id).run();
    if (!claimed?.meta?.changes) continue;
    try {
      told += await pushToAccount(ctx, env, row.player_id, { kind: 'appeal-answered', url: `${siteUrl(env) ?? ''}/account/#privacy` }, fetchFn);
    } catch (err) {
      failed ??= err;
      await ctx.db.prepare('UPDATE appeals SET pushed = 0 WHERE id = ?').bind(row.id).run().catch(() => {});
    }
  }
  if (failed) throw failed;
  return told;
}
