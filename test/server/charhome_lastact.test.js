// A realm act's answer at the character's home (server/src/characterHome.js `_do`, `_last`): the page's mark comes back
// on each answer, the last act the home kept is said again to the same page after a reconnect and to no other, and an
// answer after the judge reaches the page's new socket. Over the real vault and account service, the home's object
// state and sockets faked, and the judge a stub that answers as told.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { Character, VaultLine, _resetHomeKey } from '../../server/src/characterHome.js';
import { JUDGE_KEY_HEADER } from '../../src/net/realm/actKinds.js';
import { standService } from '../accountDb.mjs';
import { freshSave } from '../realmSeat.mjs';
import worker from '../../server-account/src/index.js';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-last-act-pins';
const JUDGE_KEY = 'judge-key-for-the-last-act-pins';
const realNow = Date.now;
let skew = 0;
Date.now = () => realNow() + skew;

function fakeState() {
  const store = new Map();
  const sockets = [];
  return {
    store,
    sockets,
    storage: {
      async get(k) {
        if (Array.isArray(k)) return new Map(k.filter((x) => store.has(x)).map((x) => [x, structuredClone(store.get(x))]));
        return structuredClone(store.get(k));
      },
      async put(k, v) {
        if (typeof k === 'object') for (const [a, b] of Object.entries(k)) store.set(a, structuredClone(b));
        else store.set(k, structuredClone(v));
      },
      async delete(k) {
        for (const x of [k].flat()) store.delete(x);
      },
      async deleteAll() {
        store.clear();
      },
      async setAlarm() {},
      async deleteAlarm() {},
    },
    acceptWebSocket: (ws) => sockets.push(ws),
    getWebSockets: () => sockets.filter((s) => !s.closed),
  };
}

function fakeSocket(state, id) {
  let att = { id, hello: false };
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
    last: (t) => ws.frames.filter((f) => f.t === t).at(-1),
  };
  state.sockets.push(ws);
  return ws;
}

const ticks = async (n = 20) => {
  for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r));
};

/** The service, a relay env whose judge answers `judge.answer(body)` (held while `judge.hold` stands), and a player. */
async function stood() {
  _resetVaultKey();
  _resetHomeKey();
  skew = 0;
  const S = await standService({ VAULT_KEY: KEY, HOME_DOOR: 'measure' });
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  S.env.IDENTITY_PUBLIC_KEY = pub;
  const lines = new Map();
  const judge = { answer: (/** @type {any} */ _body) => ({ ok: false, why: 'no answer set' }), hold: null };
  const env = {
    CHAR_HOME: 'on',
    VAULT_KEY: KEY,
    IDENTITY_PUBLIC_KEY: pub,
    GS_JUDGE_KEY: JUDGE_KEY,
    JUDGE: {
      fetch: async (req) => {
        const body = await req.json();
        if (req.headers.get(JUDGE_KEY_HEADER) !== JUDGE_KEY) return new Response('{}', { status: 404 });
        if (judge.hold) await judge.hold;
        return Response.json(judge.answer(body));
      },
    },
    ACCOUNTS: { fetch: async (req) => worker.fetch(req, S.env) },
    VAULT_LINES: {
      idFromName: (n) => n,
      get: (n) => {
        if (!lines.has(n)) lines.set(n, new VaultLine({}, env));
        const line = lines.get(n);
        return { fetch: (url, init) => line.fetch(new Request(url, init)) };
      },
    },
    CHARACTERS: { idFromName: (n) => n, get: () => ({ fetch: async () => Response.json({ ok: true }) }) },
  };
  const who = await S.seated('Aldric', { save: freshSave({ name: 'Aldric', race: 'breton', masteredSkills: [] }) });
  const tok = async () => {
    skew += 1000;   // the home takes each token once
    return (await S.call('/v1/auth/token', { character: who.character }, who.secret)).body.token;
  };
  return { judge, env, who, tok };
}

test("home acts: the page's mark comes back on its answers; the last act kept is said again to the same page after a reconnect, and to no other page; an answer after the judge reaches the page's new socket (mutants: the mark dropped; no last act kept; the last act for any mark; the answer to the asking socket alone)", async () => {
  const { judge, env, who, tok } = await stood();
  judge.answer = (b) => ({ ok: true, set: { masteredSkills: [b.a.id] } });
  const state = fakeState();
  const home = new Character(state, env);
  const hello = async () => {
    const o = fakeSocket(state, who.character);
    await home.webSocketMessage(o, JSON.stringify({ t: 'hello', tok: await tok() }));
    return o;
  };
  const ws = await hello();
  const MARK = '0123456789abcdef';
  const OTHER = 'fedcba9876543210';
  const act = (o, n, id, m = MARK) => home.webSocketMessage(o, JSON.stringify({ t: 'do', n, k: 'master', a: { id }, m }));
  await act(ws, 1, 99);
  assert.deepEqual(ws.last('did'), { t: 'did', n: 1, m: MARK, ok: false, why: 'shape' }, 'a refusal carries it too');
  await act(ws, 2, 3, 'not-a-mark');
  assert.deepEqual(ws.last('did'), { t: 'did', n: 2, ok: false, why: 'shape' }, 'a mark of the wrong shape is no mark');
  await act(ws, 3, 3);
  const kept = { t: 'did', n: 3, m: MARK, ok: true, set: { masteredSkills: [3] } };
  assert.deepEqual(ws.last('did'), kept);
  assert.deepEqual(state.store.get('home:meta').did, { n: 3, m: MARK, set: { masteredSkills: [3] } }, 'kept with the record');
  const back = await hello();
  await home.webSocketMessage(back, JSON.stringify({ t: 'last', m: OTHER }));
  assert.equal(back.last('did'), undefined, 'a page reloaded since hears nothing');
  await home.webSocketMessage(back, JSON.stringify({ t: 'last', m: MARK }));
  assert.deepEqual(back.last('did'), kept, 'the same page hears its last act again');
  let release = () => {};
  judge.hold = new Promise((r) => {
    release = r;
  });
  const asked = act(back, 4, 4);
  await ticks();
  const again = await hello();
  release();
  await asked;
  judge.hold = null;
  assert.deepEqual(again.last('did'), { t: 'did', n: 4, m: MARK, ok: true, set: { masteredSkills: [4] } }, 'the new socket hears it');
  // an act with no mark is answered to the socket that asked alone
  judge.hold = new Promise((r) => {
    release = r;
  });
  const bare = home.webSocketMessage(again, JSON.stringify({ t: 'do', n: 5, k: 'master', a: { id: 5 } }));
  await ticks();
  const third = await hello();
  release();
  await bare;
  judge.hold = null;
  assert.deepEqual(again.last('did'), { t: 'did', n: 5, ok: true, set: { masteredSkills: [5] } });
  assert.equal(third.last('did'), undefined);
});
