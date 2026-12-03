// The staff page's reads: how the service's gate is heard, when the made-up answers stand in, what the made-up
// answers hold, and what each graph draws from them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { gateOf, queryOf, createData, loadEvents, loadWindow, EVENTS_A_READ, EVENT_READS_MOST } from '../../staff/app/data.js';
import { mockAnswer, SPIKE_EVERY, SPIKE_LASTS } from '../../staff/app/mock.js';
import { SERVICE_KEY } from '../../staff/app/session.js';
import { spanOf, spanWindow, roomMean, roomLate, TICK_BUDGET_MS, hasPlace } from '../../staff/app/model.js';
import { GRAPHS, graphClaims, otherGraphs, graphData, graphEmpty } from '../../staff/app/graphs.js';
import { metricEventOk, metricKeyOk, metricJoinOf, METRIC_EVENT_KINDS, METRIC_FAMILIES } from '../../src/net/metricsLaw.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { worldPixelOk } from '../../src/net/wire.js';

const NOW = 1_794_859_200_000 + 17 * 60_000;
const store = (held) => ({ getItem: (k) => held[k] ?? null });
const signed = { [SERVICE_KEY]: 'https://beta-accounts.daggerfalljs.dev' };
/** The tab's staff session, as the staff door hands it to the reads. */
const staffSession = () => 'staff-sek';
const page = (hostname, search = '') => ({ hostname, search });

test('the gate is the service\'s: the page tells its refusals apart and shows nothing behind one', () => {
  assert.equal(gateOf({ ok: true, data: {} }), 'open');
  assert.equal(gateOf({ ok: false, error: 'auth', status: 401 }), 'signin');
  assert.equal(gateOf({ ok: false, error: 'anything', status: 401 }), 'signin');
  assert.equal(gateOf({ ok: false, error: 'staff-session' }), 'signin');
  assert.equal(gateOf({ ok: false, error: 'staff-admin', status: 403 }), 'staff');
  assert.equal(gateOf({ ok: false, error: 'not-found', status: 404 }), 'none');
  assert.equal(gateOf({ ok: false, error: 'offline' }), 'offline');
  assert.equal(gateOf({ ok: false, error: 'server', status: 500 }), 'error');
  assert.equal(gateOf(null), 'error');
});

test('a query leaves out what is empty', () => {
  assert.equal(queryOf({ from: 1, to: 2, c: null, r: '', before: undefined, limit: 500 }), '?from=1&to=2&limit=500');
  assert.equal(queryOf({}), '');
  assert.equal(queryOf({ keys: 'gold.*,seats' }), '?keys=gold.*%2Cseats');
});

test('a deployed page asks the service the game\'s page asks, with the staff session, and never makes its answers up', async () => {
  const asked = [];
  const fetch = async (url, init) => {
    asked.push([url, init.headers['x-staff-session'], init.headers.authorization]);
    return { ok: false, status: 403, json: async () => ({ error: 'staff-admin' }) };
  };
  const data = createData({ fetch, storage: store(signed), location: page('www.daggerfallonline.com'), staffSession, now: () => NOW });
  assert.equal(data.mock(), false);
  assert.equal(data.base, 'https://beta-accounts.daggerfalljs.dev');
  const res = await data.get('/v1/metrics/now');
  assert.deepEqual(asked, [['https://beta-accounts.daggerfalljs.dev/v1/metrics/now', 'staff-sek', undefined]]);
  assert.equal(gateOf(res), 'staff');
  const down = createData({ fetch: async () => { throw new TypeError('down'); }, storage: store(signed), location: page('www.daggerfallonline.com'), staffSession, now: () => NOW });
  assert.equal(gateOf(await down.get('/v1/metrics/now')), 'offline');
  assert.equal(down.mock(), false, 'a deployed page that cannot reach the service says so');
});

