// The launcher's account: sign in, sign out and link Discord. The shell makes every call, so the page never holds a
// session. The session is kept where the game reads it (<userData>/Prefs, the file store's `dagger.account.session`),
// so a sign-in here is the game's sign-in, and a sign-out in the game shows here at the next look.
//
// Plain Node, no Electron imports: main.cjs hands in the store, fetch and the way to open a browser, and the repo's
// own `node --test` drives it (test/tooling/launcheraccount.test.js).
'use strict';

// Restated because this file is CommonJS in the shell and must not import the ESM game. The test pins each against
// src/net/accountClient.js.
const SESSION_KEY = 'dagger.account.session';
const SERVICE_KEY = 'dagger.account.service';
const DEFAULT_ACCOUNT_SERVICE = 'https://daggerfall-accounts.mackcothran.workers.dev';

/** The website's account page: making an account, a lost password, and the rest the launcher does not draw. */
const ACCOUNT_PAGE = 'https://daggerfalljs.dev/account/';
const ACCOUNT_LINKS = Object.freeze({
  'account-register': `${ACCOUNT_PAGE}#create`,
  'account-recover': `${ACCOUNT_PAGE}#recover`,
  'account-manage': ACCOUNT_PAGE,
});
/** The name this device has in the account's device list. */
const DEVICE_LABEL = 'DFO Online app';
const CALL_TIMEOUT_MS = 15_000;
/** The sign-in line (the service's ADMIT-LINE): how often the launcher asks again, and the longest it waits a time. */
const QUEUE_TRIES = 6;
const QUEUE_WAIT_MAX_MS = 30_000;
const HANDLE_MAX = 64;
const PASSWORD_MAX = 1024;

/** The service's refusals the launcher can meet, in the player's words. Anything else is `server`'s. */
const WORDS = Object.freeze({
  'bad-login': 'That username and password do not match.',
  rate: 'Too many tries. Wait a few minutes, then try again.',
  banned: 'This account is banned.',
  offline: 'The account service did not answer. Check your connection.',
  queue: 'Many players are signing in. Try again in a minute.',
  auth: 'You were signed out. Sign in again.',
  server: 'Something went wrong. Try again.',
  'handle-empty': 'Type your username.',
  'password-empty': 'Type your password.',
  'discord-needs-account': 'Linking Discord needs a username and a password.',
  'discord-sign-in-off': 'Discord sign-in is not ready yet. Link it on the website.',
  'link-password': 'Type your password to link Discord.',
  guest: 'Signing in here leaves this PC\'s guest account behind. Press Sign in again to go on.',
});
/** Said beside the form while a guest account is on this PC. */
const GUEST_NOTE = 'This PC has a guest account. Give it a username in the game first to keep it.';
const wordsOf = (error) => WORDS[error] ?? WORDS.server;

/** The stored session, when it is one the game wrote: its secret is all a call needs. */
function storedSession(storage) {
  try {
    const raw = storage.getItem(SESSION_KEY);
    const session = raw ? JSON.parse(raw) : null;
    return typeof session?.secret === 'string' && session.secret ? session : null;
  } catch {
    return null;
  }
}

/** The service the game talks to: its own override exactly as the game reads it (net/accountClient.js serviceBase), or
 *  the default. A packaged app takes no override (`override` false): the launcher sends a password there.
 *  @param {any} storage @param {boolean} [override] */
function serviceOf(storage, override = true) {
  if (!override) return DEFAULT_ACCOUNT_SERVICE;
  try {
    const set = storage.getItem(SERVICE_KEY);
    return typeof set === 'string' && /^https:\/\/\S+$/.test(set) ? set : DEFAULT_ACCOUNT_SERVICE;
  } catch {
    return DEFAULT_ACCOUNT_SERVICE;
  }
}

/**
 * The launcher's account, as a small machine the shell drives and the page draws. `override` lets the game's service
 * override in Prefs be used (a development copy); a packaged app passes false.
 * @param {{ storage: { getItem: Function, setItem: Function, removeItem: Function },
 *   fetchFn: (url: string, init: any) => Promise<any>, openExternal: (url: string) => any,
 *   onChange?: () => void, sleep?: (ms: number) => Promise<void>, override?: boolean }} deps
 */
