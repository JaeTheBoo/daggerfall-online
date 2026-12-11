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
  HOME_RETRY_MS,
  HOME_PART_CHARS,
  HOME_FRAME_MAX,
  HOME_STAMP_FIELD,
  framesOf,
  partsReader,
  urgentPrintOf,
  lineOf,
  HOME_LAW_V,
} from '../../src/net/realm/charHome.js';
import {
  VAULT_COMMIT_PATH,
  VAULT_CHECKOUT_PATH,
  VAULT_RELEASE_PATH,
  VAULT_GROUP_MAX,
  VAULT_GROUP_BYTES_MAX,
} from '../../src/net/realm/vaultWire.js';
import { REALM_TEXT_MAX_BYTES } from '../../src/net/realm/realmSaveCodec.js';
import { verifyToken, claimsValid } from '../../src/net/identityToken.js';
import { standService } from '../accountDb.mjs';
import { freshSave, realmJoinAt, recordOf, seatRealm } from '../realmSeat.mjs';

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
  // these pins walk a tab's join, which the homes' door lets through only under measure
  const S = await standService({ VAULT_KEY: KEY, HOME_DOOR: 'measure' });
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  S.env.IDENTITY_PUBLIC_KEY = pub;
  const asked = [];
  const lines = new Map();
  /** The homes the relay holds, by realm id: one asks another to let go through CHARACTERS, as on the relay. */
  const homes = new Map();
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
    CHARACTERS: {
      idFromName: (n) => n,
      get: (n) => {
        if (!homes.has(n)) homes.set(n, new Character(fakeState(), env));
        const home = homes.get(n);
        return { fetch: (req, init) => home.fetch(new Request(req, init)) };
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
    const tok = async (ask = {}) => {
      later(1000);   // a token's claims differ only by their second, and the home takes each token once
      return (await S.call('/v1/auth/token', { character: who.character, home: true, ...ask }, who.secret)).body.token;
    };
    return { ...who, tok };
  };
  const row = (id) => S.env.DB._raw.prepare('SELECT seq, lease, lease_epoch FROM realm_characters WHERE id = ?').get(id);
  /** A home for `p`, its socket said hello. */
  const seat = async (p, state = fakeState(), tok = null) => {
    const home = new Character(state, env);
    homes.set(p.character, home);
    const ws = fakeSocket(state, p.character);
    await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: tok ?? (await p.tok()) }));
    return { home, ws, state };
  };
  /** A checkpoint as the page sends it: its save names the character, as every save the page writes does. */
  const ck = (home, ws, n, save, summary = null) =>
    Promise.all(
      framesOf({ t: 'ck', n, summary }, JSON.stringify({ characterId: ws.deserializeAttachment().id, ...save })).map((f) =>
        home.webSocketMessage(ws, JSON.stringify(f)),
      ),
    );
  /** Whether any line holds a commit waiting for its tick. */
  const lineWaits = () => [...lines.values()].some((l) => l.waiting.length > 0);
  return { S, env, asked, lines, sendLines, ring, player, row, seat, ck, lineWaits };
}

/** Turns of the loop until `cond` holds: a step that runs across several awaits, reached without a clock. */
const until = async (cond, n = 500) => {
  for (let i = 0; i < n && !cond(); i++) await new Promise((r) => setImmediate(r));
  assert.ok(cond(), 'the awaited step came');
};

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
  await home.webSocketMessage(other, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await b.tok() }));
  assert.equal(other.closed.code, HOME_CLOSE.refused);
  // a token said twice
  const tok = await a.tok();
  const fresh = new Character(fakeState(), env);
  const w1 = fakeSocket(fresh.state, a.character);
  await fresh.webSocketMessage(w1, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok }));
  const w2 = fakeSocket(fresh.state, a.character);
  await fresh.webSocketMessage(w2, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok }));
  assert.equal(w2.closed.code, HOME_CLOSE.refused, 'a token is taken once');
  assert.equal(w1.closed, null, 'a refused hello takes nothing over');
  const w3 = fakeSocket(fresh.state, a.character);
  await fresh.webSocketMessage(w3, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await a.tok() }));
  assert.equal(w1.closed.code, HOME_CLOSE.replaced, 'the newest socket holds the character');
  assert.ok(w3.last('ready'));
});

