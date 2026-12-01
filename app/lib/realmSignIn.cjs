// A realm's sign-in, from its launcher. A test realm is opened by Discord alone, so its launcher signs the player in
// before the game starts: the player presses the button and reads Discord in their own browser, which the account
// service then sends back to a loopback address the launcher listens on (discordBack.cjs), with a one-time pass. The
// launcher collects the session with that pass and its own word. The session is kept where the game keeps it (the
// shell's file store), so the game starts signed in. The steps and the keys are the website's entrance's own.
'use strict';

const crypto = require('node:crypto');
const { listenForDiscord } = require('./discordBack.cjs');

/** Where the game keeps the session, and the mark of a device that has signed in through Discord before. */
const SESSION_KEY = 'dagger.account.session';
const DISCORD_KNOWN_KEY = 'dagger.account.discord';
const DISCORD_START_PATH = '/v1/auth/discord/start';
const DISCORD_FINISH_PATH = '/v1/auth/discord/finish';
/** How often the launcher asks whether Discord has answered, how long it keeps asking, and one ask's limit, ms. */
const DISCORD_POLL_MS = 2_000;
const DISCORD_WAIT_MS = 600_000;
/** How often the launcher asks for a sign-in the browser has come back from, while the service cannot be reached. */
const FINISH_TRIES = 5;
const ASK_MS = 15_000;
/** The service's words that mean a kept session opens nothing now. Any other failure is the service not reached. */
const GATE_REFUSALS = Object.freeze(['auth', 'no-account', 'discord-only', 'discord-again', 'banned']);

/** Whether an address is Discord's own sign-in, the only place the launcher may send a browser. @param {unknown} url */
const discordAddressOk = (url) => typeof url === 'string' && url.startsWith('https://discord.com/oauth2/authorize?');

const WORDS = Object.freeze({
  'terms-unaccepted': 'Tick both boxes to agree to the Terms of Service and the Privacy Policy.',
  'terms-stale': 'The Terms of Service or the Privacy Policy has changed. Update this app, then tick the boxes again.',
  'no-account': 'That account no longer exists.',
  rate: 'Too many attempts. Wait a few minutes and try again.',
  auth: 'You have been signed out. Sign in again.',
  queue: 'Many players are signing in at once, so you are in line. Try again in a few seconds.',
  server: 'The account service had a problem. Try again.',
  offline: 'Could not reach the account service. Check your connection.',
  maintenance: 'The servers are down for maintenance. Try again in a few minutes.',
  banned: 'This account is banned.',
  'not-kept': 'This computer would not keep you signed in. Check the app can write to its folder and try again.',
  'discord-only': 'Sign in with Discord to play here.',
  'discord-again': 'Sign in with Discord again to keep playing.',
  'discord-declined': 'Discord was not given leave, so nobody was signed in.',
  'discord-member': 'That Discord account is not on the Daggerfall Online server.',
  'discord-role': 'That Discord account has no role that opens this realm.',
  'discord-down': 'Discord did not answer. Try again in a moment.',
  'discord-state': 'That sign-in ran out. Start again.',
  'discord-terms': 'This Discord account is new here. Tick the boxes to make its game account.',
});
/** The sentence for the service's word. A word with no sentence is said as a problem at the service. */
const refusalText = (word) => (Object.hasOwn(WORDS, word) ? WORDS[word] : WORDS.server);

/**
 * One call to the account service: `{ ok, data }`, or `{ ok: false, error }` with the service's word (`offline`
 * where it was not reached).
 * @param {{ fetch: typeof fetch, base: string, secret?: string | null }} via @param {string} path @param {any} [body]
 */
async function ask({ fetch, base, secret = null }, path, body = null) {
  const headers = { accept: 'application/json' };
  if (body) headers['content-type'] = 'application/json';
  if (secret) headers.authorization = `Bearer ${secret}`;
  let answer;
  try {
    answer = await fetch(`${base}${path}`, { method: body ? 'POST' : 'GET', headers, body: body ? JSON.stringify(body) : undefined, signal: AbortSignal.timeout(ASK_MS) });
  } catch {
    return { ok: false, error: 'offline' };
  }
  let data = null;
  try { data = await answer.json(); } catch { data = null; }
  if (answer.ok && data && typeof data === 'object') return { ok: true, data };
  return { ok: false, error: typeof data?.error === 'string' ? data.error : 'server', status: answer.status };
}

