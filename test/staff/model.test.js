// The staff page's view models: the numbers the Metrics tab draws, worked out from the service's answers.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  SPANS, spanOf, spanWindow, seriesKeysQueries, bucketStarts, alignPoints, rowsOf, rowsOfKeys, largestRows, netOf, bucketEvents, eventShown,
  clusterPoints, fanOffsets, eventRadius, roomRadius, tickHeat, roomMean, roomView, roomLate, TICK_BUDGET_MS, freshness, fmtCount, fmtAge, fmtKeyValue, detailRows, whoWords, roomParts, hasPlace,
  playersOnline, PLAYERS_FRESH_MS,
} from '../../staff/app/model.js';
import { KIND_ORDER, kindColour, kindWords } from '../../staff/app/kinds.js';
import { METRIC_FAMILIES, METRIC_EVENT_KINDS } from '../../src/net/metricsLaw.js';
import { SIM_TICK_MS } from '../../src/sim/index.js';

const MIN = 60_000;
const win = { from: 0, to: 10 * MIN, step: 1, stepMs: MIN };

test('a span of time: the picker offers five, and a window ends at the close of the bucket now stands in', () => {
  assert.deepEqual(SPANS.map((s) => s.key), ['15m', '1h', '6h', '24h', '7d']);
  assert.equal(spanOf('nonsense').key, '1h');
  for (const span of SPANS) {
    const now = 1_794_859_000_123;
    const w = spanWindow(span, now);
    assert.equal(w.to - w.from, span.ms);
    assert.ok(w.to > now && w.to - now <= w.stepMs, 'now stands in the last bucket');
    assert.equal(w.to % w.stepMs, 0);
    assert.ok(bucketStarts(w).length <= 180, `${span.key}: a graph has few enough buckets to read`);
    assert.equal(bucketStarts(w).length, span.ms / w.stepMs);
  }
});

test('the series asks name every family of the law once, bare and by family, a few families a read', () => {
  const reads = seriesKeysQueries();
  assert.ok(reads.length > 1 && reads.every((q) => q.split(',').length <= 40), 'each read within the words a read takes');
  const asked = reads.flatMap((q) => q.split(','));
  assert.equal(new Set(asked).size, asked.length, 'no family asked twice');
  for (const family of Object.keys(METRIC_FAMILIES)) {
    assert.ok(asked.includes(family), `${family} bare`);
    assert.ok(asked.includes(`${family}.*`), `${family} by family`);
  }
});

test('points laid on buckets: a sum with nothing told is 0, a gauge is a gap, and a point past the window is left out', () => {
  const pts = [[0, 4, 4], [2 * MIN, 6, 9], [99 * MIN, 5, 5], [-MIN, 1, 1]];
  const sum = alignPoints(pts, win, 'sum');
  assert.deepEqual(sum.vals.slice(0, 4), [4, 0, 6, 0]);
  const gauge = alignPoints(pts, win, 'gauge');
  assert.deepEqual(gauge.vals.slice(0, 4), [4, null, 6, null]);
  assert.deepEqual(gauge.most.slice(0, 3), [4, null, 9]);
  assert.equal(sum.vals.length, 10);
});

test('a family is drawn from whatever keys it holds: the largest eight as they are and the rest as one', () => {
  const keys = {};
  for (let i = 1; i <= 11; i++) keys[`gold.in.s${i}`] = { join: 'sum', pts: [[0, i * 10, i * 10], [MIN, i, i]] };
  keys['gold.out.shop'] = { join: 'sum', pts: [[0, 7, 7]] };
  keys['gold.inside'] = { join: 'sum', pts: [[0, 1000, 1000]] };
  const rows = rowsOf(keys, 'gold.in', win);
  assert.equal(rows.length, 11, 'gold.inside and gold.out are not under gold.in');
  assert.equal(rows[0].tail, 's11');
  const kept = largestRows(rows);
  assert.equal(kept.length, 9);
  assert.deepEqual(kept.slice(0, 8).map((r) => r.tail), ['s11', 's10', 's9', 's8', 's7', 's6', 's5', 's4']);
  const other = kept[8];
  assert.equal(other.tail, 'other');
  assert.equal(other.parts, 3);
  assert.equal(other.vals[0], 10 + 20 + 30);
  assert.equal(other.total, 66);
  assert.equal(kept.reduce((a, r) => a + r.total, 0), rows.reduce((a, r) => a + r.total, 0), 'nothing is lost in the gathering');
  assert.equal(largestRows(rows.slice(0, 8)).length, 8, 'eight or fewer are all kept, with no other');
  assert.deepEqual(netOf(rows, rowsOf(keys, 'gold.out', win), 10).slice(0, 2), [660 - 7, 66]);
  assert.deepEqual(rowsOfKeys(keys, ['gold.out.shop', 'not.told'], win).map((r) => r.key), ['gold.out.shop']);
});