test('with no staff session nothing is asked at all', async () => {
  let asked = 0;
  const data = createData({ fetch: async () => { asked += 1; return { ok: true, status: 200, json: async () => ({}) }; }, storage: store({ [SERVICE_KEY]: signed[SERVICE_KEY] }), location: page('www.daggerfallonline.com'), now: () => NOW });
  assert.equal(gateOf(await data.get('/v1/metrics/now')), 'signin');
  assert.equal(asked, 0);
  assert.equal(data.signedIn(), false);
});

test('made-up answers: when the address asks, and on a local page with no service named or none answering', async () => {
  const never = async () => { throw new Error('the network is not to be asked'); };
  const asked = createData({ fetch: never, storage: store(signed), location: page('www.daggerfallonline.com', '?mock=1'), now: () => NOW });
  assert.equal(asked.mock(), true);
  assert.equal((await asked.get('/v1/metrics/now')).data.on, true);
  const local = createData({ fetch: never, storage: store({}), location: page('localhost'), now: () => NOW });
  assert.equal(local.mock(), true, 'a local page never asks the public service');
  assert.ok((await local.get('/v1/metrics/now')).ok);
  const pointed = createData({ fetch: async () => { throw new TypeError('refused'); }, storage: store(signed), location: page('localhost', '?service=http://127.0.0.1:8787'), staffSession, now: () => NOW });
  assert.equal(pointed.base, 'http://127.0.0.1:8787');
  assert.equal(pointed.mock(), false);
  assert.ok((await pointed.get('/v1/metrics/now')).ok, 'the service named did not answer');
  assert.equal(pointed.mock(), true);
  const kept = createData({ fetch: never, storage: store(signed), location: page('localhost'), now: () => NOW });
  assert.equal(kept.mock(), false, 'a local page whose device keeps a service asks that one');
});

test('events are read a page at a time, each from before the last one held, up to the bound', async () => {
  const all = Array.from({ length: EVENTS_A_READ * EVENT_READS_MOST + 300 }, (_, i) => ({ id: 100_000 - i, at: 100_000 - i, k: 'move', w: 'speed' }));
  const asks = [];
  const data = {
    async get(path, q) {
      asks.push(q.before);
      const from = q.before == null ? 0 : all.findIndex((e) => e.id < q.before);
      const ev = all.slice(from, from + q.limit);
      return { ok: true, data: { ev, more: from + q.limit < all.length } };
    },
  };
  const res = await loadEvents(data, { from: 0, to: 1 });
  assert.equal(res.ev.length, EVENTS_A_READ * EVENT_READS_MOST);
  assert.equal(new Set(res.ev.map((e) => e.id)).size, res.ev.length, 'no event twice');
  assert.equal(res.more, true);
  assert.deepEqual(asks, [null, 100_000 - 499, 100_000 - 999, 100_000 - 1499]);
  const refused = await loadEvents({ get: async () => ({ ok: false, error: 'staff-admin', status: 403 }) }, { from: 0, to: 1 });
  assert.equal(gateOf(refused), 'staff');
});

