// The game server's feed of grants (game-server/src/grantFeed.js): batched by time and by count, signed for its
// audience so the account service's door opens them, tried again after a failure, signed again when found stale, the
// oldest dropped past its bound, copied at the push, never in the caller's way, and off with no key. Then the wiring:
// the rooms' onGrant, on this thread or from a room worker, and a take in a worker's room recorded by the service.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { WebSocket } from 'ws';
import { createGrantFeed, grantFeedFromEnv, FEED_STALE_TRIES } from '../../game-server/src/grantFeed.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { RoomTable } from '../../game-server/src/rooms.js';
import { importPublicKeyB64, mintToken } from '../../src/net/identityToken.js';
import { encodeFrame, readGsLoot } from '../../src/net/gsWire.js';
import { openGsGrants, gsGrantValid, GS_GRANT_PATH, GS_GRANT_SIG_HEADER, GS_GRANT_BATCH_MAX } from '../../src/net/gsGrantLaw.js';
import * as RL from '../../src/systems/roomLoot.js';
import { skip, PARITY, STILL, REALM, roomFoes } from './gsLootSeats.mjs';

const { subtle } = globalThis.crypto;

async function pair() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  const pkcs8 = Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', kp.privateKey))).toString('base64');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }), pkcs8 };
}

let place = 0;
/** A grant of gold as the loot hands it. */
const grant = (over = {}) => ({
  uid: (++place).toString(16).padStart(16, '0'),
  account: 'acct-ann',
  ci: `r${'a'.repeat(20)}`,
  room: 'dungeon:m7:s',
  canon: 'enc:2',
  g: 0,
  p: place,
  bonus: false,
  item: null,
  gold: 10,
  worth: 10,
  at: Date.now(),
  ...over,
});

/** A service for `audience` that answers with `answers` in turn (the last one after) - a status, 'throw', or a
 *  status and its body - opening every batch it is sent. */
function service(publicKey, answers = [202], audience = 'live') {
  const posts = [];
  const batches = [];
  let next = 0;
  const fetch = async (url, init) => {
    const answer = answers[Math.min(next++, answers.length - 1)];
    if (answer === 'throw') throw new Error('connection refused');
    const status = typeof answer === 'number' ? answer : answer.status;
    const opened = await openGsGrants(init.body, init.headers[GS_GRANT_SIG_HEADER], publicKey, { subtle, nowMs: Date.now(), audience });
    posts.push({ url, status, uids: opened.ok ? opened.batch.grants.map((g) => g.uid) : null });
    batches.push(opened.batch ?? null);
    const written = { ok: true, written: opened.batch?.grants.length ?? 0, known: 0, clash: 0, refused: 0, bad: 0 };
    const body = typeof answer === 'object' ? answer.body : status === 202 ? written : { error: 'gs-shape' };
    return new Response(JSON.stringify(body), { status });
  };
  return { posts, batches, fetch };
}

