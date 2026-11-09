// The server's fields of a realm save at the character's home (server/src/characterHome.js, src/net/realm/saveOwners.js):
// a checkpoint keeps the home's values of them and tells the page, an act runs only through the game server's judge
// (server/src/homeActs.js), and a checkout's record is booted by the judge as this build writes it. Over the real vault
// and account service, the home's object state and sockets faked, and the judge a stub that answers as told.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { Character, VaultLine, _resetHomeKey } from '../../server/src/characterHome.js';
import { ActGate } from '../../server/src/homeActs.js';
import { HOME_FLUSH_SOON_MS, framesOf } from '../../src/net/realm/charHome.js';
import { JUDGE_KEY_HEADER, JUDGE_PATH, ACTS_PER_MINUTE } from '../../src/net/realm/actKinds.js';
import { standService } from '../accountDb.mjs';
import { freshSave, recordOf } from '../realmSeat.mjs';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-field-pins';
const JUDGE_KEY = 'judge-key-for-the-field-pins';
const realNow = Date.now;
let skew = 0;
Date.now = () => realNow() + skew;
const later = (ms) => {
  skew += ms;
};

function fakeState() {
  const store = new Map();
  const sockets = [];
  const st = {
    store,
    sockets,
    alarm: null,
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
      async setAlarm(t) {
        st.alarm = t;
      },
      async deleteAlarm() {
        st.alarm = null;
      },
    },
    acceptWebSocket: (ws) => sockets.push(ws),
    getWebSockets: () => sockets.filter((s) => !s.closed),
  };
  return st;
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

/**
 * The service, a relay env with a stub judge, and helpers. `judge(body)` answers each ask (`{ ok, set }` or
 * `{ ok: false, why }`), or the stub answers 404 when the key it hears is not the judge's.
 */
