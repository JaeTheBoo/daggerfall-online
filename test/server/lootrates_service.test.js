// The loot rates' road from the account service to every thread that rolls loot: the loot_rates table and its checks
// (server-account/migrations/0237_loot_rates.sql, server-account/src/lootRates.js), the game server's signed door, its
// read at start, waited on before the server opens, and on its own timer (game-server/src/lootRatesPull.js), and the post
// to the room workers and the judge.
// The rates here are made up (test/lootRates.mjs): the real ones are kept out of the repository.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { EventEmitter } from 'node:events';
import worker from '../../server-account/src/index.js';
import { standService } from '../accountDb.mjs';
import { ROUTES } from '../../server-account/src/service.js';
import { readLootRates, saveLootRates, lootRatesOfRow, pageLootRates, PAGE_LOOT_RATES_KEPT_MS } from '../../server-account/src/lootRates.js';
import { accountLootRates, SESSION_KEY } from '../../src/net/accountClient.js';
import { sessionStorageOf } from '../accountDb.mjs';
import {
  sealGsLootRates,
  openGsLootRates,
  GS_LOOT_RATES_PATH,
  GS_LOOT_RATES_SIG_HEADER,
  GS_LOOT_RATES_AGE_MAX_MS,
} from '../../src/net/gsLootRatesLaw.js';
import { sealGsChapters, GS_CHAPTERS_PATH, GS_CHAPTERS_SIG_HEADER } from '../../src/net/gsChaptersLaw.js';
import { importPublicKeyB64 } from '../../src/net/identityToken.js';
import { installedLootRates } from '../../src/systems/loot/lootLevelGate.js';
import { createLootRatesPull, lootRatesPullFromEnv, lootRatesFromAnswer, lootRatesPosts } from '../../game-server/src/lootRatesPull.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { createRoomPool, LOOT_RATES } from '../../game-server/src/pool.js';
import { judgePost } from '../../game-server/src/actVerdict.js';
import { STAND_IN_LOOT_RATES, clearLootRates } from '../lootRates.mjs';

const { subtle } = globalThis.crypto;

test.afterEach(() => clearLootRates());

async function keyPair() {
  const pair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', pair.publicKey))).toString('base64url');
  const pkcs8 = Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', pair.privateKey))).toString('base64');
  return { privateKey: pair.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }), raw, pkcs8 };
}

/** The service with the game server's public key, and a fetch that reaches it. */
async function standRates() {
  const key = await keyPair();
  const service = await standService({ GS_GRANT_PUBLIC_KEY: key.raw });
  const fetch = (url, init) => worker.fetch(new Request(url, init), service.env);
  return { ...service, key, fetch, raw: service.env.DB._raw };
}

/** The game server's ask, signed with `key` at `nowMs`, as the door hears it. */
async function askDoor(rates, { key = rates.key.privateKey, nowMs = Date.now(), sig = null } = {}) {
  const sealed = await sealGsLootRates(key, { subtle, nowMs, audience: 'live' });
  const response = await rates.fetch(`https://accounts.invalid${GS_LOOT_RATES_PATH}`, {
    method: 'POST',
    headers: { [GS_LOOT_RATES_SIG_HEADER]: sig ?? sealed.sig },
    body: sealed.body,
  });
  return { status: response.status, body: await response.json() };
}

test('the table starts empty, holds one row at most, and refuses by hand a row the gate could not read', async () => {
  const { raw, env } = await standRates();
  assert.deepEqual(await readLootRates(env.DB), { rates: null, at: null, by: null }, 'created empty: nothing is gated');
  const insert = (values) =>
    raw
      .prepare(
        `INSERT INTO loot_rates (id, rare_floor, rare_hold_to, rare_step, rare_full_at, legendary_floor, legendary_hold_to,
         legendary_step, legendary_full_at, drought_from, at, by) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)`,
      )
      .run(...values);
  const { rare, legendary, droughtFrom } = STAND_IN_LOOT_RATES;
  const good = [1, rare.floor, rare.holdTo, rare.step, rare.fullAt, legendary.floor, legendary.holdTo, legendary.step, legendary.fullAt, droughtFrom, 100, 'Owner'];
  assert.throws(() => insert([2, ...good.slice(1)]), /CHECK/, 'one row at most');
  assert.throws(() => insert([1, 1.5, ...good.slice(2)]), /CHECK/, 'a floor past 1');
  assert.throws(() => insert([...good.slice(0, 4), rare.holdTo, ...good.slice(5)]), /CHECK/, 'a full level at the hold level');
  assert.throws(() => insert([...good.slice(0, 7), legendary.floor / 2, ...good.slice(8)]), /CHECK/, 'a step under its floor');
  assert.throws(() => insert([...good.slice(0, 8), legendary.holdTo + 1, ...good.slice(9)]), /CHECK/, 'a step with no level to climb after it');
  assert.throws(() => insert([...good.slice(0, 9), 0, ...good.slice(10)]), /CHECK/, 'a drought level of 0');
  insert(good);
  assert.deepEqual((await readLootRates(env.DB)).rates, STAND_IN_LOOT_RATES, 'a row written by hand reads as the gate reads it');
  assert.equal(lootRatesOfRow(null), null);
});

