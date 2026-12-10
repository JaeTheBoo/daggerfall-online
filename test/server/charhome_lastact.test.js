// A realm act's answer at the character's home (server/src/characterHome.js `_do`, `_last`): the page's mark comes back
// on each answer; a page that asks whether the home kept its act hears its did again, or that it was not kept, once a
// socket, and never another page's set; an answer after the judge reaches the page's new socket; and an act holds the
// home until its answer is written. Over the real vault and account service, the home's object state and sockets
// faked, and the judge a stub that answers as told.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { Character, VaultLine, _resetHomeKey } from '../../server/src/characterHome.js';
import { JUDGE_KEY_HEADER } from '../../src/net/realm/actKinds.js';
import { HOME_LAW_V } from '../../src/net/realm/charHome.js';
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
    all: (t) => ws.frames.filter((f) => f.t === t),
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
  // the boot's own judge is never held
  const env = {
    CHAR_HOME: 'on',
    VAULT_KEY: KEY,
    IDENTITY_PUBLIC_KEY: pub,
    GS_JUDGE_KEY: JUDGE_KEY,
    JUDGE: {
      fetch: async (req) => {
        const body = await req.json();
        if (req.headers.get(JUDGE_KEY_HEADER) !== JUDGE_KEY) return new Response('{}', { status: 404 });
        if (judge.hold && body.k !== 'boot') await judge.hold;
        return Response.json(body.k === 'boot' ? { ok: true, set: {} } : judge.answer(body));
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
    return (await S.call('/v1/auth/token', { character: who.character, home: true }, who.secret)).body.token;
  };
  return { judge, env, who, tok };
}

test("home acts: the page's mark comes back on its answers; a page that asks after a reconnect whether its act was kept hears its did again, or that it was not kept, and another page never hears the set; an answer after the judge reaches the page's new socket (mutants: the mark dropped; no last act kept; the last act for any mark or number; the answer to the asking socket alone)", async () => {
  const { judge, env, who, tok } = await stood();
  judge.answer = (b) => ({ ok: true, set: { masteredSkills: [b.a.id] } });
  const state = fakeState();
  const home = new Character(state, env);
  const hello = async () => {
    const o = fakeSocket(state, who.character);
    await home.webSocketMessage(o, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await tok() }));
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
  const other = await hello();
  await home.webSocketMessage(other, JSON.stringify({ t: 'last', m: OTHER, n: 3 }));
  assert.deepEqual(other.all('did'), [{ t: 'did', n: 3, m: OTHER, ok: false, why: 'unkept' }], 'a page reloaded since: not its act, and never the set');
  const back = await hello();
  await home.webSocketMessage(back, JSON.stringify({ t: 'last', m: MARK, n: 1 }));
  assert.deepEqual(back.last('did'), { t: 'did', n: 1, m: MARK, ok: false, why: 'unkept' }, 'a refused act was not kept');
  await home.webSocketMessage(back, JSON.stringify({ t: 'last', m: MARK, n: 3 }));
  assert.deepEqual(back.last('did'), kept, 'the same page hears its kept act again');
  let release = () => {};
  judge.hold = new Promise((r) => {
    release = r;
  });
  const asked = act(back, 4, 4);
  await ticks();
  // while the act is at its judge the home cannot say: it says nothing, and the act's own did comes
  await home.webSocketMessage(back, JSON.stringify({ t: 'last', m: MARK, n: 4 }));
  assert.deepEqual(back.last('did'), kept, 'nothing while the judge holds it');
  const again = await hello();
  release();
  await asked;
  judge.hold = null;
  const four = { t: 'did', n: 4, m: MARK, ok: true, set: { masteredSkills: [4] } };
  assert.deepEqual(again.last('did'), four, 'the new socket hears it');
  assert.deepEqual(back.last('did'), four);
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

test("home acts: a socket hears the answer to `last` once an act, and only after its hello, and a socket without hello hears no act's answer; a frame of the wrong shape hears nothing (mutants: `last` answered each time; a lower number answered after a higher; no hello asked; the answer told to a socket without hello)", async () => {
  const { judge, env, who, tok } = await stood();
  judge.answer = (b) => ({ ok: true, set: { masteredSkills: [b.a.id] } });
  const state = fakeState();
  const home = new Character(state, env);
  const MARK = '0123456789abcdef';
  const ws = fakeSocket(state, who.character);
  const last = (o, f) => home.webSocketMessage(o, JSON.stringify({ t: 'last', ...f }));
  // a socket that never said hello hears nothing
  await last(ws, { m: MARK, n: 1 });
  assert.deepEqual(ws.frames, []);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await tok() }));
  // a socket that has not said hello yet, beside the one that holds the character: a hello would close it
  const stranger = fakeSocket(state, who.character);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'do', n: 1, k: 'master', a: { id: 3 }, m: MARK }));
  const kept = { t: 'did', n: 1, m: MARK, ok: true, set: { masteredSkills: [3] } };
  assert.deepEqual(ws.all('did'), [kept]);
  for (const f of [{ m: MARK }, { m: MARK, n: 0 }, { m: MARK, n: 1.5 }, { m: MARK, n: '1' }, { m: 'not-a-mark', n: 1 }, { n: 1 }]) await last(ws, f);
  assert.deepEqual(ws.all('did'), [kept], 'a frame of the wrong shape hears nothing');
  for (let i = 0; i < 200; i++) await last(ws, { m: MARK, n: 1 });
  assert.deepEqual(ws.all('did'), [kept, kept], 'two hundred asks, one answer');
  await last(ws, { m: MARK, n: 2 });
  await last(ws, { m: MARK, n: 1 });
  await last(ws, { m: MARK, n: 2 });
  assert.deepEqual(ws.all('did'), [kept, kept, { t: 'did', n: 2, m: MARK, ok: false, why: 'unkept' }], 'each act once, in order');
  await last(stranger, { m: MARK, n: 1 });
  assert.deepEqual(stranger.all('did'), [], "a socket that never said hello hears no act's answer, told or asked");
  // a new socket of the same page asks afresh
  const back = fakeSocket(state, who.character);
  await home.webSocketMessage(back, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await tok() }));
  await last(back, { m: MARK, n: 1 });
  assert.deepEqual(back.all('did'), [kept]);
});

