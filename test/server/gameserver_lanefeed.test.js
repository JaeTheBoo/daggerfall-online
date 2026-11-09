// The game server's lane feed (game-server/src/laneFeed.js) against a relay the test plays: its homes keep their copy
// in memory, store it when a mark asks, and lose what they did not store when they restart; an old relay's homes store
// each event they apply and answer once for the batch. What a restart owes is never dropped, the bound drops in
// batches, a store ask that changes nothing backs off, a gap's resend is stored, a slow trickle is stored once a hold,
// a home's name past the law costs no other lane, and a rollback loses nothing.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { createHomeFeed, HOME_FEED_QUEUE_MAX } from '../../game-server/src/homeFeed.js';
import { openFeedLog } from '../../game-server/src/feedLog.js';
import { FEED_QUEUE_MAX } from '../../game-server/src/grantFeed.js';

const { subtle } = globalThis.crypto;
const gs = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
const ciOf = (/** @type {number} */ i) => `r${i.toString(16).padStart(20, '0')}`;
const use = (/** @type {string} */ ci) => ({ ci, k: 'use', u: { 20: 1 } });
const sleep = (/** @type {number} */ ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** Waits, in real time, until `fn` holds. */
async function until(fn, ms = 3000) {
  const end = Date.now() + ms;
  while (!fn()) {
    if (Date.now() > end) throw new Error(`timed out waiting for ${fn}`);
    await sleep(2);
  }
}

/**
 * The relay as the test plays it. A home's `at` and `kept` are the last sequences its copy applied and stored, and `got`
 * every sequence it applied, in order. `mode` 'old' answers once for the batch; `down` refuses the post; `keepsNone`
 * answers a store ask without storing; `refuse(ev)` drops an event at the door; `names` gives a home its copy's name.
 */
function relayOf() {
  /** @type {Map<string, { life: string, at: number, kept: number, got: number[], stores: number }>} */
  const homes = new Map();
  const relay = {
    mode: 'new',
    posts: 0,
    down: false,
    keepsNone: false,
    refuse: (/** @type {any} */ _ev) => false,
    /** @type {Map<string, string>} */
    names: new Map(),
    homes,
    /** A home restarts: its copy as last stored. @param {string} ci */
    restart(ci) {
      const home = homeOf(ci);
      home.at = home.kept;
      home.got = home.got.filter((s) => s <= home.kept);
    },
    /** @param {string} _url @param {any} init */
    async fetch(_url, init) {
      relay.posts++;
      if (relay.down) throw new Error('connection refused');
      const batch = JSON.parse(new TextDecoder().decode(init.body));
      /** @type {Map<string, any[]>} */
      const byHome = new Map();
      for (const ev of batch.evs) if (!relay.refuse(ev)) byHome.set(ev.ci, [...(byHome.get(ev.ci) ?? []), ev]);
      /** @type {Record<string, any>} */
      const each = {};
      let applied = 0;
      for (const [ci, evs] of byHome) {
        const home = homeOf(ci);
        const mark = relay.mode === 'new' ? (batch.hs?.[ci] ?? null) : null;
        if (mark && mark[0] === home.life && mark[1] > home.at) {
          each[ci] = { ok: true, gap: true, applied: 0, life: home.life, at: home.at, kept: home.kept };
          continue;
        }
        const fresh = evs.filter((ev) => ev.s > home.at);
        for (const ev of fresh) home.got.push(ev.s);
        if (fresh.length) home.at = fresh[fresh.length - 1].s;
        applied += fresh.length;
        const named = !!mark && !home.life;
        if (named) home.life = relay.names.get(ci) ?? 'a1b2c3d4e5f60718';
        if ((!mark || named || (mark[2] === 1 && !relay.keepsNone)) && home.kept !== home.at) {
          home.kept = home.at;
          home.stores++;
        }
        each[ci] = { ok: true, applied: fresh.length, ...(mark ? { life: home.life, at: home.at, kept: home.kept } : {}) };
      }
      const body = relay.mode === 'new' ? { ok: true, homes: byHome.size, bad: 0, r: each } : { ok: true, homes: byHome.size, applied, unheld: 0, bad: 0 };
      return new Response(JSON.stringify(body), { status: 200, headers: { 'content-type': 'application/json' } });
    },
  };
  const homeOf = (/** @type {string} */ ci) => {
    if (!homes.has(ci)) homes.set(ci, { life: '', at: 0, kept: 0, got: [], stores: 0 });
    return /** @type {{ life: string, at: number, kept: number, got: number[], stores: number }} */ (homes.get(ci));
  };
  return relay;
}

/** @param {ReturnType<typeof relayOf>} relay @param {Record<string, unknown>} [more] */
const feedOf = (relay, more = {}) =>
  createHomeFeed({ url: 'https://relay', key: gs.privateKey, audience: 'beta', fetch: relay.fetch, log: () => {}, waitMs: 5, reportMs: 0, ...more });

/** A store that holds nothing: what the bound takes, pass by pass. */
const passesStore = () => {
  /** @type {any[][]} */
  const passes = [];
  return { passes, store: /** @type {any} */ ({ pending: [], meta: {}, keepMeta() {}, add() {}, flush() {}, took: (/** @type {any[]} */ recs) => passes.push(recs) }) };
};

test('lane feed: a store ask answered with no store waits out the lane\'s backoff, not a post each turn', async (t) => {
  for (const kind of ['a home that never stores', 'a door that drops the event a store ask carries']) {
    const relay = relayOf();
    /** @type {string[]} */
    const lines = [];
    const feed = feedOf(relay, { holdMs: 50, retryMs: 100, random: () => 0.5, log: (/** @type {string} */ line) => lines.push(line) });
    t.after(() => feed.close(10));
    const ci = ciOf(1);
    // the first event names the copy and stores it, the second is held, and its store is asked a hold later
    feed.push(use(ci));
    await until(() => feed.stats().sent === 1);
    feed.push(use(ci));
    await until(() => feed.stats().sent === 2);
    if (kind === 'a home that never stores') relay.keepsNone = true;
    else relay.refuse = (ev) => ev.s === 2;
    const from = relay.posts;
    await sleep(1000);
    const posts = relay.posts - from;
    t.diagnostic(`${kind}: ${posts} posts in a second`);
    assert.ok(posts >= 2 && posts <= 8, `${kind}: ${posts} posts in a second, where the backoff allows about 4`);
    if (kind === 'a home that never stores') assert.ok(lines.some((line) => line.includes('answered with no store')), lines.join('\n'));
    await feed.close(10);
  }
});

test('lane feed: a restart with 45,000 events owed drops none, and past its bound the feed drops new ones, oldest first', async (t) => {
  const dir = mkdtempSync(join(tmpdir(), 'lane-feed-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const path = join(dir, 'homes.log');
  const LANES = 1500;
  const EACH = 30;
  // the last run stopped while each fighting seat's home held 30 events unstored
  const last = openFeedLog(path, { log: () => {} });
  last.meta = { p: '0011223344556677', seqTo: 50_000 };
  last.keepMeta();
  let s = 0;
  for (let k = 0; k < EACH; k++) for (let l = 0; l < LANES; l++) last.add({ s: ++s, ci: ciOf(l), k: 'use', u: { 20: 1 } });
  last.flush();
  const store = openFeedLog(path, { log: () => {} });
  /** @type {any[]} */
  const gone = [];
  const took = store.took;
  store.took = (recs) => {
    gone.push(...recs);
    took(recs);
  };
  const BOUND = 1000;
  const feed = createHomeFeed({ url: 'https://relay', key: gs.privateKey, audience: 'beta', fetch: () => new Promise(() => {}), log: () => {}, reportMs: 0, waitMs: 60_000, store, queueMax: BOUND });
  t.after(() => feed.close(10));
  assert.deepEqual([feed.stats().dropped, feed.stats().waiting], [0, LANES * EACH], 'every event the last run owed waits to go');
  // the relay is not reached meanwhile: one past the bound drops the oldest new ones, down to 95% of it
  for (let i = 0; i <= BOUND; i++) feed.push(use(ciOf(i % LANES)));
  const dropped = BOUND + 1 - Math.floor(BOUND * 0.95);
  assert.equal(feed.stats().dropped, dropped);
  assert.deepEqual(
    gone.map((rec) => rec.s),
    Array.from({ length: dropped }, (_, i) => 50_001 + i),
    'the oldest new ones, across the lanes',
  );
  assert.equal(feed.stats().waiting, LANES * EACH + Math.floor(BOUND * 0.95));
  assert.equal(store.stats().owed, LANES * EACH + Math.floor(BOUND * 0.95), 'and what is owed stays on disk');
});

test('lane feed: a long outage drops in batches, each reading the lanes once, and the home feed holds more than the grant feed', async (t) => {
  const { passes, store } = passesStore();
  const BOUND = 2000;
  const feed = createHomeFeed({ url: 'https://relay', key: gs.privateKey, audience: 'beta', fetch: () => new Promise(() => {}), log: () => {}, reportMs: 0, waitMs: 60_000, store, queueMax: BOUND });
  t.after(() => feed.close(10));
  const PUSHED = 10_000;
  for (let i = 0; i < PUSHED; i++) feed.push(use(ciOf(i % 1500)));
  const dropped = passes.reduce((n, recs) => n + recs.length, 0);
  assert.equal(feed.stats().dropped, dropped);
  assert.ok(dropped >= PUSHED - BOUND, `${dropped} dropped`);
  assert.ok(passes.length <= 100, `${passes.length} passes for ${dropped} dropped: about one for each 5% of the bound`);
  t.diagnostic(`${dropped} dropped in ${passes.length} passes`);
  // the home feed's own bound holds what the grant feed's would drop: a minute and more of every seat's events
  const roomy = createHomeFeed({ url: 'https://relay', key: gs.privateKey, audience: 'beta', fetch: () => new Promise(() => {}), log: () => {}, reportMs: 0, waitMs: 60_000, store: passesStore().store });
  t.after(() => roomy.close(10));
  for (let i = 0; i <= FEED_QUEUE_MAX; i++) roomy.push(use(ciOf(i % 1500)));
  assert.ok(HOME_FEED_QUEUE_MAX > FEED_QUEUE_MAX);
  assert.equal(roomy.stats().dropped, 0, `${FEED_QUEUE_MAX + 1} waiting, past the grant feed's bound`);
});

test('lane feed: what a gap sends again asks a store, so a home that restarts again loses nothing more', async (t) => {
  const relay = relayOf();
  const feed = feedOf(relay);
  t.after(() => feed.close(10));
  const ci = ciOf(1);
  let pushed = 0;
  for (let round = 1; round <= 4; round++) {
    for (let i = 0; i < 19; i++) {
      feed.push(use(ci));
      pushed++;
      await feed.flush();
    }
    relay.restart(ci);
    feed.push(use(ci));
    pushed++;
    await feed.flush();
    const home = /** @type {any} */ (relay.homes.get(ci));
    assert.deepEqual([home.at, home.kept], [pushed, pushed], `round ${round}: what went again is stored`);
    assert.equal(feed.stats().resent, 20 * round - 1, `round ${round}: only what the home lost since its last store goes again`);
  }
  assert.deepEqual(relay.homes.get(ci)?.got, Array.from({ length: pushed }, (_, i) => i + 1), 'each event applied once, in order');
});

test('lane feed: a slow trickle still asks a store once its oldest held event is a hold old', async (t) => {
  let clock = 1_000_000;
  const relay = relayOf();
  const feed = feedOf(relay, { nowMs: () => clock, holdMax: 1000, holdMs: 60_000 });
  t.after(() => feed.close(10));
  const ci = ciOf(1);
  // an event every 2 s for 200 s: the first names and stores the copy, then each minute's hold is one store
  for (let i = 0; i < 100; i++) {
    clock += 2000;
    feed.push(use(ci));
    await feed.flush();
  }
  const stores = relay.homes.get(ci)?.stores ?? 0;
  assert.ok(stores >= 4 && stores <= 5, `${stores} stores in 200 s of a trickle`);
});

test('lane feed: a home\'s name past the law is read as none, so the seal still holds its post-mates\' events', async (t) => {
  const relay = relayOf();
  const feed = feedOf(relay);
  t.after(() => feed.close(10));
  const [a, b] = [ciOf(1), ciOf(2)];
  relay.names.set(a, 'NOT-A-NAME');
  // the first names each copy, the second is held, so each lane keeps the name its home gave
  for (let round = 0; round < 3; round++) {
    feed.push(use(a));
    feed.push(use(b));
    await feed.flush();
  }
  assert.deepEqual([feed.stats().bad, feed.stats().dropped], [0, 0]);
  assert.deepEqual(relay.homes.get(b)?.got, [2, 4, 6], 'her events reach her home');
  assert.deepEqual(relay.homes.get(a)?.got, [1, 3, 5], 'and his his');
});

test('lane feed: a relay rolled back to one whose homes store each event loses none of what the lanes held', async (t) => {
  const relay = relayOf();
  const feed = feedOf(relay, { holdMs: 600_000, retryMs: 5, random: () => 0.5 });
  t.after(() => feed.close(10));
  const cis = [ciOf(1), ciOf(2), ciOf(3)];
  /** @type {Record<string, number[]>} */
  const sent = Object.fromEntries(cis.map((ci) => [ci, []]));
  let s = 0;
  const send = (/** @type {string} */ ci) => {
    feed.push(use(ci));
    sent[ci].push(++s);
  };
  // each home names its copy with its first event and holds the next four unstored
  for (const ci of cis) send(ci);
  await feed.flush();
  for (let i = 0; i < 4; i++) for (const ci of cis) send(ci);
  await feed.flush();
  assert.equal(feed.stats().holding, 12);
  // the relay goes down, and comes back as the old one: each home reads its copy as last stored
  relay.down = true;
  send(cis[0]);
  await feed.flush();
  relay.down = false;
  relay.mode = 'old';
  for (const ci of cis) relay.restart(ci);
  for (const ci of cis) send(ci);
  await feed.flush();
  for (const ci of cis) assert.deepEqual(relay.homes.get(ci)?.got, sent[ci], `${ci}: each event once, in order`);
  assert.equal(feed.stats().holding, 0);

  // with no failed post first, the lanes the first answer did not cover go again in order too
  const again = relayOf();
  const quiet = feedOf(again, { holdMs: 600_000 });
  t.after(() => quiet.close(10));
  /** @type {Record<string, number[]>} */
  const got = Object.fromEntries(cis.map((ci) => [ci, []]));
  let seq = 0;
  for (let i = 0; i < 5; i++) {
    for (const ci of cis) {
      quiet.push(use(ci));
      got[ci].push(++seq);
    }
    await quiet.flush();
  }
  assert.equal(quiet.stats().holding, 12);
  again.mode = 'old';
  for (const ci of cis) again.restart(ci);
  quiet.push(use(cis[0]));
  got[cis[0]].push(++seq);
  await quiet.flush();
  for (const ci of cis.slice(1)) {
    quiet.push(use(ci));
    got[ci].push(++seq);
  }
  await quiet.flush();
  for (const ci of cis.slice(1)) assert.deepEqual(again.homes.get(ci)?.got, got[ci], `${ci}: each event once, in order`);
});
