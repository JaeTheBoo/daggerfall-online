// The page's session over a realm character's home, end to end: src/systems/realmHome.js on one side of a socket, the
// real Character (server/src/characterHome.js) on the other, and the account Worker's vault on the real migrations
// behind it. The home's object state and sockets are the runtime's calls faked, as in charhome_actor.test.js. The
// home's clock is moved by hand, and the page's timers are the test's.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { seizeRealmRecord } from '../../server-account/src/realm.js';
import { Character, VaultLine, _resetHomeKey } from '../../server/src/characterHome.js';
import { HOME_CLOSE, HOME_FLUSH_SOON_MS, HOME_LINGER_MS, HOME_LEND_MS, CHAR_HOME_PREFIX } from '../../src/net/realm/charHome.js';
import { openHomeBoot, mintHomeToken, claimsOf, stampIn, HOME_AGAIN_MS } from '../../src/systems/realmHome.js';
import { readUnsent, readStranded, realmList, sweepUnsent, openRealmBoot as joinBoot, createRealmSession as tabSession } from '../../src/systems/realmSaves.js';
import { openRealmBoot as hostBoot, createRealmSession as hostSession } from '../../src/scenes/realmHomeHost.js';
import { holdAllSkills, skillsAllHeld } from '../../src/net/realm/saveOwners.js';
import { standService } from '../accountDb.mjs';
import { freshSave, realmJoinAt, recordOf, seatRealm } from '../realmSeat.mjs';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-page-pins';
const BASE = 'https://accounts.invalid';
const RELAY = 'wss://relay.test';
const realNow = Date.now;
let skew = 0;
Date.now = () => realNow() + skew;
const skewBy = (/** @type {number} */ ms) => { skew += ms; };
const ticks = async (n = 30) => { for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r)); };
/** Turns until `done`: a hello that joins first runs the token, the join and the checkout through the service. */
const until = async (/** @type {() => boolean} */ done) => { for (let i = 0; i < 200 && !done(); i++) await ticks(); };
/** A page socket the home said `ready` on, or closed. */
const helloed = (/** @type {any} */ sock) => !!sock && (sock.done || sock.server.frames.some((/** @type {any} */ f) => f.t === 'ready'));

function memStore() {
  const m = new Map();
  return {
    getItem: (/** @type {string} */ k) => (m.has(k) ? m.get(k) : null),
    setItem: (/** @type {string} */ k, /** @type {string} */ v) => { m.set(k, String(v)); },
    removeItem: (/** @type {string} */ k) => { m.delete(k); },
    key: (/** @type {number} */ i) => [...m.keys()][i] ?? null,
    get length() { return m.size; },
  };
}

/** The page's timers, fired only when the test runs them. */
function clock() {
  /** @type {Array<{ at: number, fn: () => void }>} */
  const due = [];
  let t = 0;
  return {
    later: (/** @type {() => void} */ fn, /** @type {number} */ ms) => {
      const e = { at: t + ms, fn };
      due.push(e);
      return () => { const i = due.indexOf(e); if (i >= 0) due.splice(i, 1); };
    },
    async run(/** @type {number} */ ms) {
      const end = t + ms;
      for (;;) {
        due.sort((a, b) => a.at - b.at);
        const e = due[0];
        if (!e || e.at > end) break;
        due.shift();
        t = e.at;
        e.fn();
        await ticks();
      }
      t = end;
      await ticks();
    },
    now: () => t,
  };
}

/** The runtime's object state: storage, the alarm, and the sockets it holds. */
function fakeState() {
  const store = new Map();
  /** @type {any[]} */
  const sockets = [];
  const st = {
    store,
    sockets,
    /** @type {number | null} */ alarm: null,
    storage: {
      async get(/** @type {any} */ k) {
        if (Array.isArray(k)) return new Map(k.filter((x) => store.has(x)).map((x) => [x, structuredClone(store.get(x))]));
        return structuredClone(store.get(k));
      },
      async put(/** @type {any} */ k, /** @type {any} */ v) {
        if (typeof k === 'object') for (const [a, b] of Object.entries(k)) store.set(a, structuredClone(b));
        else store.set(k, structuredClone(v));
      },
      async delete(/** @type {any} */ k) { for (const x of [k].flat()) store.delete(x); },
      async deleteAll() { store.clear(); },
      async setAlarm(/** @type {number} */ t) { st.alarm = t; },
      async deleteAlarm() { st.alarm = null; },
    },
    getWebSockets: () => sockets.filter((s) => !s.closed),
  };
  return st;
}