test('the made-up answers keep the law: every event, key and room is one a server could tell', () => {
  const day = { from: NOW - 86_400_000, to: NOW };
  const first = mockAnswer('/v1/metrics/events', { ...day, limit: 500 }, NOW).data;
  assert.equal(first.ev.length, 500);
  assert.equal(first.more, true);
  const second = mockAnswer('/v1/metrics/events', { ...day, limit: 500, before: first.ev[499].id }, NOW).data;
  const ev = [...first.ev, ...second.ev];
  assert.ok(ev.length >= 300, `${ev.length} events in a day`);
  assert.equal(new Set(ev.map((e) => e.id)).size, ev.length);
  for (let i = 1; i < ev.length; i++) assert.ok(ev[i - 1].at >= ev[i].at && ev[i - 1].id > ev[i].id, 'newest first');
  for (const e of ev) {
    assert.ok(metricEventOk(e), JSON.stringify(e));
    assert.equal(e.sev, METRIC_EVENT_KINDS[e.k]);
    assert.ok(e.at >= day.from && e.at < day.to);
    if (hasPlace(e)) assert.ok(worldPixelOk(e.x, e.y));
  }
  assert.deepEqual([...new Set(ev.map((e) => e.k))].sort(), Object.keys(METRIC_EVENT_KINDS).sort(), 'every kind is there to judge');
  assert.ok(ev.some((e) => hasPlace(e) && !inBay(e.x, e.y)), 'some past the Bay');
  assert.ok(ev.some((e) => !hasPlace(e)), 'some with no place');
  assert.ok(new Set(ev.filter(hasPlace).map((e) => `${e.x},${e.y}`)).size >= 10, 'spread over places');
  const one = ev.find((e) => e.c);
  const theirs = mockAnswer('/v1/metrics/events', { ...day, c: one.c }, NOW).data.ev;
  assert.ok(theirs.length >= 1 && theirs.every((e) => e.c === one.c));
  assert.ok(mockAnswer('/v1/metrics/events', { ...day, kinds: 'cheat,error' }, NOW).data.ev.every((e) => e.k === 'cheat' || e.k === 'error'));
  const keys = mockAnswer('/v1/metrics/keys', day, NOW).data.keys;
  assert.ok(keys.length >= 40);
  for (const k of keys) assert.ok(metricKeyOk(k.k) && k.join === metricJoinOf(k.k) && ['gs', 'home'].includes(k.src), k.k);
  assert.equal(mockAnswer('/v1/metrics/nothing', {}, NOW).status, 404);
  const now = mockAnswer('/v1/metrics/now', {}, NOW).data;
  assert.ok(now.on && now.last.gs <= NOW && now.last.home <= NOW && now.head.seats > 0 && now.head['main.busy'] <= 100);
});

test('the made-up lag spike: a crowded room that fell behind, slow events under it, and counters that match the dots', () => {
  const start = Math.ceil(NOW / 60_000 / SPIKE_EVERY) * SPIKE_EVERY * 60_000 - SPIKE_EVERY * 60_000;
  const at = start + 20 * 60_000;
  const win = spanWindow(spanOf('1h'), at);
  const keys = mockAnswer('/v1/metrics/series', { from: win.from, to: win.to, step: win.step, keys: Object.keys(METRIC_FAMILIES).flatMap((f) => [f, `${f}.*`]).join(',') }, at).data.keys;
  const p99 = keys['tick.p99'].pts;
  assert.ok(Math.max(...p99.map((p) => p[1])) > TICK_BUDGET_MS * 2, 'the spike reads on the tick graph');
  assert.ok(p99.filter((p) => p[1] > TICK_BUDGET_MS).length >= SPIKE_LASTS);
  assert.ok(Math.max(...keys.seats.pts.map((p) => p[1])) > Math.min(...keys.seats.pts.map((p) => p[1])) + 30, 'under a crowd');
  for (const [k, held] of Object.entries(keys)) assert.equal(held.join, metricJoinOf(k));
  const events = mockAnswer('/v1/metrics/events', { from: win.from, to: win.to, limit: 500 }, at).data.ev;
  const slow = events.filter((e) => e.k === 'slow');
  assert.ok(slow.length >= SPIKE_LASTS && slow.every((e) => e.r === slow[0].r && e.d.ms > TICK_BUDGET_MS));
  for (const kind of ['cheat', 'move', 'vitals']) {
    const dots = events.filter((e) => e.k === kind).reduce((a, e) => a + (e.n ?? 1), 0);
    const counted = Object.entries(keys).filter(([k]) => k.startsWith(`${kind}.`)).reduce((a, [, held]) => a + held.pts.reduce((s, p) => s + p[1], 0), 0);
    assert.equal(counted, dots, `${kind}: the graph and the dots agree`);
  }
  const slice = mockAnswer('/v1/metrics/rooms', { from: start + (12 * 60_000), to: start + (18 * 60_000) }, at).data.rooms;
  const hot = slice.find((r) => r.r === slow[0].r);
  assert.ok(roomMean(hot) > TICK_BUDGET_MS && roomLate(hot), 'the crowded room is hot in the spike\'s own minutes');
  const calm = slice.filter((r) => r !== hot);
  assert.ok(calm.length >= 8 && calm.every((r) => roomMean(r) < TICK_BUDGET_MS / 2), 'and the others are not');
  assert.ok(calm.some((r) => r.seats >= 10), 'a crowd that is fine reads apart from a crowd that lags');
  assert.ok(slice.some((r) => !hasPlace(r)), 'a room with no pixel');
  const wide = mockAnswer('/v1/metrics/series', { from: at - 7 * 86_400_000, to: at, step: 60, keys: 'seats,gold.*' }, at).data;
  assert.ok(Object.keys(wide.keys).every((k) => k === 'seats' || k.startsWith('gold.')));
  assert.ok(wide.keys.seats.pts.length >= 160 && wide.keys.seats.pts.every((p) => p[2] >= p[1]));
});