async function stood({ judged = true } = {}) {
  _resetVaultKey();
  _resetHomeKey();
  skew = 0;
  const S = await standService({ VAULT_KEY: KEY, HOME_DOOR: 'measure' });
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  S.env.IDENTITY_PUBLIC_KEY = pub;
  const lines = new Map();
  /** @type {any[]} */
  const asks = [];
  const judge = { answer: (/** @type {any} */ _body) => ({ ok: false, why: 'no answer set' }), hold: null };
  const env = {
    CHAR_HOME: 'on',
    VAULT_KEY: KEY,
    IDENTITY_PUBLIC_KEY: pub,
    ...(judged
      ? {
          GS_JUDGE_KEY: JUDGE_KEY,
          JUDGE: {
            fetch: async (req) => {
              const body = await req.json();
              asks.push({ url: new URL(req.url).pathname, key: req.headers.get(JUDGE_KEY_HEADER), body });
              if (req.headers.get(JUDGE_KEY_HEADER) !== JUDGE_KEY) return new Response('{}', { status: 404 });
              if (judge.hold) await judge.hold;
              return Response.json(judge.answer(body));
            },
          },
        }
      : {}),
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
  const ring = async (home) => {
    const p = home.alarm();
    await ticks();
    for (const l of lines.values()) {
      if (l.timer) clearTimeout(l.timer);
      l.timer = null;
      await l.send();
    }
    await p;
  };
  const player = async (handle, save = null) => {
    const who = await S.seated(handle, { save });
    const tok = async () => {
      later(1000);
      return (await S.call('/v1/auth/token', { character: who.character }, who.secret)).body.token;
    };
    return { ...who, tok };
  };
  const seat = async (p) => {
    const state = fakeState();
    const home = new Character(state, env);
    const ws = fakeSocket(state, p.character);
    await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', tok: await p.tok() }));
    return { home, ws, state };
  };
  const ck = (home, ws, n, save) =>
    Promise.all(framesOf({ t: 'ck', n, summary: null }, JSON.stringify(save)).map((f) => home.webSocketMessage(ws, JSON.stringify(f))));
  const act = (home, ws, n, k, a) => home.webSocketMessage(ws, JSON.stringify({ t: 'do', n, k, a }));
  return { S, env, judge, asks, ring, player, seat, ck, act };
}

const makeup = (extra = {}) =>
  freshSave({ name: 'Aldric', race: 'breton', reflexes: 2, masteredSkills: [], arcanePath: null, pathPrompted: false, ...extra });

test('home fields: a checkpoint that edits the makeup keeps the home\'s, says so to the page, and commits the home\'s', async () => {
  const { S, judge, player, seat, ck, ring } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  const a = await player('Aldric', makeup());
  const { home, ws } = await seat(a);
  await ck(home, ws, 1, makeup({ race: 'nord', reflexes: 0, masteredSkills: [5, 6], goldPieces: 90, cheat: 1 }));
  const ckd = ws.last('ckd');
  assert.deepEqual(ckd.set, { race: 'breton', reflexes: 2, masteredSkills: [] });
  const held = JSON.parse(home.held.save);
  assert.equal(held.race, 'breton');
  assert.equal(held.goldPieces, 90, 'the page\'s own fields pass');
  assert.equal('cheat' in held, false, 'a field in no list is dropped');
  assert.equal(home.held.keptSaid, 'race, reflexes, masteredSkills, cheat');
  later(HOME_FLUSH_SOON_MS);
  await ring(home);
  const rec = recordOf(S.env, a.character);
  assert.deepEqual([rec.race, rec.reflexes, rec.masteredSkills, rec.goldPieces], ['breton', 2, [], 90]);
  // the page took the home's word: its next checkpoint agrees, and the log says so once
  await ck(home, ws, 2, makeup({ goldPieces: 90 }));
  assert.deepEqual(ws.last('ckd'), { t: 'ckd', n: 2 });
  assert.equal(home.held.keptSaid, '');
});

test("home fields: the summary's level, class and race are the kept save's, its face and gender the page's", async () => {
  const { S, judge, player, seat, ring } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  const a = await player('Aldric', makeup({ level: 3 }));
  const { home, ws } = await seat(a);
  const summary = { level: 40, className: 'Archmage', race: 'nord', gender: 'female', face: 7 };
  const save = makeup({ level: 40 });
  await Promise.all(framesOf({ t: 'ck', n: 1, summary }, JSON.stringify(save)).map((f) => home.webSocketMessage(ws, JSON.stringify(f))));
  assert.deepEqual(ws.last('ckd').set, { level: 3 });
  const className = makeup().career?.name ?? null;
  assert.notEqual(className, 'Archmage');
  assert.deepEqual(home.held.summary, { level: 3, className, race: 'breton', gender: 'female', face: 7 });
  later(HOME_FLUSH_SOON_MS);
  await ring(home);
  assert.equal(recordOf(S.env, a.character).level, 3, "the vault keeps the home's level");
});

const rowSummary = (S, id) => JSON.parse(S.env.DB._raw.prepare('SELECT summary FROM realm_characters WHERE id = ?').get(id).summary ?? 'null');

test("home acts: an act that moves the level moves the tile's with it, so the vault commits no level claim", async () => {
  const { S, judge, player, seat, act, ring } = await stood();
  judge.answer = (b) => (b.k === 'levelUp' ? { ok: true, set: { level: 4 } } : { ok: true, set: {} });
  const a = await player('Aldric', makeup({ level: 3 }));
  const { home, ws } = await seat(a);
  const summary = { level: 3, className: null, race: 'breton', gender: 'female', face: 7 };
  await Promise.all(framesOf({ t: 'ck', n: 1, summary }, JSON.stringify(makeup({ level: 3 }))).map((f) => home.webSocketMessage(ws, JSON.stringify(f))));
  await act(home, ws, 2, 'levelUp', { s: [1, 1, 1, 1, 1, 0, 0, 0] });
  assert.deepEqual(ws.last('did'), { t: 'did', n: 2, ok: true, set: { level: 4 } });
  assert.equal(home.held.summary.level, 4);
  later(HOME_FLUSH_SOON_MS);
  await ring(home);
  assert.equal(recordOf(S.env, a.character).level, 4);
  assert.equal(rowSummary(S, a.character).level, 4, "the committed tile claims the save's level");
});

test("home boot: a boot that lowers the level lowers the tile's, before anything is committed", async () => {
  const { S, judge, player, seat } = await stood();
  judge.answer = (b) => (b.k === 'boot' ? { ok: true, set: { level: 2 } } : { ok: false, why: 'x' });
  const a = await player('Aldric', makeup({ level: 3 }));
  S.env.DB._raw
    .prepare('UPDATE realm_characters SET summary = ? WHERE id = ?')
    .run(JSON.stringify({ level: 3, className: null, race: 'breton', gender: 'male', face: 2 }), a.character);
  const { home } = await seat(a);
  assert.equal(JSON.parse(home.held.save).level, 2);
  assert.deepEqual([home.held.summary.level, home.held.summary.face], [2, 2], "the booted record's level, the page's face");
});

test('home fields: a once flag set and a rising marker climbed at a checkpoint stand; cleared or lowered, they do not', async () => {
  const { judge, player, seat, ck } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  const a = await player('Aldric', makeup({ loanAmnesty: 0 }));
  const { home, ws } = await seat(a);
  await ck(home, ws, 1, makeup({ pathPrompted: true, loanAmnesty: 1 }));
  assert.equal(ws.last('ckd').set, undefined);
  await ck(home, ws, 2, makeup({ pathPrompted: false, loanAmnesty: 0 }));
  assert.deepEqual(ws.last('ckd').set, { pathPrompted: true, loanAmnesty: 1 });
});

test('home acts: an act runs on the save the page last sent; the judge\'s fields are kept, committed soon and told', async () => {
  const { S, judge, asks, player, seat, ck, act, ring } = await stood();
  judge.answer = (b) => (b.k === 'master' ? { ok: true, set: { masteredSkills: [b.a.id] } } : { ok: true, set: {} });
  const a = await player('Aldric', makeup());
  const { home, ws } = await seat(a);
  await ck(home, ws, 1, makeup({ goldPieces: 140 }));
  await act(home, ws, 7, 'master', { id: 3 });
  const ask = asks.at(-1);
  assert.deepEqual([ask.url, ask.key, ask.body.k, ask.body.a, ask.body.id], [JUDGE_PATH, JUDGE_KEY, 'master', { id: 3 }, a.character]);
  assert.equal(ask.body.save.goldPieces, 140, 'the judge reads the checkpoint sent before the act');
  assert.deepEqual(ws.last('did'), { t: 'did', n: 7, ok: true, set: { masteredSkills: [3] } });
  assert.deepEqual(JSON.parse(home.held.save).masteredSkills, [3]);
  const due = home.held.due - Date.now();
  assert.ok(due > 0 && due <= HOME_FLUSH_SOON_MS, `an act's change goes soon (${due} ms)`);
  later(HOME_FLUSH_SOON_MS);
  await ring(home);
  assert.deepEqual(recordOf(S.env, a.character).masteredSkills, [3]);
  // the page, told, writes it too: its next checkpoint agrees
  await ck(home, ws, 2, makeup({ goldPieces: 140, masteredSkills: [3] }));
  assert.equal(ws.last('ckd').set, undefined);
});

test('home acts: refused for a bad shape, a boot asked by the page, a refusal of the rule, and a judge that answers past its act', async () => {
  const { judge, player, seat, act } = await stood();
  const a = await player('Aldric', makeup());
  const { home, ws } = await seat(a);
  const saved = home.held.save;
  await act(home, ws, 1, 'master', { id: 99 });
  assert.deepEqual(ws.last('did'), { t: 'did', n: 1, ok: false, why: 'shape' });
  await act(home, ws, 2, 'boot', {});
  assert.equal(ws.last('did').why, 'shape');
  await home.webSocketMessage(ws, JSON.stringify({ t: 'do', n: 3, k: 'master', a: { id: 3, pad: 'x'.repeat(600) } }));
  assert.equal(ws.last('did').why, 'shape', 'a frame past its bound');
  judge.answer = () => ({ ok: false, why: 'Long Blade must reach 100 first.' });
  await act(home, ws, 4, 'master', { id: 3 });
  assert.deepEqual(ws.last('did'), { t: 'did', n: 4, ok: false, why: 'Long Blade must reach 100 first.' });
  judge.answer = () => ({ ok: true, set: { masteredSkills: [3], race: 'nord' } });
  await act(home, ws, 5, 'master', { id: 3 });
  assert.deepEqual(ws.last('did'), { t: 'did', n: 5, ok: false, why: 'judge' });
  judge.answer = () => ({ ok: true, set: { goldPieces: 1e9 } });
  await act(home, ws, 6, 'master', { id: 3 });
  assert.equal(ws.last('did').why, 'judge', 'a judge naming a page field is not believed either');
  assert.equal(home.held.save, saved, 'nothing refused moved the save');
});

test('home acts: with no judge every act is refused, and the checkout\'s record is the vault\'s', async () => {
  const { player, seat, act } = await stood({ judged: false });
  const a = await player('Aldric', makeup());
  const { home, ws } = await seat(a);
  await act(home, ws, 1, 'master', { id: 3 });
  assert.deepEqual(ws.last('did'), { t: 'did', n: 1, ok: false, why: 'judge' });
  assert.equal(JSON.parse(home.held.save).race, 'breton');
});

test('home acts: one act at a time a character, and so many a minute', async () => {
  const { judge, player, seat, act } = await stood();
  const a = await player('Aldric', makeup());
  const { home, ws } = await seat(a);
  let release = () => {};
  judge.hold = new Promise((r) => {
    release = r;
  });
  judge.answer = () => ({ ok: true, set: { masteredSkills: [3] } });
  const first = act(home, ws, 1, 'master', { id: 3 });
  await ticks();
  // the second is answered at once, waiting on no judge: the judge is let go before the check, so a home that sends
  // it on fails here rather than waits
  const second = act(home, ws, 2, 'master', { id: 4 });
  await Promise.race([second, ticks()]);
  const busy = ws.frames.find((f) => f.t === 'did' && f.n === 2) ?? null;
  release();
  await Promise.all([first, second]);
  assert.deepEqual(busy, { t: 'did', n: 2, ok: false, why: 'busy' });
  assert.equal(ws.frames.filter((f) => f.t === 'did' && f.n === 1).at(-1).ok, true);
  judge.hold = null;
  const gate = new ActGate(3, 60_000);
  assert.deepEqual([gate.take(0), gate.take(1), gate.take(2), gate.take(3)], [true, true, true, false]);
  assert.equal(gate.take(60_001), true, 'a minute on, there is room again');
  for (let i = 0; i < ACTS_PER_MINUTE; i++) await act(home, ws, 10 + i, 'master', { id: 3 });
  assert.equal(ws.last('did').why, 'busy', `the home's own gate holds ${ACTS_PER_MINUTE} a minute`);
});

test('home boot: at a checkout the judge writes the record\'s server fields as this build does; a judge away leaves the vault\'s', async () => {
  const { judge, asks, player, seat } = await stood();
  const boot = { masteredSkills: [], arcanePath: null, pathPrompted: true, binderGift: 1 };
  judge.answer = (b) => (b.k === 'boot' ? { ok: true, set: boot } : { ok: false, why: 'x' });
  const a = await player('Aldric', freshSave({ name: 'Aldric', race: 'breton' }));
  const { home, ws } = await seat(a);
  assert.equal(asks[0].body.k, 'boot');
  const ready = JSON.parse(ws.last('ready').d);
  assert.deepEqual([ready.masteredSkills, ready.arcanePath], [[], null], 'the page plays the booted record');
  // the page's restore gives a gift and raises its marker together: the marker stays the record's
  assert.deepEqual([ready.binderGift, ready.pathPrompted], [undefined, undefined], 'a boot sets the act fields alone');
  assert.deepEqual(JSON.parse(home.held.save).masteredSkills, []);
  const b = await player('Brenna', freshSave({ name: 'Brenna', race: 'nord' }));
  judge.answer = () => ({ ok: true, set: { goldPieces: 5 } });
  const other = await seat(b);
  const rec = JSON.parse(other.ws.last('ready').d);
  assert.equal(rec.goldPieces, 100, 'a boot that names a page field is not believed');
  assert.equal('masteredSkills' in rec, false);
});
