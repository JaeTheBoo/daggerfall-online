// A feed's queue on disk (game-server/src/feedLog.js): what a run held and the far end never took is what the next run
// sends first, in its order; the mark moves only past what was all taken, and a record taken above one still owed is
// named in a line so no restart sends it; the log empties once all was taken, and is written afresh when it grows past
// what is owed; a cut line is passed over; and a failing disk is said once while the feed goes on. Then the grant feed
// over it: a restart sends what the last run left.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import * as nodeFs from 'node:fs';
import { mkdtempSync, rmSync, readFileSync, writeFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { openFeedLog } from '../../game-server/src/feedLog.js';
import { createGrantFeed } from '../../game-server/src/grantFeed.js';
import { openGsGrants, GS_GRANT_SIG_HEADER } from '../../src/net/gsGrantLaw.js';

const { subtle } = globalThis.crypto;
const quiet = { log: () => {} };

function dirFor(t) {
  const dir = mkdtempSync(join(tmpdir(), 'feed-log-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  return dir;
}
const rec = (n) => ({ uid: `u${n}`, n });
const lines = (path) => readFileSync(path, 'utf8').split('\n').filter(Boolean);

test('feed log: what a run held and the far end never took is pending at the next open, in order', (t) => {
  const path = join(dirFor(t), 'deep', 'grants.log');
  const log = openFeedLog(path, quiet);
  assert.deepEqual(log.pending, [], 'a new log, its folder made');
  const [a, b, c] = [rec(1), rec(2), rec(3)];
  for (const r of [a, b, c]) log.add(r);
  assert.equal(existsSync(path), false, 'nothing written before a flush');
  log.flush();
  assert.equal(lines(path).length, 3);
  log.took([a]);
  assert.equal(log.stats().mark, 1);
  const again = openFeedLog(path, quiet);
  assert.deepEqual(again.pending, [b, c]);
  assert.equal(again.stats().last, 3);
  const d = rec(4);
  again.add(d);
  assert.equal(again.stats().last, 4, 'numbers go on past the last run');
  again.flush();
  again.took(again.pending);
  again.took([d]);
  assert.deepEqual(lines(path), [], 'all taken: the log is empty');
  assert.deepEqual(JSON.parse(readFileSync(`${path}.at`, 'utf8')).mark, 4);
  assert.deepEqual(openFeedLog(path, quiet).pending, []);
});

test('feed log: a record taken out of order waits on those below it for the mark, and a log grown past what is owed is written afresh', async (t) => {
  const path = join(dirFor(t), 'grants.log');
  const log = openFeedLog(path, { ...quiet, compactLines: 8 });
  const recs = Array.from({ length: 10 }, (_, i) => rec(i + 1));
  for (const r of recs) log.add(r);
  log.flush();
  log.took([recs[1]]);
  assert.equal(log.stats().mark, 0, 'the first is still out');
  assert.deepEqual(openFeedLog(path, quiet).pending.map((r) => r.n), recs.map((r) => r.n), 'a restart sends the second again: the far end takes it once');
  log.took(recs.slice(0, 8));
  assert.equal(log.stats().mark, 8);
  await new Promise((resolve) => setImmediate(resolve));
  assert.deepEqual(lines(path).map((l) => JSON.parse(l).n), [9, 10], 'ten lines for two owed: written afresh at the next turn');
  assert.deepEqual(openFeedLog(path, quiet).pending, [recs[8], recs[9]]);
});

test('feed log: a big log is written afresh a step at a time beside the old, and what came and went meanwhile is kept right', (t) => {
  const path = join(dirFor(t), 'homes.log');
  /** @type {number[]} */
  const writes = [];
  const fs = {
    ...nodeFs,
    appendFileSync: (/** @type {string} */ p, /** @type {string} */ text) => {
      if (p.endsWith('homes.log.tmp')) writes.push(Buffer.byteLength(text));
      return nodeFs.appendFileSync(p, text);
    },
  };
  /** @type {(() => void)[]} */
  const turns = [];
  const STEP = 1024;
  /** @type {string[]} */
  const said = [];
  const log = openFeedLog(path, { ...quiet, log: (line) => said.push(line), fs, compactLines: 64, stepBytes: STEP, defer: (fn) => turns.push(fn) });
  const recs = Array.from({ length: 400 }, (_, i) => rec(i + 1));
  for (const r of recs) log.add(r);
  log.flush();
  // three quarters taken: four lines for each owed, so the log is written afresh, and its first step waits its turn
  log.took(recs.slice(0, 300));
  assert.equal(log.stats().compacting, true);
  assert.deepEqual(writes, [], 'the call that begins it writes none of it');
  assert.equal(turns.length, 1, 'the first step waits its turn');
  /** @type {() => void} */ (turns.shift())();
  assert.equal(turns.length, 1, 'and so does the next');
  // meanwhile one comes and is written to the old log, one the walk passed is taken, and one it has not reached
  const late = rec(401);
  log.add(late);
  log.flush();
  log.took([recs[310], recs[398]]);
  while (turns.length) /** @type {() => void} */ (turns.shift())();
  assert.equal(log.stats().compacting, false);
  assert.ok(writes.length >= 3 && writes.every((n) => n <= STEP + 64), `steps of ${writes.join(', ')} bytes`);
  const owed = [...recs.slice(300).filter((r) => r.n !== 311 && r.n !== 399), late];
  assert.deepEqual(openFeedLog(path, quiet).pending, owed, 'a restart sends what is owed, once each, and nothing taken');
  assert.equal(lines(path).length, owed.length + 2, 'written afresh: what is owed, the one taken after the walk wrote it, and a line naming it');
  assert.deepEqual(JSON.parse(lines(path).at(-1)), { x: [311, 399] });
  // a log all taken while it is written afresh is emptied at once, and the steps left do nothing
  const more = Array.from({ length: 300 }, (_, i) => rec(500 + i));
  for (const r of more) log.add(r);
  log.flush();
  log.took([...recs.slice(300), late]);
  log.took(more.slice(0, 250));
  assert.equal(log.stats().compacting, true);
  log.took(more.slice(250));
  assert.deepEqual([log.stats().owed, log.stats().compacting], [0, false]);
  while (turns.length) /** @type {() => void} */ (turns.shift())();
  assert.deepEqual(lines(path), [], 'all taken: the log is empty');
  assert.deepEqual(said, [], 'and no step left behind says the disk failed');
});

test('feed log: a record taken while one below it is owed is named in a line at the next write, so a restart sends it no more', (t) => {
  const path = join(dirFor(t), 'homes.log');
  const log = openFeedLog(path, quiet);
  const recs = Array.from({ length: 4 }, (_, i) => rec(i + 1));
  for (const r of recs) log.add(r);
  log.flush();
  log.took([recs[1], recs[3]]);
  assert.equal(log.stats().mark, 0, 'the first is still owed');
  log.flush();
  assert.deepEqual(JSON.parse(lines(path).at(-1)), { x: [2, 4] });
  assert.deepEqual(openFeedLog(path, quiet).pending, [recs[0], recs[2]], 'a restart sends what is owed alone');
  const fleeting = rec(5);
  log.add(fleeting);
  log.took([fleeting]);
  log.flush();
  assert.equal(lines(path).length, 5, 'one taken before it was written needs no line');
  log.took([recs[0]]);
  assert.equal(log.stats().mark, 2, 'the mark moves to below the oldest owed');
  log.took([recs[2]]);
  assert.equal(log.stats().mark, 5);
  assert.deepEqual(lines(path), [], 'all taken: the log is empty');
});

test('feed log: a line a stop cut short is passed over, and the feed\'s own record is kept with the mark', (t) => {
  const path = join(dirFor(t), 'homes.log');
  writeFileSync(path, `${JSON.stringify({ n: 1, r: rec(1) })}\n{"n":2,"r":{"ui`);
  const log = openFeedLog(path, quiet);
  assert.deepEqual(log.pending, [rec(1)]);
  log.meta = { p: '0011223344556677', seqTo: 10_000 };
  log.keepMeta();
  assert.deepEqual(openFeedLog(path, quiet).meta, { p: '0011223344556677', seqTo: 10_000 });
});

test('feed log: a disk that fails is said once, and the feed goes on in memory', () => {
  const said = [];
  const broken = () => {
    throw new Error('read-only file system');
  };
  const fs = { mkdirSync: broken, readFileSync: broken, writeFileSync: broken, appendFileSync: broken, renameSync: broken };
  const log = openFeedLog('/nowhere/grants.log', { fs, log: (l) => said.push(l) });
  const a = rec(1);
  log.add(a);
  assert.doesNotThrow(() => log.flush());
  assert.doesNotThrow(() => log.took([a]));
  assert.doesNotThrow(() => log.keepMeta());
  assert.equal(said.length, 1);
  assert.match(said[0], /^feed log: \/nowhere\/grants\.log could not be made a home \(read-only file system\); the feed goes on in memory$/);
  assert.deepEqual(log.stats().mark, 1);
});

test('feed log: the grant feed over it - a restart sends first what the last run left, and nothing the service took', async (t) => {
  const path = join(dirFor(t), 'grants.log');
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const sent = [];
  let up = false;
  const fetch = async (_url, init) => {
    if (!up) throw new Error('connection refused');
    const opened = await openGsGrants(init.body, init.headers[GS_GRANT_SIG_HEADER], kp.publicKey, { subtle, nowMs: Date.now() });
    sent.push(...opened.batch.grants.map((g) => g.uid));
    return new Response(JSON.stringify({ ok: true, written: opened.batch.grants.length }), { status: 202 });
  };
  const grant = (n) => ({ uid: n.toString(16).padStart(16, '0'), account: 'acct-ann', ci: `r${'a'.repeat(20)}`, room: 'dungeon:m7:s', canon: 'enc:2', g: 0, p: n, bonus: false, item: null, gold: 10, worth: 10, at: Date.now() });
  const opts = { url: 'http://acct', key: kp.privateKey, fetch, log: () => {}, waitMs: 5, reportMs: 0, retryMs: 5 };
  const said = [];
  const down = createGrantFeed({ ...opts, store: openFeedLog(path, quiet) });
  for (const n of [1, 2, 3]) down.push(grant(n));
  await down.flush();
  await down.close(10);
  assert.equal(lines(path).length, 3, 'what the service never took is on disk');
  up = true;
  const next = createGrantFeed({ ...opts, log: (l) => said.push(l), store: openFeedLog(path, quiet) });
  assert.ok(said.includes('grant feed: 3 grants left by the last run go first'), said.join('\n'));
  next.push(grant(4));
  await next.flush();
  assert.deepEqual(sent, [1, 2, 3, 4].map((n) => n.toString(16).padStart(16, '0')));
  await next.close(10);
  assert.deepEqual(lines(path), [], 'all taken');
  const third = createGrantFeed({ ...opts, store: openFeedLog(path, quiet) });
  await third.flush();
  await third.close(10);
  assert.equal(sent.length, 4, 'nothing the service took goes again');
});