test('everything told is drawn: each key belongs to a graph, and a family with a long tail keeps its largest eight', async () => {
  const data = createData({ fetch: null, storage: store({}), location: page('localhost', '?mock=1'), now: () => NOW });
  const win = spanWindow(spanOf('6h'), NOW);
  const res = await loadWindow(data, win);
  assert.ok(res.ok && res.events.length > 20 && res.rooms.length > 5);
  const graphs = [...GRAPHS, ...otherGraphs(res.keys)];
  assert.equal(new Set(graphs.map((g) => g.id)).size, graphs.length);
  for (const key of Object.keys(res.keys)) assert.ok(graphs.some((g) => graphClaims(g, key)), `${key} has a graph`);
  assert.ok(otherGraphs(res.keys).some((g) => g.id === 'more-mem') && otherGraphs(res.keys).some((g) => g.id === 'more-net'), 'a family no graph names gets one');
  assert.deepEqual(otherGraphs({ 'gold.in.quest': {}, seats: {} }), []);
  const by = Object.fromEntries(graphs.map((g) => [g.id, graphData(g, res.keys, win)]));
  for (const [id, d] of Object.entries(by)) assert.ok(!graphEmpty(d), `${id} has something to show`);
  const goldIn = by['gold-in'].rows;
  assert.equal(goldIn.length, 9);
  assert.equal(goldIn[8].label, 'other');
  assert.equal(goldIn.filter((r) => r.label === 'other').length, 1, 'the teller\'s own folded tail is inside it');
  const told = Object.entries(res.keys).filter(([k]) => k.startsWith('gold.in.')).reduce((a, [, held]) => a + held.pts.reduce((s, p) => s + p[1], 0), 0);
  assert.equal(goldIn.reduce((a, r) => a + r.total, 0), told, 'the eight and the other hold all of it');
  const net = by['gold-net'];
  assert.equal(net.rows.length, 1);
  assert.equal(net.rows[0].total, net.beside[0].total - net.beside[1].total);
  assert.deepEqual(net.beside.map((r) => r.label), ['in', 'out']);
  assert.deepEqual(by.tick.rows.map((r) => r.key).sort(), ['main.loop99', 'tick.late99', 'tick.p50', 'tick.p99']);
  assert.deepEqual(by.people.rows.map((r) => r.label), ['players online', 'in dungeons', 'dungeon rooms'], 'the people graph names its lines');
  assert.ok(by.acts.rows.every((r) => r.key !== 'acts.ok') && by.acts.beside[0].key === 'acts.ok');
  assert.ok(!by.loot.rows.some((r) => r.key === 'loot.gold') && by['loot-gold'].rows[0].key === 'loot.gold');
  assert.deepEqual(graphData(GRAPHS.find((g) => g.id === 'gold-net'), {}, win), { rows: [], beside: [] });
  assert.ok(graphEmpty(graphData(GRAPHS.find((g) => g.id === 'cheat'), {}, win)));
});