async function stood(/** @type {string | null} */ door = 'measure') {
  _resetVaultKey();
  _resetHomeKey();
  skew = 0;
  // these pins walk a tab's join, which the homes' door lets through only under measure
  const S = await standService({ VAULT_KEY: KEY, ...(door ? { HOME_DOOR: door } : {}) });
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  S.env.IDENTITY_PUBLIC_KEY = pub;
  const lines = new Map();
  /** The homes the relay holds, by realm id: one asks another to let go through CHARACTERS, as on the relay. */
  const homes = new Map();
  /** @type {any} */
  const env = {
    CHAR_HOME: 'on',
    VAULT_KEY: KEY,
    IDENTITY_PUBLIC_KEY: pub,
    ACCOUNTS: { fetch: async (/** @type {Request} */ req) => worker.fetch(req, S.env) },
    VAULT_LINES: {
      idFromName: (/** @type {string} */ n) => n,
      get: (/** @type {string} */ n) => {
        if (!lines.has(n)) lines.set(n, new VaultLine({}, env));
        const line = lines.get(n);
        return { fetch: (/** @type {string} */ url, /** @type {any} */ init) => line.fetch(new Request(url, init)) };
      },
    },
    CHARACTERS: {
      idFromName: (/** @type {string} */ n) => n,
      get: (/** @type {string} */ n) => ({ fetch: (/** @type {any} */ req, /** @type {any} */ init) => homes.get(n).fetch(new Request(req, init)) }),
    },
  };
  const sendLines = async () => {
    await ticks();
    for (const l of lines.values()) {
      if (l.timer) clearTimeout(l.timer);
      l.timer = null;
      await l.send();
    }
    await ticks();
  };
  const ring = async (/** @type {any} */ home) => {
    const p = home.alarm();
    await sendLines();
    await p;
    await ticks();
  };
  const row = (/** @type {string} */ id) => S.env.DB._raw.prepare('SELECT seq, lease, lease_epoch, svc_seq FROM realm_characters WHERE id = ?').get(id);

  /** The character's home, and the page's WebSocket to it: a frame each way a turn later, in order. */
  const homeFor = (/** @type {string} */ id) => {
    const state = fakeState();
    const home = new Character(state, env);
    homes.set(id, home);
    /** @type {any[]} */
    const opened = [];
    class PageSocket {
      constructor(/** @type {string} */ url) {
        assert.equal(url, `${RELAY}${CHAR_HOME_PREFIX}${id}`);
        /** @type {any} */ this.onopen = null;
        /** @type {any} */ this.onmessage = null;
        /** @type {any} */ this.onclose = null;
        /** @type {any} */ this.onerror = null;
        this.done = false;
        this.chain = Promise.resolve();
        let att = { id, hello: false };
        const page = this;
        /** the home's side of the socket */
        this.server = {
          /** @type {any[]} */ frames: [],
          /** @type {any} */ closed: null,
          send: (/** @type {string} */ s) => {
            page.server.frames.push(JSON.parse(s));
            setImmediate(() => { if (!page.done) page.onmessage?.({ data: s }); });
          },
          close: (/** @type {number} */ code, /** @type {string} */ why) => {
            page.server.closed = { code, why };
            setImmediate(() => page._closed(code, why));
          },
          serializeAttachment: (/** @type {any} */ a) => { att = structuredClone(a); },
          deserializeAttachment: () => att,
        };
        state.sockets.push(this.server);
        opened.push(this);
        setImmediate(() => this.onopen?.());
      }
      send(/** @type {string} */ raw) {
        if (this.done) throw new Error('closed');
        this.chain = this.chain.then(() => home.webSocketMessage(this.server, raw));
      }
      close(code = 1000, reason = '') {
        if (this.server.closed) return;
        this.server.closed = { code, why: reason };
        this.chain = this.chain.then(() => home.webSocketClose(this.server));
        setImmediate(() => this._closed(code, reason));
      }
      /** the page's network went: the home hears the close as the runtime tells it */
      drop() {
        this.server.closed = { code: 1006 };
        this.chain = this.chain.then(() => home.webSocketClose(this.server));
        this._closed(1006, '');
      }
      _closed(/** @type {number} */ code, /** @type {string} */ reason) {
        if (this.done) return;
        this.done = true;
        this.onclose?.({ code, reason });
      }
    }
    return { home, state, opened, WS: PageSocket, last: () => opened.at(-1) };
  };

  /** A player seated as a realm character, and the page's door to the account service. */
  const player = async (/** @type {string} */ handle, /** @type {any} */ save = null) => {
    const who = await S.seated(handle, { save });
    const storage = memStore();
    const io = { fetch: (/** @type {string} */ u, /** @type {any} */ i) => worker.fetch(new Request(u, i), S.env), base: BASE, secret: who.secret, storage, player: who.id };
    return { ...who, io, storage };
  };
  /** The page booted through the character's home, and its session. `mark` names the page. */
  const boot = async (/** @type {any} */ p, at = homeFor(p.character), /** @type {any} */ minted = null, mark = '0123456789abcdef') => {
    const clk = clock();
    /** @type {string[]} */
    const lost = [];
    // a token's claims differ only by their second, and the home takes each token once
    const mint = minted ?? ((/** @type {any} */ io, /** @type {string} */ id) => { skewBy(1000); return mintHomeToken(io, id); });
    const b = await openHomeBoot({ io: p.io, id: p.character, relay: RELAY, WS: at.WS, later: clk.later, mint, mark });
    assert.equal(b.ok, true, JSON.stringify(b));
    const s = b.home({ onLost: (/** @type {string} */ w) => lost.push(w), hidden: () => false, watchHidden: () => {}, now: clk.now, rand: () => 0.5 });
    return { ...at, clk, b, s, lost };
  };
  /** Whether the service names a character no lease holds at rest (`ri`): until it does, a hello after the lease
   *  went back is refused. */
  const signsHome = async (/** @type {any} */ p) => {
    skewBy(1000);
    return claimsOf((await mintHomeToken(p.io, p.character)).data?.token)?.ri === p.character;
  };
  return { S, env, sendLines, ring, row, homeFor, player, boot, signsHome };
}
const NO_RI = "the service names no character at rest (ri) for a character no lease holds";

