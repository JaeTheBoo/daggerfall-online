// @ts-check
// A password already published in a breach is refused before it is set. The check asks a public list for every hash
// that starts with the same five characters as this password's, and looks for the rest among the answers: the
// password never leaves the service, and neither does its whole hash. A list that does not answer refuses nothing.
import { normalise } from './password.js';

/** The list, asked by a hash's first five characters. */
export const BREACH_RANGE_URL = 'https://api.pwnedpasswords.com/range/';
/** How long the list is waited for, milliseconds. */
export const BREACH_WAIT_MS = 1500;
/** The routes that set a password. */
export const PASSWORD_SET_ROUTES = new Set(['/v1/auth/register', '/v1/account/password', '/v1/auth/recover']);

/** Whether the service checks: the `PASSWORD_BREACH` switch, `on` or anything else. @param {any} env */
export const breachOn = (env) => String(env?.PASSWORD_BREACH ?? '').toLowerCase() === 'on';

/**
 * Whether `password` is on the list, in the form the service keeps it: the letters as they are stored, not as they
 * were typed. False where the list cannot be asked or does not answer in time.
 * @param {string} password
 * @param {{ subtle: SubtleCrypto, fetch: (url: string, init?: any) => Promise<any>, waitMs?: number }} via
 */
export async function passwordBreached(password, { subtle, fetch, waitMs = BREACH_WAIT_MS }) {
  try {
    const hash = new Uint8Array(await subtle.digest('SHA-1', new TextEncoder().encode(normalise(password))));
    let hex = '';
    for (const byte of hash) hex += byte.toString(16).padStart(2, '0');
    hex = hex.toUpperCase();
    const answer = await fetch(`${BREACH_RANGE_URL}${hex.slice(0, 5)}`, {
      headers: { 'add-padding': 'true', 'user-agent': 'account-service' },
      signal: globalThis.AbortSignal?.timeout?.(waitMs),
    });
    if (!answer?.ok) return false;
    const rest = hex.slice(5);
    for (const line of String(await answer.text()).split('\n')) {
      const [suffix, count] = line.trim().split(':');
      if (suffix === rest) return Number(count) > 0;
    }
    return false;
  } catch {
    return false;
  }
}

/**
 * The refusal for a request that sets a breached password: `password-breached`, or null.
 * @param {any} env @param {string} path @param {any} body
 * @param {{ subtle: SubtleCrypto, fetch: (url: string, init?: any) => Promise<any> }} via
 */
export async function breachRefusal(env, path, body, via) {
  if (!breachOn(env) || !PASSWORD_SET_ROUTES.has(path) || typeof body?.password !== 'string' || !body.password) return null;
  return (await passwordBreached(body.password, via)) ? 'password-breached' : null;
}