test('saveLootRates writes a whole set under who set it, clears it with null, and writes nothing for a set the gate refuses', async () => {
  const { env } = await standRates();
  assert.deepEqual(await saveLootRates(env.DB, STAND_IN_LOOT_RATES, 1000, 'Owner'), { rates: STAND_IN_LOOT_RATES, was: null });
  assert.deepEqual(await readLootRates(env.DB), { rates: STAND_IN_LOOT_RATES, at: 1000, by: 'Owner' });
  assert.equal(await saveLootRates(env.DB, { ...STAND_IN_LOOT_RATES, droughtFrom: 0 }, 1001, 'Owner'), null);
  assert.equal((await readLootRates(env.DB)).at, 1000, 'nothing written');
  const changed = { ...STAND_IN_LOOT_RATES, droughtFrom: 6 };
  assert.deepEqual((await saveLootRates(env.DB, changed, 1002, 'Lead')).was, STAND_IN_LOOT_RATES);
  assert.deepEqual(await saveLootRates(env.DB, null, 1003, 'Lead'), { rates: null, was: changed });
  assert.deepEqual(await readLootRates(env.DB), { rates: null, at: null, by: null });
});

test("the game server's door answers the rates to its signed ask alone: a stranger's, a stale one, another door's signature and a service with no key are refused (mutants: the signature unchecked)", async () => {
  assert.ok(ROUTES.has(GS_LOOT_RATES_PATH));
  const rates = await standRates();
  assert.deepEqual(await askDoor(rates), { status: 200, body: { rates: null } }, 'none set');
  await saveLootRates(rates.env.DB, STAND_IN_LOOT_RATES, 1000, 'Owner');
  assert.deepEqual(await askDoor(rates), { status: 200, body: { rates: STAND_IN_LOOT_RATES } });
  const stranger = await keyPair();
  assert.deepEqual(await askDoor(rates, { key: stranger.privateKey }), { status: 401, body: { error: 'gs-signature' } });
  assert.deepEqual(await askDoor(rates, { nowMs: Date.now() - GS_LOOT_RATES_AGE_MAX_MS - 1000 }), { status: 409, body: { error: 'gs-stale' } });
  const chapters = await sealGsChapters(rates.key.privateKey, { subtle, nowMs: Date.now() });
  assert.deepEqual(await askDoor(rates, { sig: chapters.sig }), { status: 401, body: { error: 'gs-signature' } }, "the chapter door's signature opens nothing here");
  const sealed = await sealGsLootRates(rates.key.privateKey, { subtle, nowMs: Date.now() });
  const crossed = await rates.fetch(`https://accounts.invalid${GS_CHAPTERS_PATH}`, { method: 'POST', headers: { [GS_CHAPTERS_SIG_HEADER]: sealed.sig }, body: sealed.body });
  assert.equal(crossed.status, 401, "nor does this door's open the chapter door");
  const get = await rates.fetch(`https://accounts.invalid${GS_LOOT_RATES_PATH}`, { method: 'GET' });
  assert.equal(get.status, 405);
  const keyless = await standService({});
  const response = await worker.fetch(
    new Request(`https://accounts.invalid${GS_LOOT_RATES_PATH}`, { method: 'POST', headers: { [GS_LOOT_RATES_SIG_HEADER]: sealed.sig }, body: sealed.body }),
    keyless.env,
  );
  assert.deepEqual([response.status, await response.json()], [503, { error: 'gs-closed' }]);
  assert.deepEqual(await openGsLootRates(new Uint8Array(0), sealed.sig, rates.key.publicKey, { subtle, nowMs: Date.now() }), { error: 'gs-shape' });
});