test('the page boots through the home, its checkpoint is kept, and the vault takes it with the stamp of the page that sent it', async () => {
  const { S, ring, row, player, boot } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 77 }));
  const { home, b, s, lost } = await boot(a);
  assert.equal(b.seq, 1);
  assert.equal(b.snap.goldPieces, 77);
  assert.equal(b.snap.characterId, a.character);
  assert.equal(row(a.character).lease, home.held.lease, 'the home checked the character out');
  assert.deepEqual(await s.checkpoint(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 90 }))), { ok: true, seq: 1 });
  assert.equal(readUnsent(a.storage, a.character), null, 'kept by the home: no copy on the device');
  skewBy(HOME_FLUSH_SOON_MS);
  await ring(home);
  assert.equal(row(a.character).seq, 2);
  assert.equal(recordOf(S.env, a.character).goldPieces, 90);
  assert.deepEqual(stampIn(JSON.stringify(recordOf(S.env, a.character))), { mark: '0123456789abcdef', n: 1 });
  assert.equal(s.seq, 2, "the commit's word moved the session's sequence");
  assert.deepEqual(lost, []);
});

test("the leave commits and gives the lease back; a rejoin mints a token for the character at rest and plays on through a new checkout", async (t) => {
  const { ring, row, player, boot, signsHome } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  const { home, s, opened } = await boot(a);
  assert.equal((await s.checkpoint(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 60 })))).ok, true);
  const left = s.leave();
  await until(() => home.held?.linger != null);
  await ring(home);
  assert.deepEqual(await left, { ok: true, data: { released: true } });
  assert.deepEqual([row(a.character).seq, row(a.character).lease], [2, null]);
  assert.equal(home.held, null);
  if (!(await signsHome(a))) return t.skip(NO_RI);
  const epoch = row(a.character).lease_epoch;
  const again = await s.rejoin();
  assert.deepEqual(again, { ok: true, seq: 2 });
  assert.equal(opened.length, 2);
  assert.equal(row(a.character).lease, home.held.lease, 'a new checkout');
  assert.notEqual(row(a.character).lease_epoch, epoch);
  assert.equal((await s.checkpoint(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 70 })))).ok, true);
  skewBy(HOME_FLUSH_SOON_MS);
  await ring(home);
  assert.equal(row(a.character).seq, 3);
});

test("a tab's join fences the home, and the page is told the character is another's", async () => {
  const { S, ring, player, boot } = await stood();
  const a = await player('Aldric');
  const { home, s, lost, last } = await boot(a);
  await realmJoinAt(S.env, a.secret, a.character);
  assert.equal((await s.checkpoint(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 999 })))).ok, true);
  skewBy(HOME_FLUSH_SOON_MS);
  await ring(home);
  assert.deepEqual(lost, ['lease']);
  assert.equal(s.lost, 'lease');
  assert.equal(last().server.closed.code, HOME_CLOSE.lost);
});

test('a socket that drops is said hello on again inside the wait: the same checkout, and the checkpoints go on', async () => {
  const { ring, row, player, boot } = await stood();
  const a = await player('Aldric');
  const { home, s, clk, opened, lost } = await boot(a);
  assert.equal((await s.checkpoint(JSON.stringify(freshSave({ name: 'Aldric', readiedSpellIndex: 3 })))).ok, true);
  const epoch = row(a.character).lease_epoch;
  opened.at(-1).drop();
  await ticks();
  assert.ok(home.held.linger > Date.now(), 'the home waits for the page');
  await clk.run(HOME_AGAIN_MS);
  await until(() => helloed(opened[1]));
  await ticks();
  assert.equal(opened.length, 2);
  assert.equal(home.held.linger, null);
  assert.equal(row(a.character).lease_epoch, epoch, 'no new checkout');
  assert.equal((await s.checkpoint(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 140 })))).ok, true);
  skewBy(HOME_FLUSH_SOON_MS);
  await ring(home);
  assert.equal(row(a.character).seq, 2);
  assert.deepEqual(lost, []);
});

test("past the wait the home lets the character go, and the hello after it checks it out again with a token for the character at rest", async (t) => {
  const { ring, row, player, boot, signsHome } = await stood();
  const a = await player('Aldric');
  const { home, s, clk, opened, lost } = await boot(a);
  assert.equal((await s.checkpoint(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 120 })))).ok, true);
  opened.at(-1).drop();
  await ticks();
  skewBy(HOME_LINGER_MS);
  await ring(home);
  assert.equal(row(a.character).lease, null, 'committed and given back');
  assert.equal(row(a.character).seq, 2);
  if (!(await signsHome(a))) return t.skip(NO_RI);
  await clk.run(HOME_AGAIN_MS);
  await until(() => helloed(opened[1]));
  await ticks();
  assert.equal(opened.length, 2);
  assert.equal(row(a.character).lease, home.held.lease);
  assert.deepEqual(lost, [], "the vault's save is the one this page sent");
});

