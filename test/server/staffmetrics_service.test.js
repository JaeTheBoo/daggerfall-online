// The staff's measure on the account service (server-account/src/staffMetrics.js): the two doors a server tells it at,
// how tellers and minutes join, every read an admin makes and who is refused one, the hours rolled up, the rows past
// their keep, and the whole of it gone while STAFF_METRICS is off.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { standService, T0 } from '../accountDb.mjs';
import { seatRealm } from '../realmSeat.mjs';
import { METRICS_VERSION, METRIC_MINUTE_MS, METRIC_MAX_AGE_MS, metricMinuteOf } from '../../src/net/metricsLaw.js';
import { GS_METRICS_PATH, GS_METRICS_SIG_HEADER, VAULT_METRICS_PATH, METRICS_MAX_BYTES } from '../../src/net/gsMetricsLaw.js';
import { VAULT_KEY_HEADER } from '../../src/net/realm/vaultWire.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { ROUTES, METRIC_ROUTES, METRIC_READ_ROUTES } from '../../server-account/src/service.js';
import { runCron, CRON_HOUR, HOUR_JOBS } from '../../server-account/src/cron.js';
import {
  metricsOn,
  rollMetricHours,
  sweepMetrics,
  METRIC_MINUTES_KEEP_MS,
  METRIC_HOURS_KEEP_MS,
  METRIC_EVENTS_KEEP_MS,
  METRIC_ROOMS_KEEP_MS,
  METRIC_BATCHES_KEEP_MS,
  SERIES_KEYS_MAX,
  SERIES_FOUND_MAX,
  EVENTS_LIMIT_MAX,
} from '../../server-account/src/staffMetrics.js';
import { STAFF_SESSION_HEADER } from '../../server-account/src/staff.js';
import { ownerStaffSession } from '../staffKeySignIn.mjs';

const { subtle } = globalThis.crypto;
const HOUR = 3_600_000;
const DAY = 24 * HOUR;
const VAULT_KEY = 'v'.repeat(48);
const ADMIN_ROLE = '123456789012345678';
/** The clock a test starts at: seventeen and a half minutes into an hour. */
const NOW = T0 * 1000 + 5 * HOUR + 17 * METRIC_MINUTE_MS + 30_000;
const MINUTE = metricMinuteOf(NOW);
let made = 0;
const idOf = () => (++made).toString(16).padStart(16, '0');
const batch = (more = {}) => ({ v: METRICS_VERSION, src: 'gs', id: idOf(), at: NOW, minute: MINUTE - METRIC_MINUTE_MS, rows: [], ev: [], rooms: [], ...more });

async function stand(extra = {}) {
  _resetVaultKey();
  let now = NOW;
  const realNow = Date.now;
  Date.now = () => now;
  const pair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', pair.publicKey))).toString('base64url');
  const s = await standService({ GS_GRANT_PUBLIC_KEY: pub, GS_GRANT_AUDIENCE: 'beta', VAULT_KEY, STAFF_METRICS: 'on', DEVELOPER_HANDLES: 'boss', ...extra });
  const raw = s.env.DB._raw;
  const ask = async (path, init) => {
    const res = await worker.fetch(new Request(`https://accounts.invalid${path}`, init), s.env);
    return { status: res.status, body: await res.json().catch(() => null), origin: res.headers.get('access-control-allow-origin') };
  };
  /** A batch at the game server's door, signed as the game server signs it unless `over` says otherwise. */
  const gs = async (b, over = {}) => {
    const body = over.body ?? new TextEncoder().encode(JSON.stringify(b));
    const sig = over.sig ?? (await signRaw(over.key ?? pair.privateKey, body, over.audience ?? 'beta'));
    return ask(GS_METRICS_PATH, { method: over.method ?? 'POST', headers: { [GS_METRICS_SIG_HEADER]: sig }, ...(over.method === 'GET' ? {} : { body }) });
  };
  /** A batch at the homes' door, under the vault's key. */
  const home = (b, key = VAULT_KEY) => ask(VAULT_METRICS_PATH, { method: 'POST', headers: { 'content-type': 'application/json', [VAULT_KEY_HEADER]: key }, body: JSON.stringify(b) });
  /** A read as the staff site makes it, with a staff session. */
  const get = (path, session = null) => ask(path, { headers: session ? { [STAFF_SESSION_HEADER]: session } : {} });
  const count = (table) => Number(raw.prepare(`SELECT COUNT(*) AS n FROM ${table}`).get().n);
  /** An account on a staff list signed in to the staff tools: `staff` its staff session, `again()` a new one. */
  const admin = async (handle) => {
    const who = { ...(await s.registered(handle)), staff: '' };
    who.again = async () => {
      const opened = await ownerStaffSession(s, handle);
      assert.equal(opened.status, 200, JSON.stringify(opened.body));
      who.staff = opened.body.session;
    };
    await who.again();
    return who;
  };
  return { ...s, raw, ask, gs, home, get, admin, count, pair, clock: (ms) => (now = ms), restore: () => (Date.now = realNow) };
}