test("the game server's read posts the rates at each read, null when none are set; a read that fails keeps what the threads hold and says so once; off with no grant key (mutants: the read's post)", async () => {
  const rates = await standRates();
  const posted = [];
  const lines = [];
  let away = false;
  const fetch = async (url, init) => {
    if (away) throw new Error('connection refused');
    return rates.fetch(url, init);
  };
  const pull = createLootRatesPull({ url: 'https://accounts.invalid', key: rates.key.privateKey, post: (r) => posted.push(r), fetch, start: false, log: (l) => lines.push(l) });
  assert.equal(await pull.pull(), true);
  await saveLootRates(rates.env.DB, STAND_IN_LOOT_RATES, 1000, 'Owner');
  assert.equal(await pull.pull(), true);
  assert.deepEqual(posted, [null, STAND_IN_LOOT_RATES]);
  away = true;
  assert.equal(await pull.pull(), false);
  assert.equal(await pull.pull(), false);
  assert.equal(posted.length, 2, 'nothing posted: the threads keep the last rates');
  assert.deepEqual(pull.stats(), { reads: 2, failed: 2 });
  assert.deepEqual(lines, [
    'loot rates: none are set, so loot rolls ungated',
    'loot rates: read and installed',
    'loot rates: the account service gave none (Error); the threads keep the last rates read',
  ]);
  assert.equal(lootRatesFromAnswer({ rates: { ...STAND_IN_LOOT_RATES, droughtFrom: 0 } }), undefined, 'a set the gate refuses keeps what stands');
  assert.equal(lootRatesFromAnswer({ error: 'gs-closed' }), undefined);
  const offLines = [];
  assert.equal(await lootRatesPullFromEnv({}, { url: 'https://accounts.invalid', post: () => {}, log: (l) => offLines.push(l) }), null);
  assert.deepEqual(offLines, ['loot rates: off (no GS_GRANT_KEY): loot rolls ungated']);
});

test('the read from the environment signs with GS_GRANT_KEY and reads at once', async () => {
  const rates = await standRates();
  await saveLootRates(rates.env.DB, STAND_IN_LOOT_RATES, 1000, 'Owner');
  const realFetch = globalThis.fetch;
  globalThis.fetch = (url, init) => rates.fetch(url, init);
  const posted = [];
  let pull = null;
  try {
    pull = await lootRatesPullFromEnv({ GS_GRANT_KEY: rates.key.pkcs8 }, { url: 'https://accounts.invalid', post: (r) => posted.push(r), log: () => {} });
    for (let i = 0; i < 50 && !posted.length; i++) await new Promise((resolve) => setTimeout(resolve, 10));
  } finally {
    pull?.close();
    globalThis.fetch = realFetch;
  }
  assert.deepEqual(posted, [STAND_IN_LOOT_RATES]);
});

test('the room pool posts the rates to every worker ahead of its other entries, and again to a worker started after (mutants: a new worker unposted)', async (t) => {
  const workers = [];
  const pool = createRoomPool({
    count: 2,
    log: () => {},
    reportMs: 1e9,
    start: () => {
      const stand = Object.assign(new EventEmitter(), { got: [], postMessage: (q) => { for (let i = 0; i < q.length; i += 3) stand.got.push(q.slice(i, i + 3)); }, terminate: async () => {} });
      workers.push(stand);
      return stand;
    },
  });
  t.after(() => pool.close());
  const settle = () => new Promise((resolve) => setTimeout(resolve, 20));
  pool.lootRates(STAND_IN_LOOT_RATES);
  await settle();
  assert.deepEqual(workers.map((w) => w.got), [[[LOOT_RATES, 0, STAND_IN_LOOT_RATES]], [[LOOT_RATES, 0, STAND_IN_LOOT_RATES]]]);
  pool.lootRates(null);
  await settle();
  assert.deepEqual(workers[0].got.at(-1), [LOOT_RATES, 0, null], 'null takes them away');
  pool.lootRates(STAND_IN_LOOT_RATES);
  workers[1].emit('exit', 1);
  for (let i = 0; i < 100 && workers.length < 3; i++) await new Promise((resolve) => setTimeout(resolve, 20));
  await settle();
  assert.equal(workers.length, 3, 'the lost worker was started again');
  assert.deepEqual(workers[2].got[0], [LOOT_RATES, 0, STAND_IN_LOOT_RATES], 'its first entry is the rates');
});

test("the judge's threads install the rates posted to them, and a null takes them away", () => {
  judgePost('loot-rates', STAND_IN_LOOT_RATES);
  assert.deepEqual(installedLootRates(), STAND_IN_LOOT_RATES);
  judgePost('loot-rates', null);
  assert.equal(installedLootRates(), null);
});

