// @ts-check
// The panel's calls to the account service. Every staff route is a POST of JSON, with the staff session in a header
// of its own; an answer is `{ ok, data }` or `{ ok: false, error, status }`, and a failure is never a throw.
import { STAFF_SESSION_KEY } from '../../src/net/staffBridge.js';

// The account service the panel asks: the game's own, and no other. The game lets a device name another service;
// the panel does not, because whatever that named would be handed a staff sign-in. The page's own policy
// (index.html) lets it connect to this address and to the game's relay, and nowhere else.
export const ACCOUNT_SERVICE = 'https://daggerfall-accounts.mackcothran.workers.dev';
/** The header a staff session rides in (server-account/src/staff.js STAFF_SESSION_HEADER). */
export const SESSION_HEADER = 'x-staff-session';
/** Where the panel keeps its session for this tab: the key it takes out while it opens a tab, and that a game tab drops from a copy. */
export const SESSION_KEY = STAFF_SESSION_KEY;
/** What a sign-out says when the service was not reached (server-account/src/staff.js STAFF_IDLE_S, in minutes). */
export const NOT_TOLD = 'The service was not told. This session ends by itself after 30 minutes without use.';
/** How long a call is given, ms. */
export const CALL_MS = 20_000;

/** What each refusal means, in a sentence staff can act on. A word not here is shown as it is. */
export const REFUSALS = Object.freeze({
  offline: 'The service could not be reached. Check the connection.',
  server: 'The service had a problem. Try again.',
  rate: 'Too many requests. Wait a minute.',
  body: 'The service did not accept those fields.',
  maintenance: 'The servers are down for maintenance.',
  'staff-login': 'That handle, password or device key was not accepted.',
  'staff-key': 'This browser\'s key is no longer accepted.',
  'key-taken': 'That device key is already enrolled for another account.',
  'staff-session': 'Your staff session has ended. Sign in again.',
  'staff-admin': 'Only an Admin can do that.',
  'staff-owner': 'Only an owner can do that.',
  'staff-self': 'You cannot do that to your own account.',
  'staff-keys-full': 'This account holds the most device keys it can. Forget one first.',
  'staff-banned': 'This account is banned.',
  'staff-claimed': 'Another staff member holds this case.',
  'staff-one-case': 'A Moderator holds one case at a time. Release yours first.',
  'no-case': 'That case is closed or does not exist.',
  'no-player': 'No such player.',
  'no-appeal': 'That appeal is answered or does not exist.',
  'appeal-own': 'You made this decision, so another staff member must uphold it. You may grant the appeal.',
  'admin-sanction': 'An Admin made this sanction, so an Admin must lift it.',
  'not-banned': 'That account is not banned.',
  'not-moderator': 'This account has no moderator rights.',
  protected: 'That account is staff and cannot be sanctioned here.',
  'bad-minutes': 'That is not a number of minutes the service takes.',
  'bad-days': 'That is not a number of days the service takes.',
});

/** The sentence for a refusal. @param {{ error?: string }|string} refused */
export const refusalText = (refused) => {
  const word = typeof refused === 'string' ? refused : (refused?.error ?? 'server');
  return /** @type {Record<string, string>} */ (REFUSALS)[word] ?? `Refused: ${word}.`;
};

/**
 * @typedef {{ ok: boolean, data?: any, error?: string, status?: number }} StaffAnswer
 * @typedef {{ token: string, handle: string, role: string, owner: boolean, expiresAt: number, keyId?: string }} StaffSession
 */

/**
 * The panel's door to the service. `session()` is the session this tab holds, or null; `call(path, body)` asks a
 * staff route with it. A session the service no longer knows is dropped, and `onEnded` is told.
 * @param {{ fetch?: typeof fetch, base?: string, storage?: any, onEnded?: () => void }} [io]
 */
export function createStaffApi({ fetch: ask = globalThis.fetch.bind(globalThis), base = ACCOUNT_SERVICE, storage = null, onEnded = () => {} } = {}) {
  /** @type {StaffSession|null} */
  let held = null;
  try {
    const kept = JSON.parse(storage?.getItem?.(SESSION_KEY) ?? 'null');
    if (kept && typeof kept.token === 'string' && kept.expiresAt * 1000 > Date.now()) held = kept;
  } catch {
    held = null;
  }
  const keep = (/** @type {StaffSession|null} */ session) => {
    held = session;
    try {
      if (session) storage?.setItem?.(SESSION_KEY, JSON.stringify(session));
      else storage?.removeItem?.(SESSION_KEY);
    } catch {
      /* a tab with no storage keeps its session in memory */
    }
  };

  /** @param {string} path @param {object} [body] @param {{ token?: string|null }} [how] @returns {Promise<StaffAnswer>} */
  const post = async (path, body = {}, { token = held?.token ?? null } = {}) => {
    let answer;
    try {
      answer = await ask(`${base}${path}`, {
        method: 'POST',
        headers: { 'content-type': 'application/json', ...(token ? { [SESSION_HEADER]: token } : {}) },
        body: JSON.stringify(body),
        signal: AbortSignal.timeout(CALL_MS),
      });
    } catch {
      return { ok: false, error: 'offline' };
    }
    let data = null;
    try {
      data = await answer.json();
    } catch {
      data = null;
    }
    if (answer.ok && data && typeof data === 'object') return { ok: true, data };
    const error = typeof data?.error === 'string' ? data.error : 'server';
    if (error === 'staff-session' && token && token === held?.token) {
      keep(null);
      onEnded();
    }
    return { ok: false, error, status: answer.status, data };
  };

  return {
    base,
    session: () => held,
    call: post,
    /**
     * Sign in, or enrol this device with an owner's invite. `proof` is the device key's signature.
     * @param {{ handle: string, password: string, invite?: string, label?: string }} form @param {{ pub: string, ts: number, sig: string }} proof
     */
    async open(form, proof) {
      const enrol = !!form.invite;
      const answer = await post(enrol ? '/v1/staff/enroll' : '/v1/staff/login', { handle: form.handle, password: form.password, ...(enrol ? { invite: form.invite, label: form.label } : {}), ...proof }, { token: null });
      if (!answer.ok) return answer;
      const said = answer.data;
      keep({ token: said.session, handle: said.handle ?? form.handle, role: said.role, owner: said.owner === true, expiresAt: said.expiresAt, keyId: said.keyId });
      return answer;
    },
    /** Sign out: this session, or every session of the account. The tab lets go of it whatever the service answers. */
    async close(all = false) {
      const answer = held ? await post('/v1/staff/logout', { all }) : { ok: true };
      keep(null);
      return answer;
    },
  };
}