/** The kept session, or null. A shape, not a truth: only a call says whether the service still honours it. */
function readSession(storage) {
  try {
    const kept = JSON.parse(storage.getItem(SESSION_KEY) ?? 'null');
    return typeof kept?.secret === 'string' && kept.secret ? kept : null;
  } catch {
    return null;
  }
}

/** Keep a session. What the game keeps beside it stays when the session is the same account's. */
function keepSession(storage, { id, name, kind, sessionId, secret }) {
  if (typeof secret !== 'string' || !secret) return false;
  const was = readSession(storage);
  const base = was && was.id === id ? was : {};
  try {
    storage.setItem(SESSION_KEY, JSON.stringify({ ...base, id, name, kind, sessionId, secret }));
    return true;
  } catch {
    return false;
  }
}

function forgetSession(storage) {
  try { storage.removeItem(SESSION_KEY); } catch { /* nothing was kept */ }
}

/**
 * Begin a sign-in through Discord. The word that collects the session is made here and never leaves this computer:
 * the service holds only its hash. `accepted` is the documents' versions the player ticked, which a Discord account
 * new to the realm needs, and `back` the loopback address the service sends the browser back to. Answers
 * `{ ok, url, state, verifier }`, the address being Discord's own.
 */
async function beginSignIn(via, { accepted = null, back = null, random = crypto.randomBytes } = {}) {
  const verifier = random(32).toString('base64url');
  const challenge = crypto.createHash('sha256').update(verifier).digest('base64url');
  const answer = await ask(via, DISCORD_START_PATH, { challenge, ...(back ? { back } : {}), ...(accepted ? { terms: accepted.terms, privacy: accepted.privacy } : {}) });
  if (!answer.ok) return { ok: false, error: String(answer.error) };
  const url = String(answer.data?.url ?? '');
  const state = String(answer.data?.state ?? '');
  if (!discordAddressOk(url) || !state) return { ok: false, error: 'server' };
  return { ok: true, url, state, verifier };
}

/**
 * Collect a begun sign-in once the browser is back at the launcher's listener (`received`: its state and pass), unless
 * the launcher stopped waiting (`alive`). Answers `{ ok, name }`, or `{ ok: false, error }`: the service's word,
 * `discord-state` when it ran out, `stopped`. @param {any} via @param {any} storage
 * @param {{ state: string, verifier: string, received: Promise<{ state: string, pass: string } | null>, label?: string | null,
 *   alive?: () => boolean, wait?: (ms: number) => Promise<unknown> }} sign
 */
async function collectSignIn(via, storage, { state, verifier, received, label = null, alive = () => true, wait = (ms) => new Promise((done) => setTimeout(done, ms)) }) {
  const back = await received;
  if (!alive()) return { ok: false, error: 'stopped' };
  if (!back || back.state !== state) return { ok: false, error: 'discord-state' };
  for (let tries = 0; tries < FINISH_TRIES; tries++) {
    if (tries) await wait(DISCORD_POLL_MS);
    const answer = await ask(via, DISCORD_FINISH_PATH, { state, verifier, label, pass: back.pass });
    if (!alive()) return { ok: false, error: 'stopped' };
    if (!answer.ok && ['offline', 'server', 'rate'].includes(String(answer.error))) continue;
    if (!answer.ok) return { ok: false, error: String(answer.error) };
    if (typeof answer.data?.secret !== 'string' || !answer.data.secret) return { ok: false, error: 'server' };
    if (!keepSession(storage, answer.data)) return { ok: false, error: 'not-kept' };
    try { storage.setItem(DISCORD_KNOWN_KEY, '1'); } catch { /* a computer that keeps nothing is asked for its ticks again */ }
    return { ok: true, name: String(answer.data.name ?? '') };
  }
  return { ok: false, error: 'offline' };
}

/**
 * The launcher's sign-in, as one thing the shell holds: what it shows (`view`), and the player's four presses.
 * `open(url)` shows Discord's address in the player's browser; `changed()` is called whenever the view moved;
 * `listen()` opens the way back the browser is sent to (discordBack.cjs).
 * @param {{ via: { fetch: typeof fetch, base: string }, storage: any, title: string, label?: string | null,
 *   accepted: () => Promise<{ terms: string, privacy: string } | null>, open: (url: string) => void, changed: () => void,
 *   wait?: (ms: number) => Promise<unknown>, listen?: typeof listenForDiscord }} at
 */