test('a folded tail a teller sends joins the rest, so a graph has one other', () => {
  const row = (tail, total) => ({ key: `gold.in.${tail}`, tail, join: 'sum', vals: [total, 0], most: [null, null], total });
  const few = largestRows([row('quest', 50), row('other', 900), row('sale', 20)]);
  assert.deepEqual(few.map((r) => [r.key, r.total]), [['gold.in.quest', 50], ['gold.in.sale', 20], ['other', 900]]);
  const many = largestRows([...Array.from({ length: 10 }, (_, i) => row(`s${i}`, 100 - i)), row('other', 5000)]);
  assert.equal(many.length, 9);
  assert.equal(many.filter((r) => r.tail === 'other').length, 1);
  assert.equal(many[8].total, 5000 + 92 + 91);
  assert.equal(many[8].parts, 3);
});

test('a room: its mean step is its step time over its steps, and it fell behind when the mean or the worst ran past the budget', () => {
  assert.equal(roomMean({ tickMs: 60_000, ticks: 1200 }), 50);
  assert.equal(roomMean({ tickMs: 60_000, ticks: 0 }), 0);
  assert.equal(roomMean({}), 0);
  assert.equal(roomView({ r: 'world:1,1', tickMs: 12_000, ticks: 1200 }).mean, 10);
  assert.ok(roomLate({ tickMs: 60_000, ticks: 1200, tickMost: 51 }));
  assert.ok(roomLate({ tickMs: 12_000, ticks: 1200, tickMost: 140 }), 'a room that mostly keeps up but once did not');
  assert.ok(!roomLate({ tickMs: 12_000, ticks: 1200, tickMost: 30 }));
});

test('a key the answer gives no join for takes its family\'s', () => {
  const rows = rowsOf({ seats: { pts: [[0, 3, 5]] }, 'cheat.sale': { pts: [[0, 2, 2]] } }, 'seats', win);
  assert.equal(rows[0].join, 'gauge');
  assert.equal(rowsOf({ 'cheat.sale': { pts: [[0, 2, 2]] } }, 'cheat', win)[0].join, 'sum');
});

test('events counted a bucket and a kind, each once whatever it stands for', () => {
  const events = [{ at: 30_000, k: 'cheat' }, { at: 40_000, k: 'move', n: 12 }, { at: 3 * MIN + 1, k: 'cheat', n: 2 }, { at: 99 * MIN, k: 'death' }];
  const b = bucketEvents(events, win);
  assert.equal(b.starts.length, 10);
  assert.equal(b.byKind.cheat[0], 1);
  assert.equal(b.byKind.move[0], 1);
  assert.equal(b.byKind.cheat[3], 1);
  assert.equal(b.totals[0], 2);
  assert.equal(b.totals.reduce((a, v) => a + v, 0), 3, 'an event past the window is not counted');
  for (const k of KIND_ORDER) assert.equal(b.byKind[k].length, 10);
});

