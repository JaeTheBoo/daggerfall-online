// The gains a page asks of its character's home (server/src/characterHome.js `_gain`, src/net/realm/claimBook.js):
// answered in memory, one small write, the coin a numbered change, the rules that spoke filed by account at the next
// commit. Over the real vault and account service, with the home's object state and sockets faked.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { Character, _resetHomeKey } from '../../server/src/characterHome.js';
import { HOME_LAW_V } from '../../src/net/realm/charHome.js';
import { heldOf } from '../../src/net/realm/heldClock.js';
import { hourCeiling } from '../../src/net/realm/claimBook.js';
import { gainTries, purseTries, gainRowOf } from '../../tools/gsCheatBots.mjs';
import { standService } from '../accountDb.mjs';
import { freshSave } from '../realmSeat.mjs';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-gain-pins';
const realNow = Date.now;
let skew = 0;
Date.now = () => realNow() + skew;
const id = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');

function fakeState(store = new Map()) {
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
function fakeSocket(state, character) {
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

/** The vault and the relay's env, one home a character; `claims` the relay's setting. */
async function stood(claims, save = {}) {
  _resetVaultKey();
  _resetHomeKey();
  skew = 0;
  const S = await standService({ VAULT_KEY: KEY });
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  S.env.IDENTITY_PUBLIC_KEY = pub;
  const env = { CHAR_HOME: 'on', VAULT_KEY: KEY, IDENTITY_PUBLIC_KEY: pub, ACCOUNTS: { fetch: (req) => worker.fetch(req, S.env) }, ...(claims ? { CLAIMS: claims } : {}) };
  const a = await S.seated('Aldric', { save: freshSave({ name: 'Aldric', goldPieces: 100, ...save }) });
  skew += 1000;
  const mint = async () => (await S.call('/v1/auth/token', { character: a.character, home: true }, a.secret)).body.token;
  const state = fakeState();
  const home = new Character(state, env);
  const ws = fakeSocket(state, a.character);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await mint() }));
  assert.ok(home.held, 'the home holds him');
  const gain = (q, cs, on = ws, h = home) => h.webSocketMessage(on, JSON.stringify({ t: 'gain', q, cs }));
  const tn = ws.all('ready')[0]?.tn ?? 0;
  const flagRows = () => S.env.DB._raw.prepare('SELECT player, char_id, seq, detail FROM claim_flags ORDER BY id').all();
  const stored = async () => {
    const row = S.env.DB._raw.prepare('SELECT obj FROM realm_characters WHERE id = ?').get(a.character);
    const got = await S.env.SAVES.get(row.obj);
    return JSON.parse(await got.text());
  };
  return { S, a, env, home, ws, state, gain, tn, flagRows, stored, mint };
}

test('home gains: with the setting unset the home answers `off` and writes nothing', async () => {
  const { ws, gain, state, home } = await stood(null);
  const before = state.writes.put;
  await gain(1, [{ i: id(1), k: 'pick', c: 10 }]);
  assert.deepEqual(ws.last('gained'), { t: 'gained', q: 1, ok: false, why: 'off' });
  assert.equal(state.writes.put, before);
  assert.equal(home.held.owned.pc, 0);
});

test('home gains: a gain is one numbered change and one write, and the save is not rewritten', async () => {
  const { ws, gain, state, home, tn } = await stood('on');
  const text = home.held.save;
  const before = { put: state.writes.put, delete: state.writes.delete, keys: state.writes.keys.length };
  await gain(1, [{ i: id(1), k: 'pick', c: 30 }]);
  assert.deepEqual(ws.last('gained'), { t: 'gained', q: 1, ok: true, rs: [{ i: id(1), c: 30 }], own: { n: tn + 1, c: 30 } }, 'the change rides the answer');
  assert.ok(ws.frames.findIndex((f) => f.t === 'gained') < ws.frames.findIndex((f) => f.t === 'own'), 'and is told after it');
  assert.deepEqual(ws.last('own'), { t: 'own', n: tn + 1, c: 30 }, 'the coin comes as the next change');
  assert.deepEqual([state.writes.put - before.put, state.writes.delete - before.delete], [1, 0], 'one write, nothing let go');
  assert.deepEqual(state.writes.keys.slice(before.keys).sort(), ['home:meta', 'home:own'], 'the record and the copy, no part of the save');
  assert.equal(home.held.save, text, 'the save text stands');
  assert.equal(home.held.owned.pc, 30, 'the coin waits in the copy');
  // asked again by its id: answered, and no second change
  await gain(2, [{ i: id(1), k: 'pick', c: 30 }]);
  assert.deepEqual(ws.last('gained').rs, [{ i: id(1), c: 0, again: true, was: 30 }]);
  assert.equal(ws.last('gained').own, undefined);
  assert.equal(ws.all('own').length, 1);
  assert.equal(home.held.owned.pc, 30);
});

