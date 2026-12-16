// The game server's events in a character's home (server/src/characterHome.js): the relay's door checks a signed
// batch and hands each event to its character's home, which applies it once to its owned copy, tells a socket that
// asked, stores the copy when the feed asks or a group is measured, and logs where the page's saves differ from the
// copy in each group the relay measures. The feed holds what a home has not stored and sends it again after a
// restart, and a home that does not answer is sent its events again alone. Over the real vault, with the home's
// object state and its sockets faked.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { Character, gsEvDoor, gsRecDoor, askHome, _resetHomeKey, RELAY_EVS_MAX } from '../../server/src/characterHome.js';
import { SEAT_QUIET_MS } from '../../src/net/realm/ownSeats.js';
import { framesOf, GS_REC_PATH, HOME_LAW_V } from '../../src/net/realm/charHome.js';
import { VAULT_KEY_HEADER } from '../../src/net/realm/vaultWire.js';
import { sealGsEvs, GS_EV_PATH, GS_EV_SIG_HEADER } from '../../src/net/gsEvLaw.js';
import { sealGsRec, GS_REC_SIG_HEADER } from '../../src/net/gsRecLaw.js';
import { importGsPassKey } from '../../src/net/gsPass.js';
import { SKILLS } from '../../src/systems/skills.js';
import { standService } from '../accountDb.mjs';
import { createHomeFeed } from '../../game-server/src/homeFeed.js';
import { openFeedLog } from '../../game-server/src/feedLog.js';
import { LANE_HOLD_MAX } from '../../game-server/src/laneFeed.js';
import { mkdtempSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { freshSave, layRecord } from '../realmSeat.mjs';
import { ownDigestOf } from '../../tools/ownDigest.mjs';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-event-pins';
const P = '0011223344556677';
/** GS_PASS_KEY, which seals the game server's record reads. */
const PASS_KEY = 'ab'.repeat(32);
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
      get: async (k) =>
        Array.isArray(k) ? new Map(k.filter((x) => store.has(x)).map((x) => [x, structuredClone(store.get(x))])) : structuredClone(store.get(k)),
      put: async (k, v) => {
        if (typeof k === 'object') for (const [a, b] of Object.entries(k)) store.set(a, structuredClone(b));
        else store.set(k, structuredClone(v));
      },
      delete: async (k) => {
        for (const x of [k].flat()) store.delete(x);
      },
      deleteAll: async () => store.clear(),
      setAlarm: async () => {},
      deleteAlarm: async () => {},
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
    all: (t) => ws.frames.filter((f) => f.t === t),
  };
  state.sockets.push(ws);
  return ws;
}

/** The vault, a game server's key pair, and the relay's env with its homes by realm id. */
async function stood() {
  _resetVaultKey();
  _resetHomeKey();
  skew = 0;
  const S = await standService({ VAULT_KEY: KEY });
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  S.env.IDENTITY_PUBLIC_KEY = pub;
  const gs = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const homes = new Map();
  /** By realm id, what stands between the door and a home: `(request, pass) => answer`. */
  const hooks = new Map();
  const env = {
    CHAR_HOME: 'on',
    VAULT_KEY: KEY,
    IDENTITY_PUBLIC_KEY: pub,
    GS_PASS_KEY: PASS_KEY,
    GS_GRANT_PUBLIC_KEY: Buffer.from(new Uint8Array(await subtle.exportKey('raw', gs.publicKey))).toString('base64url'),
    GS_GRANT_AUDIENCE: 'beta',
    ACCOUNTS: { fetch: (req) => worker.fetch(req, S.env) },
    CHARACTERS: {
      idFromName: (n) => n,
      get: (n) => {
        if (!homes.has(n)) homes.set(n, new Character(fakeState(), env));
        return {
          fetch: (req, init) => {
            const r = new Request(req, init);
            const pass = () => homes.get(n).fetch(r);
            return hooks.has(n) ? hooks.get(n)(r, pass) : pass();
          },
        };
      },
    },
  };
  const player = async (handle, save) => {
    const who = await S.seated(handle, { save });
    const tok = async () => {
      skew += 1000;
      return (await S.call('/v1/auth/token', { character: who.character, home: true }, who.secret)).body.token;
    };
    return { ...who, tok };
  };
  const seat = async (p) => {
    const state = fakeState();
    const home = new Character(state, env);
    homes.set(p.character, home);
    const ws = fakeSocket(state, p.character);
    await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await p.tok() }));
    return { home, ws, state };
  };
  const ck = (home, ws, n, save) =>
    Promise.all(framesOf({ t: 'ck', n, summary: null }, JSON.stringify(save)).map((f) => home.webSocketMessage(ws, JSON.stringify(f))));
  /** A batch sealed with the game server's key (or `key`) and posted to the relay's door. */
  const post = async (evs, { key = gs.privateKey, audience = 'beta', nowMs = Date.now(), env_ = env } = {}) => {
    const sealed = await sealGsEvs(evs, key, { subtle, nowMs, producer: P, audience });
    const res = await gsEvDoor(
      new Request(`https://relay${GS_EV_PATH}`, { method: 'POST', headers: { [GS_EV_SIG_HEADER]: sealed.sig }, body: sealed.body }),
      env_,
    );
    return { status: res.status, body: await res.json() };
  };
  /** The game server's home feed, posting to the relay's door. */
  const feedOf = (more = {}) =>
    createHomeFeed({
      url: 'https://relay',
      key: gs.privateKey,
      audience: 'beta',
      fetch: (url, init) => gsEvDoor(new Request(url, init), env),
      log: () => {},
      waitMs: 5,
      reportMs: 0,
      ...more,
    });
  return { S, env, gs, homes, hooks, player, seat, ck, post, feedOf };
}

