// The game server's events in a character's home (server/src/characterHome.js): the relay's door checks a signed
// batch and hands each event to its character's home, which applies it once to its owned copy, tells the page, and
// logs where the page's saves differ from the copy in each group the relay measures. Over the real vault, with the
// home's object state and its sockets faked.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { Character, gsEvDoor, gsRecDoor, askHome, _resetHomeKey, RELAY_EVS_MAX } from '../../server/src/characterHome.js';
import { framesOf, GS_REC_PATH } from '../../src/net/realm/charHome.js';
import { VAULT_KEY_HEADER } from '../../src/net/realm/vaultWire.js';
import { sealGsEvs, GS_EV_PATH, GS_EV_SIG_HEADER } from '../../src/net/gsEvLaw.js';
import { SKILLS } from '../../src/systems/skills.js';
import { standService } from '../accountDb.mjs';
import { createHomeFeed } from '../../game-server/src/homeFeed.js';
import { openFeedLog } from '../../game-server/src/feedLog.js';
import { mkdtempSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { freshSave, layRecord } from '../realmSeat.mjs';
import { ownDigestOf } from '../../tools/ownDigest.mjs';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-event-pins';
const P = '0011223344556677';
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
  const env = {
    CHAR_HOME: 'on',
    VAULT_KEY: KEY,
    IDENTITY_PUBLIC_KEY: pub,
    GS_GRANT_PUBLIC_KEY: Buffer.from(new Uint8Array(await subtle.exportKey('raw', gs.publicKey))).toString('base64url'),
    GS_GRANT_AUDIENCE: 'beta',
    ACCOUNTS: { fetch: (req) => worker.fetch(req, S.env) },
    CHARACTERS: {
      idFromName: (n) => n,
      get: (n) => {
        if (!homes.has(n)) homes.set(n, new Character(fakeState(), env));
        const home = homes.get(n);
        return { fetch: (req, init) => home.fetch(new Request(req, init)) };
      },
    },
  };
  const player = async (handle, save) => {
    const who = await S.seated(handle, { save });
    const tok = async () => {
      skew += 1000;
      return (await S.call('/v1/auth/token', { character: who.character }, who.secret)).body.token;
    };
    return { ...who, tok };
  };
  const seat = async (p) => {
    const state = fakeState();
    const home = new Character(state, env);
    homes.set(p.character, home);
    const ws = fakeSocket(state, p.character);
    await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', tok: await p.tok() }));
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
  return { S, env, gs, homes, player, seat, ck, post };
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

test('home events: the door hands each event to its home, which applies it once by its sequence and tells the page', async () => {
  const { player, seat, post } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 50 }));
  const { home, ws, state } = await seat(a);
  assert.equal(home.held.owned.own.gold.purse, 50, 'the copy is read off the record checked out');
  const evs = [
    { s: 1, ci: a.character, k: 'loot', gold: 30 },
    { s: 2, ci: a.character, k: 'use', u: { [SKILLS.LongBlade]: 4, [SKILLS.CriticalStrike]: 4 } },
    { s: 3, ci: a.character, k: 'kill', t: 7, l: 3 },
  ];
  const r = await post(evs);
  assert.deepEqual([r.status, r.body], [200, { ok: true, homes: 1, applied: 3, unheld: 0, bad: 0 }]);
  const own = home.held.owned.own;
  assert.equal(own.gold.purse, 80);
  assert.equal(own.skills.uses[SKILLS.LongBlade] - (freshSave().skillUses?.[SKILLS.LongBlade] ?? 0), 4);
  assert.equal(own.seen.kills, 1);
  assert.deepEqual(ws.all('own').at(-1), {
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
  assert.equal(home.held.owned.own.gold.purse, 80);
  assert.equal(ws.all('own').length, 1);
  const later = await post([...evs, { s: 4, ci: a.character, k: 'loot', gold: 5 }]);
  assert.equal(later.body.applied, 1, 'only what is past the last sequence');
  assert.equal(home.held.owned.own.gold.purse, 85);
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
  assert.equal(home.held.owned.own.gold.purse, 50);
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
  assert.deepEqual(first, [`own: ${a.character} gold purse: the server holds 50, the page 150`]);
  assert.deepEqual(await logged(() => ck(home, ws, 3, freshSave({ name: 'Aldric', goldPieces: 150 }))), [], 'said once');
  await post([{ s: 1, ci: a.character, k: 'loot', gold: 100 }]);
  const after = await logged(() => ck(home, ws, 4, freshSave({ name: 'Aldric', goldPieces: 150 })));
  assert.deepEqual(after, [`own: ${a.character} gold purse: agrees again`]);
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
  assert.equal(home.held.owned.from.gold.purse, 50);
  await post([{ s: 1, ci: a.character, k: 'loot', gold: 30 }]);
  layRecord(S.env, a.character, freshSave({ name: 'Aldric', goldPieces: 450 }));
  await home.webSocketMessage(ws, JSON.stringify({ t: 'acted', n: 1 }));
  assert.ok(ws.all('back').length === 1, 'the lease is back');
  assert.equal(home.held.owned.own.gold.purse, 480, 'the act\'s 400 on top of the event\'s 30');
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
  assert.equal(again.held.owned.own.gold.purse, 87);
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
  assert.equal(home.held.owned.own.gold.purse, 80);
  const uses = home.held.owned.own.skills.uses[SKILLS.Running];
  const second = feedOf(openFeedLog(join(dir, 'homes.log'), { log: () => {} }));
  assert.equal(second.producer, first.producer, 'the producer is kept with the log');
  await second.flush();
  await second.close(10);
  assert.deepEqual([second.stats().sent, second.stats().applied], [2, 0], 'sent again, applied once');
  assert.equal(home.held.owned.own.gold.purse, 80);
  assert.equal(home.held.owned.own.skills.uses[SKILLS.Running], uses);
});

test('home events: two seats in two rooms - only the seat that read the record last earns, and the one before keeps what it sent before that read', async () => {
  const { env, player, seat, post } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric' }));
  const { home, state } = await seat(a);
  const SEAT_A = '00000000000000aa';
  const SEAT_B = '00000000000000bb';
  const read = async (n, at) => {
    const res = await gsRecDoor(new Request(`https://relay${GS_REC_PATH}`, { method: 'POST', body: JSON.stringify({ tok: await a.tok(), seat: n, at }) }), env);
    return res.json();
  };
  const run = (s, n, m) => ({ s, ci: a.character, k: 'use', u: { [SKILLS.Running]: 1 }, n, m });
  const uses = () => home.held.owned.own.skills.uses[SKILLS.Running] ?? 0;
  const base = uses();
  const first = await read(SEAT_A, 1000);
  assert.deepEqual([first.held, first.seat], [true, SEAT_A], 'the answer names the seat that read');
  await post([run(1, SEAT_A, 1500), run(2, SEAT_B, 1600)]);
  assert.equal(uses(), base + 1, 'a seat that did not read earns nothing');
  await read(SEAT_B, 2000);
  assert.deepEqual(state.store.get('home:own').seat, { n: SEAT_B, at: 2000 }, 'kept with the copy');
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
  assert.equal(o.own.gold.purse, 50, 'no loot from the relay');
  assert.deepEqual([o.pupil.pl, o.pupil.ml], [3, 9]);
  assert.deepEqual(state.store.get('home:own').pupil, o.pupil, 'kept with the copy');
  const many = Array.from({ length: RELAY_EVS_MAX + 5 }, () => evs[0]);
  assert.equal((await askHome(env, a.character, { t: 'rel', evs: many })).applied, RELAY_EVS_MAX, 'at most RELAY_EVS_MAX an ask');
  const direct = await home.fetch(new Request(`https://home/char/${a.character}`, { method: 'POST', body: JSON.stringify({ t: 'rel', evs }) }));
  assert.equal(direct.status, 404, "a stranger's word reaches no home");
});