test("home acts: an act holds the home from its check until its answer is written, so the next is judged on a save with it in it - one asked while the first's write waits in the queue is refused busy, and asked again it reads the first (mutants: the act let go at its judge's answer)", async () => {
  const { judge, env, who, tok } = await stood();
  /** @type {any[]} the mastered skills each act's judge read */
  const read = [];
  judge.answer = (b) => {
    const had = b.save?.masteredSkills ?? [];
    read.push(had);
    return { ok: true, set: { masteredSkills: [...had, b.a.id] } };
  };
  const state = fakeState();
  const home = new Character(state, env);
  const ws = fakeSocket(state, who.character);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await tok() }));
  const act = (n, id) => home.webSocketMessage(ws, JSON.stringify({ t: 'do', n, k: 'master', a: { id } }));
  let answer = () => {};
  judge.hold = new Promise((r) => {
    answer = r;
  });
  const first = act(1, 3);
  await ticks();
  // a job that waits on I/O holds the queue, and the second act's check waits behind it
  let free = () => {};
  const held = home._serial(() => new Promise((r) => {
    free = r;
  }));
  const second = act(2, 4);
  await ticks();
  judge.hold = null;
  answer();
  await ticks();
  free();
  await held;
  await first;
  await second;
  assert.deepEqual(ws.all('did'), [
    { t: 'did', n: 2, ok: false, why: 'busy' },
    { t: 'did', n: 1, ok: true, set: { masteredSkills: [3] } },
  ]);
  assert.deepEqual(read, [[]], 'the second never reached the judge');
  assert.deepEqual(JSON.parse(home.held.save).masteredSkills, [3]);
  await act(3, 4);
  assert.deepEqual(ws.last('did'), { t: 'did', n: 3, ok: true, set: { masteredSkills: [3, 4] } });
  assert.deepEqual(read, [[], [3]]);
  assert.deepEqual(JSON.parse(home.held.save).masteredSkills, [3, 4]);
});