/** Waits, in real time, until `fn` holds. */
async function until(fn, ms = 3000) {
  const end = realNow() + ms;
  while (!fn()) {
    if (realNow() > end) throw new Error(`timed out waiting for ${fn}`);
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
}

/** What the home logs while `fn` runs. */
async function logged(fn) {
  const lines = [];
  const was = console.log;
  console.log = (line) => lines.push(String(line));
  try {
    await fn();
  } finally {
    console.log = was;
  }
  return lines.filter((l) => l.startsWith('own: '));
}

/** The event frames a socket heard: the coin a loot grants goes as a numbered change of its own (`own` with `n`). */
const evsOf = (ws) => ws.all('own').filter((f) => f.evs);

test('home events: the door hands each event to its home, which applies it once by its sequence and tells a socket that asked', async () => {
  const { player, seat, post } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  const { home, ws, state } = await seat(a);
  assert.equal(home.held.owned.own.gold.c, 50, 'the copy is read off the record checked out');
  await home.webSocketMessage(ws, JSON.stringify({ t: 'own', on: true }));
  const evs = [
    { s: 1, ci: a.character, k: 'loot', gold: 30 },
    { s: 2, ci: a.character, k: 'use', u: { [SKILLS.LongBlade]: 4, [SKILLS.CriticalStrike]: 4 } },
    { s: 3, ci: a.character, k: 'kill', t: 7, l: 3 },
  ];
  const r = await post(evs);
  assert.deepEqual([r.status, r.body], [200, { ok: true, homes: 1, applied: 3, unheld: 0, bad: 0 }]);
  const own = home.held.owned.own;
  assert.equal(own.gold.c, 80);
  assert.equal(own.skills.uses[SKILLS.LongBlade] - (freshSave().skillUses?.[SKILLS.LongBlade] ?? 0), 4);
  assert.equal(own.seen.kills, 1);
  assert.deepEqual(evsOf(ws).at(-1), {
    t: 'own',
    evs: [
      { k: 'loot', gold: 30 },
      { k: 'use', u: { [SKILLS.LongBlade]: 4, [SKILLS.CriticalStrike]: 4 } },
      { k: 'kill', t: 7, l: 3 },
    ],
  });
  assert.deepEqual(state.store.get('home:own').at, { [P]: 3 }, 'kept with the last sequence applied');
  assert.equal(state.store.get('home:meta').owned, undefined, 'and not in the record the save rides');
  const again = await post(evs);
  assert.deepEqual([again.status, again.body.applied], [200, 0], 'a batch sent twice applies once');
  assert.equal(home.held.owned.own.gold.c, 80);
  assert.equal(evsOf(ws).length, 1);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'own', on: false }));
  const later = await post([...evs, { s: 4, ci: a.character, k: 'loot', gold: 5 }]);
  assert.equal(later.body.applied, 1, 'only what is past the last sequence');
  assert.equal(home.held.owned.own.gold.c, 85);
  assert.equal(evsOf(ws).length, 1, 'a socket that stopped asking hears no more of them');
});

test('home events: a socket that never asked is told nothing of them, since the page reads none', async () => {
  const { player, seat, post } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  const { home, ws } = await seat(a);
  const r = await post([{ s: 1, ci: a.character, k: 'loot', gold: 30 }]);
  assert.equal(r.body.applied, 1);
  assert.equal(home.held.owned.own.gold.c, 80);
  assert.deepEqual(evsOf(ws), []);
});

test('home events: an ask for the events that lands while the hello checks the character out is kept', async () => {
  const { env, homes, player, post } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  const state = fakeState();
  const home = new Character(state, env);
  homes.set(a.character, home);
  const ws = fakeSocket(state, a.character);
  // the hello has read the socket's attachment, and waits on the vault's checkout
  const vault = env.ACCOUNTS.fetch;
  let release = () => {};
  const held = new Promise((resolve) => (release = resolve));
  let reached = () => {};
  const inside = new Promise((resolve) => (reached = resolve));
  env.ACCOUNTS.fetch = async (req) => {
    reached();
    await held;
    return vault(req);
  };
  const hello = home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await a.tok() }));
  await inside;
  const own = home.webSocketMessage(ws, JSON.stringify({ t: 'own', on: true }));
  env.ACCOUNTS.fetch = vault;
  release();
  await Promise.all([hello, own]);
  assert.equal(ws.deserializeAttachment().own, true, 'the ask is kept');
  await post([{ s: 1, ci: a.character, k: 'loot', gold: 30 }]);
  assert.equal(evsOf(ws).length, 1, 'and the socket hears the events');
});