test("an act borrows the home's lease: it runs under the lent lease, and the home reads the record back", async () => {
  const { S, ring, row, player, boot, sendLines } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  const { home, s, lost } = await boot(a);
  assert.equal((await s.checkpoint(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 80 })))).ok, true);
  /** @type {any} */
  let saw = null;
  const act = s.transact(async (/** @type {any} */ at) => {
    saw = { ...at, row: row(a.character) };
    // an act lands as prepareRealmRecord lands one: the record one on, at an object of its own
    const key = `act-${a.character}-${at.seq + 1}`;
    const bytes = new TextEncoder().encode(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 30 })));
    S.env.SAVES._map.set(key, bytes);
    S.env.DB._raw.prepare('UPDATE realm_characters SET seq = ?, obj = ?, bytes = ? WHERE id = ? AND lease = ?').run(at.seq + 1, key, bytes.byteLength, a.character, at.lease);
    return { ok: true, seq: at.seq + 1 };
  });
  await sendLines();
  const r = await act;
  assert.deepEqual(r, { ok: true, seq: 3 });
  assert.equal(saw.lease, home.held.lease, 'the lent lease is the checkout\'s');
  assert.equal(saw.seq, 2, 'what waited was committed first');
  assert.equal(saw.row.seq, 2);
  assert.equal(s.seq, 3);
  assert.equal(JSON.parse(home.held.save).goldPieces, 30, "the home holds the act's record");
  assert.equal((await s.checkpoint(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 35 })))).ok, true);
  skewBy(HOME_FLUSH_SOON_MS);
  await ring(home);
  assert.equal(row(a.character).seq, 4);
  assert.equal(recordOf(S.env, a.character).goldPieces, 35);
  assert.deepEqual(lost, []);
});

test('an act whose page drops while the lease is out: the home takes it back when the lend runs out and lets the character go, and the next hello checks it out again', async (t) => {
  const { S, ring, row, player, boot, signsHome } = await stood();
  const a = await player('Aldric');
  const { home, s, clk, opened, lost } = await boot(a);
  /** @type {any} */
  let release = null;
  const act = s.transact(async (/** @type {any} */ at) => {
    await new Promise((r) => { release = r; });
    const key = `act-${a.character}-${at.seq + 1}`;
    const bytes = new TextEncoder().encode(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 5 })));
    S.env.SAVES._map.set(key, bytes);
    S.env.DB._raw.prepare('UPDATE realm_characters SET seq = ?, obj = ?, bytes = ? WHERE id = ? AND lease = ?').run(at.seq + 1, key, bytes.byteLength, a.character, at.lease);
    return { ok: true, seq: at.seq + 1 };
  });
  await ticks();
  assert.ok(home.held.lent, 'the lease is out');
  opened.at(-1).drop();
  release();
  await ticks();
  await clk.run(HOME_AGAIN_MS);
  await until(() => opened[1]?.done === true);
  await ticks();
  assert.equal(opened.length, 2);
  assert.deepEqual([opened[1].server.closed?.code, opened[1].server.closed?.why], [1013, 'lent'], 'no hello while the lease is out');
  skewBy(HOME_LEND_MS);
  await ring(home);
  assert.equal(home.held, null, 'taken back, and let go: the wait for the page ran out while the lease was lent');
  assert.deepEqual([row(a.character).seq, row(a.character).lease], [2, null]);
  if (!(await signsHome(a))) return t.skip(NO_RI);
  await clk.run(HOME_AGAIN_MS * 2);
  await until(() => opened.length === 3 && helloed(opened[2]));
  await ticks();
  assert.equal(opened.length, 3);
  assert.equal(row(a.character).lease, home.held.lease, 'checked out again');
  assert.deepEqual(await act, { ok: true, seq: 2 });
  assert.equal(s.seq, 2);
  assert.equal(row(a.character).seq, 2);
  assert.deepEqual(lost, []);
  assert.equal((await s.checkpoint(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 6 })))).ok, true);
});

test("a fall held for a Resurrect runs on the lent lease, and the session ends dead; the hold's end goes through the home", async () => {
  const { player, boot, row } = await stood();
  const a = await player('Aldric');
  const { home, s, lost, last } = await boot(a);
  assert.equal(await s.die('fell', { hold: true }), true);
  assert.equal(s.lost, 'dead');
  assert.equal(home.held.dead, true, 'the home holds the fall');
  assert.equal(row(a.character).seq, 1, 'the fall writes no save');
  assert.equal(await s.die('fell'), true);
  await until(() => home.held == null);
  assert.equal(home.held, null, 'the home heard the tombstone and let the character go');
  assert.equal(last().server.closed?.code, HOME_CLOSE.lost);
  assert.deepEqual(lost, [], "the page's own fall is not a loss it is told");
});