test('the filters: kinds, a slice of time, one character, one room', () => {
  const e = { at: 500, k: 'move', c: 'c1', r: 'world:1,2' };
  assert.ok(eventShown(e, {}));
  assert.ok(!eventShown(e, { kinds: new Set(['cheat']) }));
  assert.ok(eventShown(e, { kinds: new Set(['move']), slice: [500, 501] }));
  assert.ok(!eventShown(e, { slice: [0, 500] }), 'a slice ends before its end');
  assert.ok(!eventShown(e, { c: 'c2' }));
  assert.ok(!eventShown(e, { r: 'world:9,9' }));
});

test('dots near one another are gathered on the gravest, and a gathering knows whether one pixel holds it', () => {
  const at = (sx, sy, e) => ({ sx, sy, e: { at: 1, ...e } });
  const points = [
    at(100, 100, { id: 1, k: 'death', x: 5, y: 5 }),
    at(104, 103, { id: 2, k: 'cheat', x: 5, y: 5, n: 3 }),
    at(109, 100, { id: 3, k: 'move', x: 6, y: 5 }),
    at(400, 400, { id: 4, k: 'move', x: 90, y: 90 }),
    at(400, 400, { id: 5, k: 'watch', x: 90, y: 90 }),
  ];
  const clusters = clusterPoints(points, 15);
  assert.equal(clusters.length, 2);
  const [a, b] = clusters;
  assert.equal(a.kind, 'cheat', 'the gravest seeds the gathering');
  assert.deepEqual([a.sx, a.sy], [104, 103]);
  assert.deepEqual(a.items.map((e) => e.id).sort(), [1, 2, 3]);
  assert.equal(a.n, 5);
  assert.equal(a.sev, METRIC_EVENT_KINDS.cheat);
  assert.equal(a.same, false, 'two pixels of the map');
  assert.deepEqual(a.kinds, { cheat: 1, death: 1, move: 1 });
  assert.equal(b.same, true);
  assert.equal(b.items.length, 2);
  assert.equal(clusterPoints(points, 2).length, 4, 'a shorter reach parts all but the two on one spot');
  assert.equal(clusterPoints(points, 1000).length, 1);
  assert.equal(clusterPoints(points, 1000)[0].items.length, 5, 'no dot is lost');
});

test('a gathering at one place opens as a ring with every member apart', () => {
  assert.deepEqual(fanOffsets(1), [[0, 0]]);
  const ring = fanOffsets(8, 14);
  assert.equal(ring.length, 8);
  for (let i = 0; i < 8; i++) {
    const [x1, y1] = ring[i];
    const [x2, y2] = ring[(i + 1) % 8];
    assert.ok(Math.hypot(x1 - x2, y1 - y2) >= 13, 'neighbours stand a dot apart');
  }
  assert.ok(Math.abs(ring[0][0]) < 1e-9 && ring[0][1] < 0, 'the first stands at the top');
});

test('sizes and heat: graver and more read larger, and a room at its tick budget is hot', () => {
  assert.ok(eventRadius(3) > eventRadius(2) && eventRadius(2) > eventRadius(1));
  assert.ok(eventRadius(2, 100) > eventRadius(2, 1));
  assert.ok(eventRadius(3, 1e9) <= 12);
  assert.ok(roomRadius(80) > roomRadius(10) && roomRadius(1e6) <= 44);
  assert.equal(TICK_BUDGET_MS, SIM_TICK_MS, 'the budget is the sim\'s own tick');
  assert.equal(tickHeat(0), 0);
  assert.equal(tickHeat(TICK_BUDGET_MS), 1);
  assert.equal(tickHeat(TICK_BUDGET_MS * 4), 1);
  assert.ok(tickHeat(10) < tickHeat(30));
});

test('how fresh a server\'s last word is', () => {
  const now = 10_000_000;
  assert.equal(freshness(null, now), 'never');
  assert.equal(freshness(0, now), 'never');
  assert.equal(freshness(now - 60_000, now), 'ok');
  assert.equal(freshness(now - 200_000, now), 'late');
  assert.equal(freshness(now - 3_600_000, now), 'stale');
});