async function until(check, ms = 3000) {
  const end = Date.now() + ms;
  while (!check()) {
    if (Date.now() > end) throw new Error('waited too long');
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
}

test('grant feed: off with no key - says so once, takes every grant and sends none', async () => {
  const lines = [];
  const feed = createGrantFeed({ url: 'http://127.0.0.1:8787', key: null, fetch: () => assert.fail('no post'), log: (l) => lines.push(l) });
  assert.equal(feed.on, false);
  for (let i = 0; i < 50; i++) feed.push(grant());
  await feed.flush();
  await feed.close();
  assert.equal(feed.stats().taken, 50);
  assert.equal(feed.stats().sent, 0);
  assert.equal(lines.filter((l) => /grant feed: off/.test(l)).length, 1);
  assert.equal(lines.length, 1);
  const silent = [];
  assert.equal((await grantFeedFromEnv({}, { url: 'http://127.0.0.1:8787', log: (l) => silent.push(l) })).on, false);
  const bad = [];
  assert.equal((await grantFeedFromEnv({ GS_GRANT_KEY: 'not-a-key' }, { url: 'http://x', log: (l) => bad.push(l) })).on, false);
  assert.ok(bad.some((l) => /no Ed25519 private key/.test(l)));
  const { pkcs8 } = await pair();
  const on = await grantFeedFromEnv({ GS_GRANT_KEY: pkcs8 }, { url: 'http://127.0.0.1:8787', log: () => {} });
  assert.equal(on.on, true, 'the minted private half turns it on');
  await on.close(10);
  const nameless = [];
  const off = await grantFeedFromEnv({ GS_GRANT_KEY: pkcs8, GS_GRANT_AUDIENCE: 'Beta Two' }, { url: 'http://x', log: (l) => nameless.push(l) });
  assert.equal(off.on, false, 'an audience that is no name signs nothing');
  assert.ok(nameless.some((l) => /GS_GRANT_AUDIENCE is no audience/.test(l)));
});

test('grant feed: it signs for its audience - the beta\'s batch opens on the beta\'s door and on no other', async () => {
  const keys = await pair();
  const beta = service(keys.publicKey, [202], 'beta');
  const live = service(keys.publicKey, [202], 'live');
  const feed = await grantFeedFromEnv({ GS_GRANT_KEY: keys.pkcs8, GS_GRANT_AUDIENCE: 'beta' }, { url: 'http://acct', log: () => {} });
  const sent = [];
  const tee = createGrantFeed({ url: 'http://acct', key: keys.privateKey, audience: 'beta', fetch: async (url, init) => { sent.push(init); return beta.fetch(url, init); }, log: () => {}, waitMs: 5, reportMs: 0 });
  tee.push(grant());
  await until(() => tee.stats().sent === 1);
  assert.equal(beta.posts[0].uids.length, 1, 'the beta opens it');
  await live.fetch('http://acct', sent[0]);
  assert.equal(live.posts[0].uids, null, 'live does not');
  await tee.close(10);
  await feed.close(10);
});

test('grant feed: a batch the service finds stale is signed again at the service\'s time, and dropped after FEED_STALE_TRIES', async () => {
  const keys = await pair();
  const theirs = Date.now() + 5 * 60_000;
  const stale = { status: 409, body: { error: 'gs-stale', now: theirs } };
  const svc = service(keys.publicKey, [stale, 202]);
  const feed = createGrantFeed({ url: 'http://acct', key: keys.privateKey, fetch: svc.fetch, log: () => {}, waitMs: 5, reportMs: 0 });
  feed.push(grant());
  await until(() => feed.stats().sent === 1);
  assert.equal(svc.posts.length, 2, 'signed again at once, no backoff');
  assert.ok(Math.abs(svc.batches[1].at - theirs) < 1000, 'at the service\'s time');
  assert.equal(feed.stats().failing, 0);
  await feed.close(10);
  const lines = [];
  const never = service(keys.publicKey, [stale]);
  const stuck = createGrantFeed({ url: 'http://acct', key: keys.privateKey, fetch: never.fetch, log: (l) => lines.push(l), waitMs: 5, reportMs: 0 });
  stuck.push(grant());
  stuck.push(grant());
  await until(() => stuck.stats().stale === 2);
  assert.equal(never.posts.length, FEED_STALE_TRIES + 1);
  assert.equal(stuck.stats().waiting, 0, 'dropped, never held forever');
  assert.ok(lines.some((l) => /stale 3 times; dropped/.test(l)));
  await stuck.close(10);
});

test('grant feed: the service\'s answer counted - a clash said once a minute, a grant it refused alone counted bad', async () => {
  const keys = await pair();
  const answer = { status: 202, body: { ok: true, written: 1, known: 0, clash: 1, refused: 0, bad: 1 } };
  const svc = service(keys.publicKey, [answer]);
  const lines = [];
  const feed = createGrantFeed({ url: 'http://acct', key: keys.privateKey, fetch: svc.fetch, log: (l) => lines.push(l), waitMs: 5, reportMs: 0 });
  for (let i = 0; i < 3; i++) {
    feed.push(grant());
    await until(() => feed.stats().sent === i + 1);
  }
  assert.deepEqual(['written', 'clash', 'bad'].map((k) => feed.stats()[k]), [3, 3, 3]);
  assert.equal(lines.filter((l) => /a uid the account service holds for another grant/.test(l)).length, 1);
  await feed.close(10);
});

test('grant feed: a grant is copied at its push - a room that changes the piece after the take changes nothing queued', async () => {
  const keys = await pair();
  const svc = service(keys.publicKey);
  const feed = createGrantFeed({ url: 'http://acct', key: keys.privateKey, fetch: svc.fetch, log: () => {}, waitMs: 60_000, reportMs: 0 });
  const item = { name: 'Dagger', affixes: [{ id: 'keen', value: 2 }] };
  const live = grant({ item, gold: 0, worth: 40, extra: 'the room\'s own' });
  feed.push(live);
  item.name = 'Daedric Dagger';
  item.affixes[0].value = 9;
  await feed.flush();
  assert.deepEqual(svc.batches[0].grants[0].item, { name: 'Dagger', affixes: [{ id: 'keen', value: 2 }] });
  assert.equal('extra' in svc.batches[0].grants[0], false, 'only the law\'s fields');
  feed.push({ ...grant({ gold: 0, worth: 1 }), item: { cannot: () => 'cloned' } });
  assert.equal(feed.stats().bad, 1, 'a piece that cannot be copied is counted, never queued');
  await feed.close(10);
});

test('grant feed: a grant waits a short time for others, and they go in one batch, signed, to the door', async () => {
  const keys = await pair();
  const svc = service(keys.publicKey);
  const feed = createGrantFeed({ url: 'http://acct', key: keys.privateKey, fetch: svc.fetch, log: () => {}, waitMs: 30, reportMs: 0 });
  const sent = [grant(), grant(), grant({ item: { name: 'Dagger' }, gold: 0, worth: 40 })];
  for (const g of sent) feed.push(g);
  assert.equal(svc.posts.length, 0, 'nothing on the push');
  await until(() => feed.stats().sent === 3);
  assert.deepEqual(svc.posts, [{ url: `http://acct${GS_GRANT_PATH}`, status: 202, uids: sent.map((g) => g.uid) }]);
  assert.deepEqual([feed.stats().written, feed.stats().waiting], [3, 0]);
  await feed.close(10);
});

test('grant feed: a full batch goes at once - 130 grants are 64, 64, then 2 after the wait', async () => {
  const keys = await pair();
  const svc = service(keys.publicKey);
  const feed = createGrantFeed({ url: 'http://acct', key: keys.privateKey, fetch: svc.fetch, log: () => {}, waitMs: 60_000, reportMs: 0 });
  for (let i = 0; i < 130; i++) feed.push(grant());
  await until(() => svc.posts.length === 2);
  assert.deepEqual(svc.posts.map((p) => p.uids.length), [GS_GRANT_BATCH_MAX, GS_GRANT_BATCH_MAX]);
  assert.equal(feed.stats().waiting, 2, 'two short of a batch: they wait');
  await feed.flush();
  assert.deepEqual(svc.posts.map((p) => p.uids.length), [64, 64, 2]);
  assert.equal(new Set(svc.posts.flatMap((p) => p.uids)).size, 130, 'each once');
  await feed.close(10);
});

test('grant feed: a failed post is tried again, after a wait that grows, with the same grants first in line', async () => {
  const keys = await pair();
  const svc = service(keys.publicKey, ['throw', 503, 202]);
  const lines = [];
  const feed = createGrantFeed({ url: 'http://acct', key: keys.privateKey, fetch: svc.fetch, log: (l) => lines.push(l), waitMs: 5, retryMs: 20, random: () => 0.5, reportMs: 0 });
  const first = [grant(), grant()];
  for (const g of first) feed.push(g);
  await until(() => svc.posts.length === 1);
  assert.equal(feed.stats().failing, 2, 'not reached, then refused with a 503');
  feed.push(grant());
  await until(() => feed.stats().sent === 3);
  assert.deepEqual(svc.posts[0].uids, first.map((g) => g.uid), 'the 503 batch');
  assert.deepEqual(svc.posts[1].uids.slice(0, 2), first.map((g) => g.uid), 'the same grants first, once reached');
  assert.equal(feed.stats().failing, 0);
  assert.equal(lines.filter((l) => /trying again/.test(l)).length, 1, 'the first failure is said, not each');
  assert.ok(lines.some((l) => /reached again after 2 failed tries/.test(l)));
  await feed.close(10);
});

test('grant feed: a batch the door refuses by its shape is dropped and counted, never tried again', async () => {
  const keys = await pair();
  const svc = service(keys.publicKey, [400, 202]);
  const feed = createGrantFeed({ url: 'http://acct', key: keys.privateKey, fetch: svc.fetch, log: () => {}, waitMs: 5, reportMs: 0 });
  feed.push(grant());
  await until(() => feed.stats().rejected === 1);
  feed.push(grant());
  await until(() => feed.stats().sent === 1);
  assert.equal(svc.posts.length, 2);
  await feed.close(10);
});

test('grant feed: past its bound the queue drops its oldest grants, counted and said once a minute', async () => {
  const keys = await pair();
  const svc = service(keys.publicKey);
  const lines = [];
  const feed = createGrantFeed({ url: 'http://acct', key: keys.privateKey, fetch: svc.fetch, log: (l) => lines.push(l), waitMs: 60_000, queueMax: 5, reportMs: 0 });
  const pushed = Array.from({ length: 8 }, () => grant());
  for (const g of pushed) feed.push(g);
  assert.deepEqual([feed.stats().dropped, feed.stats().waiting], [3, 5]);
  await feed.flush();
  assert.deepEqual(svc.posts[0].uids, pushed.slice(3).map((g) => g.uid), 'the newest kept');
  assert.equal(lines.filter((l) => /dropped past the queue/.test(l)).length, 1);
  await feed.close(10);
});

test('grant feed: a push never waits on the service, never posts on its own turn, and never throws', async () => {
  const keys = await pair();
  let release;
  const held = new Promise((resolve) => (release = resolve));
  let calls = 0;
  const fetch = async () => {
    calls++;
    await held;
    return new Response(JSON.stringify({ ok: true, written: 64 }), { status: 202 });
  };
  const feed = createGrantFeed({ url: 'http://acct', key: keys.privateKey, fetch, log: () => {}, waitMs: 5, queueMax: 1000, reportMs: 0 });
  const start = performance.now();
  for (let i = 0; i < 10_000; i++) feed.push(grant());
  for (const junk of [null, undefined, 'grant', 7, { ...grant(), uid: 'NOT-A-UID' }, { ...grant(), ci: null }]) feed.push(junk);
  const spent = performance.now() - start;
  assert.equal(calls, 0, 'no post on the push turn');
  assert.ok(spent < 2000, `10k pushes took ${spent.toFixed(0)} ms`);
  assert.equal(feed.stats().unseated, 5, 'no record, no character: counted, never queued');
  assert.equal(feed.stats().dropped, 10_000 + 1 - 1000);
  await until(() => calls === 1);
  assert.equal(feed.stats().waiting, 1000, 'one batch in the air, the rest held');
  release();
  await feed.flush();
  assert.equal(feed.stats().bad, 1, 'a grant the law would refuse is never sent');
  assert.equal(feed.stats().waiting, 0);
  await feed.close(10);
});

test('grant feed: a seat with no realm character is counted and sent nowhere; a closed feed takes no more', async () => {
  const keys = await pair();
  const svc = service(keys.publicKey);
  const feed = createGrantFeed({ url: 'http://acct', key: keys.privateKey, fetch: svc.fetch, log: () => {}, waitMs: 60_000, reportMs: 0 });
  feed.push(grant({ ci: null }));
  feed.push(grant());
  await feed.close(500);
  assert.deepEqual([feed.stats().unseated, feed.stats().sent], [1, 1], 'the close sent what it held');
  feed.push(grant());
  await feed.flush();
  assert.equal(svc.posts.length, 1);
});

test('grant feed: the rooms hand each grant to onGrant - on this thread, and from a room worker with its frames', async (t) => {
  assert.equal(typeof new RoomTable().onGrant, 'function', 'with none it is a no-op');
  assert.doesNotThrow(() => new RoomTable().onGrant(grant()));
  const got = [];
  const onGrant = (g) => got.push(g);
  assert.equal(new RoomTable({ onGrant }).onGrant, onGrant);
  const { publicKey } = await pair();
  const local = await createGameServer({ port: 0, publicKey, log: () => {}, onGrant });
  t.after(() => local.close());
  const one = grant();
  local.rooms.onGrant(one);
  assert.deepEqual(got, [one], 'on this thread');
  const dir = mkdtempSync(join(tmpdir(), 'gs-grant-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const pooled = await createGameServer({ port: 0, publicKey, workers: 1, setup: { places: dir }, log: () => {}, onGrant });
  t.after(() => pooled.close());
  const two = [grant(), grant()];
  pooled.pool.workers[0].emit('message', { q: [], logs: [], grants: two });
  pooled.pool.workers[0].emit('message', { q: [], logs: [] });
  assert.deepEqual(got, [one, ...two], 'from a worker, in its order');
  const quiet = await createGameServer({ port: 0, publicKey, workers: 1, setup: { places: dir }, log: () => {} });
  t.after(() => quiet.close());
  assert.doesNotThrow(() => quiet.pool.workers[0].emit('message', { q: [], logs: [], grants: [grant()] }), 'no feed, nothing done');
});

test('grant feed: a take a worker room grants is the main thread feed record, signed, that the service writes', { skip, timeout: 120_000 }, async (t) => {
  const tokens = await pair();
  const feedKeys = await pair();
  const svc = service(feedKeys.publicKey);
  const feed = createGrantFeed({ url: 'http://acct', key: feedKeys.privateKey, fetch: svc.fetch, log: () => {}, waitMs: 10, reportMs: 0 });
  t.after(() => feed.close(10));
  const gs = await createGameServer({ port: 0, publicKey: tokens.publicKey, log: () => {}, foes: true, workers: 1, setup: { arena2: process.env.ARENA2_PATH }, reportMs: 1e9, onGrant: (g) => feed.push(g) });
  t.after(() => gs.close());
  // The room's twin on this thread rolls each pile's base on the terms the worker's word says, as a client does. A
  // pile no seat opened says no signature yet; the claim says the twin's, and the worker refuses a base it did not roll.
  const { foes: twin } = await roomFoes(PARITY);
  const tok = await mintToken({ s: 'acct-one', n: 'Tester', k: 'linked', ad: 'gs', ...REALM }, tokens.privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  const ws = new WebSocket(`ws://localhost:${gs.port}/play`);
  t.after(() => ws.close());
  const frames = [];
  ws.on('message', (d) => frames.push(JSON.parse(String(d))));
  await new Promise((resolve, reject) => {
    ws.on('open', resolve);
    ws.on('error', reject);
  });
  ws.send(JSON.stringify({ t: 'hello', tok, room: PARITY, id: 'relay0001' }));
  const words = () => frames.filter((m) => m.t === 'loot').flatMap((m) => readGsLoot(m)?.l ?? []);
  await until(() => words().some((w) => w.k.startsWith('loot:')), 30_000);
  let pick = null;
  for (const w of words().filter((x) => x.k.startsWith('loot:'))) {
    const box = twin.loot.boxes.get(w.k);
    box.terms = { g: w.g, lv: w.lv, n: w.n ?? 1, tm: w.tm };
    box.base = null;
    const base = twin.loot._base(box);
    const p = base.items.findIndex(Boolean);
    if (p >= 0 && (w.h === undefined || base.h === w.h)) {
      pick = { w, p, n: RL.pieceCount(base.items[p]), h: base.h, pos: box.holder.pos };
      break;
    }
  }
  assert.ok(pick, 'a pile with a piece');
  ws.send(JSON.stringify({ t: 'in', f: [encodeFrame(1 / 60, STILL, 0, 0)], j: [], p: [...pick.pos], w: null, anchor: true, free: true, a: 0 }));
  const state = RL.roomState(RL.validRoomWord(pick.w));
  const verdictOf = (id) => words().filter((w) => w.k === pick.w.k).flatMap((w) => w.y ?? []).find(([vid]) => vid === id)?.[1] ?? null;
  // The body stands at the pile once the worker has stepped its frame, and is trusted there once it has stood a second
  // (shadow.js SETTLE_MS) with a frame since, as a client sends them; a claim before that is refused, and said again.
  let claimed = null;
  for (let k = 1; k <= 20 && claimed === null; k++) {
    ws.send(JSON.stringify({ t: 'in', f: [encodeFrame(1 / 60, STILL, 0, 0)], j: [], p: [...pick.pos], w: null, a: 0 }));
    const id = RL.roomClaimId('relay0001', 'st', k);
    ws.send(JSON.stringify({ t: 'claim', w: RL.claimWord(pick.w.k, state, pick.h, [{ id, p: pick.p, n: pick.n, tm: 0 }], []) }));
    for (let w = 0; w < 50 && verdictOf(id) === null; w++) await new Promise((r) => setTimeout(r, 20));
    if (verdictOf(id) === pick.n) claimed = id;
    else await new Promise((r) => setTimeout(r, 200));
  }
  assert.ok(claimed, 'the worker granted the take');
  await until(() => svc.batches.some((b) => b?.grants.length), 10_000);
  const grants = svc.batches.flatMap((b) => b?.grants ?? []);
  assert.equal(grants.length, 1, 'one take, one record');
  const [g] = grants;
  assert.deepEqual([g.account, g.ci, g.room, g.canon, g.g, g.p, g.bonus], ['acct-one', REALM.ci, frames.find((m) => m.t === 'welcome').loot, pick.w.k, pick.w.g, pick.p, false], 'the room by the dungeon the welcome named');
  assert.ok(gsGrantValid(g), 'a record the account service takes');
  assert.ok(frames.some((m) => m.t === 'loot' && (readGsLoot(m)?.u ?? []).some(([id, uid]) => id === claimed && uid === g.uid)), 'and the seat holds its piece by the same id');
  assert.deepEqual([feed.stats().written, feed.stats().waiting], [1, 0], 'written once');
});