test('home events: a forged batch, another environment\'s, or a relay with no key moves nothing', async () => {
  const { env, player, seat, post } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  const { home } = await seat(a);
  const evs = [{ s: 1, ci: a.character, k: 'loot', gold: 9000 }];
  const other = await subtle.generateKey({ name: 'Ed25519' }, false, ['sign', 'verify']);
  assert.equal((await post(evs, { key: other.privateKey })).status, 403);
  assert.equal((await post(evs, { audience: 'live' })).status, 403);
  assert.equal((await post(evs, { nowMs: Date.now() - 3_600_000 })).body.error, 'gs-stale');
  assert.equal((await post(evs, { env_: { ...env, GS_GRANT_PUBLIC_KEY: '' } })).status, 503);
  assert.equal((await post(evs, { env_: { ...env, CHAR_HOME: 'off' } })).status, 404);
  assert.equal(home.held.owned.own.gold.c, 50);
  const res = await gsEvDoor(new Request(`https://relay${GS_EV_PATH}`), env);
  assert.equal(res.status, 405);
});

test('home events: an event for a character no home holds is spent, and a home asked directly needs the relay\'s key', async () => {
  const { env, homes, post } = await stood();
  const nobody = 'r0123456789abcdef0123';
  const r = await post([{ s: 1, ci: nobody, k: 'loot', gold: 5 }]);
  assert.deepEqual([r.status, r.body.unheld, r.body.applied], [200, 1, 0]);
  assert.equal(homes.get(nobody).held, null, 'nothing kept for it');
  const direct = await homes.get(nobody).fetch(
    new Request(`https://home/char/${nobody}`, { method: 'POST', body: JSON.stringify({ t: 'ev', p: P, evs: [] }) }),
  );
  assert.equal(direct.status, 404, 'a stranger reaches no home');
  assert.ok(env.VAULT_KEY);
});

test('home events: under measure each difference is logged once, and again when it agrees; under page nothing is', async () => {
  const { env, player, seat, ck, post } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  const { home, ws } = await seat(a);
  assert.deepEqual(await logged(() => ck(home, ws, 1, freshSave({ name: 'Aldric', goldPieces: 150 }))), [], 'page: nothing');
  env.OWN_MODE = 'gold:measure';
  const first = await logged(() => ck(home, ws, 2, freshSave({ name: 'Aldric', goldPieces: 150 })));
  assert.deepEqual(first, [`own: ${a.character} gold c: the server holds 50, the page 150`]);
  assert.deepEqual(await logged(() => ck(home, ws, 3, freshSave({ name: 'Aldric', goldPieces: 150 }))), [], 'said once');
  await post([{ s: 1, ci: a.character, k: 'loot', gold: 100 }]);
  const after = await logged(() => ck(home, ws, 4, freshSave({ name: 'Aldric', goldPieces: 150 })));
  assert.deepEqual(after, [`own: ${a.character} gold c: agrees again`]);
  assert.deepEqual(home.held.owned.said, {});
  const items = await logged(() => ck(home, ws, 5, freshSave({ name: 'Aldric', goldPieces: 150, items: [{ templateIndex: 131, material: 1, stackCount: 20 }] })));
  assert.deepEqual(items, [], 'a group the setting does not measure says nothing');
  env.OWN_MODE = '';
});

test('home events: the digest reads every line the home logs under measure', async () => {
  const { env, player, seat, ck, post } = await stood();
  const a = await player('Brenna', freshSave({ name: 'Brenna', goldPieces: 50 }));
  const { home, ws } = await seat(a);
  const save = freshSave({ name: 'Brenna', goldPieces: 150, items: [{ templateIndex: 131, material: 1, stackCount: 20 }] });
  env.OWN_MODE = 'measure';
  const lines = await logged(async () => {
    await ck(home, ws, 1, save);
    await post([{ s: 1, ci: a.character, k: 'loot', gold: 100 }, { s: 2, ci: a.character, k: 'kill', t: 3, l: 2 }]);
    await ck(home, ws, 2, save);
    await home._lose('elsewhere');
  });
  env.OWN_MODE = '';
  assert.equal(lines.length, 4, lines.join('\n'));
  const d = ownDigestOf(lines);
  assert.deepEqual(d.unread, []);
  assert.equal(d.lines, 4);
  const [c] = d.characters;
  assert.equal(c.id, a.character);
  assert.deepEqual(c.open.map((x) => [x.g, x.own, x.page]), [['items', 0, 20]]);
  assert.equal(d.groups.gold.agreed, 1);
  assert.deepEqual(d.leaves, { leaves: 1, events: 2, loot: 1, use: 0, kill: 1, death: 0, open: 1 });
});

test('home events: what a lent act changed on the record moves the copy, the events that came meanwhile kept', async () => {
  const { S, player, seat, post } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  const { home, ws } = await seat(a);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'lend', n: 1 }));
  assert.ok(ws.all('lent').length === 1, 'the lease is lent');
  assert.equal(home.held.owned.from.gold.c, 50);
  await post([{ s: 1, ci: a.character, k: 'loot', gold: 30 }]);
  layRecord(S.env, a.character, freshSave({ name: 'Aldric', goldPieces: 450 }));
  await home.webSocketMessage(ws, JSON.stringify({ t: 'acted', n: 1 }));
  assert.ok(ws.all('back').length === 1, 'the lease is back');
  assert.equal(home.held.owned.own.gold.c, 480, 'the act\'s 400 on top of the event\'s 30');
  assert.equal(home.held.owned.from, null);
});

