// @ts-check
// The session this device signed in with, kept where the game keeps it: the site and the game share an address, so
// signing in on one is signing in on the other. The shape is the game's own (net/accountClient.js keepSiteSession).

/** Where the session is kept (net/accountClient.js SITE_SESSION_KEY). */
export const SITE_SESSION_KEY = 'dagger.account.session';

/**
 * The stored session, or null. A shape, not a truth: only a call says whether the service still honours it.
 * @param {any} storage @returns {{ id?: string, name?: string, kind?: string, sessionId?: string, secret: string }|null}
 */
export function readSession(storage) {
  try {
    const raw = storage?.getItem?.(SITE_SESSION_KEY);
    if (!raw) return null;
    const kept = JSON.parse(raw);
    return typeof kept?.secret === 'string' && kept.secret ? kept : null;
  } catch {
    return null;
  }
}

/**
 * Keep a session. What the game keeps beside it (the glyphs and looks it has adopted) stays when the session is the
 * same account's; another account's is written fresh. Recovery codes are never part of this.
 * @param {any} storage @param {{ id: string, name: string, kind: string, sessionId: string, secret: string }} session
 */
export function keepSiteSession(storage, { id, name, kind, sessionId, secret }) {
  if (typeof secret !== 'string' || !secret) return false;
  const was = readSession(storage);
  const base = was && was.id === id ? was : {};
  try {
    storage?.setItem?.(SITE_SESSION_KEY, JSON.stringify({ ...base, id, name, kind, sessionId, secret }));
    return true;
  } catch {
    return false;
  }
}

/** What the service says the account is called now, laid over the kept session of the same secret. @param {any} storage @param {{ name?: string, kind?: string }} view @param {string} secret */
export function adoptName(storage, view, secret) {
  const was = readSession(storage);
  if (!was || was.secret !== secret) return false;
  const next = { ...was };
  if (typeof view?.name === 'string' && view.name) next.name = view.name;
  if (view?.kind === 'guest' || view?.kind === 'linked') next.kind = view.kind;
  if (next.name === was.name && next.kind === was.kind) return false;
  try {
    storage?.setItem?.(SITE_SESSION_KEY, JSON.stringify(next));
    return true;
  } catch {
    return false;
  }
}

/**
 * Forget the session: on a sign-out, and whenever the service says it no longer knows it. With `asked`, the secret a
 * refused call carried, a device that holds another secret by now keeps it: a registration gives its session a new
 * one, and a call sent just before it is refused for the old.
 * @param {any} storage @param {string|null} [asked]
 */
export function forgetSiteSession(storage, asked = null) {
  const kept = readSession(storage)?.secret ?? null;
  if (typeof asked === 'string' && asked && kept !== null && kept !== asked) return false;
  try {
    storage?.removeItem?.(SITE_SESSION_KEY);
    return true;
  } catch {
    return false;
  }
}