test('home: a checkpoint is kept and answered; gold, items or the level go to the vault soon, anything else later', async () => {
  const { S, player, seat, ck, ring, row } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  const { home, ws, state } = await seat(a);
  await ck(home, ws, 1, freshSave({ name: 'Aldric', goldPieces: 50, readiedSpellIndex: 10 }));
  assert.deepEqual(ws.last('ckd'), { t: 'ckd', n: 1 });
  assert.equal(state.store.get('home:meta').dirty, true, 'kept before it is answered');
  const due = home.held.due - Date.now();
  assert.ok(due > HOME_FLUSH_LATER_MS - 1000 && due <= HOME_FLUSH_LATER_MS, `a walk waits for later (${due} ms)`);
  await ck(home, ws, 2, freshSave({ name: 'Aldric', goldPieces: 60, readiedSpellIndex: 11 }));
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
  await home.webSocketMessage(back, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await a.tok() }));
  assert.equal(back.last('ready').seq, 1);
  assert.equal(row(a.character).lease_epoch, epoch);
  assert.equal(home.held.linger, null);
  await ck(home, back, 1, freshSave({ name: 'Aldric', readiedSpellIndex: 3 }));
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
  await ck(home, ws, 1, freshSave({ name: 'Aldric', readiedSpellIndex: 9 }));
  await home.webSocketMessage(ws, JSON.stringify({ t: 'bye' }));
  assert.ok(state.alarm <= Date.now(), 'the alarm is now');
  await ring(home);
  assert.deepEqual([row(a.character).seq, row(a.character).lease], [2, null]);
  assert.ok(ws.last('bye'));
  assert.equal(ws.closed.code, 1000);
});

test('home: a character at rest boots again - after a bye, a mint asked for a home signs ri, and the world is never handed it (mutants: ri unsigned; ri signed unasked; ri for the dead; ri refused at the hello)', async () => {
  const { S, player, seat, ring, row } = await stood();
  const claimsOf = async (tok) => (await verifyToken(tok, S.identityPublic, { subtle, nowS: Math.floor(Date.now() / 1000) })).claims;
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 70 }));
  const one = await seat(a);
  await one.home.webSocketMessage(one.ws, JSON.stringify({ t: 'bye' }));
  await ring(one.home);
  assert.equal(row(a.character).lease, null, 'at rest');
  const world = await claimsOf(await a.tok({ home: false }));
  assert.deepEqual([world.rc, 'ci' in world, 'ri' in world], [0, false, false], 'a mint for the world: no character');
  const tok = await a.tok({ home: true });
  const asked = await claimsOf(tok);
  assert.deepEqual([asked.rc, 'ci' in asked, asked.ri], [0, false, a.character], 'rc 0, so the world refuses it');
  assert.equal(claimsValid(asked), true);
  assert.equal(claimsValid({ ...asked, rc: 1, ci: a.character }), false, 'never beside the realm\'s yes');
  assert.equal(claimsValid({ ...asked, ri: 'Aldric' }), false, 'a realm id alone');
  const two = await seat(a, undefined, tok);
  assert.ok(two.ws.last('ready'), 'the home checked it out');
  assert.equal(two.home.held.id, a.character);
  assert.ok(row(a.character).lease, 'in play again, under the home');
  const inPlay = await claimsOf(await a.tok({ home: true }));
  assert.deepEqual([inPlay.rc, inPlay.ci, 'ri' in inPlay], [1, a.character, false], 'in play: the token as ever');
  S.env.DB._raw.prepare('UPDATE realm_characters SET lease = NULL, dead_at = 1 WHERE id = ?').run(a.character);
  assert.equal('ri' in (await claimsOf(await a.tok({ home: true }))), false, 'the dead: none');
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
  assert.equal(urgentPrintOf({ ...base, readiedSpellIndex: 5 }), print);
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
  await ck(home, ws, 1, freshSave({ name: 'Aldric', items: [sword], readiedSpellIndex: 4 }));
  assert.ok(home.held.due - Date.now() > HOME_FLUSH_SOON_MS, 'a walk waits');
  await ck(home, ws, 2, freshSave({ name: 'Aldric', items: [forged], readiedSpellIndex: 4 }));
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
  await ck(home, ws, 1, freshSave({ name: 'Aldric', goldPieces: 80, readiedSpellIndex: 2 }));
  const lent = await lend(home, ws, 7, sendLines);
  assert.equal(row(a.character).seq, 2, 'what waited went first');
  assert.deepEqual(lent, { t: 'lent', n: 7, lease: home.held.lease, seq: 2 });
  await ck(home, ws, 2, freshSave({ name: 'Aldric', goldPieces: 9999 }));
  assert.deepEqual(ws.last('no'), { t: 'no', why: 'held', n: 2 });
  const seq = actOn(S, a.character, lent.lease, freshSave({ name: 'Aldric', goldPieces: 30, readiedSpellIndex: 2 }));
  await home.webSocketMessage(ws, JSON.stringify({ t: 'acted', n: 7, seq }));
  assert.deepEqual(ws.last('back'), { t: 'back', n: 7, seq: 3, g: { c: -50 } }, "the gold the act moved, coin and paper, told");
  assert.equal(JSON.parse(home.held.save).goldPieces, 30, "the home holds the act's record");
  await ck(home, ws, 3, freshSave({ name: 'Aldric', goldPieces: 35, readiedSpellIndex: 2 }));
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
  await home.webSocketMessage(other, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await a.tok() }));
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

