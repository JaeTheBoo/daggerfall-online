// @ts-check
// The law of a herald card the relay hands the account service to post as the bot, with the Courier's map. Pure.
// A post: {v:"herald1", id, at, family, channel, card, pin}. `id` is the card's hash (heraldPostId), so a resent card is
// posted once; `channel` the channel's or thread's id; `card` heraldCard's webhook body; `pin` {lane, px?, py?, station?}
// where the map marks the event, or null for no map. Signed with the relay's receipt key (GATE_SIGNING_KEY) over
// "herald1\n" and the body, the staff feeds' way, so no other feed's bytes pass as a post; the service (heraldBot.js)
// proves it with GATE_PUBLIC_KEY.
import { _b64url, SIG_BYTES } from '../../src/net/identityToken.js';
import { HERALD_FAMILIES } from '../../src/net/herald/heraldCard.js';

export const HERALD_POST_V = 'herald1';
/** The service's door. */
export const HERALD_POST_PATH = '/v1/herald/post';
/** The header a post's signature rides. */
export const HERALD_POST_SIG_HEADER = 'x-relay-herald-sig';
/** The most bytes a post's body may be: a card is at most 6,000 characters of embed, and room. */
export const HERALD_POST_MAX_BYTES = 16 * 1024;
/** How old a post may be when it arrives, ms: the herald may owe a card for hours while Discord refuses it. */
export const HERALD_POST_AGE_MAX_MS = 24 * 3600_000;
/** How long the relay waits on the service, ms: the service draws the map and posts before it answers. */
export const HERALD_POST_MS = 8_000;
/** The highest theatre a pin may name. */
export const HERALD_LANE_MAX = 63;

const SNOWFLAKE_RE = /^\d{15,21}$/;
const ID_HEX_RE = /^[0-9a-f]{32}$/;
const isObj = (/** @type {unknown} */ value) => !!value && typeof value === 'object' && !Array.isArray(value);

/** A pin the map can place: a pixel, a Ketch station's city, or its theatre alone. @param {unknown} pin */
export function heraldPinOk(pin) {
  if (pin === null) return true;
  if (!isObj(pin)) return false;
  const at = /** @type {any} */ (pin);
  if (!Number.isSafeInteger(at.lane) || at.lane < 0 || at.lane > HERALD_LANE_MAX) return false;
  if ((at.px !== undefined || at.py !== undefined) && !(Number.isFinite(at.px) && Number.isFinite(at.py))) return false;
  const station = typeof at.station === 'string' && at.station.length > 0 && at.station.length <= 40;
  return at.station === undefined || station; // a theatre alone is ringed at its province
}

/** Whether a post is one this law takes. @param {any} post */
export function heraldPostValid(post) {
  if (!isObj(post) || post.v !== HERALD_POST_V || !ID_HEX_RE.test(String(post.id))) return false;
  if (!Number.isSafeInteger(post.at) || post.at <= 0) return false;
  if (!Object.hasOwn(HERALD_FAMILIES, post.family) || !SNOWFLAKE_RE.test(String(post.channel))) return false;
  const card = post.card;
  if (!isObj(card) || !Array.isArray(card.embeds) || card.embeds.length !== 1 || !isObj(card.embeds[0])) return false;
  if (card.content !== undefined && typeof card.content !== 'string') return false;
  return heraldPinOk(post.pin ?? null);
}

/** A card's id: its family and body hashed, so the same card sent again is the same post. */
export async function heraldPostId(/** @type {string} */ family, /** @type {any} */ card, { subtle }) {
  const bytes = new TextEncoder().encode(`${family}\n${JSON.stringify(card)}`);
  const hash = new Uint8Array(await subtle.digest('SHA-256', bytes));
  return [...hash.slice(0, 16)].map((b) => b.toString(16).padStart(2, '0')).join('');
}

const enc = new TextEncoder();
/** The bytes a post's signature signs: the law's word, then the body. @param {Uint8Array} body */
const signedBytes = (body) => {
  const word = enc.encode(`${HERALD_POST_V}\n`);
  const out = new Uint8Array(word.length + body.length);
  out.set(word, 0);
  out.set(body, word.length);
  return out;
};

/**
 * THE RELAY'S HALF: a post's body and signature, or null with no key, a post the law refuses, or one too big.
 * @param {any} post @param {CryptoKey|null} privateKey @param {{ subtle: SubtleCrypto }} io
 */
export async function sealHeraldPost(post, privateKey, { subtle }) {
  if (!privateKey || !heraldPostValid(post)) return null;
  const body = enc.encode(JSON.stringify(post));
  if (body.length > HERALD_POST_MAX_BYTES) return null;
  const sig = new Uint8Array(await subtle.sign({ name: 'Ed25519' }, privateKey, signedBytes(body)));
  return { body, sig: _b64url.encode(sig) };
}

/**
 * THE SERVICE'S HALF: the post, when its signature holds and it is one, young enough - or `{ error }` (herald-closed:
 * no relay key; herald-shape; herald-signature; herald-stale). Never throws.
 * @param {Uint8Array} body @param {unknown} sig64 @param {CryptoKey|null} publicKey @param {{ subtle: SubtleCrypto, nowMs: number }} io
 */
export async function openHeraldPost(body, sig64, publicKey, { subtle, nowMs }) {
  if (!publicKey) return { error: 'herald-closed' };
  if (!(body instanceof Uint8Array) || !body.length || body.length > HERALD_POST_MAX_BYTES)
    return { error: 'herald-shape' };
  const sig = typeof sig64 === 'string' ? _b64url.decode(sig64) : null;
  if (!sig || sig.length !== SIG_BYTES) return { error: 'herald-signature' };
  let good = false;
  try {
    good = await subtle.verify({ name: 'Ed25519' }, publicKey, sig, signedBytes(body));
  } catch {
    good = false;
  }
  if (!good) return { error: 'herald-signature' };
  let post;
  try {
    post = JSON.parse(new TextDecoder().decode(body));
  } catch {
    return { error: 'herald-shape' };
  }
  if (!heraldPostValid(post)) return { error: 'herald-shape' };
  if (Math.abs(nowMs - post.at) > HERALD_POST_AGE_MAX_MS) return { error: 'herald-stale' };
  return { ok: true, post };
}
