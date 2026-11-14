// @ts-check
// The relay's pass for a seat on the game server. The relay binds each relay id to the secret of the page that first
// named it in a room, and the game server cannot see that binding. So the relay vouches for it: the account, the realm
// character, the room, the relay id and an expiry, sealed with an HMAC under GS_PASS_KEY, a secret only the relay and
// the game server hold. The game server names a seat by a pass that matches the seat's token and room and by nothing
// else, so no page can wear another player's name in its foes stream.
import { whoIdOf } from './wire.js';
/* global atob, btoa */

/** The relay welcome's field that carries the pass, beside the game server's address (`gs`). */
export const GS_PASS_FIELD = 'gp';
/** How long a pass stands. The page shows it again on each new socket to the game server while the room lasts, and
 *  asks the relay for the next GS_PASS_RENEW_S before it runs out, so a long stay keeps its name and its seat. A pass
 *  that leaks opens a seat in its room only this long, and only with a fresh token of its own account. */
export const GS_PASS_TTL_S = 7200;
/** The longest pass a reader takes, so a stranger's text is refused before any crypto. */
export const GS_PASS_MAX = 512;
/** The page asks the relay to seal its pass again (`gp`) when the game server names its seat nobody, and this long
 *  before the pass runs out. The relay answers one ask a socket in GS_PASS_ASK_MS, and the page waits as long. */
export const GS_PASS_RENEW_S = 3600;
export const GS_PASS_ASK_MS = 30_000;
/** The secret's form: 32 bytes as hex, as `openssl rand -hex 32` writes it. */
const KEY_RE = /^[0-9a-f]{64}$/i;
const B64U_RE = /^[A-Za-z0-9_-]+$/;
const SIG_BYTES = 32;

const enc = new TextEncoder();
const dec = new TextDecoder();

/** @param {Uint8Array} bytes */
function b64u(bytes) {
  let bin = '';
  for (const b of bytes) bin += String.fromCharCode(b);
  return btoa(bin).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

/** @param {string} text @returns {Uint8Array<ArrayBuffer>|null} */
function unb64u(text) {
  if (!B64U_RE.test(text)) return null;
  try {
    const bin = atob(text.replace(/-/g, '+').replace(/_/g, '/') + '='.repeat((4 - (text.length % 4)) % 4));
    const out = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
    return out;
  } catch {
    return null;
  }
}

/**
 * A relay welcome's pass, kept with the room it was sealed for, or null when the welcome carries none.
 * @param {any} welcome @param {unknown} room
 * @returns {{ room: string, pass: string }|null}
 */
export function gsPassOf(welcome, room) {
  const pass = welcome?.[GS_PASS_FIELD];
  return typeof pass === 'string' && pass.length <= GS_PASS_MAX && typeof room === 'string' ? { room, pass } : null;
}

/**
 * When a pass runs out, in seconds, as its body says, or null for text that is no pass. Unchecked: the page reads its
 * own pass only to ask for the next one in time, and the game server checks the seal.
 * @param {unknown} pass
 * @returns {number|null}
 */
export function gsPassExpiry(pass) {
  if (typeof pass !== 'string' || pass.length > GS_PASS_MAX) return null;
  const bytes = unb64u(pass.slice(0, Math.max(0, pass.indexOf('.'))));
  try {
    const fields = bytes ? JSON.parse(dec.decode(bytes)) : null;
    return Array.isArray(fields) && Number.isSafeInteger(fields[4]) ? fields[4] : null;
  } catch {
    return null;
  }
}

/**
 * The HMAC key for `secret`, 64 hex digits; null when it is unset or malformed.
 * @param {unknown} secret
 * @returns {Promise<CryptoKey|null>}
 */
export async function importGsPassKey(secret, subtle = globalThis.crypto.subtle) {
  const text = typeof secret === 'string' ? secret.trim() : '';
  if (!KEY_RE.test(text)) return null;
  const bytes = new Uint8Array(text.length / 2);
  for (let i = 0; i < bytes.length; i++) bytes[i] = parseInt(text.slice(i * 2, i * 2 + 2), 16);
  return subtle.importKey('raw', bytes, { name: 'HMAC', hash: 'SHA-256' }, false, ['sign', 'verify']);
}

/**
 * A pass for relay id `id` in `room`, for account `s` and realm character `ci` (null for none), standing until `e`,
 * in seconds.
 * @param {CryptoKey} key
 * @param {{ s: string, ci?: string|number|null, room: string, id: string, e: number }} fields
 */
export async function sealGsPass(key, { s, ci = null, room, id, e }, subtle = globalThis.crypto.subtle) {
  const body = b64u(enc.encode(JSON.stringify([s, ci ?? null, room, id, e])));
  const sig = new Uint8Array(await subtle.sign('HMAC', key, enc.encode(body)));
  return `${body}.${b64u(sig)}`;
}

/**
 * The relay id a pass vouches for, or null. A pass that is malformed, sealed under another key, past its expiry, or
 * for another account, realm character or room names nobody.
 * @param {CryptoKey|null} key
 * @param {unknown} pass
 * @param {{ s: string, ci?: string|number|null, room: string, nowS: number }} seat
 * @returns {Promise<string|null>}
 */
export async function openGsPass(key, pass, { s, ci = null, room, nowS }, subtle = globalThis.crypto.subtle) {
  if (!key || typeof pass !== 'string' || pass.length > GS_PASS_MAX) return null;
  const dot = pass.indexOf('.');
  if (dot <= 0 || dot !== pass.lastIndexOf('.')) return null;
  const body = pass.slice(0, dot);
  const sig = unb64u(pass.slice(dot + 1));
  if (!sig || sig.length !== SIG_BYTES) return null;
  if (!(await subtle.verify('HMAC', key, sig, enc.encode(body)))) return null;
  let f = null;
  try {
    const bytes = unb64u(body);
    f = bytes ? JSON.parse(dec.decode(bytes)) : null;
  } catch {
    f = null;
  }
  if (!Array.isArray(f) || f.length !== 5) return null;
  const [ps, pci, proom, pid, pe] = f;
  if (ps !== s || (pci ?? null) !== (ci ?? null) || proom !== room) return null;
  if (!Number.isSafeInteger(pe) || pe <= nowS) return null;
  return whoIdOf({ id: pid });
}
