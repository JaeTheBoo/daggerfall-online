// A character's home stood up for a test: the real vault and account service behind it, its object state and its
// socket faked. `standHome` answers the home, its socket, and helpers to send frames and read the vault.
import assert from 'node:assert/strict';
import worker from '../server-account/src/index.js';
import { _resetVaultKey } from '../server-account/src/vault.js';
import { Character, _resetHomeKey, ARRIVAL_LATE_MS } from '../server/src/characterHome.js';
import { arrivalKeyOf } from '../src/net/realm/pieceBook.js';
import { HOME_LAW_V } from '../src/net/realm/charHome.js';
import { standService } from './accountDb.mjs';
import { freshSave } from './realmSeat.mjs';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-home-harness';
const realNow = Date.now;
/** The clock the homes read, moved by `skew.ms`. */
export const skew = { ms: 0 };
Date.now = () => realNow() + skew.ms;

export function fakeState(store = new Map()) {
  const sockets = [];
  const st = {
    store,
    sockets,
    writes: { put: 0, delete: 0, keys: /** @type {string[]} */ ([]) },
    storage: {
      get: async (k) =>
        Array.isArray(k) ? new Map(k.filter((x) => store.has(x)).map((x) => [x, structuredClone(store.get(x))])) : structuredClone(store.get(k)),
      put: async (k, v) => {
        st.writes.put += 1;
        if (typeof k === 'object') for (const [a, b] of Object.entries(k)) (store.set(a, structuredClone(b)), st.writes.keys.push(a));
        else (store.set(k, structuredClone(v)), st.writes.keys.push(k));
      },
      delete: async (k) => {
        st.writes.delete += 1;
        for (const x of [k].flat()) store.delete(x);
      },
      deleteAll: async () => store.clear(),
      setAlarm: async () => {},
      deleteAlarm: async () => {},
    },
    acceptWebSocket: (ws) => sockets.push(ws),
    getWebSockets: () => sockets.filter((s) => !s.closed),
  };
  return st;
}

export function fakeSocket(state, character) {
  let att = { id: character, hello: false };
  const ws = {
    frames: [],
    closed: null,
    send: (s) => ws.frames.push(JSON.parse(s)),
    close: (code, why) => {
      ws.closed = { code, why };
    },
    serializeAttachment: (a) => {
      att = structuredClone(a);
    },
    deserializeAttachment: () => att,
    all: (t) => ws.frames.filter((f) => f.t === t),
    last: (t) => ws.frames.filter((f) => f.t === t).at(-1),
  };
  state.sockets.push(ws);
  return ws;
}

/**
 * One home with one character. `claims` is the relay's setting (`on`, `log` or null), `save` what the character's
 * first save holds beside a fresh one.
 * `beside` stands a second character on the realm of a home stood before, so the two homes can ask each other.
 * @param {string | null} claims @param {Record<string, unknown>} [save]
 * @param {{ beside?: any, name?: string }} [o]
 */
export async function standHome(claims, save = {}, { beside = null, name = 'Aldric' } = {}) {
  if (!beside) {
    _resetVaultKey();
    _resetHomeKey();
    skew.ms = 0;
  }
  const S = beside?.S ?? (await standService({ VAULT_KEY: KEY }));
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  S.env.IDENTITY_PUBLIC_KEY = pub;
  /** @type {Map<string, any>} every home of this realm, by its character: what one home asks another through */
  const homes = beside?.homes ?? new Map();
  const env = beside?.env ?? {
    CHAR_HOME: 'on',
    VAULT_KEY: KEY,
    IDENTITY_PUBLIC_KEY: pub,
    ACCOUNTS: { fetch: (req) => worker.fetch(req, S.env) },
    CHARACTERS: { idFromName: (id) => id, get: (id) => ({ fetch: (req) => homes.get(id)?.fetch(req) ?? new Response('{}', { status: 404 }) }) },
    ...(claims ? { CLAIMS: claims } : {}),
  };
  const a = await S.seated(name, { save: freshSave({ name, goldPieces: 100, ...save }) });
  skew.ms += 1000;
  const mint = async () => (await S.call('/v1/auth/token', { character: a.character, home: true }, a.secret)).body.token;
  const state = fakeState();
  const home = new Character(state, env);
  homes.set(a.character, home);
  const ws = fakeSocket(state, a.character);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await mint() }));
  assert.ok(home.held, 'the home holds him');
  const tn = ws.all('ready')[0]?.tn ?? 0;
  const sendOnce = (frame, on = ws, h = home) => h.webSocketMessage(on, JSON.stringify(frame));
  /**
   * A frame as a page sends it. An arrival nothing proves yet waits for its proof (the home's `_late`), and a page
   * asks again: so the arrivals that wait are asked once more with the wait over, and the answer read is the first
   * with their last word laid in. `sendOnce` asks once, for a test of the wait itself.
   */
  const send = async (frame, on = ws, h = home) => {
    const start = on.frames.length;
    await sendOnce(frame, on, h);
    // a change the home made of its own is told after the answer
    const first = on.frames.slice(start).find((f) => f.t === 'packed');
    if (frame?.t !== 'pack' || !Array.isArray(first?.rs)) return;
    const waiting = (frame.as ?? []).filter((a) => a.k !== 'pile' && h.late?.has(arrivalKeyOf(a)) && first.rs.some((r) => r.i === a.i && r.no === 'wait'));
    if (!waiting.length) return;
    for (const [k, at] of h.late) h.late.set(k, at - ARRIVAL_LATE_MS);
    const asked = on.frames.length;
    await sendOnce({ t: 'pack', q: frame.q, as: waiting }, on, h);
    const said = on.frames.splice(asked);
    const again = said.find((f) => f.t === 'packed');
    on.frames.push(...said.filter((f) => f !== again));
    if (Array.isArray(again?.rs)) first.rs = first.rs.map((r) => again.rs.find((x) => x.i === r.i) ?? r);
  };
  /** A checkpoint of `page` (a save object), told the changes up to `ca`; answers the home's save after. */
  let n = 0;
  const checkpoint = async (page, ca = home.held.owned.tn, on = ws, h = home) => {
    await send({ t: 'ck', n: ++n, ca, i: 0, of: 1, d: JSON.stringify(page) }, on, h);
    const last = on.frames.filter((f) => f.t === 'ckd' || f.t === 'no').at(-1);
    assert.equal(last.t, 'ckd', JSON.stringify(last));
    return JSON.parse(h.held.save);
  };
  const kept = () => JSON.parse(home.held.save);
  /** A second home over the same storage, as after the relay stops, and the page's hello to it. */
  const restart = async () => {
    const again = fakeState(state.store);
    const back = new Character(again, env);
    const ws2 = fakeSocket(again, a.character);
    skew.ms += 1000;
    await back.webSocketMessage(ws2, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await mint(), ca: home.held.owned.tn }));
    assert.ok(back.held, JSON.stringify(ws2.frames));
    return { home: back, ws: ws2 };
  };
  return { S, a, env, homes, home, ws, state, tn, send, sendOnce, checkpoint, kept, restart, mint };
}