/** A body signed for the game server's metrics door, whatever it holds. */
async function signRaw(key, body, audience) {
  const head = new TextEncoder().encode(`gs-met1\n${audience}\n`);
  const bytes = new Uint8Array(head.length + body.length);
  bytes.set(head, 0);
  bytes.set(body, head.length);
  return Buffer.from(new Uint8Array(await subtle.sign({ name: 'Ed25519' }, key, bytes))).toString('base64url');
}

test("the staff's measure: each door keeps a good batch whole, keeps one told twice once, and refuses a forged, misdirected, stale or misshapen one with nothing written", async () => {
  const s = await stand();
  try {
    const event = { at: NOW - 40_000, k: 'cheat', w: 'sale-seat', c: 'r402bb349ab04553df14c', r: 'dungeon:m131233', x: 233, y: 131, d: { asked: 180, paid: 0 } };
    const told = batch({ rows: [['seats', 12], ['gold.in.quest', 500]], ev: [event], rooms: [['dungeon:m131233', 233, 131, 12, 40, 310.5, 22.1, 1200]] });
    const first = await s.gs(told);
    assert.deepEqual([first.status, first.body], [202, { ok: true, rows: 2, ev: 1, rooms: 1 }]);
    assert.deepEqual(['metric_minutes', 'metric_events', 'metric_rooms', 'metric_batches'].map(s.count), [2, 1, 1, 1]);
    assert.deepEqual({ ...s.raw.prepare('SELECT src, k, w, sev, c, a, r, x, y, n, d FROM metric_events').get() },
      { src: 'gs', k: 'cheat', w: 'sale-seat', sev: 3, c: 'r402bb349ab04553df14c', a: null, r: 'dungeon:m131233', x: 233, y: 131, n: 1, d: '{"asked":180,"paid":0}' });
    const again = await s.gs(told);
    assert.deepEqual([again.status, again.body], [202, { ok: true, known: true }], 'told twice');
    assert.deepEqual(['metric_minutes', 'metric_events', 'metric_rooms', 'metric_batches'].map(s.count), [2, 1, 1, 1], 'kept once');
    assert.equal(s.raw.prepare("SELECT v FROM metric_minutes WHERE k = 'gold.in.quest'").get().v, 500, 'and counted once');

    const homes = batch({ src: 'home', rows: [['homes', 7]], ev: [{ at: NOW - 30_000, k: 'watch', w: 'gold-rise' }] });
    const h1 = await s.home(homes);
    assert.deepEqual([h1.status, h1.body], [200, { ok: true, rows: 1, ev: 1, rooms: 0 }]);
    assert.deepEqual([(await s.home(homes)).body, s.count('metric_batches')], [{ ok: true, known: true }, 2]);

    // the refusals, each with nothing written
    const before = ['metric_minutes', 'metric_events', 'metric_rooms', 'metric_batches'].map(s.count);
    const other = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
    const refused = async (res, status, error) => assert.deepEqual([(await res).status, (await res).body], [status, { error }]);
    await refused(s.gs(batch(), { key: other.privateKey }), 401, 'gs-signature');
    await refused(s.gs(batch(), { sig: 'A'.repeat(86) }), 401, 'gs-signature');
    await refused(s.gs(batch(), { audience: 'live' }), 401, 'gs-signature');
    await refused(s.gs(batch({ src: 'home' })), 400, 'gs-shape');
    await refused(s.gs(batch({ rows: [['seats', 3], ['made.up', 1]] })), 400, 'gs-shape');
    await refused(s.gs(batch({ minute: MINUTE - METRIC_MAX_AGE_MS - METRIC_MINUTE_MS })), 400, 'gs-shape');
    await refused(s.gs(batch(), { body: new TextEncoder().encode('{not json') }), 400, 'gs-shape');
    await refused(s.gs(batch(), { body: new Uint8Array(METRICS_MAX_BYTES + 1) }), 413, 'too-large');
    await refused(s.gs(batch(), { method: 'GET' }), 405, 'method');
    await refused(s.home(batch({ src: 'gs' })), 400, 'metrics-shape');
    await refused(s.home(batch({ src: 'home', ev: [{ at: NOW, k: 'gossip', w: 'x' }] })), 400, 'metrics-shape');
    await refused(s.home(batch({ src: 'home', rooms: [['x']] })), 400, 'metrics-shape');
    await refused(s.home(batch({ src: 'home' }), 'w'.repeat(48)), 404, 'not-found');
    await refused(s.ask(VAULT_METRICS_PATH, { method: 'POST', headers: { [VAULT_KEY_HEADER]: VAULT_KEY }, body: '[1]' }), 400, 'body');
    assert.deepEqual(['metric_minutes', 'metric_events', 'metric_rooms', 'metric_batches'].map(s.count), before, 'a refused batch writes nothing');
    // a service that holds no key for the game server keeps none of its batches
    s.env.GS_GRANT_PUBLIC_KEY = '';
    await refused(s.gs(batch()), 503, 'gs-closed');
  } finally {
    s.restore();
  }
});

