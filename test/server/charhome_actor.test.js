// A realm character's home (server/src/characterHome.js) over the real vault: the Worker of server-account on the real
// migrations, reached as the relay reaches it. The home's object state and its sockets are fakes of the runtime's
// calls; the clock is moved by hand.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { Character, VaultLine, charHomeDoor, groupsOf, _resetHomeKey } from '../../server/src/characterHome.js';
import {
  HOME_CLOSE,
  HOME_FLUSH_SOON_MS,
  HOME_FLUSH_LATER_MS,
  HOME_LINGER_MS,
  HOME_LEND_MS,
  HOME_PART_CHARS,
  framesOf,
  partsReader,
  urgentPrintOf,
  lineOf,
} from '../../src/net/realm/charHome.js';
import { VAULT_COMMIT_PATH, VAULT_GROUP_MAX } from '../../src/net/realm/vaultWire.js';
import { standService } from '../accountDb.mjs';
import { freshSave, realmJoinAt, recordOf } from '../realmSeat.mjs';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-home-pins';
const realNow = Date.now;
let skew = 0;
Date.now = () => realNow() + skew;
const later = (ms) => {
  skew += ms;
};

/** The runtime's object state: storage with its batched calls and the alarm, and the sockets it holds. */
function fakeState() {
  const store = new Map();
  const sockets = [];
  const st = {
    store,
    sockets,
    alarm: null,
    storage: {
      async get(k) {
        if (Array.isArray(k)) {
          assert.ok(k.length <= 128, 'a batched get takes 128 keys');
          return new Map(k.filter((x) => store.has(x)).map((x) => [x, structuredClone(store.get(x))]));
        }
        return structuredClone(store.get(k));
      },
      async put(k, v) {
        if (typeof k === 'object') {
          assert.ok(Object.keys(k).length <= 128, 'a batched put takes 128 keys');
          for (const [a, b] of Object.entries(k)) store.set(a, structuredClone(b));
        } else store.set(k, structuredClone(v));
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

/** A socket the home holds: what it was sent, how it closed, its attachment. */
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

async function stood() {
  _resetVaultKey();
  _resetHomeKey();
  skew = 0;
  const S = await standService({ VAULT_KEY: KEY });
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  S.env.IDENTITY_PUBLIC_KEY = pub;
  const asked = [];
  const lines = new Map();
  const env = {
    CHAR_HOME: 'on',
    VAULT_KEY: KEY,
    IDENTITY_PUBLIC_KEY: pub,
    ACCOUNTS: {
      fetch: async (req) => {
        const body = await req.clone().json().catch(() => null);
        asked.push({ path: new URL(req.url).pathname, body });
        return worker.fetch(req, S.env);
      },
    },
    VAULT_LINES: {
      idFromName: (n) => n,
      get: (n) => {
        if (!lines.has(n)) lines.set(n, new VaultLine({}, env));
        const line = lines.get(n);
        return { fetch: (url, init) => line.fetch(new Request(url, init)) };
      },
    },
  };
  /** Every line's waiting commits sent now, as its tick would. */
  const sendLines = async () => {
    await ticks();
    for (const l of lines.values()) {
      if (l.timer) clearTimeout(l.timer);
      l.timer = null;
      await l.send();
    }
  };
  /** The home's alarm, its line answered. */
  const ring = async (home) => {
    const p = home.alarm();
    await sendLines();
    await p;
  };
  const player = async (handle, save = null) => {
    const who = await S.seated(handle, { save });
    const tok = async () => {
      later(1000);   // a token's claims differ only by their second, and the home takes each token once
      return (await S.call('/v1/auth/token', { character: who.character }, who.secret)).body.token;
    };
    return { ...who, tok };
  };
  const row = (id) => S.env.DB._raw.prepare('SELECT seq, lease, lease_epoch FROM realm_characters WHERE id = ?').get(id);
  /** A home for `p`, its socket said hello. */
  const seat = async (p, state = fakeState()) => {
    const home = new Character(state, env);
    const ws = fakeSocket(state, p.character);
    await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', tok: await p.tok() }));
    return { home, ws, state };
  };
  const ck = (home, ws, n, save, summary = null) =>
    Promise.all(framesOf({ t: 'ck', n, summary }, JSON.stringify(save)).map((f) => home.webSocketMessage(ws, JSON.stringify(f))));
  return { S, env, asked, lines, sendLines, ring, player, row, seat, ck };
}

test('home: off unless CHAR_HOME is on and the vault key is set; only a socket for a realm id is handed on', async () => {
  const handed = [];
  const env = { CHAR_HOME: 'on', VAULT_KEY: 'k', CHARACTERS: { idFromName: (n) => n, get: (n) => ({ fetch: () => (handed.push(n), new Response('ok')) }) } };
  const ask = (path, env_, upgrade = 'websocket') =>
    charHomeDoor(new Request(`https://relay${path}`, { headers: upgrade ? { Upgrade: upgrade } : {} }), env_);
  const id = 'r0123456789abcdef0123';
  assert.equal((await ask(`/char/${id}`, { ...env, CHAR_HOME: 'off' })).status, 404);
  assert.equal((await ask(`/char/${id}`, { ...env, VAULT_KEY: '' })).status, 404);
  assert.equal((await ask('/char/not-a-realm-id', env)).status, 404);
  assert.equal((await ask(`/char/${id}`, env, null)).status, 426);
  assert.equal(await (await ask(`/char/${id}`, env)).text(), 'ok');
  assert.deepEqual(handed, [id]);
});

test('home: a hello checks the character out with the player\'s token and hands the save over; another\'s token or one said twice is refused', async () => {
  const { player, row, seat, env } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 77 }));
  const b = await player('Brenna');
  const { home, ws, state } = await seat(a);
  const ready = ws.last('ready');
  assert.equal(ready.seq, 1);
  assert.equal(JSON.parse(ready.d).goldPieces, 77);
  assert.equal(row(a.character).lease, home.held.lease, 'the vault holds the home\'s lease');
  assert.equal(state.store.get('home:meta').lease, home.held.lease, 'and the home keeps it in its storage');
  // Brenna's token at Aldric's home
  const other = fakeSocket(state, a.character);
  await home.webSocketMessage(other, JSON.stringify({ t: 'hello', tok: await b.tok() }));
  assert.equal(other.closed.code, HOME_CLOSE.refused);
  // a token said twice
  const tok = await a.tok();
  const fresh = new Character(fakeState(), env);
  const w1 = fakeSocket(fresh.state, a.character);
  await fresh.webSocketMessage(w1, JSON.stringify({ t: 'hello', tok }));
  const w2 = fakeSocket(fresh.state, a.character);
  await fresh.webSocketMessage(w2, JSON.stringify({ t: 'hello', tok }));
  assert.equal(w2.closed.code, HOME_CLOSE.refused, 'a token is taken once');
  assert.equal(w1.closed, null, 'a refused hello takes nothing over');
  const w3 = fakeSocket(fresh.state, a.character);
  await fresh.webSocketMessage(w3, JSON.stringify({ t: 'hello', tok: await a.tok() }));
  assert.equal(w1.closed.code, HOME_CLOSE.replaced, 'the newest socket holds the character');
  assert.ok(w3.last('ready'));
});

test('home: a checkpoint is kept and answered; gold, items or the level go to the vault soon, anything else later', async () => {
  const { S, player, seat, ck, ring, row } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  const { home, ws, state } = await seat(a);
  await ck(home, ws, 1, freshSave({ name: 'Aldric', goldPieces: 50, posX: 10 }));
  assert.deepEqual(ws.last('ckd'), { t: 'ckd', n: 1 });
  assert.equal(state.store.get('home:meta').dirty, true, 'kept before it is answered');
  const due = home.held.due - Date.now();
  assert.ok(due > HOME_FLUSH_LATER_MS - 1000 && due <= HOME_FLUSH_LATER_MS, `a walk waits for later (${due} ms)`);
  await ck(home, ws, 2, freshSave({ name: 'Aldric', goldPieces: 60, posX: 11 }));
  const soon = home.held.due - Date.now();
  assert.ok(soon > 0 && soon <= HOME_FLUSH_SOON_MS, `gold goes soon (${soon} ms)`);
  assert.equal(state.alarm, home.held.due, 'the alarm is set at it');
  await ring(home);
  assert.equal(row(a.character).seq, 1, 'not before it is due');
  later(HOME_FLUSH_SOON_MS);
  await ring(home);
  assert.equal(row(a.character).seq, 2);
  assert.equal(recordOf(S.env, a.character).goldPieces, 60);
  assert.deepEqual([ws.last('saved').seq, ws.last('saved').held], [2, null]);
  assert.equal(home.held.dirty, false);
  assert.equal(state.alarm, null, 'nothing more to do');
});

test('home: many homes\' commits go to the vault as one request, one transaction', async () => {
  const { player, seat, ck, row, asked, sendLines } = await stood();
  const seated = [];
  for (const n of ['Aldric', 'Brenna', 'Corwin']) {
    const p = await player(n);
    seated.push({ p, ...(await seat(p)) });
  }
  for (const s of seated) await ck(s.home, s.ws, 1, freshSave({ name: s.p.handle, goldPieces: 120 }));
  later(HOME_FLUSH_SOON_MS);
  const before = asked.filter((x) => x.path === VAULT_COMMIT_PATH).length;
  // the three ring together; their lines gather them
  const rung = seated.map((s) => s.home.alarm());
  await sendLines();
  await Promise.all(rung);
  const commits = asked.filter((x) => x.path === VAULT_COMMIT_PATH).slice(before);
  const lineCount = new Set(seated.map((s) => lineOf(s.p.character))).size;
  assert.equal(commits.length, lineCount, 'one request a line');
  assert.equal(commits.reduce((n, c) => n + c.body.entries.length, 0), 3);
  for (const s of seated) assert.equal(row(s.p.character).seq, 2);
});

test('home: a newer checkout fences the home - a tab\'s join leaves its commit stale, and the page is told the character is lost', async () => {
  const { S, player, seat, ck, ring, row } = await stood();
  const a = await player('Aldric');
  const { home, ws, state } = await seat(a);
  await realmJoinAt(S.env, a.secret, a.character);
  await ck(home, ws, 1, freshSave({ goldPieces: 999 }));
  later(HOME_FLUSH_SOON_MS);
  await ring(home);
  assert.equal(ws.last('lost').why, 'stale');
  assert.equal(ws.closed.code, HOME_CLOSE.lost);
  assert.equal(home.held, null);
  assert.equal(state.store.size, 0, 'nothing of it is kept');
  assert.equal(row(a.character).seq, 1, 'the tab\'s record stands');
});

test('home: a socket that closes keeps the character for a reconnect; past the wait the home commits and gives the lease back', async () => {
  const { player, seat, ck, ring, row } = await stood();
  const a = await player('Aldric');
  const { home, ws, state } = await seat(a);
  const epoch = row(a.character).lease_epoch;
  await home.webSocketClose(ws);
  ws.closed = { code: 1006 };
  assert.ok(home.held.linger > Date.now());
  // a reconnect inside the wait: the same checkout, no new epoch
  const back = fakeSocket(state, a.character);
  await home.webSocketMessage(back, JSON.stringify({ t: 'hello', tok: await a.tok() }));
  assert.equal(back.last('ready').seq, 1);
  assert.equal(row(a.character).lease_epoch, epoch);
  assert.equal(home.held.linger, null);
  await ck(home, back, 1, freshSave({ name: 'Aldric', posX: 3 }));
  await home.webSocketClose(back);
  back.closed = { code: 1006 };
  later(HOME_LINGER_MS);
  await ring(home);
  assert.equal(row(a.character).seq, 2, 'what waited for later went before it let go');
  assert.equal(row(a.character).lease, null, 'and the lease went back');
  assert.equal(home.held, null);
  assert.equal(state.store.size, 0);
});

test('home: a home that woke from its storage commits what it kept - the same lease and save', async () => {
  const { S, player, seat, ck, ring, row, env } = await stood();
  const a = await player('Aldric');
  const { home, ws, state } = await seat(a);
  await ck(home, ws, 1, freshSave({ name: 'Aldric', goldPieces: 140 }));
  const woke = new Character(state, env);
  later(HOME_FLUSH_SOON_MS);
  await ring(woke);
  assert.equal(row(a.character).seq, 2);
  assert.equal(recordOf(S.env, a.character).goldPieces, 140);
});

test('home: a bye commits and gives the character back at once', async () => {
  const { player, seat, ck, ring, row } = await stood();
  const a = await player('Aldric');
  const { home, ws, state } = await seat(a);
  await ck(home, ws, 1, freshSave({ name: 'Aldric', posX: 9 }));
  await home.webSocketMessage(ws, JSON.stringify({ t: 'bye' }));
  assert.ok(state.alarm <= Date.now(), 'the alarm is now');
  await ring(home);
  assert.deepEqual([row(a.character).seq, row(a.character).lease], [2, null]);
  assert.ok(ws.last('bye'));
  assert.equal(ws.closed.code, 1000);
});

test('home: a save longer than a frame comes in parts both ways, and a part out of order starts again', async () => {
  const { S, player, seat, ck, ring } = await stood();
  const long = 'x'.repeat(HOME_PART_CHARS + 1000);
  const a = await player('Aldric', freshSave({ name: 'Aldric', notes: long }));
  const { home, ws } = await seat(a);
  const parts = ws.frames.filter((f) => f.t === 'ready');
  assert.equal(parts.length, 2);
  assert.equal(JSON.parse(parts.map((f) => f.d).join('')).notes, long);
  await ck(home, ws, 1, freshSave({ name: 'Aldric', notes: long, goldPieces: 130 }));
  assert.deepEqual(ws.last('ckd'), { t: 'ckd', n: 1 });
  later(HOME_FLUSH_SOON_MS);
  await ring(home);
  assert.equal(recordOf(S.env, a.character).notes, long);
  const r = partsReader(1e6);
  assert.equal(r.take({ i: 1, of: 2, d: 'b' }), null);
  assert.equal(r.take({ i: 0, of: 2, d: 'a' }), null);
  assert.equal(r.take({ i: 1, of: 2, d: 'b' }), 'ab');
  assert.equal(partsReader(3).take({ i: 0, of: 1, d: 'abcd' }), null, 'past its bound');
});

test('home: a vault away is tried again later, and a commit whose answer was lost is the vault\'s one on', async () => {
  const { player, seat, ck, ring, row, env } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await seat(a);
  await ck(home, ws, 1, freshSave({ name: 'Aldric', goldPieces: 150 }));
  later(HOME_FLUSH_SOON_MS);
  const real = env.ACCOUNTS.fetch;
  // the commit lands, and its answer is lost on the way back
  env.ACCOUNTS.fetch = async (req) => {
    await real(req);
    throw new Error('the line dropped');
  };
  await ring(home);
  env.ACCOUNTS.fetch = real;
  assert.equal(row(a.character).seq, 2, 'it landed');
  assert.equal(home.held.seq, 1, 'the home does not know');
  assert.equal(home.held.unsure, true);
  assert.ok(home.held.due > Date.now(), 'tried again later');
  later(60_000);
  await ring(home);
  assert.equal(home.held.seq, 2, 'the vault one on is its own write');
  await ring(home);
  assert.equal(row(a.character).seq, 3, 'and the newest save goes after it');
  assert.equal(home.held.dirty, false);
  assert.equal(ws.last('lost'), undefined);
});

test('home: a group holds at most its count and its bytes, and one character once', () => {
  const w = (id, n = 10) => ({ entry: { id, save: 'x'.repeat(n) } });
  assert.deepEqual(groupsOf([w('a'), w('b'), w('a')]).map((g) => g.map((x) => x.entry.id)), [['a', 'b'], ['a']]);
  const many = Array.from({ length: VAULT_GROUP_MAX + 5 }, (_, i) => w(`c${i}`));
  assert.deepEqual(groupsOf(many).map((g) => g.length), [VAULT_GROUP_MAX, 5]);
  assert.deepEqual(groupsOf([w('big', 40 * 1024 * 1024), w('small')]).map((g) => g.length), [1, 1], 'one save past the bound goes alone');
});

test('home: a save\'s print moves with its gold, its pieces and its level, never with a piece\'s wear or a step', () => {
  const sword = { templateIndex: 120, uid: 'u0123456789abcdef', currentCondition: 1000, value: 100 };
  const base = freshSave({ goldPieces: 10, items: [sword] });
  const print = urgentPrintOf(base);
  assert.equal(urgentPrintOf({ ...base, posX: 5 }), print);
  assert.equal(urgentPrintOf({ ...base, items: [{ ...sword, currentCondition: 400 }] }), print);
  assert.notEqual(urgentPrintOf({ ...base, goldPieces: 11 }), print);
  assert.notEqual(urgentPrintOf({ ...base, level: 2 }), print);
  assert.notEqual(urgentPrintOf({ ...base, items: [] }), print);
  assert.notEqual(urgentPrintOf({ ...base, items: [sword, { templateIndex: 7, stackCount: 3 }] }), print);
});

test('home: a piece the save\'s judge finds goes to the vault soon, though its value is the same (mutants: the judge left out of the print)', async () => {
  const { player, seat, ck } = await stood();
  const sword = { templateIndex: 120, uid: 'u0123456789abcdef', material: 2, quality: 2, stackCount: 1, currentCondition: 1000, maxCondition: 1000 };
  const forged = { ...sword, enchantments: [null] };
  assert.equal(urgentPrintOf(freshSave({ items: [forged] })), urgentPrintOf(freshSave({ items: [sword] })), 'its value is the same');
  const a = await player('Aldric', freshSave({ name: 'Aldric', items: [sword] }));
  const { home, ws } = await seat(a);
  await ck(home, ws, 1, freshSave({ name: 'Aldric', items: [sword], posX: 4 }));
  assert.ok(home.held.due - Date.now() > HOME_FLUSH_SOON_MS, 'a walk waits');
  await ck(home, ws, 2, freshSave({ name: 'Aldric', items: [forged], posX: 4 }));
  const soon = home.held.due - Date.now();
  assert.ok(soon > 0 && soon <= HOME_FLUSH_SOON_MS, `a finding goes soon (${soon} ms)`);
});

/** The page asks for the lease, the home's line answered; the `lent` frame it got. */
const lend = async (home, ws, n, sendLines) => {
  const p = home.webSocketMessage(ws, JSON.stringify({ t: 'lend', n }));
  await sendLines();
  await p;
  return ws.last('lent');
};
/** An act under the lent lease, landed as prepareRealmRecord lands one: the record one on, at an object of its own. */
const actOn = (S, id, lease, save) => {
  const r = S.env.DB._raw.prepare('SELECT seq FROM realm_characters WHERE id = ? AND lease = ?').get(id, lease);
  assert.ok(r, 'the act runs under the lent lease');
  const key = `act-${id}-${r.seq + 1}`;
  const bytes = new TextEncoder().encode(JSON.stringify(save));
  S.env.SAVES._map.set(key, bytes);
  S.env.DB._raw.prepare('UPDATE realm_characters SET seq = ?, obj = ?, bytes = ? WHERE id = ?').run(r.seq + 1, key, bytes.byteLength, id);
  return r.seq + 1;
};

test('home: an act borrows the lease - what waits is committed first, checkpoints wait while it is out, and the record comes back with the act\'s change (mutants: the lease lent before the commit; a checkpoint taken while lent; the record not read again)', async () => {
  const { S, player, seat, ck, ring, row, sendLines } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  const { home, ws } = await seat(a);
  await ck(home, ws, 1, freshSave({ name: 'Aldric', goldPieces: 80, posX: 2 }));
  const lent = await lend(home, ws, 7, sendLines);
  assert.equal(row(a.character).seq, 2, 'what waited went first');
  assert.deepEqual(lent, { t: 'lent', n: 7, lease: home.held.lease, seq: 2 });
  await ck(home, ws, 2, freshSave({ name: 'Aldric', goldPieces: 9999 }));
  assert.deepEqual(ws.last('no'), { t: 'no', why: 'held', n: 2 });
  const seq = actOn(S, a.character, lent.lease, freshSave({ name: 'Aldric', goldPieces: 30, posX: 2 }));
  await home.webSocketMessage(ws, JSON.stringify({ t: 'acted', n: 7, seq }));
  assert.deepEqual(ws.last('back'), { t: 'back', n: 7, seq: 3 });
  assert.equal(JSON.parse(home.held.save).goldPieces, 30, "the home holds the act's record");
  await ck(home, ws, 3, freshSave({ name: 'Aldric', goldPieces: 35, posX: 2 }));
  assert.deepEqual(ws.last('ckd'), { t: 'ckd', n: 3 });
  later(HOME_FLUSH_SOON_MS);
  await ring(home);
  assert.equal(row(a.character).seq, 4);
  assert.equal(recordOf(S.env, a.character).goldPieces, 35);
});

test('home: a lend over a commit that will not land is refused, and a second lend waits for the first (mutants: the lease lent over an unsent save)', async () => {
  const { player, seat, ck, sendLines, env } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await seat(a);
  await ck(home, ws, 1, freshSave({ name: 'Aldric', goldPieces: 80 }));
  const ask = env.ACCOUNTS.fetch;
  env.ACCOUNTS.fetch = async () => {
    throw new Error('the vault is away');
  };
  assert.equal(await lend(home, ws, 1, sendLines), undefined);
  assert.deepEqual(ws.last('no'), { t: 'no', why: 'offline', n: 1 });
  assert.equal(home.held.lent, null);
  assert.equal(home.held.dirty, true, 'the save still waits');
  env.ACCOUNTS.fetch = ask;
  const lent = await lend(home, ws, 2, sendLines);
  assert.equal(lent.seq, 2);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'lend', n: 3 }));
  assert.deepEqual(ws.last('no'), { t: 'no', why: 'busy', n: 3 });
});