test('the first read is waited on: it answers whether it landed, and a service that never answers is given up within the wait (mutants: the first read unwaited)', async (t) => {
  const rates = await standRates();
  await saveLootRates(rates.env.DB, STAND_IN_LOOT_RATES, 1000, 'Owner');
  const posted = [];
  const landed = createLootRatesPull({ url: 'https://accounts.invalid', key: rates.key.privateKey, post: (r) => posted.push(r), fetch: rates.fetch, pullMs: 1e9, log: () => {} });
  t.after(() => landed.close());
  assert.equal(await landed.first, true);
  assert.deepEqual(posted, [STAND_IN_LOOT_RATES], 'posted before the first read answers');
  const hung = (url, init) => new Promise((resolve, reject) => init.signal.addEventListener('abort', () => reject(init.signal.reason)));
  const lines = [];
  const startedMs = Date.now();
  const silent = createLootRatesPull({ url: 'https://accounts.invalid', key: rates.key.privateKey, post: () => assert.fail('nothing to post'), fetch: hung, waitMs: 50, retryMs: 1e9, log: (l) => lines.push(l) });
  t.after(() => silent.close());
  assert.equal(await silent.first, false);
  assert.ok(Date.now() - startedMs < 2000, 'given up within the wait, not held');
  assert.deepEqual(lines, ['loot rates: the account service gave none (TimeoutError); loot rolls ungated until a read lands']);
  const unstarted = createLootRatesPull({ url: 'https://accounts.invalid', key: rates.key.privateKey, post: () => {}, fetch: hung, start: false });
  assert.equal(await unstarted.first, false, 'no read asked, none waited on');
});

test("the reads' posts: the judge has each at once, the rooms start with the last, and a read that lands while the server is made is posted after (mutants: a read while made unposted)", () => {
  const judged = [];
  const posts = lootRatesPosts({ judge: { post: (name, value) => judged.push([name, value]) } });
  assert.equal(posts.held(), undefined, 'none before a read lands');
  posts.post(STAND_IN_LOOT_RATES);
  const startRates = posts.held();
  assert.equal(startRates, STAND_IN_LOOT_RATES);
  const changed = { ...STAND_IN_LOOT_RATES, droughtFrom: 6 };
  posts.post(changed);
  const rooms = [];
  posts.toRooms((r) => rooms.push(r), startRates);
  assert.deepEqual(rooms, [changed], 'the read that landed while the server was made');
  posts.post(null);
  assert.deepEqual(rooms, [changed, null]);
  assert.deepEqual(judged, [['loot-rates', STAND_IN_LOOT_RATES], ['loot-rates', changed], ['loot-rates', null]]);
  const quiet = lootRatesPosts();
  quiet.post(null);
  const none = [];
  quiet.toRooms((r) => none.push(r), quiet.held());
  assert.deepEqual(none, [], 'the rooms started with it: nothing more to post');
  lootRatesPosts().toRooms((r) => none.push(r), undefined);
  assert.deepEqual(none, [], 'no read landed: nothing to post');
});

test('a game server started with rates installs them before it takes a player, and one started without installs none (mutants: the start rates uninstalled)', async (t) => {
  const { publicKey } = await keyPair();
  const gs = await createGameServer({ port: 0, publicKey, log: () => {}, lootRates: STAND_IN_LOOT_RATES });
  t.after(() => gs.close());
  assert.deepEqual(installedLootRates(), STAND_IN_LOOT_RATES);
  clearLootRates();
  const plain = await createGameServer({ port: 0, publicKey, log: () => {} });
  t.after(() => plain.close());
  assert.equal(installedLootRates(), null);
});

test("a signed-in page reads the rates through its own door, kept a minute, and a staff save is read at once (mutants: the page's read unkept)", async () => {
  const service = await standService({});
  const player = await service.guest();
  assert.deepEqual(await service.call('/v1/loot-rates', {}, player.secret), { status: 200, body: { rates: null } });
  assert.equal((await service.call('/v1/loot-rates', {})).status, 401, 'no session, no rates');
  await saveLootRates(service.env.DB, STAND_IN_LOOT_RATES, 1000, 'Owner');
  assert.deepEqual((await service.call('/v1/loot-rates', {}, player.secret)).body, { rates: STAND_IN_LOOT_RATES }, 'a save is read at once');
  service.env.DB._raw.prepare('DELETE FROM loot_rates').run();
  assert.deepEqual((await service.call('/v1/loot-rates', {}, player.secret)).body, { rates: STAND_IN_LOOT_RATES }, 'a change by hand waits out the minute');
  assert.deepEqual(await pageLootRates(service.env.DB, Date.now() + PAGE_LOOT_RATES_KEPT_MS), { rates: null }, 'and is read past it');
  await saveLootRates(service.env.DB, STAND_IN_LOOT_RATES, 1001, 'Owner');
  const client = accountLootRates({ fetch: service.fetch, storage: sessionStorageOf(SESSION_KEY, player) });
  assert.deepEqual((await client.read()).data, { rates: STAND_IN_LOOT_RATES }, "the page's own call");
});