test("the staff's measure: two tellers of a minute add, a room told twice sums its ticks and keeps its most, and an event's time is held near its minute", async () => {
  const s = await stand();
  try {
    const minute = MINUTE - METRIC_MINUTE_MS;
    const room = (seats, foes, ms, most, ticks) => ['dungeon:m131233', 233, 131, seats, foes, ms, most, ticks];
    await s.home(batch({ src: 'home', minute, rows: [['homes', 4], ['gold.out.bank', 100]], rooms: [room(3, 10, 200, 9, 600)] }));
    await s.home(batch({ src: 'home', minute, rows: [['homes', 9], ['gold.out.bank', 40], ['gold.out.bank', 2]], rooms: [room(5, 4, 300, 30, 600), ['world:15,9', null, null, 1, 0, 3, 1, 1200]] }));
    const row = (k) => ({ ...s.raw.prepare('SELECT v, n, most FROM metric_minutes WHERE minute = ? AND src = ? AND k = ?').get(minute, 'home', k) });
    assert.deepEqual(row('homes'), { v: 13, n: 2, most: 9 }, 'a gauge: the tellers add, the largest one kept');
    assert.deepEqual(row('gold.out.bank'), { v: 142, n: 2, most: 100 }, 'a sum: a key told twice in one batch is one value');
    assert.deepEqual({ ...s.raw.prepare("SELECT x, y, seats, foes, tick_ms, tick_most, ticks FROM metric_rooms WHERE room = 'dungeon:m131233'").get() },
      { x: 233, y: 131, seats: 5, foes: 10, tick_ms: 500, tick_most: 30, ticks: 1200 });
    assert.deepEqual({ ...s.raw.prepare("SELECT x, y FROM metric_rooms WHERE room = 'world:15,9'").get() }, { x: null, y: null });
    await s.gs(batch({ minute, ev: [{ at: 5, k: 'death', w: 'foe' }, { at: NOW + 400 * DAY, k: 'death', w: 'fall' }, { at: minute + 7, k: 'death', w: 'spell', n: 4 }] }));
    assert.deepEqual(s.raw.prepare('SELECT at, sev, n FROM metric_events ORDER BY id').all().map((r) => [r.at, r.sev, r.n]),
      [[minute - METRIC_MAX_AGE_MS, 1, 1], [minute + 3 * METRIC_MINUTE_MS, 1, 1], [minute + 7, 1, 4]]);
  } finally {
    s.restore();
  }
});

test("the staff's measure: the reads are an Admin's alone, by a staff session on every request: none signed out, none for a Moderator, none by a game session, by either road to an Admin", async () => {
  const s = await stand({ DISCORD_ADMIN_ROLES: ADMIN_ROLE, MODERATOR_HANDLES: 'Tom' });
  try {
    const boss = await s.admin('Boss');
    const tom = await s.admin('Tom');
    const ada = await s.registered('Ada');
    await s.gs(batch({ rows: [['seats', 12]] }));
    const paths = [...METRIC_READ_ROUTES].map((p) => (p === '/v1/metrics/series' ? `${p}?keys=seats` : p));
    assert.equal(paths.length, 5);
    for (const path of paths) {
      const out = await s.get(path);
      assert.deepEqual([out.status, out.body], [401, { error: 'staff-session' }], `${path} signed out`);
      assert.deepEqual([(await s.get(path, 'not a session at all')).status], [401]);
      const moderator = await s.get(path, tom.staff);
      assert.deepEqual([moderator.status, moderator.body, moderator.origin], [403, { error: 'staff-admin' }, '*'], `${path} for a Moderator`);
      const game = await s.ask(path, { headers: { authorization: `Bearer ${boss.secret}` } });
      assert.deepEqual([game.status, game.body], [401, { error: 'staff-session' }], `${path} by an Admin's game session`);
      const dev = await s.get(path, boss.staff);
      assert.deepEqual([dev.status, dev.body.ok, dev.origin], [200, true, '*'], `${path} for an Admin`);
      assert.equal((await s.ask(path, { method: 'POST', headers: { [STAFF_SESSION_HEADER]: boss.staff, 'content-type': 'application/json' }, body: '{}' })).status, 405);
    }
    // the tab reads again on its own each half minute, which keeps no session awake
    s.raw.prepare('UPDATE staff_sessions SET last_act = last_act - 600').run();
    const idle = () => s.raw.prepare('SELECT last_act FROM staff_sessions ORDER BY token_hash').all().map((row) => row.last_act);
    const before = idle();
    assert.equal((await s.get('/v1/metrics/now', boss.staff)).status, 200);
    assert.deepEqual(idle(), before, 'a read touches no session');
    // Discord's word makes one, and its loss unmakes her at the next request
    assert.equal((await ownerStaffSession(s, 'Ada')).status, 401, 'Discord has said nothing of her yet');
    s.raw.prepare('UPDATE players SET discord_admin = 1 WHERE id = ?').run(ada.id);
    const adaSession = (await ownerStaffSession(s, 'Ada')).body.session;
    assert.equal((await s.get('/v1/metrics/now', adaSession)).status, 200);
    s.raw.prepare('UPDATE players SET discord_admin = 0 WHERE id = ?').run(ada.id);
    assert.deepEqual((await s.get('/v1/metrics/now', adaSession)).body, { error: 'staff-session' });
    // the browser's question before a read with a staff session: the header is let through
    const pre = await worker.fetch(new Request('https://accounts.invalid/v1/metrics/now', { method: 'OPTIONS' }), s.env);
    assert.equal(pre.status, 204);
    assert.match(pre.headers.get('access-control-allow-headers'), /x-staff-session/);
    // none of them is a route of the service's own list: each is a path only while the measure is on
    assert.equal([...METRIC_ROUTES].some((p) => ROUTES.has(p)), false);
  } finally {
    s.restore();
  }
});