test("the account takes another character: the home commits what waits, the page is told the character is elsewhere, and says no hello again", async () => {
  const { S, row, player, boot, homeFor } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  // a token names a realm character in play only while it holds a lease: the second's is minted while it holds its first
  const second = await seatRealm(S.env, a.secret, 'Aldwin');
  skewBy(1000);
  const tok2 = await mintHomeToken(a.io, second.id);
  await realmJoinAt(S.env, a.secret, a.character);
  const { home, s, clk, opened, lost } = await boot(a);
  assert.equal((await s.checkpoint(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 90 })))).ok, true);
  const two = await boot({ ...a, character: second.id }, homeFor(second.id), async () => tok2);
  assert.equal(row(a.character).seq, 2, 'what waited landed first');
  assert.equal(recordOf(S.env, a.character).goldPieces, 90);
  await until(() => s.lost != null);
  assert.deepEqual(lost, ['lease']);
  assert.equal(opened[0].server.closed?.code, HOME_CLOSE.lost);
  assert.equal(home.held, null);
  assert.equal(row(second.id).lease, two.home.held.lease, 'the newest character is checked out');
  await clk.run(HOME_AGAIN_MS * 8);
  assert.equal(opened.length, 1, 'no hello again');
  assert.deepEqual((await s.checkpoint(JSON.stringify(freshSave({ name: 'Aldric' })))), { ok: false, error: 'lease' });
});

const NEXT_PAGE = 'fedcba9876543210';

test("a page closed sends its page-hide checkpoint ahead of the bye: the home commits it, and the next boot finds it there", async (t) => {
  const { S, ring, player, boot, homeFor, signsHome } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  S.env.HOME_DOOR = 'refuse';
  const at = homeFor(a.character);
  const { home, s } = await boot(a, at);
  assert.equal((await s.checkpoint(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 60 })))).ok, true);
  s.saveAsItGoes(() => { s.checkpoint(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 75 }))); });
  assert.deepEqual(await s.leave({ keepalive: true }), { ok: true, data: { released: false } });
  await until(() => home.held?.linger != null);
  await ring(home);
  assert.equal(home.held, null, 'committed and let go');
  assert.equal(recordOf(S.env, a.character).goldPieces, 75, "the page-hide checkpoint reached the home before the bye");
  if (!(await signsHome(a))) return t.skip(NO_RI);
  const again = await boot(a, at, null, NEXT_PAGE);
  assert.equal(again.b.snap.goldPieces, 75);
  assert.equal(again.b.restored, undefined, 'the home holds it, so the device forgets its copy');
  assert.equal(readUnsent(a.storage, a.character), null);
});

test("a page whose last checkpoint never reached its home: the next boot plays the device's copy and lands it, the server's fields the home's", async (t) => {
  const { S, ring, player, boot, homeFor, signsHome } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  S.env.HOME_DOOR = 'refuse';
  const at = homeFor(a.character);
  const { home, s, opened } = await boot(a, at);
  assert.equal((await s.checkpoint(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 60 })))).ok, true);
  opened.at(-1).drop();
  await ticks();
  s.saveAsItGoes(() => { s.checkpoint(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 75, race: 'Khajiit' }))); });
  await s.leave({ keepalive: true });
  assert.equal(JSON.parse(/** @type {string} */ (readUnsent(a.storage, a.character)?.text)).goldPieces, 75, 'kept on the device');
  skewBy(HOME_LINGER_MS);
  await ring(home);
  assert.equal(recordOf(S.env, a.character).goldPieces, 60, 'the home committed what it had');
  if (!(await signsHome(a))) return t.skip(NO_RI);
  const again = await boot(a, at, null, NEXT_PAGE);
  assert.equal(again.b.restored, true, 'it continues the home\'s save, so it plays');
  assert.equal(again.b.missed, true);
  assert.equal(again.b.snap.goldPieces, 75);
  assert.equal(again.b.snap.race, undefined, "a server field the page wrote keeps the home's value");
  await until(() => readUnsent(a.storage, a.character) == null);
  assert.equal(readUnsent(a.storage, a.character), null, 'the home took it as the first checkpoint');
  const held = JSON.parse(home.held.save);
  assert.deepEqual([held.goldPieces, held.race, stampIn(home.held.save)?.mark], [75, undefined, NEXT_PAGE]);
  skewBy(HOME_FLUSH_SOON_MS);
  await ring(home);
  assert.equal(recordOf(S.env, a.character).goldPieces, 75);
  assert.deepEqual(again.lost, []);
});