function createLauncherAccount({ storage, fetchFn, openExternal, onChange = () => {}, sleep, override = true }) {
  const pause = sleep ?? ((ms) => new Promise((resolve) => setTimeout(resolve, ms)));
  /** `out`, `checking` or `in`; `busy` while a press is out; the Discord row as the account read says it; `guest`
   *  while the PC holds a guest's session, which a sign-in would leave behind. */
  const state = { status: 'out', busy: false, id: '', name: '', discord: null, error: '', note: '', linkOpened: false, guest: false };
  let guestWarned = false;
  /** Moves on every sign-in and sign-out: a read or a sign-in that began before one is not let to undo it. */
  let epoch = 0;
  /** Set once the game is launched: the session is the game's from then, and nothing here writes it again. */
  let released = false;
  const changed = () => {
    try {
      onChange();
    } catch {
      // the page's redraw is never the call's fault
    }
  };

  /** One call to the service: `{ ok, data }` or `{ ok: false, error, wait }`. A network failure is `offline`. */
  async function call(path, body, secret) {
    const headers = { accept: 'application/json' };
    if (body) headers['content-type'] = 'application/json';
    if (secret) headers.authorization = `Bearer ${secret}`;
    let res;
    try {
      res = await fetchFn(`${serviceOf(storage, override)}${path}`, {
        method: body ? 'POST' : 'GET',
        headers,
        body: body ? JSON.stringify(body) : undefined,
        signal: AbortSignal.timeout(CALL_TIMEOUT_MS),
      });
    } catch {
      return { ok: false, error: 'offline' };
    }
    const data = await res.json().catch(() => null);
    if (res.ok && data) return { ok: true, data };
    const error = typeof data?.error === 'string' ? data.error : 'server';
    return { ok: false, error, wait: Number.isSafeInteger(data?.wait) ? data.wait : 0 };
  }

  /** A sign-in door, asked again while the service's line says wait. */
  async function inLine(path, body) {
    let answer = await call(path, body);
    for (let tries = 1; !answer.ok && answer.error === 'queue' && tries < QUEUE_TRIES; tries++) {
      state.note = 'Many players are signing in. You are in line.';
      changed();
      await pause(Math.min(QUEUE_WAIT_MAX_MS, Math.max(1000, answer.wait)));
      answer = await call(path, body);
    }
    state.note = '';
    return answer;
  }

  const forget = () => {
    if (released) return;
    try {
      storage.removeItem(SESSION_KEY);
    } catch {
      // a file that cannot go is signed out at the service all the same
    }
  };
  const signedOut = (error = '', note = '') => {
    Object.assign(state, { status: 'out', id: '', name: '', discord: null, error, note, linkOpened: false });
  };

  /** Read the account the stored session names. No session is signed out; a refused one is forgotten. */
  async function check() {
    const asked = epoch;
    const session = storedSession(storage);
    if (!session) {
      if (state.status !== 'out') signedOut();
      state.guest = false;
      changed();
      return;
    }
    // another account's session (the game signed in as someone else): its own name, never the last one's
    if (state.id !== String(session.id ?? '')) Object.assign(state, { id: String(session.id ?? ''), name: '', discord: null, linkOpened: false });
    if (state.status !== 'in') state.status = 'checking';
    state.name ||= String(session.name ?? '');
    changed();
    const read = await call('/v1/account', null, session.secret);
    if (asked !== epoch) return;
    state.guest = false;
    if (read.ok) {
      const account = read.data?.account ?? {};
      if (account.kind !== 'linked') {
        // A guest: the game gives it a username. The launcher signs in to a whole account, and says what that leaves.
        signedOut();
        state.guest = true;
      } else {
        state.status = 'in';
        state.name = String(account.handle ?? account.name ?? session.name ?? '');
        state.discord = read.data?.discord ?? null;
        if (state.discord?.linked) state.linkOpened = false;
      }
    } else if (read.error === 'auth') {
      forget();
      signedOut('', WORDS.auth);
    } else if (session.kind !== 'linked') {
      // The service did not answer, and the session is a guest's: the launcher signs in whole accounts alone.
      signedOut('', wordsOf(read.error));
      state.guest = true;
    } else {
      // The service did not answer: the game holds the session still, so the launcher says who it is for.
      state.status = 'in';
      state.note = wordsOf(read.error);
    }
    changed();
  }

  /** Sign in with a username and a password. The session is written where the game reads it. */
  async function signIn(handle, password) {
    if (state.busy) return;
    const name = typeof handle === 'string' ? handle.trim().slice(0, HANDLE_MAX) : '';
    const secret = typeof password === 'string' ? password.slice(0, PASSWORD_MAX) : '';
    state.error = !name ? WORDS['handle-empty'] : !secret ? WORDS['password-empty'] : '';
    state.note = '';
    if (!state.error && state.guest && !guestWarned) {
      guestWarned = true;
      state.error = WORDS.guest;
    }
    if (state.error || released) return changed();
    const mine = ++epoch;
    state.busy = true;
    changed();
    try {
      const answer = await inLine('/v1/auth/login', { handle: name, password: secret, label: DEVICE_LABEL });
      // the game was launched, or the account changed, while the service answered: its session stays as it is
      if (mine !== epoch || released) return;
      if (!answer.ok) {
        state.error = wordsOf(answer.error);
        return;
      }
      const { id, name: shown, kind, sessionId, secret: key } = answer.data ?? {};
      if (typeof key !== 'string' || !key) {
        state.error = WORDS.server;
        return;
      }
      storage.setItem(SESSION_KEY, JSON.stringify({ id, name: shown, kind, sessionId, secret: key }));
      state.guest = false;
      guestWarned = false;
      state.status = 'in';
      state.id = String(id ?? '');
      state.name = String(shown ?? name);
      await check();
    } catch {
      state.error = WORDS.server;
    } finally {
      state.busy = false;
      changed();
    }
  }

  /** Sign this device out: the session goes first, whatever the service answers, so a game launched meanwhile starts
   *  signed out as asked; then the service is told. */
  async function signOut() {
    if (state.busy || released) return;
    const session = storedSession(storage);
    epoch++;
    forget();
    state.busy = true;
    changed();
    try {
      if (session) await call('/v1/auth/logout', { all: false }, session.secret);
    } finally {
      state.busy = false;
      signedOut('', 'Signed out.');
      changed();
    }
  }

  /** The game is launched: from now its session is the game's, and nothing still on its way here writes it. */
  function release() {
    released = true;
    epoch++;
  }

  /** Start Discord's sign-in for this account, once its password is proved, and open it in the player's browser.
   *  @param {string} password */
  async function linkDiscord(password = '') {
    const session = storedSession(storage);
    if (state.busy || !session) return;
    if (!password) {
      state.error = wordsOf('link-password');
      changed();
      return;
    }
    state.busy = true;
    state.error = '';
    changed();
    try {
      const answer = await call('/v1/discord/link/bot', { password }, session.secret);
      if (!answer.ok) {
        if (answer.error === 'auth') {
          forget();
          signedOut('', WORDS.auth);
        } else state.error = wordsOf(answer.error);
        return;
      }
      const url = String(answer.data?.url ?? '');
      if (!/^https:\/\/[^\s/]+\/v1\/link\/discord\?state=[\w-]+$/.test(url)) {
        state.error = WORDS.server;
        return;
      }
      await openExternal(url);
      state.linkOpened = true;
    } catch {
      state.error = WORDS.server;
    } finally {
      state.busy = false;
      changed();
    }
  }

  /** What the page draws: never the session, the password or the address Discord's sign-in was opened at. */
  function view() {
    const discord = state.discord;
    return {
      status: state.status,
      busy: state.busy,
      name: state.name,
      error: state.error,
      note: state.note || (state.status === 'out' && state.guest ? GUEST_NOTE : ''),
      discord: discord
        ? { linked: !!discord.linked, name: discord.linked ? String(discord.name ?? '') : '', canLink: !!discord.canLink && !!discord.signIn, site: discord.site !== false }
        : null,
      linkOpened: state.linkOpened,
    };
  }

  return { check, signIn, signOut, linkDiscord, release, view };
}

module.exports = { ACCOUNT_LINKS, ACCOUNT_PAGE, DEFAULT_ACCOUNT_SERVICE, DEVICE_LABEL, SERVICE_KEY, SESSION_KEY, WORDS, createLauncherAccount, serviceOf, storedSession };
