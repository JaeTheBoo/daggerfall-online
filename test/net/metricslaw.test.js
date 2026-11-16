// The staff's measure, its shapes (src/net/metricsLaw.js): what a batch may hold, and the tally a server keeps.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  METRICS_VERSION, METRIC_MINUTE_MS, METRIC_EVENTS_MAX, METRIC_DETAIL_MAX, METRIC_MAX_AGE_MS,
  metricsFromEnv, metricKeyOk, metricJoinOf, metricEventOk, metricRoomOk, metricBatchOk, metricMinuteOf, createMetricTally,
} from '../../src/net/metricsLaw.js';

const NOW = 1_794_850_000_000;
const MINUTE = metricMinuteOf(NOW);
const event = (more = {}) => ({ at: NOW, k: 'cheat', w: 'sale-seat', c: 'r402bb349ab04553df14c', r: 'dungeon:m131233', x: 233, y: 131, ...more });
const batch = (more = {}) => ({ v: METRICS_VERSION, src: 'gs', id: 'ab'.repeat(8), at: NOW, minute: MINUTE, rows: [['seats', 12]], ev: [event()], rooms: [], ...more });

test('metrics law: the setting is off unless it says on, and another word stops the start', () => {
  assert.deepEqual([metricsFromEnv(undefined), metricsFromEnv(''), metricsFromEnv('on'), metricsFromEnv('off')], ['off', 'off', 'on', 'off']);
  assert.throws(() => metricsFromEnv('log'));
});

test('metrics law: a key names a family the law holds, and a family says how its numbers join', () => {
  for (const k of ['seats', 'gold.in.quest', 'cheat.sale', 'tick.p99', 'main.busy', 'events.dropped', 'move.wall']) assert.equal(metricKeyOk(k), true, k);
  for (const k of ['Seats', 'made.up', 'gold..in', 'gold.in.a.b.c', '', 'gold in', 7, null]) assert.equal(metricKeyOk(k), false, String(k));
  assert.deepEqual([metricJoinOf('gold.in.quest'), metricJoinOf('seats'), metricJoinOf('tick.p99')], ['sum', 'gauge', 'gauge']);
});

test('metrics law: an event is a kind, a short why and what is known of where and who; nothing else passes', () => {
  assert.equal(metricEventOk(event()), true);
  assert.equal(metricEventOk({ at: NOW, k: 'error', w: 'uncaught' }), true, 'no character and no place');
  assert.equal(metricEventOk(event({ d: { paid: 0, asked: 180 }, n: 3 })), true);
  for (const bad of [event({ k: 'gossip' }), event({ w: 'a why with spaces' }), event({ x: 233, y: undefined }), event({ c: 'a b' }), event({ r: 'no room' }),
    event({ n: 0 }), event({ d: [] }), event({ d: { t: 'x'.repeat(METRIC_DETAIL_MAX) } }), event({ at: 0 }), null, []]) assert.equal(metricEventOk(bad), false);
});

test('metrics law: a room is its key, its pixel or none, and five counts', () => {
  assert.equal(metricRoomOk(['dungeon:m131233', 233, 131, 12, 40, 310.5, 22.1, 1200]), true);
  assert.equal(metricRoomOk(['world:15,9', null, null, 1, 0, 3, 1, 1200]), true);
  // a private or an owned room's key holds a second colon, a plus or a tilde, and is a room's key all the same
  for (const key of ['dungeon:m1.i0123456789abcdef.89abcdef', 'interior:m4326545.197384:own~r5e1cd54bd6574260b6c5', 'gate:300001126+2']) assert.equal(metricRoomOk([key, 1, 1, 1, 0, 3, 1, 1]), true, key);
  for (const bad of [['dungeon:m1', 1, null, 1, 0, 3, 1, 1], ['dungeon:m1', 1, 1, -1, 0, 3, 1, 1], ['x', 1, 1, 1, 0, 3, 1, 1], ['dungeon:m1', 1, 1, 1, 0, 3, 1]]) assert.equal(metricRoomOk(bad), false);
});

test('metrics law: a batch is of this shape, from a source the law names, for a minute neither old nor ahead', () => {
  assert.equal(metricBatchOk(batch(), NOW), true);
  assert.equal(metricBatchOk(batch({ src: 'home', rows: undefined, ev: undefined, rooms: undefined }), NOW), true, 'an empty one');
  for (const bad of [batch({ v: 'met0' }), batch({ src: 'page' }), batch({ id: 'xyz' }), batch({ minute: MINUTE + 1 }), batch({ minute: MINUTE - METRIC_MAX_AGE_MS - METRIC_MINUTE_MS }),
    batch({ minute: MINUTE + 10 * METRIC_MINUTE_MS }), batch({ rows: [['made.up', 1]] }), batch({ rows: [['seats', Infinity]] }), batch({ ev: Array.from({ length: METRIC_EVENTS_MAX + 1 }, () => event()) }),
    batch({ ev: [event({ k: 'gossip' })] }), batch({ rooms: [['x']] })]) assert.equal(metricBatchOk(bad, NOW), false);
});

test('metrics law: a tally sums, keeps a gauge, merges events alike and counts the ones past its cap', () => {
  const t = createMetricTally({ eventsMost: 2 });
  t.add('gold.in.quest', 100);
  t.add('gold.in.quest', 50);
  t.set('seats', 3);
  t.set('seats', 5);
  t.most('tick.p99', 4);
  t.most('tick.p99', 9);
  t.most('tick.p99', 2);
  t.add('not a key', 1);
  t.event(event());
  t.event(event());
  t.event(event({ w: 'item-source' }));
  t.event(event({ w: 'wall', k: 'move' }));
  const got = t.take();
  assert.deepEqual(Object.fromEntries(got.rows), { 'gold.in.quest': 150, seats: 5, 'tick.p99': 9, 'events.dropped': 1 });
  assert.deepEqual(got.ev.map((e) => [e.w, e.n ?? 1]), [['sale-seat', 2], ['item-source', 1]]);
  assert.deepEqual(t.take(), { rows: [], ev: [] }, 'and it starts again');
});

test('metrics law: the game server seals a batch and the service opens it, for one environment and no other', async () => {
  const { sealGsMetrics, openGsMetrics } = await import('../../src/net/gsMetricsLaw.js');
  const subtle = globalThis.crypto.subtle;
  const keys = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
  const at = { subtle, nowMs: NOW, audience: 'beta' };
  const sealed = await sealGsMetrics(batch(), keys.privateKey, at);
  assert.ok(sealed);
  const opened = await openGsMetrics(sealed.body, sealed.sig, keys.publicKey, at);
  assert.deepEqual([opened.ok, opened.batch?.rows], [true, [['seats', 12]]]);
  assert.deepEqual(await openGsMetrics(sealed.body, sealed.sig, keys.publicKey, { ...at, audience: 'live' }), { error: 'gs-signature' });
  assert.deepEqual(await openGsMetrics(sealed.body, sealed.sig, null, at), { error: 'gs-closed' });
  assert.equal(await sealGsMetrics(batch({ src: 'home' }), keys.privateKey, at), null, 'a home\'s batch is not the game server\'s to sign');
  assert.equal(await sealGsMetrics(batch({ rows: [['made.up', 1]] }), keys.privateKey, at), null);
});