test("a tab's save the homes' door refuses keeps its copy, and the boot through the home lands it", async () => {
  const { S, ring, row, player, boot, homeFor } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  const joined = await joinBoot({ io: a.io, id: a.character });
  assert.equal(joined.ok, true, JSON.stringify(joined));
  const clk = clock();
  /** @type {string[]} */
  const lost = [];
  const tab = tabSession({ io: a.io, id: a.character, lease: joined.lease, seq: joined.seq, onLost: (/** @type {string} */ w) => lost.push(w), later: clk.later, hidden: () => false, watchHidden: () => {}, now: clk.now });
  assert.equal((await tab.checkpoint(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 60 })))).ok, true, 'under measure a tab saves around the home');
  S.env.HOME_DOOR = 'refuse';
  assert.deepEqual(await tab.checkpoint(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 75 }))), { ok: false, error: 'home' });
  assert.deepEqual(lost, ['home']);
  const kept = readUnsent(a.storage, a.character);
  assert.deepEqual([kept?.seq, kept?.missed], [row(a.character).seq, true], "kept at the record's own sequence");
  const { home, b } = await boot(a, homeFor(a.character), null, NEXT_PAGE);
  assert.equal(b.restored, true);
  assert.equal(b.snap.goldPieces, 75);
  await until(() => readUnsent(a.storage, a.character) == null);
  skewBy(HOME_FLUSH_SOON_MS);
  await ring(home);
  assert.equal(recordOf(S.env, a.character).goldPieces, 75, 'the home landed it');
  assert.deepEqual(stampIn(JSON.stringify(recordOf(S.env, a.character)))?.mark, NEXT_PAGE);
});

test("a tab's copy built on the save a home stamped: the door refuses its put, and the boot through the home lands it", async () => {
  const { S, ring, row, player, boot, homeFor } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  const at = homeFor(a.character);
  const first = await boot(a, at);
  assert.equal((await first.s.checkpoint(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 60 })))).ok, true);
  const left = first.s.leave();
  await until(() => first.home.held?.linger != null);
  await ring(first.home);
  assert.equal((await left).ok, true);
  const stamp = stampIn(JSON.stringify(recordOf(S.env, a.character)));
  assert.equal(stamp?.mark, '0123456789abcdef', 'the record holds the save the home stamped');
  const joined = await hostBoot({ io: a.io, id: a.character }, { params: new URLSearchParams('') });
  assert.equal(joined.ok, true, JSON.stringify(joined));
  const clk = clock();
  /** @type {string[]} */
  const lost = [];
  /** @type {string[]} */
  const toHome = [];
  const tab = hostSession({ io: a.io, id: a.character, lease: joined.lease, seq: joined.seq, onLost: (/** @type {string} */ w) => lost.push(w), later: clk.later, hidden: () => false, watchHidden: () => {}, now: clk.now }, { toHome: (/** @type {string} */ id) => toHome.push(id) });
  S.env.HOME_DOOR = 'refuse';
  assert.deepEqual(await tab.checkpoint(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 75 }))), { ok: false, error: 'home' });
  assert.deepEqual([lost, toHome], [[], [a.character]], 'the page boots again through the home');
  const kept = readUnsent(a.storage, a.character);
  assert.deepEqual([kept?.seq, kept?.base], [row(a.character).seq, `${stamp?.mark}.${stamp?.n}`], "the copy names the home's save it builds on");
  const { home, b } = await boot(a, at, null, NEXT_PAGE);
  assert.equal(b.restored, true, 'it continues the save the home holds');
  assert.equal(b.snap.goldPieces, 75);
  await until(() => readUnsent(a.storage, a.character) == null);
  skewBy(HOME_FLUSH_SOON_MS);
  await ring(home);
  assert.equal(recordOf(S.env, a.character).goldPieces, 75, 'the home landed it');
});

/** A plain piece, with no ledger key, so a seizure's ledger has nothing to refuse. */
const SWORD = { name: 'Longsword', group: 'Weapons', templateIndex: 120, material: 5, value: 100, weightInKg: 2, maxCondition: 1000, currentCondition: 1000 };
const ARMED = (/** @type {any} */ o = {}) => JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 1000, items: [SWORD], ...o }));

/** The service takes the pack and a tenth of the purse, as a killer's claim on a fall does: the record one sequence
 *  on, its save's stamp as the page left it. */
async function seize(/** @type {any} */ S, /** @type {any} */ a) {
  const ctx = { db: S.env.DB, bucket: S.env.SAVES, rand: (/** @type {Uint8Array} */ b) => crypto.getRandomValues(b), nowS: Math.floor(Date.now() / 1000) };
  const prep = await seizeRealmRecord(ctx, a.id, a.character, (/** @type {any} */ save) => { save.items = []; save.goldPieces -= 100; return null; }, { escrow: false });
  assert.ok(!('error' in prep), JSON.stringify(prep));
  await S.env.DB.batch(prep.steps);
}

for (const door of [null, 'refuse', 'measure']) {
  test(`(door ${door ?? 'unset'}) a page's copy from before a seizure never plays over it: the next boot sets it aside`, async () => {
    const { S, ring, row, homeFor, player, boot } = await stood(door);
    const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 1000, items: [SWORD] }));
    const at = homeFor(a.character);
    const first = await boot(a, at);
    assert.equal((await first.s.checkpoint(ARMED())).ok, true);
    skewBy(HOME_FLUSH_SOON_MS);
    await ring(at.home);
    // the network goes: the next checkpoint waits on the device
    at.last().drop();
    await ticks();
    assert.equal((await first.s.checkpoint(ARMED({ foragingWait: 1 }))).ok, false);
    const kept = readUnsent(a.storage, a.character);
    assert.equal(kept?.missed, true);
    skewBy(HOME_LINGER_MS + 1000);
    await ring(at.home);
    assert.equal(row(a.character).lease, null, 'let go');
    await seize(S, a);
    assert.equal(stampIn(JSON.stringify(recordOf(S.env, a.character)))?.mark, '0123456789abcdef', "the seizure kept the page's stamp");
    assert.ok(row(a.character).svc_seq > /** @type {number} */ (kept?.seq));
    const next = await boot(a, at, null, NEXT_PAGE);
    assert.equal(next.b.restored, undefined, "the copy is older than the service's move");
    assert.equal(next.b.stranded, true, 'set aside, for the Online door to offer');
    assert.ok(readStranded(a.storage, a.character));
    assert.deepEqual([next.b.snap.items.length, next.b.snap.goldPieces], [0, 900]);
    await ticks(60);
    skewBy(HOME_FLUSH_SOON_MS + 1000);
    await ring(at.home);
    const after = recordOf(S.env, a.character);
    assert.deepEqual([after.items.length, after.goldPieces], [0, 900], 'the record keeps what the service took');
  });
}

