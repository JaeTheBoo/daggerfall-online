// @ts-check
// The proof of work a new account pays (src/net/admitProof.js is the law both ends read). The service marks each
// challenge with a key of its own, so it keeps nothing until one is spent; a spent one is kept until it would have
// lapsed, so one proof makes one account. Each account an address makes in an hour doubles the work of its next, up
// to a few doublings: an address many people share (a school, a carrier) is slowed and never priced out.
import { readChallenge, proofAnswers, PROOF_BITS_DEFAULT, PROOF_BITS_MIN, PROOF_BITS_MAX, PROOF_TTL_S } from '../../src/net/admitProof.js';
import { siteKey, toBase64Url, fromBase64Url } from './siteKeys.js';
import { switchOn, switchWarning, settingSet } from './siteSwitches.js';

/** The use the challenge key is drawn for. */
export const PROOF_KEY_INFO = 'dfo-admit-proof-v1';
/** The window an address's accounts are counted in, seconds. */
export const PROOF_MADE_WINDOW_S = 3600;

/** The most bits an address's own accounts add to the base: sixteen times the work, and no more. */
export const PROOF_STEP_MAX = 4;

/** Whether the service asks a proof: the `ADMIT_PROOF` switch, and the identity key its challenges are marked with. @param {any} env */
export function proofOn(env) {
  if (!switchOn(env, 'ADMIT_PROOF')) return false;
  if (settingSet(env, 'IDENTITY_PRIVATE_KEY')) return true;
  switchWarning('ADMIT_PROOF', 'the service has no IDENTITY_PRIVATE_KEY to mark a challenge with');
  return false;
}

/**
 * The bits asked of an address that has made `made` accounts this hour: the service's base, one more for each, up to
 * PROOF_STEP_MAX more. @param {any} env @param {number} made
 */
export function proofBitsFor(env, made) {
  const named = Number(env?.ADMIT_PROOF_BITS);
  const base = Number.isInteger(named) && named >= PROOF_BITS_MIN && named <= PROOF_BITS_MAX ? named : PROOF_BITS_DEFAULT;
  return Math.min(PROOF_BITS_MAX, base + Math.min(PROOF_STEP_MAX, Math.max(0, Math.floor(made) || 0)));
}

/**
 * How long a challenge of `bits` is good for, seconds. Harder work is given longer: the life grows with each bit past
 * the base and is twice as long at the most bits an address is asked, so a slow device finishes what it was handed.
 * @param {any} env @param {number} bits
 */
export function proofLifeFor(env, bits) {
  const step = Math.min(PROOF_STEP_MAX, Math.max(0, Math.floor(bits) - proofBitsFor(env, 0)));
  return PROOF_TTL_S + Math.floor((PROOF_TTL_S * step) / PROOF_STEP_MAX);
}

/**
 * The block an address's accounts are counted in: the address itself, or for an IPv6 address the /64 it sits in,
 * every address of which one host may use. @param {unknown} address
 */
export function addressBlock(address) {
  const text = String(address ?? '').toLowerCase();
  if (!text.includes(':') || text.includes('.')) return text;
  const [head, tail] = text.split('::');
  const left = head ? head.split(':') : [];
  const right = tail ? tail.split(':') : [];
  const groups = tail === undefined ? left : [...left, ...Array(Math.max(0, 8 - left.length - right.length)).fill('0'), ...right];
  return `${groups.slice(0, 4).map((group) => group.replace(/^0+(?=.)/, '')).join(':')}::/64`;
}

const madeKey = (/** @type {string} */ address) => `made:${addressBlock(address)}`;
const windowStart = (/** @type {number} */ nowS) => Math.floor(nowS / PROOF_MADE_WINDOW_S) * PROOF_MADE_WINDOW_S;

/** The accounts `address` has made in the hour that is open. @param {any} db @param {string} address @param {number} nowS */
async function madeBy(db, address, nowS) {
  const row = await db.prepare('SELECT count, window_start FROM rate_limits WHERE key = ?').bind(madeKey(address)).first();
  return row && row.window_start >= windowStart(nowS) ? Number(row.count) || 0 : 0;
}

/** What the mark is over: the challenge's three parts and the block of the address it was handed to. */
const markedText = (/** @type {string} */ signed, /** @type {string} */ address) => new TextEncoder().encode(`${signed}|${addressBlock(address)}`);

