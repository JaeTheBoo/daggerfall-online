// The game server's feed to the characters' homes (game-server/src/homeFeed.js): each event takes the producer and the
// next sequence, every kind the rooms make reaches the door whole and lawful, the batch opens on the event door for its
// audience, the producer and a block of sequences are kept
// with the log so a restart goes on past them with what the last run left first, the door's answer is counted, a grant
// is the home's loot event, and with no URL or key the feed is off.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { createHomeFeed, homeFeedFromEnv, lootEventOf, HOME_SEQ_BLOCK } from '../../game-server/src/homeFeed.js';
import { openFeedLog } from '../../game-server/src/feedLog.js';
import { openGsEvs, gsEvValid, GS_EV_PATH, GS_EV_SIG_HEADER, GS_EV_PRODUCER_RE } from '../../src/net/gsEvLaw.js';
import { SKILLS } from '../../src/systems/skills.js';
import { OWN_EVENT_KINDS } from '../../src/net/realm/ownedFields.js';
import { SERVED_PIECE_KINDS } from '../../src/net/realm/servedPieceLaw.js';
import { LAW_CRIMES } from '../../src/net/realm/lawBook.js';

const { subtle } = globalThis.crypto;
const CI = `r${'b'.repeat(20)}`;

/** The event door for `audience`, answering `answer` (or failing while `down`), opening each batch it is sent. */
async function door({ audience = 'beta', answer = null } = {}) {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const d = { key: kp.privateKey, batches: [], urls: [], down: false };
  d.fetch = async (url, init) => {
    if (d.down) throw new Error('connection refused');
    d.urls.push(url);
    const opened = await openGsEvs(init.body, init.headers[GS_EV_SIG_HEADER], kp.publicKey, { subtle, nowMs: Date.now(), audience });
    assert.ok(opened.ok, opened.error);
    d.batches.push(opened.batch);
    const body = answer ?? { ok: true, homes: 1, applied: opened.batch.evs.length, unheld: 0, bad: 0 };
    return new Response(JSON.stringify(body), { status: 200 });
  };
  return d;
}
const feedOn = (d, more = {}) => createHomeFeed({ url: 'http://relay', key: d.key, audience: 'beta', fetch: d.fetch, log: () => {}, waitMs: 5, reportMs: 0, retryMs: 5, ...more });

test('home feed: each event takes the producer and the next sequence, and the batch opens on the homes\' door', async (t) => {
  const d = await door();
  const feed = feedOn(d);
  t.after(() => feed.close(10));
  assert.match(feed.producer, GS_EV_PRODUCER_RE);
  const sword = { templateIndex: 120, material: 0, stackCount: 1, uid: 'p1' };
  feed.push({ ci: CI, k: 'use', u: { [SKILLS.Running]: 4 } });
  feed.push({ ci: CI, k: 'kill', t: 7, l: 3 });
  feed.push(lootEventOf({ ci: CI, gold: 0, item: sword }));
  sword.stackCount = 99;
  await feed.flush();
  assert.deepEqual(d.urls, [`http://relay${GS_EV_PATH}`]);
  const [batch] = d.batches;
  assert.equal(batch.p, feed.producer);
  assert.deepEqual(batch.evs, [
    { s: 1, ci: CI, k: 'use', u: { [SKILLS.Running]: 4 } },
    { s: 2, ci: CI, k: 'kill', t: 7, l: 3 },
    { s: 3, ci: CI, k: 'loot', gold: 0, item: { templateIndex: 120, material: 0, stackCount: 1, uid: 'p1' } },
  ], 'the piece copied at its push');
  assert.ok(batch.evs.every(gsEvValid));
  assert.deepEqual([feed.stats().sent, feed.stats().applied], [3, 3]);
});

