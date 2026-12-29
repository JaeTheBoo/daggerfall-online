// The game server's part of the staff's measure (src/net/metricsLaw.js): each room's step timed, the counters and
// events of what the server refused, cut and called, a room worker's numbers handed to the main thread with its
// report, the minute's batches, and their signed post to the account service. All of it behind STAFF_METRICS: off,
// no step reads a clock, nothing is tallied and nothing is sent.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, readFileSync, readdirSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { encodeFrame, placeFileName } from '../../src/net/gsWire.js';
import { METRIC_EVENTS_MAX, METRIC_ROOMS_MAX, METRIC_EVENT_KINDS, metricKeyOk, metricEventOk, metricRoomOk, metricBatchOk, metricMinuteOf } from '../../src/net/metricsLaw.js';
import { openGsMetrics, GS_METRICS_PATH, GS_METRICS_SIG_HEADER } from '../../src/net/gsMetricsLaw.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { RoomTable } from '../../game-server/src/rooms.js';
import { loadPlace } from '../../game-server/src/places.js';
import { workerOf } from '../../game-server/src/pool.js';
import { faultLines } from '../../game-server/src/threadFaults.js';
import { RoomVitals, VIT_RISE_MS } from '../../game-server/src/seatVitals.js';
import { LOOT_REFUSALS } from '../../game-server/src/loot.js';
import { FIX_WHY } from '../../game-server/src/shadow.js';
import { stockSheet } from '../../game-server/src/character.js';
import { setMeasure, measureOn, count, tell, tellError, tookLoot, takeMeasure, mergeMeasure, whyWord, SEAT_EVENTS_MOST } from '../../game-server/src/measure.js';
import { createRoomMeter, roomMeterFor, threadReport, topRows, ROOM_SLOW_MS, REPORT_ROOMS_MOST } from '../../game-server/src/roomMeter.js';
import { roomPixelOf, createRoomPixels } from '../../game-server/src/roomPixel.js';
import { createMeasureKeep, roomRowsOf, batchesOf } from '../../game-server/src/measureKeep.js';
import { createMetricsFeed, staffMeasureFromEnv, metricsDoorOf } from '../../game-server/src/metricsFeed.js';
import { CORPSE_ACTIVATION_DISTANCE } from '../../src/player/activate.js';
import { skip, roomFoes, seatAt, bodyWithLoot, pieceOf, claimOf, take } from './gsLootSeats.mjs';

const { subtle } = globalThis.crypto;
const SRC = new URL('../../game-server/src/', import.meta.url);
const STATS = { speed: 50, running: 30, swimming: 30 };
const WALK = { forward: 1, strafe: 0 };
const EAST = Math.PI / 2;
const CEMETERY = 'dungeon:m131233';
/** The cemetery as MAPS.BSA places it: longitude and latitude, and the pixel they name. */
const CEMETERY_ROW = { longitude: 29864, latitude: 47144 };
const CEMETERY_PIXEL = [233, 131];

/** A floor 40 m square at y 0, and a wall across x = 3 from z -20 to 20, 4 m high. */
const PLACE = {
  v: 1,
  buckets: [
    { key: 'floor', tris: [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20] },
    { key: 'wall', tris: [3, 0, -20, 3, 4, -20, 3, 4, 20, 3, 0, -20, 3, 4, 20, 3, 0, 20, 3, 0, -20, 3, 4, 20, 3, 4, -20, 3, 0, -20, 3, 0, 20, 3, 4, 20] },
  ],
};

/** This thread measures for one test, and stops after it. */
function measuring(t, now = Date.now) {
  setMeasure('on', { now });
  t.after(() => setMeasure('off'));
}

async function pair() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  const pkcs8 = Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', kp.privateKey))).toString('base64');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }), pkcs8 };
}

const until = async (ok, ms = 8000) => {
  const end = Date.now() + ms;
  while (!ok() && Date.now() < end) await new Promise((r) => setTimeout(r, 25));
  return ok();
};

/** A service that answers each post with the next of `answers` (the last one after): a status, or 'throw'. */
function service(answers = [202]) {
  const posts = [];
  let next = 0;
  const fetch = async (url, init) => {
    const answer = answers[Math.min(next++, answers.length - 1)];
    posts.push({ url, body: new Uint8Array(init.body), sig: init.headers[GS_METRICS_SIG_HEADER] });
    if (answer === 'throw') throw new Error('connection refused');
    return new Response(JSON.stringify(answer >= 400 ? { error: 'gs-shape' } : { ok: true }), { status: answer });
  };
  return { fetch, posts };
}

/** A seat a room steps, whose step costs `cost` ms on the clock `spend` turns. */
const stepper = (account, spend, cost) => ({ account, close() {}, send() {}, shadow: { step: () => spend(cost) } });

/** A minute's keep over this thread's tally, with what it sent. */
function keepOf(now = Date.now) {
  const sent = [];
  const keep = createMeasureKeep({ send: (b) => sent.push(b), nowMs: now, log: () => {} });
  return { keep, sent };
}