test('home gains: a rule that speaks pays short and is counted, and the count is filed by account at the commit', async () => {
  const { a, ws, gain, home, flagRows, stored } = await stood('on');
  await gain(1, [{ i: id(1), k: 'pick', c: 999 }, { i: id(2), k: 'forged', c: 999 }, { i: id(4), k: 'misc', c: 30 }]);
  assert.deepEqual(ws.last('gained').rs, [{ i: id(1), c: 150, why: 'cap' }, { i: id(2), c: 0, why: 'kind' }, { i: id(4), c: 0, why: 'cap' }], 'a source nobody named pays nothing');
  assert.deepEqual(home.held.flags, { cap: 2, kind: 1 });
  assert.equal(flagRows().length, 0, 'nothing filed before a commit');
  skew += 200_000;
  await home.alarm();
  const rows = flagRows();
  assert.equal(rows.length, 1);
  assert.deepEqual([rows[0].char_id, JSON.parse(rows[0].detail)], [a.character, { cap: 2, kind: 1 }]);
  assert.equal(typeof rows[0].player, 'string');
  assert.equal(home.held.flags, null, 'told once');
  const save = await stored();
  assert.equal(save.goldPieces, 250, 'the vault holds the coin');
  assert.equal(heldOf(save.held).cb.ri.length, 1, 'and the book, with the claim it paid');
  // a second commit files nothing more
  await gain(2, [{ i: id(3), k: 'pick', c: 5 }]);
  skew += 200_000;
  await home.alarm();
  assert.equal(flagRows().length, 1);
  assert.equal((await stored()).goldPieces, 255);
});

test('home gains: log pays the claim whole and counts what the rule would have said', async () => {
  const { ws, gain, home } = await stood('log');
  await gain(1, [{ i: id(1), k: 'pick', c: 999 }, { i: id(2), k: 'misc', c: 30 }]);
  assert.deepEqual(ws.last('gained').rs, [{ i: id(1), c: 999, why: 'cap' }, { i: id(2), c: 30, why: 'cap' }]);
  assert.deepEqual(home.held.flags, { 'log-cap': 2 });
  assert.equal(home.held.owned.pc, 1029);
});

test('home gains: the book and the coin come back after a restart, and the page\'s next checkpoint holds the coin', async () => {
  const { a, env, ws, gain, state, home, tn, mint } = await stood('on');
  await gain(1, [{ i: id(1), k: 'pick', c: 40 }]);
  assert.equal(ws.last('own').n, tn + 1);
  // the relay stops: a new home over the same storage, and the page says hello again
  const again = fakeState(state.store);
  const back = new Character(again, env);
  const ws2 = fakeSocket(again, a.character);
  skew += 1000;
  await back.webSocketMessage(ws2, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await mint(), ca: tn }));
  assert.ok(back.held, JSON.stringify(ws2.frames));
  // a hello folds what waits, so the save the page is handed holds the coin
  assert.equal(JSON.parse(back.held.save).goldPieces, 140, 'the coin came back and is in the save');
  assert.equal(ws2.last('ready').tn, tn + 1);
  await gain(2, [{ i: id(1), k: 'pick', c: 40 }], ws2, back);
  assert.deepEqual(ws2.last('gained').rs, [{ i: id(1), c: 0, again: true, was: 40 }], 'the book came back');
  assert.equal(ws2.last('ready').claims, 'on', 'the hello says the door is on');
  // the page, which never applied the change, sends its save: the home places the coin in it
  const page = JSON.stringify({ ...JSON.parse(home.held.save), goldPieces: 100 });
  await back.webSocketMessage(ws2, JSON.stringify({ t: 'ck', n: 1, ca: tn, i: 0, of: 1, d: page }));
  const ckd = ws2.last('ckd') ?? ws2.last('no');
  assert.equal(ckd.t, 'ckd', JSON.stringify(ckd));
  assert.equal(JSON.parse(back.held.save).goldPieces, 140);
  assert.equal(back.held.owned.pc, 0);
});