function createRealmSign({ via, storage, title, label = null, accepted, open, changed, wait, listen = listenForDiscord }) {
  /** @type {{ stage: 'checking' | 'out' | 'waiting' | 'in', name: string, said: string, tone: string, ticks: boolean }} */
  let at = { stage: 'checking', name: '', said: 'Checking your sign-in...', tone: '', ticks: false };
  /** The sign-in being waited for: a newer press, or Start again, ends the wait of an older one. */
  /** @type {{ close: () => void } | null} the listener of the sign-in under way */
  let held = null;
  let trip = 0;
  let link = '';
  const known = () => { try { return storage.getItem(DISCORD_KNOWN_KEY) === '1'; } catch { return false; } };
  const set = (next) => { at = { ...at, ...next }; changed(); };
  const out = (word = '', more = {}) => set({ stage: 'out', name: '', said: word ? refusalText(word) : '', tone: word ? 'bad' : '', ticks: !known(), ...more });

  /** A kept session the service honours is in at once; one it refuses says why, and the button waits. */
  async function start() {
    const session = readSession(storage);
    if (!session) return out();
    const mine = ++trip;
    set({ stage: 'checking', said: 'Checking your sign-in...', tone: '' });
    const answer = await ask({ ...via, secret: session.secret }, '/v1/account');
    if (mine !== trip) return undefined;
    if (answer.ok) return set({ stage: 'in', name: String(answer.data?.account?.name ?? session.name ?? ''), said: '', tone: '' });
    if (GATE_REFUSALS.includes(answer.error)) {
      if (answer.error === 'auth' || answer.error === 'no-account') forgetSession(storage);
      return out(answer.error);
    }
    // the service was not reached: the kept session stands, and the game asks again when it starts
    return set({ stage: 'in', name: String(session.name ?? ''), said: refusalText(answer.error), tone: 'bad' });
  }

  /** The button: one press is one sign-in begun. `ticked` says both documents' boxes are ticked. */
  async function signIn(ticked) {
    if (at.stage !== 'out') return undefined;
    if (at.ticks && !ticked) return set({ said: refusalText('terms-unaccepted'), tone: 'bad' });
    const mine = ++trip;
    set({ stage: 'waiting', said: 'Asking the realm...', tone: '' });
    link = '';
    // the way back: the listener the browser is sent to, let go when this sign-in ends however it ends
    let listener;
    try {
      listener = await listen();
    } catch {
      return out('server');
    }
    held = listener;
    const begun = await beginSignIn(via, { accepted: at.ticks ? await accepted() : null, back: listener.back });
    if (mine !== trip || !begun.ok) listener.close();
    if (mine !== trip) return undefined;
    if (!begun.ok) return out(begun.error, begun.error === 'discord-terms' || begun.error === 'terms-unaccepted' ? { ticks: true } : {});
    listener.expect(begun.state);
    link = begun.url;
    open(link);
    set({ said: 'Finish signing in on the Discord page in your browser. This window opens when Discord answers.' });
    const got = await collectSignIn(via, storage, { state: begun.state, verifier: begun.verifier, received: listener.received, label, alive: () => mine === trip, ...(wait ? { wait } : {}) });
    listener.close();
    if (mine !== trip) return undefined;
    link = '';
    if (got.ok) return set({ stage: 'in', name: got.name, said: '', tone: '' });
    return out(got.error, got.error === 'discord-terms' ? { ticks: true } : {});
  }

  /** Discord's page again, for a browser that did not open it or a tab that was closed. */
  const openAgain = () => { if (at.stage === 'waiting' && link) open(link); };
  /** Start again: the wait is let go. */
  const again = () => { if (at.stage !== 'waiting') return; trip += 1; held?.close(); link = ''; out(); };
  /** Sign out: the service is told, and the session is forgotten whether or not it heard. */
  async function signOut() {
    if (at.stage !== 'in') return;
    const session = readSession(storage);
    trip += 1;
    forgetSession(storage);
    out();
    if (session) await ask({ ...via, secret: session.secret }, '/v1/auth/logout', { all: false }).catch(() => {});
  }

  return {
    start, signIn, openAgain, again, signOut,
    signedIn: () => at.stage === 'in',
    view: () => ({ title, stage: at.stage, name: at.name, said: at.said, tone: at.tone, ticks: at.stage === 'out' && at.ticks, canOpen: at.stage === 'waiting' && !!link }),
  };
}

module.exports = {
  SESSION_KEY, DISCORD_KNOWN_KEY, DISCORD_START_PATH, DISCORD_FINISH_PATH, DISCORD_POLL_MS, DISCORD_WAIT_MS, GATE_REFUSALS,
  discordAddressOk, refusalText, ask, readSession, keepSession, forgetSession, beginSignIn, collectSignIn, createRealmSign,
};