test("a page that comes back after a seizure ends its session, and the record keeps what the service took", async () => {
  const { S, ring, row, homeFor, player, boot } = await stood('refuse');
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 1000, items: [SWORD] }));
  const at = homeFor(a.character);
  const p = await boot(a, at);
  assert.equal((await p.s.checkpoint(ARMED())).ok, true);
  at.last().drop();
  await ticks();
  void p.s.checkpoint(ARMED({ foragingWait: 1 }));
  await ticks();
  skewBy(HOME_LINGER_MS + 1000);
  await ring(at.home);
  assert.equal(row(a.character).lease, null, 'let go');
  await seize(S, a);
  // the network comes back: the page says hello again on its own
  skewBy(1000);
  await p.clk.run(2_000);
  await until(() => p.lost.length > 0);
  assert.deepEqual(p.lost, ['seq'], 'the record moved on without this page');
  skewBy(HOME_FLUSH_SOON_MS + 1000);
  await ring(at.home);
  const after = recordOf(S.env, a.character);
  assert.deepEqual([after.items.length, after.goldPieces], [0, 900]);
});

test("a page's copy from before another browser's act never plays over it: the next boot sets it aside", async () => {
  const { S, ring, row, homeFor, player, boot, sendLines } = await stood('refuse');
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 1000, items: [SWORD] }));
  const at = homeFor(a.character);
  const first = await boot(a, at);
  assert.equal((await first.s.checkpoint(ARMED())).ok, true);
  skewBy(HOME_FLUSH_SOON_MS);
  await ring(at.home);
  at.last().drop();
  await ticks();
  assert.equal((await first.s.checkpoint(ARMED({ foragingWait: 1 }))).ok, false);
  const kept = readUnsent(a.storage, a.character);
  assert.equal(kept?.missed, true);
  skewBy(HOME_LINGER_MS + 1000);
  await ring(at.home);
  assert.equal(row(a.character).lease, null, 'let go');
  // the player's other browser: its act moves the purse and the pack out, before any checkpoint of its own
  const storage = memStore();
  const b = await boot({ ...a, storage, io: { ...a.io, storage } }, at, null, NEXT_PAGE);
  const act = b.s.transact(async (/** @type {any} */ lent) => {
    const key = `act-${a.character}-${lent.seq + 1}`;
    const bytes = new TextEncoder().encode(JSON.stringify({ ...recordOf(S.env, a.character), goldPieces: 0, items: [] }));
    S.env.SAVES._map.set(key, bytes);
    S.env.DB._raw.prepare('UPDATE realm_characters SET seq = ?, obj = ?, bytes = ?, svc_seq = ? WHERE id = ? AND lease = ?').run(lent.seq + 1, key, bytes.byteLength, lent.seq + 1, a.character, lent.lease);
    return { ok: true, seq: lent.seq + 1 };
  });
  await sendLines();
  assert.equal((await act).ok, true);
  assert.equal(stampIn(JSON.stringify(recordOf(S.env, a.character)))?.mark, '0123456789abcdef', "the act kept the first page's stamp");
  const left = b.s.leave();
  await until(() => at.home.held?.linger != null);
  await ring(at.home);
  assert.equal((await left).ok, true);
  const next = await boot(a, at, null, 'aaaaaaaaaaaaaaaa');
  assert.equal(next.b.restored, undefined, "the copy is older than the other browser's act");
  assert.equal(next.b.stranded, true, 'set aside, for the Online door to offer');
  assert.deepEqual([next.b.snap.items.length, next.b.snap.goldPieces], [0, 0]);
});

/** A page closed as its network dies, after a checkpoint the home holds and has not committed: the page still sees
 *  its socket open, so its copy is not marked, and letting go commits the home's earlier save. */
async function closedAsTheNetworkDies(/** @type {any} */ stand, /** @type {any} */ a) {
  const { ring, row, homeFor, boot } = stand;
  const at = homeFor(a.character);
  const { home, s } = await boot(a, at);
  assert.equal((await s.checkpoint(ARMED({ foragingWait: 1 }))).ok, true, 'a checkpoint that moves only time');
  const before = row(a.character).seq;
  const sock = at.last();
  sock.send = () => {};
  s.saveAsItGoes(() => { s.checkpoint(ARMED({ goldPieces: 1075 })); });
  await s.leave({ keepalive: true });
  const kept = readUnsent(a.storage, a.character);
  assert.deepEqual([kept?.seq, kept?.missed, typeof kept?.base], [before, false, 'string'], 'kept as the socket stood, unmarked');
  sock.drop();
  await ticks();
  skewBy(HOME_LINGER_MS + 1000);
  await ring(home);
  assert.equal(row(a.character).seq, before + 1, 'letting go committed the save the home held');
  return at;
}