test('home: a page that leaves after a death held for a Resurrect is let go as any other, and nothing of the dead is written (mutants: a let-go writes for the dead)', async () => {
  const { S, player, seat, ck, ring, row, sendLines } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await seat(a);
  // stamped as a page stamps its checkpoint: the save a let-go writes the held clock into, were the character alive
  await ck(home, ws, 1, { ...freshSave({ name: 'Aldric', goldPieces: 1 }), [HOME_STAMP_FIELD]: `${'ab'.repeat(8)}.1` });
  const lent = await lend(home, ws, 1, sendLines);
  assert.equal((await S.call('/v1/realm/die', { id: a.character, lease: lent.lease, hold: true }, a.secret)).status, 200);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'acted', n: 1, seq: lent.seq }));
  assert.equal(home.held.dead, true, 'the home holds the fall');
  later(60_000);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'bye' }));
  await ring(home);
  assert.equal(home.held, null);
  assert.ok(ws.last('bye'), 'the page hears its bye, and no loss');
  assert.equal(ws.closed.code, 1000);
  assert.equal(row(a.character).seq, lent.seq, 'the record stands as the fall left it');
});

test('home: a save full of quotes and backslashes rides in parts both ways, though each part is near twice its length as a frame (mutants: the frame bound on a part\'s own length)', async () => {
  const { S, player, seat, ck, ring } = await stood();
  const odd = '"\\'.repeat(Math.ceil(HOME_PART_CHARS * 0.6));
  const a = await player('Aldric', freshSave({ name: 'Aldric', notes: odd }));
  const { home, ws } = await seat(a);
  const parts = ws.frames.filter((f) => f.t === 'ready');
  assert.ok(parts.length >= 2, 'the save is past one part');
  const longest = Math.max(...parts.map((f) => JSON.stringify(f).length));
  assert.ok(longest > HOME_PART_CHARS * 1.5, `a part is near twice its length as a frame (${longest})`);
  assert.ok(longest <= HOME_FRAME_MAX, 'and each frame the home sends is within the bound');
  assert.equal(JSON.parse(parts.map((f) => f.d).join('')).notes, odd);
  await ck(home, ws, 1, freshSave({ name: 'Aldric', notes: odd, goldPieces: 130 }));
  assert.equal(ws.closed, null, 'the page\'s frames are taken');
  assert.deepEqual(ws.last('ckd'), { t: 'ckd', n: 1 });
  later(HOME_FLUSH_SOON_MS);
  await ring(home);
  assert.equal(recordOf(S.env, a.character).notes, odd);
});