test('home feed: a kill carries the region it was earned in, and one that names none carries none (mutant: the region dropped)', async (t) => {
  const d = await door();
  const feed = feedOn(d);
  t.after(() => feed.close(10));
  feed.push({ ci: CI, k: 'kill', t: 7, l: 3, rg: 17 });
  feed.push({ ci: CI, k: 'kill', t: 7, l: 3 });
  await feed.flush();
  assert.deepEqual(d.batches[0].evs, [
    { s: 1, ci: CI, k: 'kill', t: 7, l: 3, rg: 17 },
    { s: 2, ci: CI, k: 'kill', t: 7, l: 3 },
  ]);
  assert.ok(d.batches[0].evs.every(gsEvValid));
});

test('home feed: a use goes with its seat, its time and what it was weighed at, copied at its push, and a join and a leave with their seat', async (t) => {
  const d = await door();
  const feed = feedOn(d);
  t.after(() => feed.close(10));
  const N = '0123456789abcdef';
  const w = { [SKILLS.Running]: [42, 1] };
  feed.push({ ci: CI, k: 'join', n: N });
  feed.push({ ci: CI, k: 'use', u: { [SKILLS.Running]: 4 }, w, n: N, m: 1234 });
  feed.push({ ci: CI, k: 'leave', n: N, extra: 'dropped' });
  w[SKILLS.Running][0] = 99;
  await feed.flush();
  assert.deepEqual(d.batches[0].evs, [
    { s: 1, ci: CI, k: 'join', n: N },
    { s: 2, ci: CI, k: 'use', u: { [SKILLS.Running]: 4 }, w: { [SKILLS.Running]: [42, 1] }, n: N, m: 1234 },
    { s: 3, ci: CI, k: 'leave', n: N },
  ]);
  assert.ok(d.batches[0].evs.every(gsEvValid));
});

test('home feed: a grant is the home\'s loot event - its gold, or its piece with none - and one with no character goes nowhere', async () => {
  assert.deepEqual(lootEventOf({ ci: CI, gold: 12, item: null, uid: 'x', worth: 12 }), { ci: CI, k: 'loot', gold: 12, item: null });
  assert.equal(lootEventOf(null), null);
  const d = await door();
  const feed = feedOn(d);
  feed.push(lootEventOf({ ci: null, gold: 12, item: null }));
  feed.push(null);
  await feed.flush();
  await feed.close(10);
  assert.deepEqual([feed.stats().taken, feed.stats().unseated, d.batches.length], [2, 2, 0]);
});