test('home events: the owned copy and its sequences survive a restart', async () => {
  const { env, player, seat, post } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  const { state } = await seat(a);
  await post([{ s: 1, ci: a.character, k: 'loot', gold: 30 }]);
  const again = new Character(state, env);
  const r = await again.fetch(
    new Request(`https://home/char/${a.character}`, {
      method: 'POST',
      headers: { [VAULT_KEY_HEADER]: KEY },
      body: JSON.stringify({ t: 'ev', p: P, evs: [{ s: 1, ci: a.character, k: 'loot', gold: 30 }, { s: 2, ci: a.character, k: 'loot', gold: 7 }] }),
    }),
  );
  const body = await r.json();
  assert.equal(body.applied, 1, 'the first was applied before the restart');
  assert.equal(again.held.owned.own.gold.c, 87);
});

test('home events: the game server\'s home feed reaches the door, and what a restart sends again lands once', async (t) => {
  const { env, gs, player, seat } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  const { home } = await seat(a);
  const dir = mkdtempSync(join(tmpdir(), 'home-feed-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const fetch = (url, init) => gsEvDoor(new Request(url, init), env);
  const feedOf = (store) => createHomeFeed({ url: 'https://relay', key: gs.privateKey, audience: 'beta', fetch, store, log: () => {}, waitMs: 5, reportMs: 0 });
  // A run whose disk never hears the door took them: a stop between the answer and the mark.
  const leaky = openFeedLog(join(dir, 'homes.log'), { log: () => {} });
  leaky.took = () => {};
  const first = feedOf(leaky);
  first.push({ ci: a.character, k: 'loot', gold: 30, item: null });
  first.push({ ci: a.character, k: 'use', u: { [SKILLS.Running]: 4 } });
  first.push({ ci: null, k: 'use', u: { [SKILLS.Running]: 1 } });
  await first.flush();
  await first.close(10);
  assert.deepEqual([first.stats().sent, first.stats().applied, first.stats().unseated], [2, 2, 1]);
  assert.equal(home.held.owned.own.gold.c, 80);
  const uses = home.held.owned.own.skills.uses[SKILLS.Running];
  const second = feedOf(openFeedLog(join(dir, 'homes.log'), { log: () => {} }));
  assert.equal(second.producer, first.producer, 'the producer is kept with the log');
  await second.flush();
  await second.close(10);
  assert.deepEqual([second.stats().sent, second.stats().applied], [2, 0], 'sent again, applied once');
  assert.equal(home.held.owned.own.gold.c, 80);
  assert.equal(home.held.owned.own.skills.uses[SKILLS.Running], uses);
});

test('home events: two seats in two rooms - only the seat that read the record last earns, and the one before keeps what it sent before that read', async () => {
  const { env, player, seat, post } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric' }));
  const { home, state } = await seat(a);
  const SEAT_A = '00000000000000aa';
  const SEAT_B = '00000000000000bb';
  const key = await importGsPassKey(PASS_KEY);
  // the game server's clock, half a minute back, so each sealed read stands within GS_REC_STALE_MS
  const T = Date.now() - 30_000;
  const read = async (n, at) => {
    const f = { ci: a.character, s: home.held.player, seat: n, at: T + at };
    const headers = { [GS_REC_SIG_HEADER]: await sealGsRec(key, f) };
    const res = await gsRecDoor(new Request(`https://relay${GS_REC_PATH}`, { method: 'POST', headers, body: JSON.stringify(f) }), env);
    return res.json();
  };
  const run = (s, n, m) => ({ s, ci: a.character, k: 'use', u: { [SKILLS.Running]: 1 }, n, m: T + m });
  const uses = () => home.held.owned.own.skills.uses[SKILLS.Running] ?? 0;
  const base = uses();
  const first = await read(SEAT_A, 1000);
  assert.deepEqual([first.held, first.seat], [true, SEAT_A], 'the answer names the seat that read');
  await post([run(1, SEAT_A, 1500), run(2, SEAT_B, 1600)]);
  assert.equal(uses(), base + 1, 'a seat that did not read earns nothing');
  await read(SEAT_B, 2000);
  assert.deepEqual(state.store.get('home:own').seat, { n: SEAT_B, at: T + 2000 }, 'kept with the copy');
  const r = await post([run(3, SEAT_A, 1900), run(4, SEAT_A, 2100), run(5, SEAT_B, 2200)]);
  assert.equal(r.body.applied, 3, 'each is spent once');
  assert.equal(uses(), base + 3, "the first seat's last uses before the read, and the newer seat's");
  await post([{ s: 6, ci: a.character, k: 'leave', n: SEAT_B }, run(7, SEAT_A, 2300)]);
  assert.deepEqual(home.held.owned.seat, { n: SEAT_A, at: 0 }, "the newer seat's leave frees the character, and the next seat heard takes it");
  assert.equal(uses(), base + 4);
  home.held.lent = { until: Date.now() + 60_000 };
  assert.deepEqual(await read(SEAT_B, 3000), { held: false }, "an act lent: the vault's record is read");
  assert.equal(home.held.owned.seat.n, SEAT_B, 'but the seat that read is kept');
});

test("home events: the relay's own uses and pupil state land as they come, for the character the home holds alone", async () => {
  const { env, player, seat } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  const { home, state } = await seat(a);
  const before = home.held.owned.own.skills.uses[SKILLS.LongBlade] ?? 0;
  const evs = [
    { ci: a.character, k: 'use', u: { [SKILLS.LongBlade]: 2, [SKILLS.CriticalStrike]: 2 }, r: 1 },
    { ci: a.character, k: 'pupil', pl: 3, ml: 9 },
    { ci: a.character, k: 'use', u: { [SKILLS.LongBlade]: 5 } },
    { ci: a.character, k: 'loot', gold: 5000 },
    { ci: 'r0123456789abcdef0999', k: 'use', u: { [SKILLS.LongBlade]: 5 }, r: 1 },
    { ci: a.character, k: 'use', u: { [SKILLS.LongBlade]: 0 }, r: 1 },
  ];
  assert.deepEqual(await askHome(env, a.character, { t: 'rel', evs }), { ok: true, applied: 2 });
  const o = home.held.owned;
  assert.equal(o.own.skills.uses[SKILLS.LongBlade], before + 2, "the relay's marked uses alone");
  assert.equal(o.own.gold.c, 50, 'no loot from the relay');
  assert.deepEqual([o.pupil.pl, o.pupil.ml], [3, 9]);
  assert.deepEqual(state.store.get('home:own').pupil, o.pupil, 'kept with the copy');
  let puts = 0;
  const put = state.storage.put;
  state.storage.put = async (k, v) => (puts++, put.call(state.storage, k, v));
  const pupil = (pl, ml) => askHome(env, a.character, { t: 'rel', evs: [{ ci: a.character, k: 'pupil', pl, ml }] });
  assert.deepEqual(await pupil(3, 9), { ok: true, applied: 0 }, 'the same state again');
  assert.equal(puts, 0, 'stores nothing');
  assert.deepEqual(await pupil(3, 0), { ok: true, applied: 1 }, 'a change');
  assert.deepEqual([o.pupil.pl, o.pupil.ml, puts], [3, 0, 1]);
  state.storage.put = put;
  const many = Array.from({ length: RELAY_EVS_MAX + 5 }, () => evs[0]);
  assert.equal((await askHome(env, a.character, { t: 'rel', evs: many })).applied, RELAY_EVS_MAX, 'at most RELAY_EVS_MAX an ask');
  const direct = await home.fetch(new Request(`https://home/char/${a.character}`, { method: 'POST', body: JSON.stringify({ t: 'rel', evs }) }));
  assert.equal(direct.status, 404, "a stranger's word reaches no home");
});

test("home events: a copy that holds no pupil state says so to the game server's feed, which hands it to the seat; one that holds it says nothing", async (t) => {
  const { env, player, seat, feedOf } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric' }));
  const { home } = await seat(a);
  const SEAT_A = '00000000000000aa';
  const use = (s) => ({ s, ci: a.character, k: 'use', u: { [SKILLS.LongBlade]: 1 } });
  assert.equal((await home._events(P, [use(1)])).pupil, false, 'none yet');
  await askHome(env, a.character, { t: 'rel', evs: [{ ci: a.character, k: 'pupil', pl: 3, ml: 9 }] });
  assert.equal((await home._events(P, [use(2)])).pupil, undefined, 'the state the relay told it');
  await home._events(P, [{ s: 3, ci: a.character, k: 'join', n: SEAT_A }, { s: 4, ci: a.character, k: 'leave', n: SEAT_A }]);
  assert.equal(home.held.owned.pupil, null);
  assert.equal((await home._events(P, [use(5)])).pupil, false, 'the leave of the seat that plays took it');
  home.held.owned = { ...home.held.owned, pupil: { pl: 3, ml: 9, at: 1 } };
  const lost = [];
  const feed = feedOf({ pupilLost: (ci) => lost.push(ci) });
  t.after(() => feed.close(10));
  feed.push({ ci: a.character, k: 'use', u: { [SKILLS.LongBlade]: 1 } });
  await feed.flush();
  assert.deepEqual(lost, [], 'held: the feed hands nothing');
  home.held.owned = { ...home.held.owned, pupil: null };
  feed.push({ ci: a.character, k: 'use', u: { [SKILLS.LongBlade]: 1 } });
  await feed.flush();
  assert.deepEqual(lost, [a.character], "a copy reset while the seat stays: its seat hears it");
});

test("home events: the pupil state is the playing seat's - a new seat's read ends it, and so does that seat unheard past SEAT_QUIET_MS, as when its game server stopped", async () => {
  const { env, player, seat } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric' }));
  const { home } = await seat(a);
  const SEAT_A = '00000000000000aa';
  const SEAT_B = '00000000000000bb';
  const Q = SEAT_QUIET_MS;
  const read = (n) => home._record(home.held.player, null, { n, at: 1 });
  const tell = () => askHome(env, a.character, { t: 'rel', evs: [{ ci: a.character, k: 'pupil', pl: 3, ml: 9 }] });
  const run = (s) => ({ s, ci: a.character, k: 'use', u: { [SKILLS.Running]: 1 }, n: SEAT_B, m: Date.now() });
  const mentor = () => home._mentor(home.held.owned);
  await read(SEAT_A);
  await tell();
  assert.equal(mentor(), 9, 'the relay vouched for it');
  await read(SEAT_B);
  assert.equal(home.held.owned.pupil, null, "a new seat's read: the state was the seat before's");
  assert.equal((await home._events(P, [run(1)])).pupil, false, 'and its seat has the relay tell it again');
  await tell();
  skew += Q - 5000;
  assert.equal(mentor(), 9, 'heard within the bound');
  await home._events(P, [run(2)]);
  skew += Q - 5000;
  assert.equal(mentor(), 9, 'its use is heard');
  skew += 6000;
  assert.equal(mentor(), 0, 'unheard past the bound: a pupil no more');
  assert.equal(home.held.owned.pupil, null);
  const r = await home._events(P, [run(3)]);
  assert.deepEqual([r.applied, r.pupil], [1, false], 'its late uses still fold, and its seat has the relay tell it again');
});

test('home events: under page a fighting seat\'s copy is stored about once a minute, not once an event, and a home that restarts loses none', async (t) => {
  const { env, homes, player, seat, post, feedOf } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  const { home, state } = await seat(a);
  let stores = 0;
  const put = state.storage.put;
  state.storage.put = async (k, v) => {
    if (k === 'home:own') stores++;
    return put(k, v);
  };
  const skill = SKILLS.LongBlade;
  const uses = () => homes.get(a.character).held.owned.own.skills.uses[skill] ?? 0;
  const from = uses();
  const MINUTES = 10;
  // A use a second for ten minutes from a feed that sends no mark: each batch is stored as it lands.
  for (let s = 1; s <= MINUTES * 60; s++) {
    skew += 1000;
    await post([{ s, ci: a.character, k: 'use', u: { [skill]: 1 } }]);
  }
  const before = stores;
  // The same ten minutes from the game server's feed, which holds what its home has not stored.
  stores = 0;
  const feed = feedOf();
  t.after(() => feed.close(10));
  for (let i = 0; i < MINUTES * 60; i++) {
    skew += 1000;
    feed.push({ ci: a.character, k: 'use', u: { [skill]: 1 } });
    await feed.flush();
    // the first names the copy and stores it; a full hold is the next store
    if (i === LANE_HOLD_MAX) assert.equal(stores, 2, `${stores} stores in ${i + 1} events: the feed asks a store once it holds ${LANE_HOLD_MAX}`);
  }
  const after = stores;
  t.diagnostic(`owned copy stores a minute for a seat with a use a second: ${before / MINUTES} before, ${after / MINUTES} after`);
  assert.equal(before, MINUTES * 60);
  assert.ok(after >= MINUTES && after <= MINUTES + 1, `${after} stores in ${MINUTES} minutes: about one a minute`);
  assert.equal(uses() - from, 2 * MINUTES * 60);
  assert.ok(feed.stats().holding > 0, 'the feed holds what the home applied and has not stored');
  // The next event fills the hold and is stored; five more are held, far from a full hold.
  for (let i = 0; i < 6; i++) {
    feed.push({ ci: a.character, k: 'use', u: { [skill]: 1 } });
    await feed.flush();
  }
  assert.equal(feed.stats().holding, 5);
  // The home restarts with its copy as last stored: the feed sends again what it lost, ahead of the new, and asks a store.
  homes.set(a.character, new Character(state, env));
  feed.push({ ci: a.character, k: 'use', u: { [skill]: 1 } });
  await feed.flush();
  assert.equal(uses() - from, 2 * MINUTES * 60 + 7, 'every applied event is in the copy');
  assert.equal(feed.stats().resent, 6);
  assert.equal(home.held.owned.life, homes.get(a.character).held.owned.life, 'the same copy, read back');
  assert.deepEqual(state.store.get('home:own').at, homes.get(a.character).held.owned.at, 'and what went again is stored');
  assert.equal(feed.stats().holding, 0);
  // While a group is measured, each batch is stored as before.
  env.OWN_MODE = 'gold:measure';
  stores = 0;
  for (let i = 0; i < 3; i++) {
    feed.push({ ci: a.character, k: 'use', u: { [skill]: 1 } });
    await feed.flush();
  }
  env.OWN_MODE = '';
  assert.equal(stores, 3);
  assert.equal(feed.stats().holding, 0);
});

test('home events: a home that does not answer is sent its events again alone, the others\' go on meanwhile, and each character\'s go in order', async (t) => {
  const { hooks, player, seat, feedOf } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  const b = await player('Brenna', freshSave({ name: 'Brenna', goldPieces: 50 }));
  const ha = await seat(a);
  const hb = await seat(b);
  /** The sequences each home was handed, ask by ask. */
  const asked = { [a.character]: [], [b.character]: [] };
  const handed = async (/** @type {string} */ ci, /** @type {Request} */ req) => asked[ci].push((await req.clone().json()).evs.map((e) => e.s));
  hooks.set(b.character, async (req, pass) => {
    await handed(b.character, req);
    return pass();
  });
  // Aldric's home keeps each ask waiting until the test fails it or lets it through.
  const waiting = [];
  let through = false;
  hooks.set(a.character, async (req, pass) => {
    if (through) {
      await handed(a.character, req);
      return pass();
    }
    return new Promise((resolve, reject) => {
      waiting.push({
        fail: () => reject(new Error('the home did not answer in time')),
        pass: () => handed(a.character, req).then(pass).then(resolve, reject),
      });
    });
  });
  const feed = feedOf({ retryMs: 20, random: () => 0.5 });
  t.after(() => feed.close(10));
  const gold = (/** @type {any} */ h) => h.home.held.owned.own.gold.c;
  feed.push({ ci: a.character, k: 'loot', gold: 1, item: null });
  feed.push({ ci: b.character, k: 'loot', gold: 10, item: null });
  await until(() => waiting.length === 1);
  waiting.shift().fail();
  await until(() => feed.stats().failing === 1 && gold(hb) === 60);
  // Aldric's event goes again alone after its backoff, and waits on his home; Brenna's next goes meanwhile.
  await until(() => waiting.length === 1);
  feed.push({ ci: b.character, k: 'loot', gold: 100, item: null });
  feed.push({ ci: a.character, k: 'loot', gold: 2, item: null });
  await until(() => gold(hb) === 160);
  assert.equal(waiting.length, 1, 'his second event waits behind his first');
  through = true;
  waiting.shift().pass();
  await until(() => gold(ha) === 53);
  assert.deepEqual(asked[a.character], [[1], [4]], 'his events reach his home in order, each once');
  assert.deepEqual(asked[b.character], [[2], [3]], 'hers went once each: nothing was sent her again');
  assert.equal(feed.stats().failing, 0);

  // A flush while his home fails sends his lane in a post of its own, so hers go on and come back meanwhile.
  through = false;
  const slow = feedOf({ retryMs: 60_000, random: () => 0.5 });
  t.after(() => slow.close(10));
  slow.push({ ci: a.character, k: 'loot', gold: 4, item: null });
  await until(() => waiting.length === 1);
  waiting.shift().fail();
  await until(() => slow.stats().failing === 1);
  slow.push({ ci: b.character, k: 'loot', gold: 1000, item: null });
  slow.push({ ci: a.character, k: 'loot', gold: 8, item: null });
  const flushed = slow.flush();
  await until(() => waiting.length === 1 && gold(hb) === 1160);
  slow.push({ ci: b.character, k: 'loot', gold: 2000, item: null });
  slow.push({ ci: a.character, k: 'loot', gold: 16, item: null });
  await until(() => gold(hb) === 3160);
  assert.equal(waiting.length, 1, 'his post still waits on his home, and his next waits behind it');
  through = true;
  waiting.shift().pass();
  await flushed;
  assert.equal(gold(ha), 81);
  assert.deepEqual(asked[a.character].slice(2), [[1, 3], [5]], 'his in order, one post at a time');
});

test("home events: a checkpoint that moves a skill asks the seat that plays the copy to read again; until it reads, either value lands, and after it only the new one", async () => {
  const { env, player, seat, ck, feedOf } = await stood();
  const save = freshSave({ name: 'Aldric' });
  const a = await player('Aldric', save);
  const { home, ws } = await seat(a);
  const SEAT_A = '00000000000000aa';
  const key = await importGsPassKey(PASS_KEY);
  // the game server's clock, half a minute back, so each sealed read stands within GS_REC_STALE_MS
  const T = Date.now() - 30_000;
  const read = async (at) => {
    const f = { ci: a.character, s: home.held.player, seat: SEAT_A, at: T + at };
    const headers = { [GS_REC_SIG_HEADER]: await sealGsRec(key, f) };
    return (await gsRecDoor(new Request(`https://relay${GS_REC_PATH}`, { method: 'POST', headers, body: JSON.stringify(f) }), env)).json();
  };
  const L = SKILLS.LongBlade;
  const was = save.skills[L];
  const use = (s, w, m) => ({ s, ci: a.character, k: 'use', u: { [L]: 1 }, w: { [L]: [w, 0] }, n: SEAT_A, m: T + m });
  const uses = () => home.held.owned.own.skills.uses[L] ?? 0;
  // the home's answer to the feed, as the door hands it back for the lane
  const asked = async (evs) => (await home._events(P, evs)).rr;
  assert.equal((await read(1000)).seat, SEAT_A);
  const base = uses();
  assert.equal(await asked([use(1, was, 1500)]), undefined, 'weighed at the value the record holds: no read asked');
  assert.equal(uses(), base + 1);
  assert.equal(await asked([use(2, was + 5, 1600)]), SEAT_A, 'a value the record never held is dropped, and its seat asked to read');
  assert.equal(uses(), base + 1);
  await read(1700);
  await ck(home, ws, 1, { ...save, skills: save.skills.map((v, i) => (i === L ? v + 1 : v)) });
  assert.equal(await asked([use(3, was, 2000), use(4, was + 1, 2100)]), SEAT_A, 'the raise asks the seat to read the record again');
  assert.equal(uses(), base + 3, 'and until it reads, either value lands');
  await read(10_000);
  assert.equal(await asked([use(5, was, 8000), use(6, was + 1, 10_500), use(7, was + 1, 12_000)]), undefined, 'read: no more asked');
  assert.equal(uses(), base + 6, 'the value before for a use sent before the read, the new one after');
  assert.equal(await asked([use(8, was, 12_100)]), SEAT_A, 'the value before, sent after the read: a sheet left behind, dropped and asked again');
  assert.equal(uses(), base + 6);
  await ck(home, ws, 2, { ...save, skills: save.skills.map((v, i) => (i === L ? v + 1 : v)), items: [{ group: 'Weapons', templateIndex: 131, material: 0, stackCount: 12 }] });
  await read(13_000);
  assert.equal(await asked([use(9, was + 1, 13_100)]), undefined, "a pack moved asks a read, and the seat's read answers it");
  const asks = [];
  const feed = feedOf({ reread: (ci, nonce) => asks.push([ci, nonce]) });
  await ck(home, ws, 3, { ...save, skills: save.skills.map((v, i) => (i === L ? v + 2 : v)) });
  feed.push({ ci: a.character, k: 'use', u: { [L]: 1 }, w: { [L]: [was + 1, 0] }, n: SEAT_A, m: T + 14_000 });
  await feed.flush();
  assert.deepEqual(asks, [[a.character, SEAT_A]], "the game server's feed hands the ask to its seats");
  await feed.close();
});

test('home events: a copy kept with no read weighs nothing until its seat has read the record, and asks that read', async () => {
  const { player, seat } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric' }));
  const { home } = await seat(a);
  const SEAT_A = '00000000000000aa';
  const L = SKILLS.LongBlade;
  delete home.held.owned.read;
  home.readAt = null;
  const r = await home._events(P, [{ s: 1, ci: a.character, k: 'use', u: { [L]: 1 }, w: { [L]: [99, 1] }, n: SEAT_A, m: Date.now() }]);
  assert.equal(r.rr, SEAT_A);
  assert.equal(home.held.owned.own.skills.uses[L], 1, 'taken: the seat may stand on another save');
  assert.equal(home.held.owned.read.loose, true);
});

test('home events: a spell bought or made, or a level gained, asks the seat that plays the copy to read again, as a moved pack does', async () => {
  const { env, player, seat } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric' }));
  const { home } = await seat(a);
  const SEAT_A = '00000000000000aa';
  const key = await importGsPassKey(PASS_KEY);
  const T = Date.now() - 30_000;
  const read = async (at) => {
    const f = { ci: a.character, s: home.held.player, seat: SEAT_A, at: T + at };
    const headers = { [GS_REC_SIG_HEADER]: await sealGsRec(key, f) };
    return (await gsRecDoor(new Request(`https://relay${GS_REC_PATH}`, { method: 'POST', headers, body: JSON.stringify(f) }), env)).json();
  };
  let s = 0;
  const asked = async () => (await home._events(P, [{ s: ++s, ci: a.character, k: 'kill', m: T + 1000 + s }])).rr;
  // an act moved the save the home holds, as the vault's answer writes it
  const moved = (/** @type {(save: any) => void} */ change) => {
    const save = JSON.parse(home.held.save);
    change(save);
    home.held.save = JSON.stringify(save);
  };
  assert.equal((await read(1000)).seat, SEAT_A);
  assert.equal(await asked(), undefined, 'the save it read: no read asked');
  moved((save) => (save.spells = [...(save.spells ?? []), 82]));
  assert.equal(await asked(), SEAT_A, 'a spell bought asks the read');
  await read(2000);
  assert.equal(await asked(), undefined, 'and the seat\'s read answers it');
  moved((save) => (save.spells = [...save.spells, { name: 'Made', element: 0, rangeType: 0, effects: [] }]));
  assert.equal(await asked(), SEAT_A, 'a spell made asks it');
  await read(3000);
  moved((save) => Object.assign(save, { level: (save.level ?? 1) + 1, maxHealth: (save.maxHealth ?? 0) + 9 }));
  assert.equal(await asked(), SEAT_A, 'a level gained asks it');
});

test("home events: the worn set the playing seat's room judged is laid on the save the home holds, and over the page's next checkpoint", async () => {
  const { env, player, seat, ck } = await stood();
  const blade = (templateIndex, more = {}) => ({ group: 'Weapons', templateIndex, material: 1, currentCondition: 100, maxCondition: 100, stackCount: 1, ...more });
  const a = await player('Brenna', freshSave({ name: 'Brenna', items: [blade(120, { equipSlot: 19, uid: '00000000000000a1' }), blade(113, { uid: '00000000000000b2' })] }));
  const { home, ws } = await seat(a);
  const SEAT_A = '00000000000000aa';
  const key = await importGsPassKey(PASS_KEY);
  const T = Date.now() - 30_000;
  const f = { ci: a.character, s: home.held.player, seat: SEAT_A, at: T + 1000 };
  const headers = { [GS_REC_SIG_HEADER]: await sealGsRec(key, f) };
  assert.equal((await (await gsRecDoor(new Request(`https://relay${GS_REC_PATH}`, { method: 'POST', headers, body: JSON.stringify(f) }), env)).json()).seat, SEAT_A);
  const blades = () => JSON.parse(home.held.save).items.filter((it) => it.group === 'Weapons');
  const [sword, dagger] = blades();
  const pageSave = JSON.parse(home.held.save);
  await home._events(P, [{ s: 1, ci: a.character, k: 'wear', worn: [[dagger.uid, 19]], n: SEAT_A }]);
  assert.deepEqual(blades().map((it) => it.equipSlot ?? null), [null, 19], 'the dagger in the hand, the sword in the pack');
  assert.equal(home.held.dirty, true, 'and a save is due');
  await ck(home, ws, 1, pageSave);
  assert.deepEqual(blades().map((it) => it.equipSlot ?? null), [null, 19], "a checkpoint the page took before is laid over by the server's set");
  await home._events(P, [{ s: 2, ci: a.character, k: 'wear', worn: [[sword.uid, 19]], n: '00000000000000bb' }]);
  assert.deepEqual(blades().map((it) => it.equipSlot ?? null), [null, 19], 'a seat that does not play the character says nothing of what it wears');
});