test('home: a home that stopped with a commit out takes the vault one on as its own write, not as the record moved (mutants: the commit out not kept before it goes)', async () => {
  const { S, player, seat, ck, ring, row, env, sendLines, lineWaits } = await stood();
  const a = await player('Aldric');
  const { home, ws, state } = await seat(a);
  await ck(home, ws, 1, freshSave({ name: 'Aldric', goldPieces: 150 }));
  later(HOME_FLUSH_SOON_MS);
  const rung = home.alarm();
  await until(lineWaits);
  // the home stops here: its storage as it stood with the commit out, and no socket
  const after = fakeState();
  for (const [k, v] of state.store) after.store.set(k, structuredClone(v));
  await sendLines();
  await rung;
  assert.equal(row(a.character).seq, 2, 'the commit landed, and nobody heard');
  const woke = new Character(after, env);
  await ring(woke);
  assert.ok(woke.held, 'the character is kept');
  assert.equal(woke.held.seq, 2, 'the vault one on is its own write');
  await ring(woke);
  assert.equal(row(a.character).seq, 3, 'and its save goes after it');
  assert.equal(recordOf(S.env, a.character).goldPieces, 150);
});

test('home: a vault line sends a character\'s later commit only once its earlier one is answered, in one tick or the next (mutants: the line\'s groups sent all at once)', async () => {
  const seen = [];
  let slow = true;
  const env = {
    VAULT_KEY: KEY,
    ACCOUNTS: {
      fetch: async (req) => {
        const { entries } = await req.json();
        const tag = entries.map((e) => e.save).join(',');
        const wait = slow;
        slow = false;
        seen.push(`in ${tag}`);
        if (wait) await new Promise((r) => setTimeout(r, 30));
        seen.push(`out ${tag}`);
        return new Response(JSON.stringify({ results: entries.map((e) => ({ id: e.id, ok: true, seq: e.seq })) }), {
          headers: { 'content-type': 'application/json' },
        });
      },
    },
  };
  const line = new VaultLine({}, env);
  const post = (save) => line.fetch(new Request('https://line/commit', { method: 'POST', body: JSON.stringify({ id: 'r1', seq: 2, save }) }));
  const tick = async () => {
    await ticks();
    clearTimeout(line.timer);
    line.timer = null;
    return line.send();
  };
  const both = [post('one'), post('two')];
  await tick();
  await Promise.all(both);
  assert.deepEqual(seen, ['in one', 'out one', 'in two', 'out two']);
  seen.length = 0;
  slow = true;
  const first = post('three');
  const sent = tick();
  const second = post('four');
  await Promise.all([sent, tick(), first, second]);
  assert.deepEqual(seen, ['in three', 'out three', 'in four', 'out four']);
});