/**
 * A challenge for `address`: `{ challenge, bits, expires, life }`, or `{ off: true }` where the service asks none.
 * `life` is how long the challenge is good for, in whole seconds: a device counts it from when it began, and so
 * never has to agree with the service about what the time is.
 * @param {{ db: any, nowS: number, subtle: SubtleCrypto, rand: (bytes: Uint8Array) => Uint8Array }} ctx @param {any} env @param {string} address
 */
export async function mintChallenge(ctx, env, address) {
  const key = proofOn(env) ? await siteKey(env, ctx.subtle, PROOF_KEY_INFO) : null;
  if (!key) return { off: true };
  const bits = proofBitsFor(env, await madeBy(ctx.db, address, ctx.nowS));
  const life = proofLifeFor(env, bits);
  const expires = ctx.nowS + life;
  const signed = `${toBase64Url(ctx.rand(new Uint8Array(16)))}.${bits}.${expires}`;
  const mark = new Uint8Array(await ctx.subtle.sign('HMAC', key, markedText(signed, address)));
  return { challenge: `${signed}.${toBase64Url(mark)}`, bits, expires, life };
}

/**
 * Spend the proof a request to make an account carries. Null when the account may be made; else `proof-needed`,
 * `proof-bad` (not this service's, lapsed, another block's or unanswered), `proof-weak` (fewer bits than the
 * address owes now) or `proof-spent`. The address's count is raised first and read back from that one write, so
 * proofs sent at once are each weighed against their own place in the line; a refused one gives its place back.
 * @param {{ db: any, nowS: number, subtle: SubtleCrypto }} ctx @param {any} env @param {string} address @param {any} proof
 * @returns {Promise<string|null>}
 */
export async function spendProof(ctx, env, address, proof) {
  const key = proofOn(env) ? await siteKey(env, ctx.subtle, PROOF_KEY_INFO) : null;
  if (!key) return null;
  if (!proof || typeof proof !== 'object') return 'proof-needed';
  const read = readChallenge(proof.challenge);
  if (!read) return 'proof-bad';
  if (read.expires <= ctx.nowS || read.expires > ctx.nowS + proofLifeFor(env, read.bits)) return 'proof-bad';
  const mark = fromBase64Url(read.mark, 64);
  if (!mark || !(await ctx.subtle.verify('HMAC', key, mark, markedText(read.signed, address)))) return 'proof-bad';
  if (!proofAnswers(proof.challenge, proof.nonce)) return 'proof-bad';
  const placed = await ctx.db
    .prepare(
      `INSERT INTO rate_limits (key, window_start, count) VALUES (?, ?, 1)
       ON CONFLICT(key) DO UPDATE SET
         count = CASE WHEN rate_limits.window_start >= excluded.window_start THEN rate_limits.count + 1 ELSE 1 END,
         window_start = MAX(rate_limits.window_start, excluded.window_start)
       RETURNING count`,
    )
    .bind(madeKey(address), windowStart(ctx.nowS))
    .first();
  const before = Math.max(0, (Number(placed?.count) || 1) - 1);
  const refused = async (/** @type {string} */ word) => {
    await ctx.db.prepare('UPDATE rate_limits SET count = count - 1 WHERE key = ? AND window_start = ? AND count > 0').bind(madeKey(address), windowStart(ctx.nowS)).run();
    return word;
  };
  if (read.bits < proofBitsFor(env, before)) return refused('proof-weak');
  const spent = await ctx.db.prepare('INSERT OR IGNORE INTO auth_proofs (id, expires_at) VALUES (?, ?)').bind(read.id, read.expires).run();
  return spent?.meta?.changes ? null : refused('proof-spent');
}

/** Forget the spent proofs whose challenges have lapsed, a page at a time. Answers how many went. @param {any} db @param {number} nowS @param {number} page */
export async function sweepProofs(db, nowS, page) {
  const gone = await db
    .prepare('DELETE FROM auth_proofs WHERE id IN (SELECT id FROM auth_proofs WHERE expires_at < ? LIMIT ?)')
    .bind(nowS, page)
    .run();
  return gone?.meta?.changes ?? 0;
}