test("the staff's measure: now, keys and series: the newest settled minute's gauges with the sources added, a sum's total and largest minute, a gauge's mean and most, a family by its stem, and every refusal's word", async () => {
  const s = await stand();
  try {
    const boss = await s.admin('Boss');
    const read = async (path) => (await s.get(path, boss.staff)).body;
    const m = (i) => MINUTE - i * METRIC_MINUTE_MS;
    // three minutes of a game server and two relay processes, and the minute under way told by one process so far
    for (const [i, seats, gold] of [[4, 10, 100], [3, 20, 300], [2, 60, 50]]) {
      await s.gs(batch({ minute: m(i), rows: [['seats', seats], ['tick.p99', seats / 2], ['gold.in.quest', gold], ['gold.in.loot', 7]] }));
      await s.home(batch({ src: 'home', minute: m(i), rows: [['homes', seats / 2], ['gold.in.quest', 1]] }));
      await s.home(batch({ src: 'home', minute: m(i), rows: [['homes', seats / 2 - 1]] }));
    }
    await s.home(batch({ src: 'home', minute: m(0), rows: [['homes', 3]] }));
    s.clock(NOW + 5000);
    const now = await read('/v1/metrics/now');
    assert.deepEqual(now, { ok: true, on: true, now: NOW + 5000, last: { gs: NOW, home: NOW }, minute: { gs: m(2), home: m(2) }, head: { seats: 60, 'tick.p99': 30, homes: 59 } });
    s.clock(NOW);

    const keys = await read(`/v1/metrics/keys?from=${m(10)}&to=${NOW}`);
    assert.deepEqual(keys.keys, [
      { k: 'gold.in.loot', join: 'sum', src: 'gs' }, { k: 'gold.in.quest', join: 'sum', src: 'both' }, { k: 'homes', join: 'gauge', src: 'home' },
      { k: 'seats', join: 'gauge', src: 'gs' }, { k: 'tick.p99', join: 'gauge', src: 'gs' },
    ]);
    assert.deepEqual((await read(`/v1/metrics/keys?from=${m(1)}&to=${NOW}`)).keys, [{ k: 'homes', join: 'gauge', src: 'home' }]);

    const by1 = await read(`/v1/metrics/series?from=${m(4)}&to=${m(1)}&step=1&keys=seats,gold.in.quest,deaths`);
    assert.deepEqual(by1, { ok: true, from: m(4), to: m(1), step: 1, keys: {
      deaths: { join: 'sum', pts: [] },
      'gold.in.quest': { join: 'sum', pts: [[m(4), 101, 101], [m(3), 301, 301], [m(2), 51, 51]] },
      seats: { join: 'gauge', pts: [[m(4), 10, 10], [m(3), 20, 20], [m(2), 60, 60]] },
    } });
    // one bucket over them all: a sum's total and its largest minute, a gauge's mean over its minutes and its most
    const grid = Math.floor(m(4) / (30 * METRIC_MINUTE_MS)) * 30 * METRIC_MINUTE_MS;
    const by30 = await read(`/v1/metrics/series?from=${m(4)}&to=${m(1)}&step=30&keys=gold.*,homes,seats`);
    assert.deepEqual([by30.from, by30.step, Object.keys(by30.keys)], [grid, 30, ['gold.in.loot', 'gold.in.quest', 'homes', 'seats']]);
    assert.deepEqual(by30.keys['gold.in.quest'].pts, [[grid, 453, 301]]);
    assert.deepEqual(by30.keys['gold.in.loot'].pts, [[grid, 21, 7]]);
    assert.deepEqual(by30.keys.seats.pts, [[grid, 30, 60]]);
    assert.deepEqual(by30.keys.homes.pts, [[grid, 29, 59]], 'the two processes add in each minute before the minutes join');
    assert.deepEqual(Object.keys((await read(`/v1/metrics/series?from=${m(4)}&to=${m(1)}&keys=gold.in.*`)).keys), ['gold.in.loot', 'gold.in.quest'], 'a stem below the family');

    const no = async (query, error) => assert.deepEqual(await s.get(`/v1/metrics/series?${query}`, boss.staff).then((r) => [r.status, r.body]), [400, { error }], query);
    await no('keys=seats&step=0', 'step');
    await no('keys=seats&step=90', 'step');
    await no('keys=seats&step=2000', 'step');
    await no(`keys=seats&from=${NOW}&to=${NOW - 1}`, 'span');
    await no(`keys=seats&from=${NOW - 8 * DAY}&to=${NOW}`, 'span');
    await no(`keys=seats&step=60&from=${NOW - 401 * DAY}&to=${NOW}`, 'span');
    await no('keys=seats&from=yesterday', 'span');
    await no('', 'keys');
    await no('keys=made.up', 'keys');
    await no('keys=*', 'keys');
    await no(`keys=${Array.from({ length: SERIES_KEYS_MAX + 1 }, (_, i) => `gold.k${i}`).join(',')}`, 'keys');
    assert.equal((await s.get(`/v1/metrics/series?keys=seats&step=1440&from=${NOW - 400 * DAY}&to=${NOW}`, boss.staff)).status, 200, 'a year and more by the day');
    // more keys under a stem than one read answers
    await s.gs(batch({ rows: Array.from({ length: SERIES_KEYS_MAX + 1 }, (_, i) => [`loot.k${i}`, 1]) }));
    assert.equal((await s.get('/v1/metrics/series?keys=loot.*', boss.staff)).status, 200, 'a stem with more keys than a read takes words');
    await s.gs(batch({ rows: Array.from({ length: SERIES_FOUND_MAX + 1 }, (_, i) => [`cheat.k${i}`, 1]) }));
    await no('keys=cheat.*', 'too-many-keys');
    assert.deepEqual(await s.get(`/v1/metrics/keys?from=${NOW}&to=${NOW - 1}`, boss.staff).then((r) => [r.status, r.body]), [400, { error: 'span' }]);
  } finally {
    s.restore();
  }
});