test('home: a release looks again in the queue - a hello since the alarm looked keeps the character, and one during the release waits and finds the home empty (mutants: the release not looked at again in the queue)', async () => {
  const { player, seat, ck, ring, row, env, sendLines, lineWaits } = await stood();
  const a = await player('Aldric');
  const { home, ws, state } = await seat(a);
  await ck(home, ws, 1, freshSave({ name: 'Aldric', goldPieces: 150 }));
  await home.webSocketClose(ws);
  ws.closed = { code: 1006 };
  later(HOME_LINGER_MS);
  // the alarm looks, decides to let go, and commits first; a reconnect comes while the commit is out
  const rung = home.alarm();
  await until(lineWaits);
  const back = fakeSocket(state, a.character);
  await home.webSocketMessage(back, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await a.tok() }));
  await sendLines();
  await rung;
  assert.equal(row(a.character).seq, 2);
  assert.ok(home.held, 'the reconnect keeps the character');
  assert.equal(back.closed, null);
  assert.equal(row(a.character).lease, home.held.lease);
  // a reconnect and a checkpoint while the lease goes back
  await home.webSocketClose(back);
  back.closed = { code: 1006 };
  later(HOME_LINGER_MS);
  const real = env.ACCOUNTS.fetch;
  let open = () => {};
  let held = false;
  const gate = new Promise((r) => {
    open = r;
  });
  env.ACCOUNTS.fetch = async (req) => {
    if (new URL(req.url).pathname === VAULT_RELEASE_PATH && !held) {
      held = true;
      await gate;
    }
    return real(req);
  };
  const tok = await a.tok();
  const going = ring(home);
  await until(() => held);
  const third = fakeSocket(state, a.character);
  const hello = home.webSocketMessage(third, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok }));
  const kept = ck(home, third, 3, freshSave({ name: 'Aldric', goldPieces: 170 }));
  await ticks();
  open();
  await Promise.all([going, hello, kept]);
  env.ACCOUNTS.fetch = real;
  assert.ok(third.last('ready'), 'the hello waited, then checked out again');
  assert.deepEqual(third.last('ckd'), { t: 'ckd', n: 3 });
  assert.ok(home.held?.dirty, 'and the checkpoint it was answered for is held');
  assert.equal(JSON.parse(home.held.save).goldPieces, 170);
  assert.equal(row(a.character).lease, home.held.lease, 'under a lease the vault holds');
});

test('home: a home that restarts with its sockets gone starts the wait for a reconnect, and past it gives the lease back (mutants: no wait started on a restart)', async () => {
  const { player, seat, ring, row, env } = await stood();
  const a = await player('Aldric');
  const { ws, state } = await seat(a);
  ws.closed = { code: 1006 };   // the restart takes the socket, and no close reaches the home
  const woke = new Character(state, env);
  await woke.alarm();
  assert.ok(woke.held.linger > Date.now(), 'the wait starts when it wakes');
  assert.equal(state.alarm, woke.held.linger);
  later(HOME_LINGER_MS);
  await ring(woke);
  assert.equal(row(a.character).lease, null, 'the lease went back');
  assert.equal(woke.held, null);
  assert.equal(state.store.size, 0);
});

test('home: a save past the vault\'s bound in bytes is refused by the home, though its characters fit the reader (mutants: the bound in bytes left to the vault)', async () => {
  const { player, seat, ck } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await seat(a);
  // three bytes a character: past the vault's bound in bytes, well inside it in characters
  const wide = String.fromCharCode(0x4e2d).repeat(Math.ceil(REALM_TEXT_MAX_BYTES / 3) + 1024);
  assert.ok(wide.length < REALM_TEXT_MAX_BYTES, 'its characters fit');
  await ck(home, ws, 1, freshSave({ name: 'Aldric', notes: wide }));
  assert.deepEqual(ws.last('no'), { t: 'no', why: 'too-large', n: 1 });
  assert.equal(ws.last('ckd'), undefined);
  assert.equal(home.held.dirty, false);
});

test('home: a group the vault refuses whole is sent again entry by entry, so a refusal of the request is no entry\'s own (mutants: the group\'s refusal copied to every entry)', async () => {
  const { player, seat, ck, ring, row, env } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await seat(a);
  await ck(home, ws, 1, freshSave({ name: 'Aldric', goldPieces: 140 }));
  later(HOME_FLUSH_SOON_MS);
  // the door refuses a body before it reads an entry, as it refuses one past its bound
  const real = env.ACCOUNTS.fetch;
  env.ACCOUNTS.fetch = async (req) => {
    const body = await req.clone().json().catch(() => null);
    if (new URL(req.url).pathname === VAULT_COMMIT_PATH && body?.entries?.length > 1)
      return new Response(JSON.stringify({ error: 'too-large' }), { status: 413, headers: { 'content-type': 'application/json' } });
    return real(req);
  };
  const line = env.VAULT_LINES.get(`line:${lineOf(a.character)}`);
  const bad = line.fetch('https://line/commit', {
    method: 'POST',
    body: JSON.stringify({ id: 'r0000000000000000beef', player: 'nobody', lease: 'x', epoch: 0, seq: 1, save: '{}' }),
  });
  await ring(home);
  env.ACCOUNTS.fetch = real;
  assert.equal(row(a.character).seq, 2, 'the good entry landed alone');
  assert.equal(home.held.stuck, null);
  assert.equal((await (await bad).json()).error, 'body', 'and the bad one heard its own refusal');
});

