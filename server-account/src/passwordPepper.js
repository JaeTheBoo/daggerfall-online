// @ts-check
/* global atob */
// A SECRET OVER EVERY PASSWORD HASH. A stored hash is sealed with HMAC-SHA-256 under a secret that lives only in the
// Worker's configuration, so a copy of the database alone holds nothing a password can be guessed against. The form
// names its secret: pbkdf2-sha256-hmac$<kid>$<iterations>$<salt b64>$<mac b64>, `kid` its short name
// (`PASSWORD_PEPPER = "<kid>:<secret>"`). So a secret can be replaced: a row sealed under the old one
// (`PASSWORD_PEPPER_OLD`) still opens, and is sealed under the new at its owner's next sign-in. With no secret set,
// nothing is sealed and every row reads as it always did. Recovery codes are random and are not sealed.
import { hashPassword, verifyPassword as verifyPlain, needsRehash as plainStale, parseStored, timingSafeEqual, normalise, PBKDF2_ITERS, SALT_BYTES, DERIVED_BITS, ALG } from './password.js';

/** A sealed row's first word. */
export const SEALED_ALG = `${ALG}-hmac`;
/** A secret's name: short, plain. */
export const PEPPER_KID_RE = /^[a-z0-9]{1,8}$/;
/** The fewest characters a secret may have. */
export const PEPPER_MIN_CHARS = 32;
/** How many unsealed rows one pass of the clock seals. */
export const SEAL_PAGE = 40;

const encoder = new TextEncoder();
const base64 = (/** @type {Uint8Array} */ bytes) => {
  let text = '';
  for (const byte of bytes) text += String.fromCharCode(byte);
  return btoa(text);
};
const unbase64 = (/** @type {string} */ text) => {
  try {
    const raw = atob(text);
    const out = new Uint8Array(raw.length);
    for (let i = 0; i < raw.length; i++) out[i] = raw.charCodeAt(i);
    return out;
  } catch {
    return null;
  }
};

/**
 * A configured secret, read: `{ kid, secret }`, or null for one that is unset or malformed. White space round the
 * value is not part of it: a secret pasted with a line's end after it is the secret all the same.
 * @param {unknown} value
 */
export function readPepper(value) {
  if (typeof value !== 'string') return null;
  const text = value.trim();
  const cut = text.indexOf(':');
  const kid = text.slice(0, cut);
  const secret = text.slice(cut + 1);
  return cut > 0 && PEPPER_KID_RE.test(kid) && secret.length >= PEPPER_MIN_CHARS ? { kid, secret } : null;
}

/** The secrets this isolate holds: the one new rows are sealed under, and every one a row may open under. */
let held = { current: /** @type {{ kid: string, secret: string }|null} */ (null), byKid: /** @type {Map<string, string>} */ (new Map()) };
/** @type {Map<string, Promise<CryptoKey>>} */
const keys = new Map();
let warned = '';
let unread = '';
/** The mark, in `unread`, that two secrets under one name were said. */
const SAME_NAME = 'one-name-twice';

/**
 * Take the service's secrets from its configuration. Called at the top of every request and firing: the
 * configuration is the same for an isolate's whole life, so this settles once.
 * @param {any} env
 */
export function usePeppers(env) {
  const current = readPepper(env?.PASSWORD_PEPPER);
  let old = readPepper(env?.PASSWORD_PEPPER_OLD);
  // A secret that is set and cannot be read seals nothing. That is said once, loudly: silence reads as sealed.
  for (const [name, read] of /** @type {Array<[string, any]>} */ ([['PASSWORD_PEPPER', current], ['PASSWORD_PEPPER_OLD', old]])) {
    if (!env?.[name] || read || unread.includes(name)) continue;
    unread += ` ${name}`;
    console.error(`[password] ${name} is set and cannot be read: it is <name>:<secret>, the name lower case, the secret ${PEPPER_MIN_CHARS} characters or more. Nothing is sealed under it.`);
  }
  // A row names its secret by the name alone, so two secrets under one name cannot both be held: the rows sealed
  // under the older one would be checked against the newer and open for nobody. The older is not read at all.
  if (old && current && old.kid === current.kid && old.secret !== current.secret) {
    if (!unread.includes(SAME_NAME)) {
      unread += ` ${SAME_NAME}`;
      console.error(`[password] PASSWORD_PEPPER_OLD has the name of PASSWORD_PEPPER ("${current.kid}") and another secret. A name is used once: give the new secret a new name. Rows sealed under the old secret open for nobody until then.`);
    }
    old = null;
  }
  const byKid = new Map();
  if (old) byKid.set(old.kid, old.secret);
  if (current) byKid.set(current.kid, current.secret);
  if (held.current?.kid !== current?.kid || held.current?.secret !== current?.secret || held.byKid.size !== byKid.size) keys.clear();
  held = { current, byKid };
}

/** The name of the secret new rows are sealed under, or null where none is set. */
export const currentPepperKid = () => held.current?.kid ?? null;

/** Tests stand fresh isolates. */
export function _resetPeppersForTests() {
  held = { current: null, byKid: new Map() };
  keys.clear();
  warned = '';
  unread = '';
}