test("the staff's measure: an hour that can no longer change is rolled up once, and a series by the hour reads the hours and then the minutes past them, to the same numbers", async () => {
  const s = await stand();
  try {
    const boss = await s.admin('Boss');
    const h0 = Math.floor(NOW / HOUR) * HOUR;
    // told as the clock passes: two minutes in each of three hours, by the game server and the homes
    const tell = async (minute, seats, gold) => {
      s.clock(minute + METRIC_MINUTE_MS + 5000);
      await s.gs(batch({ minute, at: minute, rows: [['seats', seats], ['gold.in.quest', gold]] }));
      await s.home(batch({ src: 'home', minute, at: minute, rows: [['gold.in.quest', 5]] }));
    };
    await tell(h0 - 2 * HOUR + 3 * METRIC_MINUTE_MS, 10, 100);
    await tell(h0 - 2 * HOUR + 40 * METRIC_MINUTE_MS, 30, 20);
    await tell(h0 - HOUR + 10 * METRIC_MINUTE_MS, 50, 1);
    await tell(h0 - HOUR + 50 * METRIC_MINUTE_MS, 70, 3);
    await tell(h0 + 2 * METRIC_MINUTE_MS, 90, 1000);
    s.clock(NOW);
    const read = async () => (await s.get(`/v1/metrics/series?from=${h0 - 2 * HOUR}&to=${NOW}&step=60&keys=seats,gold.in.quest`, boss.staff)).body;
    const want = { ok: true, from: h0 - 2 * HOUR, to: h0 + HOUR, step: 60, keys: {
      'gold.in.quest': { join: 'sum', pts: [[h0 - 2 * HOUR, 130, 105], [h0 - HOUR, 14, 8], [h0, 1005, 1005]] },
      seats: { join: 'gauge', pts: [[h0 - 2 * HOUR, 20, 30], [h0 - HOUR, 60, 70], [h0, 90, 90]] },
    } };
    assert.deepEqual(await read(), want, 'from the minutes alone');
    // 17 minutes into the hour, the hour before may still be told (a batch may be half an hour old): one hour is final
    assert.equal(await rollMetricHours({ db: s.env.DB }, NOW), 1);
    assert.deepEqual(s.raw.prepare('SELECT hour, k, v, m, most, srcs FROM metric_hours ORDER BY k').all().map((r) => ({ ...r })), [
      { hour: h0 - 2 * HOUR, k: 'gold.in.quest', v: 130, m: 2, most: 105, srcs: 3 }, { hour: h0 - 2 * HOUR, k: 'seats', v: 40, m: 2, most: 30, srcs: 1 },
    ]);
    assert.deepEqual(await read(), want, 'from one hour rolled and the minutes after it');
    assert.equal(await rollMetricHours({ db: s.env.DB }, NOW), 0, 'nothing more is final');
    s.clock(NOW + 40 * METRIC_MINUTE_MS);
    await boss.again();   // a staff session idles out in half an hour
    assert.equal(await rollMetricHours({ db: s.env.DB }, NOW + 40 * METRIC_MINUTE_MS), 1, 'the next hour, once no batch can name it');
    assert.equal(s.count('metric_hours'), 4);
    assert.deepEqual(await read().then((r) => r.keys), want.keys, 'from two hours rolled and the minutes after them');
    const keys = (await s.get(`/v1/metrics/keys?from=${h0 - 2 * HOUR}&to=${NOW}`, boss.staff)).body.keys;
    assert.deepEqual(keys, [{ k: 'gold.in.quest', join: 'sum', src: 'both' }, { k: 'seats', join: 'gauge', src: 'gs' }]);
    // by the day, over a span the minutes could not serve
    const day = (await s.get(`/v1/metrics/series?from=${NOW - 300 * DAY}&to=${NOW}&step=1440&keys=gold.in.quest`, boss.staff)).body;
    assert.deepEqual(day.keys['gold.in.quest'].pts, [[Math.floor(h0 / DAY) * DAY, 1149, 1005]]);
  } finally {
    s.restore();
  }
});

