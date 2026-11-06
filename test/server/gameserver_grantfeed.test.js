// The game server's feed of grants (game-server/src/grantFeed.js): batched by time and by count, signed so the
// account service's door opens them, tried again after a failure, the oldest dropped past its bound, never in the
// caller's way, and off with no key. Then the wiring: the rooms' onGrant, on this thread or from a room worker.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { createGrantFeed, grantFeedFromEnv } from '../../game-server/src/grantFeed.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { RoomTable } from '../../game-server/src/rooms.js';
import { importPublicKeyB64 } from '../../src/net/identityToken.js';
import { openGsGrants, GS_GRANT_PATH, GS_GRANT_SIG_HEADER, GS_GRANT_BATCH_MAX } from '../../src/net/gsGrantLaw.js';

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

/** A service that answers with `answers` in turn (the last one after), opening every batch it is sent. */
function service(publicKey, answers = [202]) {
  const posts = [];
  let next = 0;
  const fetch = async (url, init) => {
    const status = answers[Math.min(next++, answers.length - 1)];
    if (status === 'throw') throw new Error('connection refused');
    const opened = await openGsGrants(init.body, init.headers[GS_GRANT_SIG_HEADER], publicKey, { subtle, nowMs: Date.now() });
    posts.push({ url, status, uids: opened.ok ? opened.batch.grants.map((g) => g.uid) : null });
    const body = status === 202 ? { ok: true, written: opened.batch.grants.length, known: 0, refused: 0 } : { error: 'gs-shape' };
    return new Response(JSON.stringify(body), { status });
  };
  return { posts, fetch };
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