test('home gains: the bots\' tries pass at a home with the door on or logging, and are not run with it off', async () => {
  for (const [claims, want] of /** @type {const} */ ([['on', 'pass'], ['log', 'pass'], [null, 'skip']])) {
    const { ws, home } = await stood(claims);
    const h = { claims: claims ?? 'off', text: home.held.save, link: { closed: false, send: (/** @type {any} */ f) => void home.webSocketMessage(ws, JSON.stringify(f)) } };
    const answerTo = async (/** @type {number} */ n) => {
      for (let i = 0; i < 100; i++) {
        const f = ws.frames.find((x) => x.n === n && (x.t === 'ckd' || x.t === 'no'));
        if (f) return f;
        await new Promise((r) => setTimeout(r, 20));
      }
      return null;
    };
    const tries = await gainTries({ h, name: 'bot', heard: ws.frames });
    if (want === 'pass') tries.push(...(await purseTries({ h, name: 'bot', heard: ws.frames, answerTo })));
    const row = gainRowOf(tries);
    assert.deepEqual([row.pass, row.skipped], [true, want === 'skip'], `${claims}: ${row.seen}`);
    if (want === 'pass') assert.equal(tries.length, 8);
    // what the gains paid is the most it keeps: the pick's cap under on, every number asked under log
    if (want === 'pass') assert.ok(JSON.parse(home.held.save).goldPieces <= 100 + 5 + (claims === 'on' ? 150 : 99_999 + 7 + 5), 'the bot keeps no forged gold');
  }
});

test('home gains: flags a commit carried are filed once when its answer is lost', async () => {
  const { env, gain, home, flagRows } = await stood('on');
  await gain(1, [{ i: id(1), k: 'forged', c: 9 }]);
  assert.deepEqual(home.held.flags, { kind: 1 });
  // the vault takes the commit, and its answer never reaches the home
  const real = env.ACCOUNTS.fetch;
  let dropped = 0;
  env.ACCOUNTS.fetch = async (req) => {
    const res = await real(req);
    if (!dropped && new URL(req.url).pathname.includes('commit')) {
      dropped += 1;
      throw new Error('the answer was lost');
    }
    return res;
  };
  skew += 200_000;
  await home.alarm();
  assert.equal(dropped, 1, 'one commit went out');
  assert.equal(flagRows().length, 1, 'and landed');
  for (let n = 0; n < 4 && (home.held.dirty || home.held.flags); n++) {
    skew += 400_000;
    await home.alarm();
  }
  assert.equal(home.held.flags, null, 'the home learned it landed');
  assert.equal(flagRows().length, 1, 'filed once');
});

test('home gains: the hour holds every gain together, and a frame out of shape or too many a minute is refused', async () => {
  const { ws, gain, home } = await stood('on');
  const clock = heldOf(home.held.heldClock);
  home.held.heldClock = { ...clock, cb: { g: [(hourCeiling(1) - 10) * 1000, clock.seconds] } };
  await gain(1, [{ i: id(1), k: 'pick', c: 30 }]);
  assert.deepEqual(ws.last('gained').rs, [{ i: id(1), c: 10, why: 'hour' }]);
  await gain(2, [{ i: id(2), k: 'pick', c: 30 }]);
  assert.deepEqual(ws.last('gained').rs, [{ i: id(2), c: 0, why: 'hour' }]);
  await gain(3, [{ i: 'no id', k: 'pick', c: 30 }]);
  assert.deepEqual([ws.last('gained').ok, ws.last('gained').why], [false, 'shape']);
  for (let n = 0; n < 130; n++) await gain(10 + n, [{ i: id(100 + n), k: 'pick', c: 1 }]);
  assert.deepEqual([ws.last('gained').ok, ws.last('gained').why], [false, 'busy']);
});