test("the staff's measure: events come newest first with their ids and the names the service knows, a page at a time, by kind, character and room; rooms come one a room, the slowest first", async () => {
  const s = await stand();
  try {
    const boss = await s.admin('Boss');
    const tom = await s.registered('Tom');
    const R = await seatRealm(s.env, tom.secret, 'Tomcat');
    const read = async (path) => (await s.get(path, boss.staff)).body;
    const at = (i) => NOW - 50_000 + i * 1000;
    const where = { r: 'dungeon:m131233', x: 233, y: 131 };
    await s.gs(batch({ ev: [
      { at: at(1), k: 'cheat', w: 'sale-seat', c: R.id, ...where, d: { asked: 180 } },
      { at: at(2), k: 'move', w: 'wall', c: R.id, a: tom.id, r: 'town:m4326545', x: 241, y: 132, n: 6 },
      { at: at(3), k: 'death', w: 'foe', c: 'r00000000000000000000', a: 'nobody-known', ...where },
      { at: at(4), k: 'error', w: 'uncaught' },
    ] }));
    await s.home(batch({ src: 'home', ev: [{ at: at(2), k: 'watch', w: 'gold-rise', a: boss.id }] }));
    const all = await read('/v1/metrics/events');
    assert.equal(all.more, false);
    assert.deepEqual(all.ev.map((e) => [e.k, e.at, e.src]), [['error', at(4), 'gs'], ['death', at(3), 'gs'], ['watch', at(2), 'home'], ['move', at(2), 'gs'], ['cheat', at(1), 'gs']]);
    const cheat = all.ev.at(-1);
    assert.deepEqual(cheat, { id: cheat.id, at: at(1), src: 'gs', k: 'cheat', w: 'sale-seat', sev: 3, c: R.id, a: tom.id, r: 'dungeon:m131233', x: 233, y: 131, n: 1, d: { asked: 180 }, cn: 'Tomcat', an: 'Tom' },
      'the account is the character\'s where the event named none');
    assert.deepEqual(all.ev.map((e) => [e.cn, e.an, e.a]), [[null, null, null], [null, null, 'nobody-known'], [null, 'Boss', boss.id], ['Tomcat', 'Tom', tom.id], ['Tomcat', 'Tom', tom.id]]);
    assert.deepEqual([all.ev[0].d, all.ev[3].n, all.ev[0].sev, all.ev[2].sev], [null, 6, 3, 2]);
    // a page at a time
    const p1 = await read('/v1/metrics/events?limit=2');
    assert.deepEqual([p1.ev.map((e) => e.k), p1.more], [['error', 'death'], true]);
    const p2 = await read(`/v1/metrics/events?limit=2&before=${p1.ev.at(-1).id}`);
    assert.deepEqual([p2.ev.map((e) => e.k), p2.more], [['watch', 'move'], true]);
    const p3 = await read(`/v1/metrics/events?limit=2&before=${p2.ev.at(-1).id}`);
    assert.deepEqual([p3.ev.map((e) => e.k), p3.more], [['cheat'], false]);
    // the filters
    assert.deepEqual((await read('/v1/metrics/events?kinds=cheat,death')).ev.map((e) => e.k), ['death', 'cheat']);
    assert.deepEqual((await read(`/v1/metrics/events?c=${R.id}`)).ev.map((e) => e.k), ['move', 'cheat']);
    assert.deepEqual((await read('/v1/metrics/events?r=dungeon:m131233&kinds=death')).ev.map((e) => e.w), ['foe']);
    assert.deepEqual((await read(`/v1/metrics/events?from=${at(3)}&to=${at(4)}`)).ev.map((e) => e.k), ['death']);
    assert.equal((await read(`/v1/metrics/events?limit=${EVENTS_LIMIT_MAX + 5000}`)).ev.length, 5, 'a longer page is the longest');
    for (const [query, error] of [['kinds=gossip', 'kinds'], ['c=a%20b', 'filter'], ['r=nowhere', 'filter'], ['limit=0', 'limit'], ['before=999999', 'before'], ['before=x', 'before'],
      [`from=${NOW - 32 * DAY}&to=${NOW}`, 'span']])
      assert.deepEqual(await s.get(`/v1/metrics/events?${query}`, boss.staff).then((r) => [r.status, r.body]), [400, { error }], query);

    // rooms: three minutes of two rooms and one told once
    for (const [i, seats, ms, most] of [[3, 4, 100, 9], [2, 30, 4000, 180], [1, 6, 150, 12]])
      await s.gs(batch({ minute: MINUTE - i * METRIC_MINUTE_MS, rooms: [['dungeon:m131233', 233, 131, seats, seats * 3, ms, most, 1200], ['town:m4326545', 241, 132, 40, 0, 90.5, 2, 1200], ...(i === 1 ? [['world:15,9', null, null, 1, 0, 1, 1, 60]] : [])] }));
    const rooms = await read('/v1/metrics/rooms');
    assert.deepEqual(rooms.rooms, [
      { r: 'dungeon:m131233', x: 233, y: 131, seats: 30, foes: 90, tickMs: 4250, tickMost: 180, ticks: 3600, minutes: 3 },
      { r: 'town:m4326545', x: 241, y: 132, seats: 40, foes: 0, tickMs: 271.5, tickMost: 2, ticks: 3600, minutes: 3 },
      { r: 'world:15,9', x: null, y: null, seats: 1, foes: 0, tickMs: 1, tickMost: 1, ticks: 60, minutes: 1 },
    ]);
    assert.deepEqual((await read(`/v1/metrics/rooms?from=${MINUTE - METRIC_MINUTE_MS}&to=${MINUTE}`)).rooms.map((r) => [r.r, r.minutes]), [['dungeon:m131233', 1], ['town:m4326545', 1], ['world:15,9', 1]]);
    assert.deepEqual(await s.get(`/v1/metrics/rooms?from=${NOW - 32 * DAY}&to=${NOW}`, boss.staff).then((r) => [r.status, r.body]), [400, { error: 'span' }]);
  } finally {
    s.restore();
  }
});