/** The HMAC key of the secret named `kid`, or null where the service does not hold it. */
function keyOf(/** @type {string} */ kid, /** @type {SubtleCrypto} */ subtle) {
  const secret = held.byKid.get(kid);
  if (!secret) return null;
  let key = keys.get(kid);
  if (!key) {
    key = subtle.importKey('raw', encoder.encode(secret), { name: 'HMAC', hash: 'SHA-256' }, false, ['sign']);
    keys.set(kid, key);
  }
  return key;
}

/** A sealed row, taken apart, or null for anything that is not one. @param {unknown} stored */
export function parseSealed(stored) {
  if (typeof stored !== 'string') return null;
  const parts = stored.split('$');
  if (parts.length !== 5 || parts[0] !== SEALED_ALG || !PEPPER_KID_RE.test(parts[1])) return null;
  const iters = Number(parts[2]);
  if (!Number.isSafeInteger(iters) || iters < 1000 || iters > 10_000_000) return null;
  const salt = unbase64(parts[3]);
  const mac = unbase64(parts[4]);
  if (!salt || !mac || salt.length !== SALT_BYTES || mac.length !== 32) return null;
  return { kid: parts[1], iters, salt, mac };
}

/**
 * An unsealed row sealed under the current secret, or the row as it is where no secret is set or the row is not one
 * this can seal. The password is not needed: the seal is laid over the hash the row already holds.
 * @param {string} stored @param {SubtleCrypto} subtle
 */
export async function sealStored(stored, subtle) {
  const parsed = parseStored(stored);
  const kid = held.current?.kid;
  const key = kid ? keyOf(kid, subtle) : null;
  if (!parsed || !kid || !key) return stored;
  const mac = new Uint8Array(await subtle.sign('HMAC', await key, parsed.hash));
  return `${SEALED_ALG}$${kid}$${parsed.iters}$${base64(parsed.salt)}$${base64(mac)}`;
}

/**
 * Hash a password for storing: derived as ever, then sealed where a secret is set.
 * @param {string} password @param {{ subtle: SubtleCrypto, rand: (bytes: Uint8Array) => void }} ctx @param {number} [iters]
 */
export async function sealPassword(password, ctx, iters = PBKDF2_ITERS) {
  return sealStored(await hashPassword(password, ctx, iters), ctx.subtle);
}

/**
 * VERIFY a password against a stored row, sealed or not. The derivation is always done, so a row that cannot be
 * opened costs what one that can does. A sealed row whose secret the service does not hold opens for nobody.
 * @param {unknown} password @param {unknown} stored @param {{ subtle: SubtleCrypto }} ctx @param {number} [throwawayIters]
 */
export async function verifyPassword(password, stored, { subtle }, throwawayIters = PBKDF2_ITERS) {
  const sealed = parseSealed(stored);
  if (!sealed) return verifyPlain(password, stored, { subtle }, throwawayIters);
  const base = await subtle.importKey('raw', encoder.encode(normalise(password)), 'PBKDF2', false, ['deriveBits']);
  const derived = new Uint8Array(await subtle.deriveBits({ name: 'PBKDF2', hash: 'SHA-256', salt: sealed.salt, iterations: sealed.iters }, base, DERIVED_BITS));
  const key = keyOf(sealed.kid, subtle);
  if (!key) {
    if (warned !== sealed.kid) console.warn(`[password] a row is sealed under "${sealed.kid}", a secret this service does not hold - it opens for nobody`);
    warned = sealed.kid;
    return false;
  }
  const mac = new Uint8Array(await subtle.sign('HMAC', await key, derived));
  return timingSafeEqual(mac, sealed.mac);
}

/**
 * Should this row be written again on its owner's next correct sign-in? Yes for an older cost, for an unsealed row
 * while a secret is set, and for a row sealed under any secret but the current one. A sealed row is left as it is
 * while the service holds no current secret: written again then, it would lose its seal.
 * @param {unknown} stored @param {number} [iters]
 */
export function needsRehash(stored, iters = PBKDF2_ITERS) {
  const sealed = parseSealed(stored);
  if (sealed) return !!held.current && (sealed.kid !== held.current.kid || sealed.iters < iters);
  return !!held.current || plainStale(stored, iters);
}

/**
 * THE CLOCK'S PASS: the rows no sign-in has sealed yet, a page at a time, from where the last pass stopped. Each
 * write is guarded on the row still holding the hash that was read, so a password changed meanwhile is never
 * overwritten. `cursor` is the last row id done; the answer's `cursor` is where to go on, and `done` says the table's
 * end was reached. Nothing runs where no secret is set.
 * @param {any} db @param {SubtleCrypto} subtle @param {number} cursor @param {number} [page]
 */
export async function sealUnsealedRows(db, subtle, cursor, page = SEAL_PAGE) {
  if (!held.current) return { sealed: 0, cursor, done: true };
  const rows = (await db.prepare('SELECT rowid AS at, id, password FROM players WHERE rowid > ?1 AND password IS NOT NULL ORDER BY rowid LIMIT ?2').bind(cursor, page).all())?.results ?? [];
  let sealed = 0;
  let last = cursor;
  for (const row of rows) {
    last = Number(row.at);
    if (!parseStored(row.password)) continue;
    const next = await sealStored(row.password, subtle);
    if (next === row.password) continue;
    const wrote = await db.prepare('UPDATE players SET password = ?1 WHERE id = ?2 AND password = ?3').bind(next, row.id, row.password).run();
    sealed += Number(wrote?.meta?.changes ?? 0);
  }
  return { sealed, cursor: last, done: rows.length < page };
}