test('players online are the homes held while the homes still tell, and the dungeon seats are no part of it', () => {
  const now = 10_000_000;
  assert.equal(playersOnline({ homes: 3, seats: 0 }, now - MIN, now), 3, 'three characters in play, none in a dungeon');
  assert.equal(playersOnline({ seats: 2 }, now - MIN, now), 0, 'a minute with no home held');
  assert.equal(playersOnline({ homes: 3 }, now - PLAYERS_FRESH_MS - 1, now), 0, 'the homes gone quiet: no one is on');
  assert.equal(playersOnline({ homes: 3 }, now - PLAYERS_FRESH_MS, now), 3);
  assert.equal(playersOnline({ homes: 3 }, null, now), null, 'homes that never told say nothing');
  assert.equal(fmtCount(playersOnline({}, null, now)), '-');
});

test('numbers and words', () => {
  assert.equal(fmtCount(950), '950');
  assert.equal(fmtCount(1234), '1,234');
  assert.equal(fmtCount(12_340), '12.3k');
  assert.equal(fmtCount(4_500_000), '4.5M');
  assert.equal(fmtCount(17.84), '17.8');
  assert.equal(fmtCount(null), '-');
  assert.equal(fmtAge(12_000), '12 s');
  assert.equal(fmtAge(180_000), '3 min');
  assert.equal(fmtAge(7_200_000), '2 h');
  assert.equal(fmtAge(4 * 86_400_000), '4 d');
  assert.equal(fmtKeyValue('main.busy', 90), '90%');
  assert.equal(fmtKeyValue('tick.p99', 17.84), '17.8 ms');
  assert.equal(fmtKeyValue('gold.in.quest', 1500), '1,500');
  assert.deepEqual(detailRows({ a: 1, b: { c: 'x', d: [1, 2] }, e: true }), [['a', '1'], ['b.c', 'x'], ['b.d', '1, 2'], ['e', 'true']]);
  assert.deepEqual(detailRows(null), []);
  assert.deepEqual(detailRows({ m: 12.5 }, 'move'), [['Metres', '12.5']], 'in a move, m is metres');
  assert.deepEqual(detailRows({ m: 'worker gone' }, 'error'), [['Message', 'worker gone']], 'in an error, m is its message');
  assert.deepEqual(detailRows({ t: 'gained', cs: [['sale', 48000, 1200, 'purse'], ['quest', 900, 900]] }, 'cheat'), [['What', 'gained'], ['cs 1', 'sale, 48,000, 1,200, purse'], ['cs 2', 'quest, 900, 900']]);
  assert.deepEqual(detailRows({ these: [{ a: 1 }, 'x'] }, 'cheat'), [['these 1', '{"a":1}'], ['these 2', 'x']]);
  assert.deepEqual(detailRows({ ms: 61, most: 140, seats: 80 }, 'slow'), [['Mean step (ms)', '61'], ['Worst step (ms)', '140'], ['Players', '80']]);
  assert.equal(fmtKeyValue('mem.rss', 946), '946 MB');
  assert.equal(whoWords({ c: 'c1', cn: 'Ysolde' }), 'Ysolde (c1)');
  assert.equal(whoWords({ c: 'c1' }), 'c1');
  assert.equal(whoWords({ a: 'a1', an: 'ys' }), 'ys (a1)');
  assert.equal(whoWords({}), 'no one');
  assert.deepEqual(roomParts('world:12,13'), { kind: 'world', rest: '12,13' });
  assert.ok(hasPlace({ x: -40, y: 7000 }) && !hasPlace({ x: null, y: null }) && !hasPlace({}));
});

test('every kind of the law has a colour and words of its own, the gravest first', () => {
  assert.deepEqual([...KIND_ORDER].sort(), Object.keys(METRIC_EVENT_KINDS).sort());
  assert.equal(new Set(KIND_ORDER.map(kindColour)).size, KIND_ORDER.length);
  for (const k of KIND_ORDER) assert.ok(kindWords(k).length > 2 && /^#[0-9a-f]{6}$/.test(kindColour(k)));
  assert.equal(METRIC_EVENT_KINDS[KIND_ORDER[0]], 3);
  assert.ok(/^#[0-9a-f]{6}$/.test(kindColour('a-kind-of-tomorrow')));
});