test('home: a group\'s bytes are its entries as JSON, so saves full of quotes go apart though their characters would share a group (mutants: a group measured by its saves\' own bytes)', () => {
  const n = Math.floor(VAULT_GROUP_BYTES_MAX * 0.3);
  const q = (id) => ({ entry: { id, save: '"'.repeat(n) } });
  assert.deepEqual(groupsOf([q('a'), q('b')]).map((g) => g.length), [1, 1]);
  const x = (id) => ({ entry: { id, save: 'x'.repeat(n) } });
  assert.deepEqual(groupsOf([x('a'), x('b')]).map((g) => g.length), [2]);
});

test('home: a socket a newer one replaced says nothing more - its checkpoint is refused (mutants: a replaced socket still counted as said hello)', async () => {
  const { player, seat, ck } = await stood();
  const a = await player('Aldric');
  const { home, ws, state } = await seat(a);
  const newer = fakeSocket(state, a.character);
  await home.webSocketMessage(newer, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await a.tok() }));
  assert.equal(ws.closed.code, HOME_CLOSE.replaced);
  await ck(home, ws, 1, freshSave({ name: 'Aldric', goldPieces: 9999 }));
  assert.equal(ws.last('ckd'), undefined);
  assert.deepEqual(ws.last('no'), { t: 'no', why: 'hello' });
  assert.equal(home.held.dirty, false);
});

test('home: a token said once is refused after a restart too, and the storage keeps no token (mutants: the tokens said forgotten on a restart)', async () => {
  const { player, env } = await stood();
  const a = await player('Aldric');
  const state = fakeState();
  const home = new Character(state, env);
  const ws = fakeSocket(state, a.character);
  const tok = await a.tok();
  await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok }));
  assert.ok(ws.last('ready'));
  const woke = new Character(state, env);
  const again = fakeSocket(state, a.character);
  await woke.webSocketMessage(again, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok }));
  assert.deepEqual([again.closed?.code, again.closed?.why], [HOME_CLOSE.refused, 'token']);
  assert.equal(ws.closed, null, 'the player keeps the character');
  assert.ok(!JSON.stringify([...state.store.values()]).includes(tok), 'and the storage holds no token');
});

/** A vault that answers every commit's entry with the same refusal. */
const refusing = (error) => async (req) => {
  const { entries } = await req.json();
  return new Response(JSON.stringify({ results: entries.map((e) => ({ id: e.id, error })) }), {
    headers: { 'content-type': 'application/json' },
  });
};

test('home: the backoff starts again once the vault answers - after its own write is taken as the vault one on, and after a refusal no retry clears (mutants: the backoff kept past the vault one on; the backoff kept past a refusal)', async () => {
  const { player, seat, ck, ring, env } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await seat(a);
  await ck(home, ws, 1, freshSave({ name: 'Aldric', goldPieces: 150 }));
  later(HOME_FLUSH_SOON_MS);
  const real = env.ACCOUNTS.fetch;
  env.ACCOUNTS.fetch = async (req) => {
    await real(req);
    throw new Error('the line dropped');
  };
  await ring(home);
  assert.equal(home.retryMs, HOME_RETRY_MS);
  env.ACCOUNTS.fetch = real;
  later(HOME_RETRY_MS);
  await ring(home);
  assert.equal(home.held.seq, 2, 'its own write taken');
  assert.equal(home.retryMs, 0, 'the backoff starts again');
  env.ACCOUNTS.fetch = async () => {
    throw new Error('the vault is away');
  };
  await ring(home);
  assert.equal(home.retryMs, HOME_RETRY_MS);
  env.ACCOUNTS.fetch = refusing('realm-birth');
  later(HOME_RETRY_MS);
  await ring(home);
  env.ACCOUNTS.fetch = real;
  assert.equal(home.held.stuck, 'realm-birth');
  assert.equal(home.retryMs, 0, 'and again after a refusal');
});