test("the staff's measure: the hour's sweep rolls the final hours up and takes each table's rows past their keep, a minute only once its hour is rolled; off, it runs no statement", async () => {
  const s = await stand();
  try {
    const put = (sql, ...args) => s.raw.prepare(sql).run(...args);
    const old = (keep) => NOW - keep - HOUR;
    const young = (keep) => NOW - keep + HOUR;
    for (const at of [old(METRIC_EVENTS_KEEP_MS), young(METRIC_EVENTS_KEEP_MS)]) put("INSERT INTO metric_events (at, src, k, w, sev) VALUES (?, 'gs', 'death', 'foe', 1)", at);
    for (const minute of [old(METRIC_ROOMS_KEEP_MS), young(METRIC_ROOMS_KEEP_MS)]) put("INSERT INTO metric_rooms (minute, room, seats, foes, tick_ms, tick_most, ticks) VALUES (?, 'town:m1', 1, 0, 1, 1, 1)", minute);
    for (const [id, at] of [['a', old(METRIC_BATCHES_KEEP_MS)], ['b', young(METRIC_BATCHES_KEEP_MS)]]) put("INSERT INTO metric_batches (id, src, at) VALUES (?, 'gs', ?)", id, at);
    for (const hour of [old(METRIC_HOURS_KEEP_MS), young(METRIC_HOURS_KEEP_MS)]) put("INSERT INTO metric_hours (hour, k, v, m, most, srcs) VALUES (?, 'seats', 1, 1, 1, 1)", Math.floor(hour / HOUR) * HOUR);
    const minuteOld = metricMinuteOf(old(METRIC_MINUTES_KEEP_MS));
    for (const minute of [minuteOld, metricMinuteOf(young(METRIC_MINUTES_KEEP_MS)), MINUTE - 2 * HOUR, MINUTE]) put("INSERT INTO metric_minutes (minute, src, k, v, n, most) VALUES (?, 'gs', 'seats', 4, 1, 4)", minute);
    const sweep = () => runCron(s.env, { cron: CRON_HOUR, nowS: Math.floor(NOW / 1000), jobs: HOUR_JOBS.filter(([name]) => name === 'staff-chat') });
    // the sweep rides a job the hour already runs, so no job's share of a firing shrinks for it
    assert.equal(HOUR_JOBS.filter(([name]) => name === 'staff-chat').length, 1);
    assert.equal(HOUR_JOBS.some(([name]) => name === 'staff-metrics'), false);

    // off: the measure's tables are left as they are
    const off = await runCron({ ...s.env, STAFF_METRICS: 'off' }, { cron: CRON_HOUR, nowS: Math.floor(NOW / 1000), jobs: HOUR_JOBS.filter(([name]) => name === 'staff-chat') });
    assert.deepEqual(off.map((j) => j.ok), [true]);
    assert.equal(s.count('metric_minutes'), 4);

    const ran = await sweep();
    assert.deepEqual([ran[0].ok, ran[0].changed], [true, 3 + 5], 'three hours rolled, five rows gone');
    assert.deepEqual(['metric_events', 'metric_rooms', 'metric_batches'].map(s.count), [1, 1, 1]);
    assert.deepEqual(s.raw.prepare('SELECT minute FROM metric_minutes ORDER BY minute').all().map((r) => r.minute), [metricMinuteOf(young(METRIC_MINUTES_KEEP_MS)), MINUTE - 2 * HOUR, MINUTE]);
    assert.equal(s.raw.prepare('SELECT COUNT(*) AS n FROM metric_hours WHERE hour < ?').get(NOW - METRIC_HOURS_KEEP_MS).n, 0);
    assert.equal(s.count('metric_hours'), 1 + 3, 'the young hour, and the three rolled now (the oldest of them kept: it is newer than an hour\'s keep)');
    assert.deepEqual((await sweep()).map((j) => j.changed), [0], 'a second sweep finds nothing');
    // an old minute whose hour is not rolled yet stays until it is: a sweep whose share is spent rolls nothing
    s.raw.exec('DELETE FROM metric_minutes; DELETE FROM metric_hours');
    put("INSERT INTO metric_minutes (minute, src, k, v, n, most) VALUES (?, 'gs', 'seats', 4, 1, 4)", minuteOld);
    const nowS = Math.floor(NOW / 1000);
    assert.equal(await sweepMetrics({ db: s.env.DB, nowS, budget: () => false }, s.env), 0);
    assert.deepEqual([s.count('metric_minutes'), s.count('metric_hours')], [1, 0]);
    assert.equal(await sweepMetrics({ db: s.env.DB, nowS }, s.env), 2, 'rolled, then gone');
    assert.deepEqual([s.count('metric_minutes'), s.count('metric_hours')], [0, 1]);
  } finally {
    s.restore();
  }
});