const rowOf = (batch, key) => batch.rows.find(([k]) => k === key)?.[1];

// ---- the rooms' times --------------------------------------------------------------------------------------------

test('measure: each room\'s step is timed between two reads of the clock, and a slow room is named with its seats, its pixel and its ticks past the budget', async () => {
  let t = 0;
  let reads = 0;
  const clock = () => (reads++, t);
  const meter = createRoomMeter({ clock });
  const table = new RoomTable({ meter, log: () => {}, placeOf: (key) => (key === CEMETERY ? { location: { mapTableData: CEMETERY_ROW } } : null) });
  const spend = (ms) => (t += ms);
  table.join(CEMETERY, stepper('ann', spend, 30));
  table.join(CEMETERY, stepper('bob', spend, 31));
  table.join('world:12,20', stepper('cat', spend, 0.5));
  await table.get(CEMETERY).ready;
  table.step(1000);
  table.step(1050);
  assert.equal(reads, 8, 'two reads a room a tick, and no other');
  const report = threadReport(meter, table, 3, [61.5, 61.5], [0, 2]);
  const slow = report.rooms.find((r) => r[0] === CEMETERY);
  assert.deepEqual(slow, [CEMETERY, ...CEMETERY_PIXEL, 2, 0, 122, 61, 2, 2], 'its seats, the sum, the largest, the ticks and the two past the budget');
  assert.deepEqual(report.rooms.find((r) => r[0] === 'world:12,20'), ['world:12,20', 200, 328, 1, 0, 1, 0.5, 2, 0], 'a cell stands at its own middle');
  assert.deepEqual([report.tick, report.seats, report.n], [[61.5, 61.5, 2], 3, 2]);
  assert.ok(61 > ROOM_SLOW_MS, 'the budget is the tick\'s');
  assert.deepEqual(meter.take(), [], 'a take starts the count again');
  table.step(1100);
  assert.deepEqual(meter.take().map((r) => [r[0], r[7]]), [[CEMETERY, 1], ['world:12,20', 1]]);
});

test('measure: a step that throws is still timed, and the table says so as an error of its room', async (t) => {
  measuring(t);
  let now = 0;
  const meter = createRoomMeter({ clock: () => now });
  const table = new RoomTable({ meter, log: () => {} });
  table.join(CEMETERY, { account: 'ann', close() {}, shadow: { step: () => { now += 7; throw new Error('a foe with no brain'); } } });
  table.step(1000);
  assert.deepEqual(meter.take().map((r) => [r[0], r[5], r[7]]), [[CEMETERY, 7, 1]]);
  const { ev, rows } = takeMeasure();
  assert.deepEqual(ev.map((e) => [e.k, e.w, e.r, e.d]), [['error', 'room-step', CEMETERY, { m: 'a foe with no brain' }]]);
  assert.deepEqual(rows, [['events.error', 1]]);
});

test('measure: a thread hands on its slowest rooms and its fullest, never every room of a crowded thread', () => {
  const rows = Array.from({ length: 300 }, (_, i) => [`world:${i},1`, i * 16 + 8, 24, i === 7 ? 90 : 1, 0, i, 1, 200, 0]);
  const top = topRows(rows);
  assert.ok(top.length <= REPORT_ROOMS_MOST * 2 && top.length >= REPORT_ROOMS_MOST);
  assert.ok(top.some((r) => r[0] === 'world:299,1'), 'the room that took the most time');
  assert.ok(top.some((r) => r[0] === 'world:7,1'), 'and the crowded one that ran well');
  assert.equal(topRows(rows.slice(0, 5)).length, 5);
});

test('measure: a room\'s pixel is a cell\'s middle, a made place\'s own id, or its level\'s place on the Bay\'s map; past the Bay too', () => {
  assert.deepEqual(roomPixelOf('world:12,20'), [200, 328]);
  assert.deepEqual(roomPixelOf('world:-3,5'), [-40, 88], 'a cell west of the Bay');
  assert.equal(roomPixelOf(CEMETERY), null, 'a Bay place with no level read says none');
  assert.deepEqual(roomPixelOf(CEMETERY, { location: { mapTableData: CEMETERY_ROW } }), CEMETERY_PIXEL);
  assert.deepEqual(roomPixelOf('interior:m131233.65792.i0123456789abcdef.01234567', { location: { mapTableData: CEMETERY_ROW } }), CEMETERY_PIXEL, 'a building, and an instance of one');
  assert.equal(roomPixelOf('battle:7'), null);
  let read = 0;
  const pixels = createRoomPixels((key, level) => (read++, roomPixelOf(key, level)));
  assert.equal(pixels.of(CEMETERY), null);
  assert.deepEqual(pixels.of(CEMETERY, { location: { mapTableData: CEMETERY_ROW } }), CEMETERY_PIXEL, 'asked again once its level stands');
  assert.deepEqual([pixels.of(CEMETERY), pixels.of(CEMETERY), read], [CEMETERY_PIXEL, CEMETERY_PIXEL, 2], 'then kept');
});