test('home feed: the producer and a block of sequences are kept with the log, and a restart sends what was left first, below the new', async (t) => {
  const dir = mkdtempSync(join(tmpdir(), 'home-feed-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const path = join(dir, 'homes.log');
  const d = await door();
  d.down = true;
  const first = feedOn(d, { store: openFeedLog(path, { log: () => {} }) });
  first.push({ ci: CI, k: 'use', u: { [SKILLS.Jumping]: 1 } });
  first.push({ ci: CI, k: 'death' });
  await first.flush();
  await first.close(10);
  assert.deepEqual(openFeedLog(path, { log: () => {} }).meta, { p: first.producer, seqTo: HOME_SEQ_BLOCK });
  d.down = false;
  const second = feedOn(d, { store: openFeedLog(path, { log: () => {} }) });
  t.after(() => second.close(10));
  assert.equal(second.producer, first.producer);
  second.push({ ci: CI, k: 'kill', t: 1, l: 1 });
  await second.flush();
  assert.deepEqual(d.batches.map((b) => [b.p, b.evs.map((e) => e.s)]), [[first.producer, [1, 2, HOME_SEQ_BLOCK + 1]]]);
  assert.deepEqual(openFeedLog(path, { log: () => {} }).meta.seqTo, 2 * HOME_SEQ_BLOCK, 'the next block kept before its first use');
});

test('home feed: the door\'s answer is counted, and a door that fails is tried again with the same events first', async (t) => {
  const d = await door({ answer: { ok: true, homes: 2, applied: 1, unheld: 2, bad: 0 } });
  const feed = feedOn(d);
  t.after(() => feed.close(10));
  d.down = true;
  for (let i = 0; i < 3; i++) feed.push({ ci: CI, k: 'use', u: { [SKILLS.Swimming]: 1 } });
  await feed.flush();
  assert.equal(feed.stats().failing, 1);
  d.down = false;
  await feed.flush();
  assert.deepEqual(d.batches.map((b) => b.evs.map((e) => e.s)), [[1, 2, 3]]);
  assert.deepEqual([feed.stats().applied, feed.stats().unheld, feed.stats().failing], [1, 2, 0]);
});

test('home feed: off with no URL, no key or a key that is none, and says so once', async () => {
  for (const env of [{}, { GS_GRANT_KEY: 'x' }, { GS_HOME_URL: 'http://relay' }, { GS_HOME_URL: 'http://relay', GS_GRANT_KEY: 'not a key' }]) {
    const said = [];
    const feed = await homeFeedFromEnv(env, { log: (l) => said.push(l) });
    assert.equal(feed.on, false);
    feed.push({ ci: CI, k: 'death' });
    assert.equal(feed.stats().taken, 1);
    assert.deepEqual(said, ['home feed: off (no GS_GRANT_KEY or GS_HOME_URL): the homes hear nothing from this server']);
  }
});

test('home feed: every kind the rooms make reaches the door whole and lawful, a served piece and a crime too (mutant: a kind\'s fields dropped)', async (t) => {
  const d = await door();
  const feed = feedOn(d);
  t.after(() => feed.close(10));
  const N = '0123456789abcdef';
  const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
  /** One event of each kind, as the rooms push it. The relay makes `pupil` itself (server/src/gsKin.js). */
  const made = {
    crime: { c: LAW_CRIMES[0], w: 1 },
    loot: { gold: 12 },
    use: { u: { [SKILLS.Running]: 4 } },
    kill: { t: 7, l: 3 },
    death: {},
    join: { n: N },
    leave: { n: N },
    wear: { worn: [[U(1), 19]], n: N },
    raised: {},
    beside: { t: 7, l: 3 },
    spent: { u: U(1), c: 30, w: 12 },
    soul: { t: 9, ok: 1 },
    conj: { x: 3, r: 20 },
    idfy: { u: [U(1), U(2)], y: [U(2)] },
  };
  const kinds = [...OWN_EVENT_KINDS, ...SERVED_PIECE_KINDS].filter((k) => k !== 'pupil');
  assert.deepEqual(Object.keys(made).sort(), [...kinds].sort(), 'each kind the law takes has its event here');
  for (const [k, ev] of Object.entries(made)) feed.push({ ci: CI, k, ...ev });
  made.idfy.y.push(U(1));
  await feed.flush();
  assert.deepEqual(d.batches.flatMap((b) => b.evs), Object.entries(made).map(([k, ev], i) => ({ s: i + 1, ci: CI, k, ...(k === 'idfy' ? { u: [U(1), U(2)], y: [U(2)] } : ev) })), 'each whole, an Identify\'s pieces copied at its push');
  assert.equal(feed.stats().bad, 0, 'none counted bad');
});
test('home feed: a worn set goes with its seat, copied at its push, to the door its home reads', async (t) => {
  const d = await door();
  const feed = feedOn(d);
  t.after(() => feed.close(10));
  const N = '0123456789abcdef';
  const worn = [['00000000000000a1', 19], ['00000000000000b2', 4]];
  feed.push({ ci: CI, k: 'wear', worn, n: N, extra: 'dropped' });
  worn[0][1] = 21;
  await feed.flush();
  assert.deepEqual(d.batches[0].evs, [{ s: 1, ci: CI, k: 'wear', worn: [['00000000000000a1', 19], ['00000000000000b2', 4]], n: N }]);
  assert.ok(d.batches[0].evs.every(gsEvValid));
});