test("the staff's measure: off unless STAFF_METRICS says on: both doors and every read are no path at all, for an admin too", async () => {
  const s = await stand();
  try {
    const boss = await s.admin('Boss');
    for (const word of [undefined, '', 'off', 'log']) {
      s.env.STAFF_METRICS = word;
      assert.equal(metricsOn(s.env), false);
      for (const path of METRIC_READ_ROUTES) assert.deepEqual(await s.get(path, boss.staff).then((r) => [r.status, r.body]), [404, { error: 'not-found' }], `${path} with ${word}`);
      assert.deepEqual(await s.gs(batch()).then((r) => [r.status, r.body]), [404, { error: 'not-found' }]);
      assert.deepEqual(await s.home(batch({ src: 'home' })).then((r) => [r.status, r.body]), [404, { error: 'not-found' }]);
      assert.equal(s.count('metric_batches'), 0);
    }
    s.env.STAFF_METRICS = 'on';
    assert.equal((await s.get('/v1/metrics/now', boss.staff)).status, 200, 'and on again, there');
  } finally {
    s.restore();
  }
  // the binding of the same family of names is the request counter's, never this switch
  assert.equal(metricsOn({ METRICS: 'on' }), false);
  assert.equal(metricsOn({ STAFF_METRICS: 'on', METRICS: { writeDataPoint() {} } }), true);
});