test('home: a lent lease not given back is taken back, and a new socket waits while it is out (mutants: the lend never timed out; a hello taken while lent)', async () => {
  const { player, seat, ring, sendLines } = await stood();
  const a = await player('Aldric');
  const { home, ws, state } = await seat(a);
  const lent = await lend(home, ws, 1, sendLines);
  assert.equal(lent.seq, 1);
  assert.equal(state.alarm, home.held.lent.until, 'the alarm waits for it');
  const other = fakeSocket(state, a.character);
  await home.webSocketMessage(other, JSON.stringify({ t: 'hello', tok: await a.tok() }));
  assert.deepEqual([other.closed.code, other.closed.why], [1013, 'lent']);
  assert.equal(ws.closed, null, 'the lender keeps the character');
  later(HOME_LEND_MS);
  await ring(home);
  assert.deepEqual(ws.last('back'), { t: 'back', n: 1, seq: 1 });
  assert.equal(home.held.lent, null);
});

test('home: a death runs on the lent lease - held for a Resurrect, the home keeps the character and writes nothing; a tombstone loses it (mutants: a held death lost; a checkpoint of the dead taken)', async () => {
  const { S, player, seat, ck, sendLines } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await seat(a);
  let lent = await lend(home, ws, 1, sendLines);
  assert.equal((await S.call('/v1/realm/die', { id: a.character, lease: lent.lease, hold: true }, a.secret)).status, 200);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'acted', n: 1, seq: lent.seq }));
  assert.deepEqual(ws.last('back'), { t: 'back', n: 1, seq: 1, dead: true });
  await ck(home, ws, 1, freshSave({ goldPieces: 1 }));
  assert.deepEqual(ws.last('no'), { t: 'no', why: 'dead', n: 1 });
  lent = await lend(home, ws, 2, sendLines);
  assert.equal(lent.lease, home.held.lease, "the lease still lends, for a Resurrect or the hold's end");
  assert.equal((await S.call('/v1/realm/die', { id: a.character, lease: lent.lease }, a.secret)).status, 200);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'acted', n: 2, seq: lent.seq }));
  assert.equal(ws.last('lost').why, 'dead');
  assert.equal(home.held, null);
});