test('home: a checkpoint\'s parts the home cannot put together are answered, so the page sends them again (mutants: a refused part left unanswered)', async () => {
  const { player, seat, ck } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await seat(a);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'ck', n: 4, summary: null, i: 1, of: 2, d: 'x' }));
  assert.deepEqual(ws.last('no'), { t: 'no', why: 'parts', n: 4 });
  await ck(home, ws, 5, freshSave({ name: 'Aldric', readiedSpellIndex: 5 }));
  assert.deepEqual(ws.last('ckd'), { t: 'ckd', n: 5 }, 'a stream sent again is taken');
  const r = partsReader(3);
  assert.equal(r.take({ i: 0, of: 1, d: 'abcd' }), null);
  assert.equal(r.why, 'too-large');
  assert.equal(r.take({ i: 0, of: 3, d: 'a' }), null);
  assert.equal(r.why, null, 'waiting for more');
  assert.equal(r.take({ i: 1, of: 2, d: 'b' }), null);
  assert.equal(r.why, 'parts', 'a part of another count');
});

test('home: a hello whose checkout raced another join is asked to try again, not refused (mutants: a raced checkout refused)', async () => {
  const { player, env } = await stood();
  const a = await player('Aldric');
  const real = env.ACCOUNTS.fetch;
  env.ACCOUNTS.fetch = async (req) =>
    new URL(req.url).pathname === VAULT_CHECKOUT_PATH
      ? new Response(JSON.stringify({ error: 'stale' }), { status: 409, headers: { 'content-type': 'application/json' } })
      : real(req);
  const state = fakeState();
  const home = new Character(state, env);
  const ws = fakeSocket(state, a.character);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await a.tok() }));
  env.ACCOUNTS.fetch = real;
  assert.deepEqual([ws.closed.code, ws.closed.why], [1013, 'stale']);
  assert.equal(home.held, null);
});

test('home: a checkout of another character of the player asks its home to commit and let go first - the walk lands, its page is told, and the newest character is held (mutants: the other home not asked; the other home let go without its commit; a letgo without the vault key)', async () => {
  const { S, player, seat, ck, row } = await stood();
  const a = await player('Aldric');
  // a token names a realm character only while it holds a lease: the second's is minted while it holds its first
  const second = await seatRealm(S.env, a.secret, 'Aldwin');
  later(1000);
  const tok2 = (await S.call('/v1/auth/token', { character: second.id, home: true }, a.secret)).body.token;
  await realmJoinAt(S.env, a.secret, a.character);
  const one = await seat(a);
  await ck(one.home, one.ws, 1, freshSave({ name: 'Aldric', readiedSpellIndex: 21 }));
  assert.ok(one.home.held.due - Date.now() > HOME_FLUSH_SOON_MS, 'a walk waits for later');
  const keyless = await one.home.fetch(
    new Request(`https://home/char/${a.character}`, { method: 'POST', body: JSON.stringify({ t: 'letgo', player: a.id }) }),
  );
  assert.equal(keyless.status, 404, 'a letgo without the vault key finds no door');
  assert.ok(one.home.held, 'and lets nothing go');
  const two = await seat({ ...a, character: second.id, tok: async () => tok2 });
  assert.equal(row(a.character).seq, 2, 'the walk landed');
  assert.equal(recordOf(S.env, a.character).readiedSpellIndex, 21);
  assert.equal(one.ws.last('lost')?.why, 'elsewhere');
  assert.equal(one.ws.closed?.code, HOME_CLOSE.lost);
  assert.equal(one.home.held, null);
  assert.ok(two.ws.last('ready'), 'the newest character is checked out');
  assert.equal(two.home.held?.id, second.id);
  assert.equal(row(second.id).lease, two.home.held.lease);
});