// ---- off ----------------------------------------------------------------------------------------------------------

test('measure: off, no step reads a clock, nothing is tallied, and the environment starts no feed', async () => {
  setMeasure('off');
  let reads = 0;
  const clock = () => (reads++, 0);
  assert.deepEqual([roomMeterFor(undefined, clock), roomMeterFor('off', clock), measureOn()], [null, null, false]);
  const table = new RoomTable({ meter: roomMeterFor(undefined, clock), log: () => {} });
  table.join(CEMETERY, stepper('ann', () => {}, 0));
  table.step(1000);
  assert.equal(reads, 0);
  count('loot.takes');
  tell('cheat', 'pass', { account: 'ann' });
  tellError('frame', new Error('x'));
  tookLoot(5);
  mergeMeasure({ rows: [['deaths', 1]], ev: [] });
  assert.equal(takeMeasure(), null);
  const { fetch, posts } = service();
  const lines = [];
  for (const env of [{}, { STAFF_METRICS: '' }, { STAFF_METRICS: 'off', GS_GRANT_KEY: (await pair()).pkcs8 }]) {
    const m = await staffMeasureFromEnv(env, { url: 'http://acct.test', fetch, log: (l) => lines.push(l) });
    assert.deepEqual([m.on, m.heard, m.minute()], [false, null, []]);
    await m.close();
  }
  assert.deepEqual([posts.length, lines, measureOn()], [0, [], false]);
  const keyless = await staffMeasureFromEnv({ STAFF_METRICS: 'on' }, { url: 'http://acct.test', fetch, log: (l) => lines.push(l) });
  assert.deepEqual([keyless.on, measureOn(), lines.length], [false, false, 1], 'on with no key to sign with counts nothing, and says so');
  await assert.rejects(() => staffMeasureFromEnv({ STAFF_METRICS: 'log' }, { url: 'http://acct.test' }), /METRICS must be one of/);
});

// ---- the counters and the events -----------------------------------------------------------------------------------

/** Every counter key the game server tells, and every kind and why of its events but an error's own kinds. */
const KEYS = [
  'seats', 'rooms', 'main.busy', 'main.loop99', 'mem.rss', 'tick.p50', 'tick.p99', 'tick.late99',
  'loot.takes', 'loot.pieces', 'loot.gold',
  'vitals.cut', 'vitals.magicka-cut', 'vitals.fatigue-cut', 'vitals.rise-refused', 'vitals.death',
  'move.act', 'move.unfixed', 'move.wall', 'move.ahead', 'move.up', 'move.free', 'move.jump', 'move.placed', 'move.turn', 'move.outside', 'move.speed', 'move.put-back',
  ...LOOT_REFUSALS.map((why) => `cheat.loot-${why}`),
  'cheat.blow-number', 'cheat.use-potion', 'cheat.use-service', 'cheat.use-item', 'cheat.page-build', 'cheat.pass', 'cheat.boss-blow',
  'cheat.stated-kill', 'cheat.called-kill', 'cheat.pockets',
  'acts.ok', 'acts.refused', 'acts.failed',
  'deaths', 'events.slow', 'events.error', 'events.dropped',
];