test("a page closed as its network dies: the home commits its earlier save, the Online door's sweep keeps the copy, and the boot plays it", async () => {
  const stand = await stood();
  const a = await stand.player('Aldric', freshSave({ name: 'Aldric', goldPieces: 1000, items: [SWORD] }));
  const at = await closedAsTheNetworkDies(stand, a);
  const listed = await realmList(a.io);
  assert.equal(listed.characters.find((/** @type {any} */ c) => c.id === a.character)?.playing, false);
  assert.equal(sweepUnsent(a.storage, listed.characters, a.io.player), 0, "the sweep leaves a home page's copy to the boot");
  const next = await stand.boot(a, at, null, NEXT_PAGE);
  assert.equal(next.b.restored, true, "the record holds this page's own earlier save");
  assert.equal(next.b.missed, false, 'an ordinary close: said nothing of');
  assert.equal(next.b.snap.goldPieces, 1075);
});

test("a copy the sweep keeps still never plays over a service move: the boot drops it, and the record keeps the move", async () => {
  const stand = await stood();
  const a = await stand.player('Aldric', freshSave({ name: 'Aldric', goldPieces: 1000, items: [SWORD] }));
  const at = await closedAsTheNetworkDies(stand, a);
  await seize(stand.S, a);
  const listed = await realmList(a.io);
  assert.equal(sweepUnsent(a.storage, listed.characters, a.io.player), 0);
  const next = await stand.boot(a, at, null, NEXT_PAGE);
  assert.deepEqual([next.b.restored, next.b.stranded], [undefined, undefined], 'never refused, so dropped, not set aside');
  assert.equal(readUnsent(a.storage, a.character), null);
  assert.deepEqual([next.b.snap.items.length, next.b.snap.goldPieces], [0, 900]);
});

test("the home's ready names the service's last move, read again when an act gives the lease back", async () => {
  const { S, row, player, boot, sendLines } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  const { s, clk, opened, lost } = await boot(a);
  const act = s.transact(async (/** @type {any} */ at) => {
    const key = `act-${a.character}-${at.seq + 1}`;
    const bytes = new TextEncoder().encode(JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 30 })));
    S.env.SAVES._map.set(key, bytes);
    // a service move: the record one on, named as the service's
    S.env.DB._raw.prepare('UPDATE realm_characters SET seq = ?, obj = ?, bytes = ?, svc_seq = ? WHERE id = ? AND lease = ?').run(at.seq + 1, key, bytes.byteLength, at.seq + 1, a.character, at.lease);
    return { ok: true, seq: at.seq + 1 };
  });
  await sendLines();
  assert.equal((await act).ok, true);
  const moved = row(a.character).svc_seq;
  assert.equal(s.seq, moved);
  opened.at(-1).drop();
  await ticks();
  await clk.run(HOME_AGAIN_MS);
  await until(() => opened.length === 2 && helloed(opened[1]));
  assert.equal(opened[1].server.frames.find((/** @type {any} */ f) => f.t === 'ready')?.svc, moved);
  assert.deepEqual(lost, [], "the page's own act: the session goes on");
});

test('skills:server: the page holds every skill slot as the ready and each answer say it, and lets go once an answer does not (mutants: the ready unread; an answer unread)', async (t) => {
  t.after(() => holdAllSkills(false));
  const { env, player, boot, homeFor } = await stood();
  env.OWN_MODE = 'skills:server';
  const a = await player('Aldric', freshSave({ name: 'Aldric' }));
  // the page's list starts each frame opposite to what it says, as a page on its own machine would hold it: the home
  // here shares the page's module, and its own read of the mode would otherwise set the list for it
  const at = homeFor(a.character);
  const Page = at.WS;
  at.WS = class extends Page {
    /** @param {any} fn */
    set onmessage(fn) {
      this._on = fn;
    }
    get onmessage() {
      return (/** @type {any} */ e) => {
        const f = JSON.parse(e.data);
        if (f.t === 'ready' || f.t === 'ckd') holdAllSkills(f.ss !== 1);
        this._on?.(e);
      };
    }
  };
  const { s } = await boot(a, at);
  assert.equal(skillsAllHeld(), true, 'the ready said it');
  holdAllSkills(false);
  assert.equal((await s.checkpoint(JSON.stringify(freshSave({ name: 'Aldric' })))).ok, true);
  assert.equal(skillsAllHeld(), true, "and the checkpoint's answer");
  env.OWN_MODE = '';
  assert.equal((await s.checkpoint(JSON.stringify(freshSave({ name: 'Aldric' })))).ok, true);
  assert.equal(skillsAllHeld(), false, 'an answer without it: the five, as before');
});