test('measure: every key the game server tells is one the law takes, and the source tells no key or why past this list', () => {
  for (const k of KEYS) assert.equal(metricKeyOk(k), true, k);
  const told = new Set(['seats', 'rooms', 'deaths', 'events.slow', 'events.error', 'events.dropped']);
  const kinds = Object.keys(METRIC_EVENT_KINDS).join('|');
  const tellRe = new RegExp(`\\b(?:tell|tellStaff)\\('(${kinds})',\\s*([^,)]+)`, 'g');
  const dynamic = [];
  for (const name of readdirSync(SRC).filter((f) => f.endsWith('.js'))) {
    const src = readFileSync(new URL(name, SRC), 'utf8');
    for (const m of src.matchAll(/\b(?:count|gauge|gaugeMost|tally\.add)\(([^,)]+)/g)) for (const lit of m[1].matchAll(/'([a-z]+\.[a-z0-9.-]+)'/g)) told.add(lit[1]);
    for (const m of src.matchAll(tellRe)) {
      const [, kind, why] = m;
      if (kind === 'death' || kind === 'slow' || kind === 'error') continue;
      const words = /^'[a-z0-9-]+'$/.test(why.trim()) ? [why.trim().slice(1, -1)] : [...why.matchAll(/[?:]\s*'([a-z0-9-]+)'/g)].map((w) => w[1]);
      if (words.length) for (const w of words) told.add(`${kind}.${w}`);
      else dynamic.push(`${name} ${kind} ${why.trim()}`);
    }
    // the shadow's flags reach the measure by their own names (seats.js), and so do the cell body's
    if (name === 'shadow.js' || name === 'fieldBody.js') for (const m of src.matchAll(/\b(?:_flag|_note|flagged\?\.)\('([a-z]+)'/g)) told.add(`move.${m[1]}`);
  }
  for (const why of FIX_WHY) assert.ok(KEYS.includes(`move.${why}`), why);
  // the whys the source does not spell where it tells them: a refusal's own, a flag's own
  assert.deepEqual(dynamic.sort(), ['loot.js cheat `loot-${why}`', 'seats.js move flag.why', 'seats.js move why']);
  const past = [...told].filter((k) => !KEYS.includes(k));
  assert.deepEqual(past, [], 'a key the source tells that this list, and the staff\'s page, does not know');
  for (const k of KEYS.filter((key) => !key.startsWith('cheat.loot-'))) assert.ok(told.has(k), `${k} is told somewhere`);
});

test('measure: any why makes a key and an event the law takes; a seat gives its character, account and room, and a detail is a few numbers and words', (t) => {
  const NOW = 1_794_850_000_123;
  measuring(t, () => NOW);
  for (const why of ['a blow from one this server counts dead', 'UPPER case', '', 'x'.repeat(90), 'loot-far', '--', null]) {
    assert.equal(metricKeyOk(`cheat.${whyWord(why)}`), true, String(why));
    tell('cheat', why, { account: `acct-${whyWord(why).length}` });
  }
  const seat = { account: 'acct-ann', ci: 'r0123456789abcdef0123', roomKey: CEMETERY, name: 'Ann' };
  tell('vitals', 'cut', seat, { cut: 41.256, hp: 80, max: 120, skipped: { deep: 1 }, word: 'a rest' });
  tell('move', 'wall', { account: 'a b', ci: 'not an id', roomKey: 'no room' }, { m: 3 });
  tell('gossip', 'x', seat);
  const { rows, ev } = takeMeasure((key) => (key === CEMETERY ? [233, 131] : null));
  assert.equal(ev.every(metricEventOk), true);
  assert.deepEqual(ev.find((e) => e.k === 'vitals'), { at: NOW, k: 'vitals', w: 'cut', c: seat.ci, a: seat.account, r: CEMETERY, x: 233, y: 131, d: { cut: 41.26, hp: 80, max: 120, word: 'a rest' } });
  assert.deepEqual(ev.find((e) => e.k === 'move'), { at: NOW, k: 'move', w: 'wall', d: { m: 3 } }, 'an id or a room that is none is left out');
  assert.equal(rows.every(([k]) => metricKeyOk(k)), true);
  assert.equal(rows.some(([k]) => k.startsWith('gossip')), false, 'a kind the law does not name is told nothing');
});

test('measure: a flag told a frame is one event a seat a room with its count, and one seat\'s flood of kinds fills no minute', (t) => {
  measuring(t);
  const seat = { account: 'acct-ann', ci: 'r0123456789abcdef0123', roomKey: CEMETERY };
  for (let i = 0; i < 500; i++) tell('move', 'speed', seat, { m: i });
  for (let i = 0; i < 40; i++) tell('cheat', `kind-${i}`, seat);
  tell('move', 'speed', { account: 'acct-bob', ci: 'r1', roomKey: CEMETERY });
  const { rows, ev } = takeMeasure();
  const mine = ev.filter((e) => e.a === 'acct-ann');
  assert.equal(mine.length, SEAT_EVENTS_MOST);
  assert.deepEqual([mine[0].w, mine[0].n, mine[0].d], ['speed', 500, { m: 0 }]);
  assert.equal(ev.filter((e) => e.a === 'acct-bob').length, 1, 'another seat is told as ever');
  const sum = Object.fromEntries(rows);
  assert.deepEqual([sum['move.speed'], sum['events.dropped'], sum['cheat.kind-39']], [501, 40 - (SEAT_EVENTS_MOST - 1), 1], 'every one is counted, told or not');
  // and a second report of the same flag from a worker joins the first on the main thread
  const report = { rows: [['move.wall', 3]], ev: [{ at: 5, k: 'move', w: 'wall', c: 'r1', a: 'acct-bob', r: CEMETERY, n: 3 }] };
  mergeMeasure(report);
  mergeMeasure(report);
  const merged = takeMeasure();
  assert.deepEqual([merged.rows, merged.ev.map((e) => e.n)], [[['move.wall', 6]], [6]]);
});

test('measure: a fault a thread caught is an error with its message cut short, by its kind', (t) => {
  measuring(t);
  const fault = faultLines(() => {}, () => 0);
  fault('hello', 'the hello of a socket', new Error(`no such room ${'x'.repeat(400)}`));
  fault('hello', 'the hello of a socket', new Error('again'));
  const { rows, ev } = takeMeasure();
  assert.deepEqual(rows, [['events.error', 2]]);
  assert.deepEqual([ev.length, ev[0].k, ev[0].w, ev[0].n, ev[0].d.m.length], [1, 'error', 'hello', 2, 200]);
});

test('measure: a death, a death the count called, a rise refused and a declared use past the record are told where the count makes them', (t) => {
  measuring(t);
  const room = { log: () => {}, key: CEMETERY, nowMs: 0, foes: [], rest: new Map(), bodies: [] };
  room.vitals = new RoomVitals(room, { mode: 'enforce', rise: 'refuse' });
  const seat = { account: 'acct-ann', ci: 'r0123456789abcdef0123', roomKey: CEMETERY, name: 'Ann', rid: 'relay0001', sheet: Object.assign(stockSheet(), { level: 5, maxHealth: 100, health: 100, items: [] }), sheetFrom: 'record', level: 5, send: () => {}, shadow: { anchored: true, motor: { pos: [4, 0.4, 3] } } };
  const vit = (n, w, h, extra = {}) => ({ n, w, h, hm: 100, m: null, mm: null, f: null, fm: null, u: [], g: [], ...extra });
  room.vitals.join(seat, { vt: true, signed: 5 }, 0);
  room.vitals.report(seat, vit(1, 0, 100), 0);
  room.vitals.report(seat, vit(2, 0, 0), 1000);
  room.vitals.report(seat, vit(3, 0, 50, { rz: true }), 1000 + VIT_RISE_MS);
  room.vitals._usedUnheld(seat.vitals, seat, 151);
  const { rows, ev } = takeMeasure();
  const sum = Object.fromEntries(rows);
  assert.deepEqual([sum.deaths, sum['vitals.rise-refused'], sum['cheat.use-item'], sum['vitals.death']], [1, 1, 1, undefined], 'its page said this death, so the count called none');
  const death = ev.find((e) => e.k === 'death');
  assert.deepEqual([death.w, death.c, death.a, death.r, death.d.max], ['page', seat.ci, seat.account, CEMETERY, 100]);
  assert.deepEqual(ev.filter((e) => e.k !== 'death').map((e) => [e.k, e.w]).sort(), [['cheat', 'use-item'], ['vitals', 'rise-refused']]);
  // a count that reaches 0 with no word from its page is the server's call
  const other = { ...seat, account: 'acct-bob', ci: 'r1', vitals: undefined };
  room.vitals.join(other, { vt: true, signed: 5 }, 0);
  room.vitals.report(other, vit(1, 0, 100), 0);
  room.vitals._die(other.vitals, 5000, 'no word', false);
  const called = takeMeasure();
  assert.deepEqual(Object.fromEntries(called.rows), { deaths: 1, 'vitals.death': 1 });
  assert.deepEqual(called.ev.map((e) => [e.k, e.w, e.d.why]).sort(), [['death', 'server', 'no word'], ['vitals', 'death', 'no word']]);
});

test('measure: a granted take counts its piece or its gold, and a refused claim its reason', { skip }, async (t) => {
  measuring(t);
  const { foes } = await roomFoes();
  const seat = Object.assign(seatAt([0, 0, 0]), { roomKey: CEMETERY });
  foes.loot.players = new Map([[seat.account, seat]]);
  const canon = bodyWithLoot(foes, seat);
  const { p, n } = pieceOf(foes, canon);
  const at = seat.shadow.motor.pos;
  seat.shadow.motor.pos = [at[0] + CORPSE_ACTIVATION_DISTANCE + 5, at[1], at[2]];
  foes.loot.claim(seat, claimOf(foes, canon, { q: [take(seat, p, n)] }));
  foes.loot.claim(seat, claimOf(foes, canon, { q: [take(seat, p, n)], h: 'zz' }));
  seat.shadow.motor.pos = at;
  const granted = foes.loot.claim(seat, claimOf(foes, canon, { q: [take(seat, p, n)] }));
  assert.deepEqual(granted.map(([, g]) => g), [n]);
  const { rows, ev } = takeMeasure();
  const sum = Object.fromEntries(rows);
  assert.deepEqual([sum['cheat.loot-far'], sum['cheat.loot-skew'], sum['loot.takes'], (sum['loot.pieces'] ?? 0) + (sum['loot.gold'] ? 1 : 0)], [1, 1, 1, 1]);
  assert.deepEqual(ev.map((e) => [e.k, e.w, e.c, e.a, e.r]), [['cheat', 'loot-far', seat.ci, seat.account, CEMETERY]], 'a refusal an honest page meets is counted and told no event');
});

// ---- the minute -----------------------------------------------------------------------------------------------------

test('measure: a minute\'s batch holds the gauges, the busiest rooms and a slow room\'s event; its rooms rank by time and by seats', (t) => {
  const NOW = 1_794_850_030_000;
  measuring(t, () => NOW);
  const { keep, sent } = keepOf(() => NOW);
  keep.heard({ rooms: [[CEMETERY, 233, 131, 2, 9, 122, 61, 2, 2], ['world:12,20', 200, 328, 1, 0, 1, 0.5, 2, 0]], tick: [3, 61.5, 2], seats: 3, n: 2, rows: [['loot.takes', 4]], ev: [] }, 0);
  keep.heard({ rooms: [[CEMETERY, 233, 131, 5, 7, 40, 30, 2, 0]], tick: [4, 31, 1], seats: 6, n: 1, rows: [['loot.takes', 1]], ev: [] }, 0);
  keep.heard({ rooms: [['dungeon:m9', null, null, 40, 0, 2, 1, 200, 0]], tick: [1, 2, 0], seats: 40, n: 1, rows: [], ev: [] }, 1);
  const [batch, ...more] = keep.minute();
  assert.deepEqual([more.length, sent.length, metricBatchOk(batch, NOW)], [0, 1, true]);
  assert.deepEqual([batch.src, batch.minute, batch.at, /^[0-9a-f]{16}$/.test(batch.id)], ['gs', metricMinuteOf(NOW), NOW, true]);
  assert.deepEqual([rowOf(batch, 'seats'), rowOf(batch, 'rooms'), rowOf(batch, 'tick.p50'), rowOf(batch, 'tick.p99'), rowOf(batch, 'tick.late99'), rowOf(batch, 'loot.takes'), rowOf(batch, 'events.slow')], [46, 2, 4, 61.5, 2, 5, 2], 'each thread\'s newest seats and rooms, the worst worker\'s ticks');
  for (const k of ['main.busy', 'main.loop99', 'mem.rss']) assert.ok(Number.isFinite(rowOf(batch, k)), k);
  assert.equal(batch.rooms.every(metricRoomOk), true);
  assert.deepEqual(batch.rooms.find((r) => r[0] === CEMETERY), [CEMETERY, 233, 131, 5, 9, 162, 61, 4], 'the most seats and foes seen, the time summed, the longest step, the ticks');
  assert.deepEqual(batch.ev, [{ at: NOW, k: 'slow', w: 'tick', r: CEMETERY, x: 233, y: 131, n: 2, d: { ms: 40.5, most: 61, ticks: 4, seats: 5, foes: 9 } }]);
  assert.deepEqual(keep.minute()[0].rooms, [], 'the next minute starts with no room');
  const many = new Map(Array.from({ length: 200 }, (_, i) => [`world:${i},2`, { x: i * 16 + 8, y: 40, seats: i === 3 ? 80 : 1, foes: 0, sum: i === 3 ? 0.1 : i, most: 1, n: 100 }]));
  const ranked = roomRowsOf(many);
  assert.equal(ranked.length, METRIC_ROOMS_MAX);
  assert.ok(ranked.some((r) => r[0] === 'world:199,2') && ranked.some((r) => r[0] === 'world:3,2'), 'the slowest and the fullest both show');
});

test('measure: a full minute is several batches, the counters and the rooms in the first, each under its own id', () => {
  const NOW = 1_794_850_030_000;
  const ev = Array.from({ length: METRIC_EVENTS_MAX * 2 + 5 }, (_, i) => ({ at: NOW, k: 'move', w: 'wall', c: `r${i}`, r: CEMETERY }));
  const batches = batchesOf({ rows: [['seats', 3]], ev }, [[CEMETERY, 233, 131, 1, 0, 3, 1, 20]], metricMinuteOf(NOW), NOW);
  assert.deepEqual(batches.map((b) => [b.rows.length, b.ev.length, b.rooms.length]), [[1, METRIC_EVENTS_MAX, 1], [0, METRIC_EVENTS_MAX, 0], [0, 5, 0]]);
  assert.equal(batches.every((b) => metricBatchOk(b, NOW)), true);
  assert.equal(new Set(batches.map((b) => b.id)).size, 3);
});

// ---- the feed -------------------------------------------------------------------------------------------------------

test('measure: a built batch is signed for the service\'s audience and opens under the game server\'s key; the environment names the door', async (t) => {
  const { privateKey, publicKey, pkcs8 } = await pair();
  const { fetch, posts } = service();
  const lines = [];
  assert.equal(metricsDoorOf({}, 'http://acct.test/'), `http://acct.test${GS_METRICS_PATH}`, 'the grant feed\'s address, with the metrics\' path');
  assert.equal(metricsDoorOf({ GS_METRICS_URL: 'http://other.test/m' }, 'http://acct.test'), 'http://other.test/m');
  const measure = await staffMeasureFromEnv({ STAFF_METRICS: 'on', GS_GRANT_KEY: pkcs8, GS_GRANT_AUDIENCE: 'beta' }, { url: 'http://acct.test', fetch, log: (l) => lines.push(l) });
  t.after(() => setMeasure('off'));
  assert.deepEqual([measure.on, measureOn(), lines], [true, true, [`staff measure: on, a batch a minute to http://acct.test${GS_METRICS_PATH}`]]);
  measure.heard({ rooms: [[CEMETERY, 233, 131, 2, 9, 122, 61, 2, 2]], tick: [3, 61.5, 2], seats: 2, n: 1, rows: [['deaths', 1]], ev: [{ at: Date.now(), k: 'death', w: 'server', c: 'r1', a: 'acct-ann', r: CEMETERY }] }, 0);
  tell('cheat', 'page-build');
  assert.equal(measure.minute().length, 1);
  await measure.close();
  assert.equal(measureOn(), false);
  assert.ok(posts.length >= 1 && posts.every((p) => p.url === `http://acct.test${GS_METRICS_PATH}`));
  const opened = await openGsMetrics(posts[0].body, posts[0].sig, publicKey, { subtle, nowMs: Date.now(), audience: 'beta' });
  assert.equal(opened.ok, true, opened.error);
  assert.deepEqual([rowOf(opened.batch, 'deaths'), rowOf(opened.batch, 'cheat.page-build'), rowOf(opened.batch, 'seats'), opened.batch.rooms.length], [1, 1, 2, 1]);
  assert.deepEqual(opened.batch.ev.map((e) => [e.k, e.w, e.x ?? null]).sort(), [['cheat', 'page-build', null], ['death', 'server', 233], ['slow', 'tick', 233]]);
  assert.equal((await openGsMetrics(posts[0].body, posts[0].sig, publicKey, { subtle, nowMs: Date.now(), audience: 'live' })).error, 'gs-signature', 'signed for no other audience');
  const direct = createMetricsFeed({ url: 'http://acct.test/m', key: privateKey, fetch, log: () => {} });
  direct.send({ not: 'a batch' });
  await direct.close();
  assert.deepEqual([direct.stats().bad, direct.stats().sent], [1, 0], 'what is no batch is never sent');
});

test('measure: a batch the service refuses is dropped and counted, one it is not reached for is tried once more, and a service that is down holds few', async () => {
  const { privateKey } = await pair();
  const NOW = Date.now();
  const batch = () => batchesOf({ rows: [['seats', 1]], ev: [] }, [], metricMinuteOf(NOW), NOW)[0];
  const feedOf = (answers, more = {}) => {
    const s = service(answers);
    const lines = [];
    return { ...s, lines, feed: createMetricsFeed({ url: 'http://acct.test/m', key: privateKey, fetch: s.fetch, log: (l) => lines.push(l), retryMs: 5, ...more }) };
  };
  const refused = feedOf([400, 202]);
  refused.feed.send(batch());
  refused.feed.send(batch());
  await until(() => refused.feed.stats().sent === 1);
  assert.deepEqual([refused.posts.length, refused.feed.stats().refused, refused.feed.stats().sent, refused.feed.stats().dropped], [2, 1, 1, 0], 'never tried again, and the next goes on');
  assert.match(refused.lines[0], /refused a batch \(400 gs-shape\)/);
  const down = feedOf(['throw', 503, 'throw', 202]);
  down.feed.send(batch());
  await until(() => down.feed.stats().dropped === 1);
  assert.deepEqual([down.posts.length, down.feed.stats().dropped], [2, 1], 'two tries, then it goes');
  down.feed.send(batch());
  await until(() => down.feed.stats().sent === 1);
  assert.deepEqual([down.posts.length, down.feed.stats().sent], [4, 1], 'reached on its second try');
  assert.ok(down.lines.some((l) => l.includes('reached again')));
  let hang = null;
  const stuck = createMetricsFeed({ url: 'http://acct.test/m', key: privateKey, fetch: () => new Promise((resolve) => (hang = resolve)), log: () => {}, queueMax: 3 });
  for (let i = 0; i < 10; i++) stuck.send(batch());
  await until(() => hang !== null);
  assert.deepEqual([stuck.stats().waiting, stuck.stats().dropped], [3, 6], 'the oldest go past the queue\'s bound');
  await stuck.close(20);
  hang(new Response('{}', { status: 202 }));
});

// ---- the threads ----------------------------------------------------------------------------------------------------

/** The first dungeon key that lands on each of `count` workers. */
function roomsByWorker(count) {
  const keys = new Array(count).fill(null);
  for (let id = 1; keys.includes(null); id++) keys[workerOf(`dungeon:m${id}`, count)] ??= `dungeon:m${id}`;
  return keys;
}

/** A game server over a folder holding `rooms`' walls, with what its threads measured. */
async function server(t, rooms, { workers, measure }) {
  const dir = mkdtempSync(join(tmpdir(), 'gs-measure-'));
  for (const room of rooms) writeFileSync(join(dir, placeFileName(room)), JSON.stringify({ ...PLACE, room }));
  const { privateKey, publicKey } = await pair();
  const heard = [];
  const gs = await createGameServer({ port: 0, publicKey, workers, setup: { places: dir, ...(measure ? { measure } : {}) }, placeOf: (key) => loadPlace(dir, key), log: () => {}, reportMs: 150, onMeasure: (m, index) => heard.push({ m, index }) });
  t.after(async () => {
    await gs.close();
    rmSync(dir, { recursive: true, force: true });
  });
  const tok = (s, ci) => mintToken({ s, n: 'Tester', k: 'linked', ad: 'gs', rc: 1, ci }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  return { gs, heard, tok };
}

/** A socket that says its hello, stands in the room, then steps through the wall. */
async function throughTheWall(port, hello) {
  const ws = new WebSocket(`ws://localhost:${port}/play`);
  const frames = [];
  ws.on('message', (data) => frames.push(JSON.parse(String(data))));
  await new Promise((resolve) => ws.on('open', resolve));
  ws.send(JSON.stringify(hello));
  assert.ok(await until(() => frames.some((f) => f.t === 'welcome')), 'welcomed');
  ws.send(JSON.stringify({ t: 'in', f: [encodeFrame(1 / 60, WALK, EAST, 0)], p: [0, 0, 0], w: null, anchor: true }));
  await new Promise((r) => setTimeout(r, 120));
  ws.send(JSON.stringify({ t: 'in', f: [encodeFrame(1 / 60, WALK, EAST, 0)], p: [3.5, 0, 0], w: null }));
  assert.ok(await until(() => frames.some((f) => f.t === 'flag')), 'flagged');
  return ws;
}

test('measure: a room worker hands its rooms\' times, its ticks and what it counted to the main thread with its report, and a worker that measures nothing hands none', async (t) => {
  const NOW = Date.now();
  measuring(t);
  const { keep } = keepOf();
  const rooms = roomsByWorker(2);
  const { gs, heard, tok } = await server(t, rooms, { workers: 2, measure: 'on' });
  const ci = 'r0123456789abcdef0123';
  const ws = await throughTheWall(gs.port, { t: 'hello', tok: await tok('acct-ann', ci), room: rooms[1], stats: STATS });
  assert.ok(await until(() => heard.some((h) => h.m.rows.some(([k]) => k === 'move.wall'))), 'the flag reached the main thread');
  assert.ok(await until(() => [0, 1].every((i) => heard.some((h) => h.index === i))), 'each worker reports');
  const mine = heard.filter((h) => h.index === 1 && h.m.rooms.length);
  const row = mine.at(-1).m.rooms.find((r) => r[0] === rooms[1]);
  assert.deepEqual([row[3], row[7] > 0, row[5] >= row[6], mine.at(-1).m.seats, mine.at(-1).m.n], [1, true, true, 1, 1], 'its room, with its seat and its ticks');
  assert.equal(mine.at(-1).m.tick.every(Number.isFinite), true);
  for (const h of heard) keep.heard(h.m, h.index);
  const [batch] = keep.minute();
  assert.equal(metricBatchOk(batch, NOW), true);
  assert.deepEqual([rowOf(batch, 'move.wall'), rowOf(batch, 'seats'), rowOf(batch, 'rooms')], [1, 1, 1]);
  const flag = batch.ev.find((e) => e.k === 'move');
  assert.deepEqual([flag.w, flag.c, flag.a, flag.r, Number.isFinite(flag.d.m)], ['wall', ci, 'acct-ann', rooms[1], true]);
  assert.ok(batch.rooms.some((r) => r[0] === rooms[1] && r[3] === 1));
  ws.close();
  const quiet = await server(t, rooms, { workers: 2, measure: null });
  await new Promise((r) => setTimeout(r, 500));
  assert.deepEqual(quiet.heard, [], 'off, a worker\'s report carries no measure');
});

test('measure: with every room on the main thread the rooms\' times and counts are handed on the same way, and a page of another build is counted at the door', async (t) => {
  measuring(t);
  const room = 'dungeon:m7';
  const { gs, heard, tok } = await server(t, [room], { workers: 0, measure: 'on' });
  const ws = await throughTheWall(gs.port, { t: 'hello', tok: await tok('acct-ann', 'r0123456789abcdef0123'), room, stats: STATS });
  assert.ok(await until(() => heard.some((h) => h.m.rows.some(([k]) => k === 'move.wall') && h.m.rooms.some((r) => r[0] === room && r[3] === 1))), 'the report hands the room and the flag on');
  assert.deepEqual(heard.at(-1).index, 0);
  ws.close();
  takeMeasure();
  const { publicKey } = await pair();
  const gated = await createGameServer({ port: 0, publicKey, workers: 0, placeOf: () => null, log: () => {}, build: 'abcdef0123' });
  t.after(() => gated.close());
  const old = new WebSocket(`ws://localhost:${gated.port}/play`);
  const closed = new Promise((resolve) => old.on('close', resolve));
  old.on('open', () => old.send(JSON.stringify({ t: 'hello', tok: 'x', room })));
  await closed;
  const { rows, ev } = takeMeasure();
  assert.deepEqual([Object.fromEntries(rows)['cheat.page-build'], ev.map((e) => [e.k, e.w])], [1, [['cheat', 'page-build']]]);
});
