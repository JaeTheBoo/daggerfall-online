// A character's carries (game-server/src/seatEvents.js) live on the main thread between its seats (pool.js): a join
// takes them to its worker, and the leave hands them back, so a seat on another worker goes on where the last left off
// and refills nothing. Their times cross threads on the wall clock, and a seat that left is held by none of them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { EventEmitter } from 'node:events';
import { mkdtempSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { openSeatEvents, carryOut, carryIn, carryJoin, carryLeave, carryKeyOf, seatLeft, tallySwing } from '../../game-server/src/seatEvents.js';
import { createRoomPool, workerOf, JOIN, FRAME, LEAVE, LAG, FORWARD_MS } from '../../game-server/src/pool.js';
import { RoomTable } from '../../game-server/src/rooms.js';
import { seatLeave } from '../../game-server/src/seats.js';
import { stockSheet } from '../../game-server/src/character.js';
import { SKILLS } from '../../src/systems/skills.js';
import { weaponSkillUsed } from '../../src/characters/weapons.js';
import { SWING_CREDIT_BANK } from '../../src/net/refereeUses.js';

const CI = `r${'c'.repeat(20)}`;
const WHO = { s: 'acct-ann', n: 'Ann', rc: 1, ci: CI };
const KEY = carryKeyOf(WHO.s, CI);
const sword = { templateIndex: (() => { for (let i = 0; i < 1024; i++) if (weaponSkillUsed(i) === SKILLS.LongBlade) return i; return -1; })() };
const seatOn = (store) => {
  const seat = { account: WHO.s, name: 'Ann', ci: CI, sheet: stockSheet(), sheetFrom: 'record', nonce: '0123456789abcdef' };
  openSeatEvents(seat, () => {}, store);
  return seat;
};
/** Two room keys, the first on worker 0 of two and the second on worker 1. */
const ROOMS = (() => {
  const on = [null, null];
  for (let i = 0; on.includes(null); i++) on[workerOf(`dungeon:m99999${i}`, 2)] ??= `dungeon:m99999${i}`;
  return on;
})();
const turn = () => new Promise((resolve) => setTimeout(resolve, FORWARD_MS + 10));

test('carries: their times go out on the wall clock and come in on the thread\'s own; the seat and the ground marks stay behind', () => {
  const store = new Map();
  const seat = seatOn(store);
  tallySwing(seat, sword, 1_000);
  const c = seat.events.carry;
  c.tally._skillChallenge = { tier: 3, at: 900 };
  c.tally._skillSpam = { [SKILLS.LongBlade]: { v: 4, at: 950 } };
  c.tally.skillUseFrac = [0.5, 0.25];
  c.tally._moveMark = { 21: { src: {}, at: 3, credit: 1 } };
  c.runS = 0.1;
  c.stealthMin = 7;
  const out = carryOut(c, 10_000);
  assert.deepEqual(out.swing, { n: SWING_CREDIT_BANK - 1, at: 11_000 });
  assert.equal(out.swungAt, 11_000);
  assert.deepEqual(out.tally._skillChallenge, { tier: 3, at: 10_900 });
  assert.deepEqual(out.tally._skillSpam, { [SKILLS.LongBlade]: { v: 4, at: 10_950 } });
  assert.equal(JSON.stringify(out).includes('_moveMark'), false, 'the ground marks rest on the seat\'s odometer');
  assert.equal(structuredClone(out).swing.at, 11_000, 'plain data a thread can copy');
  const back = carryIn(out, 4_000);
  assert.equal(back.tally.seat, null, 'held by no seat yet');
  assert.deepEqual(back.swing, { n: SWING_CREDIT_BANK - 1, at: 7_000 });
  assert.equal(back.swungAt, 7_000);
  assert.deepEqual(back.tally._skillChallenge, { tier: 3, at: 6_900 });
  assert.deepEqual(back.tally._skillSpam, { [SKILLS.LongBlade]: { v: 4, at: 6_950 } });
  assert.deepEqual(back.tally.skillUseFrac, [0.5, 0.25]);
  assert.equal(back.runS, 0.1);
  assert.equal(back.stealthMin, 7);
  assert.equal(carryIn(carryOut(seatOn(new Map()).events.carry, 5), 2).swungAt, null, 'a time not set stays not set');
});

test('carries: a worker seats what the join brought and hands it back at the leave, keeping none; a join with none starts afresh', () => {
  const store = new Map();
  const old = seatOn(store);
  tallySwing(old, sword, 1_000);
  tallySwing(old, sword, 1_001);
  const data = carryOut(old.events.carry, 0);
  store.clear();
  assert.equal(carryJoin(store, WHO, data, 0), KEY);
  const seat = seatOn(store);
  tallySwing(seat, sword, 1_002);
  assert.equal(seat.events.uses.size, 0, 'the bucket the last seat spent, on another worker');
  const given = carryLeave(store, KEY, seat, 0);
  assert.equal(store.size, 0, 'the worker keeps none');
  assert.equal(given.swing.n < 1, true);
  store.set(KEY, old.events.carry);
  carryJoin(store, WHO, null, 0);
  assert.equal(seatOn(store).events.carry.swing.n, SWING_CREDIT_BANK, 'none starts afresh, whatever the worker kept');
  assert.equal(carryLeave(store, KEY, { events: null }, 0), null, 'a seat with no count hands back none');
});

test('carries: a seat that left is held by none of its carries, though a table keeps them; a newer seat keeps its own', () => {
  const table = new RoomTable({ onEvent: () => {} });
  const seat = seatOn(table.carries);
  const t = seat.events.tally;
  t._pupil = { mentor: 30 };
  t._mentor = { level: 30 };
  t._odometer = { h: 1, v: 0 };
  seatLeft(seat);
  assert.equal(t.seat, null, 'no seat, so no shadow or level');
  assert.deepEqual([t._pupil, t._mentor, t._odometer], [null, null, null]);
  assert.equal(table.carries.get(KEY), seat.events.carry, 'the table still keeps them');
  assert.equal(t.level, 1, 'read with no seat, they read nothing');
  const next = seatOn(table.carries);
  seatLeft(seat);
  assert.equal(next.events.tally.seat, next, "an older seat's leave lets go of nothing of a newer seat's");
  const unstood = seatOn(table.carries);
  unstood.left = true;
  unstood.roomKey = 'dungeon:m1';
  seatLeave(table, unstood, 0, () => {});
  assert.equal(unstood.events.tally.seat, null, 'a seat that never stood lets go too');
});

/** A pool of two stand-in workers that keep what they are posted, `[kind, id, payload]` each. */
function standIns(t, opts = {}) {
  const workers = [];
  const pool = createRoomPool({
    count: 2,
    log: () => {},
    reportMs: 1e9,
    onEvent: () => {},
    start: () => {
      const w = Object.assign(new EventEmitter(), { got: [], postMessage: (q) => { for (let i = 0; i < q.length; i += 3) w.got.push(q.slice(i, i + 3)); }, terminate: async () => {} });
      workers.push(w);
      return w;
    },
    ...opts,
  });
  t.after(() => pool.close());
  const ws = () => ({ closed: [], close(code, why) { this.closed.push([code, why]); } });
  const seat = (room) => pool.join({ ws: ws(), room, who: WHO, hello: { tok: 't' } });
  return { pool, workers, seat };
}
const kinds = (w) => w.got.map(([k]) => k);

test("carries: a join waits for its character's carries from the worker its last seat left, with its frames, then goes with them", async (t) => {
  const { pool, workers, seat } = standIns(t, { carryWaitMs: 60_000 });
  const first = seat(ROOMS[0]);
  await turn();
  const [kind, id, payload] = workers[0].got[0];
  assert.equal(kind, JOIN);
  assert.equal(payload.carry, null, 'a first seat starts afresh');
  first.leave();
  const next = seat(ROOMS[1]);
  next.frame('f1');
  next.lag(12);
  await turn();
  assert.deepEqual(kinds(workers[0]), [JOIN, LEAVE]);
  assert.deepEqual(workers[1].got, [], 'held while the last worker holds the carries');
  const data = { swing: { n: 0, at: 5 } };
  workers[0].emit('message', { q: [], logs: [], carries: [[id, KEY, data]] });
  await turn();
  assert.deepEqual(kinds(workers[1]), [JOIN, FRAME, LAG], 'then posted, its frames after it in their order');
  assert.deepEqual(workers[1].got[0][2].carry, data);
  assert.equal(workers[1].got[1][2], 'f1');
  assert.equal(pool.carryOf(KEY), data);
  const nextId = workers[1].got[0][1];
  next.leave();
  const gone = seat(ROOMS[0]);
  gone.frame('never');
  gone.leave();
  const last = seat(ROOMS[0]);
  workers[1].emit('message', { q: [], logs: [], carries: [[nextId, KEY, { swing: { n: 1, at: 9 } }]] });
  await turn();
  const posted = workers[0].got.slice(2);
  assert.deepEqual(kinds({ got: posted }), [JOIN], 'a join that left while it waited is never posted');
  assert.deepEqual(posted[0][2].carry, { swing: { n: 1, at: 9 } });
  last.leave();
});

test('carries: a worker that does not answer in carryWaitMs is let go, and what it hands back late is not read; a lost worker hands back nothing', async (t) => {
  const { pool, workers, seat } = standIns(t, { carryWaitMs: 40 });
  const first = seat(ROOMS[0]);
  await turn();
  const firstId = workers[0].got[0][1];
  first.leave();
  seat(ROOMS[1]);
  await turn();
  assert.deepEqual(workers[1].got, []);
  await new Promise((resolve) => setTimeout(resolve, 80));
  assert.deepEqual(kinds(workers[1]), [JOIN], 'gone on from what this thread kept');
  assert.equal(workers[1].got[0][2].carry, null);
  workers[0].emit('message', { q: [], logs: [], carries: [[firstId, KEY, { late: 1 }]] });
  assert.equal(pool.carryOf(KEY), null, 'late, not read');

  const other = standIns(t, { carryWaitMs: 60_000 });
  const a = other.seat(ROOMS[0]);
  await turn();
  a.leave();
  other.seat(ROOMS[1]);
  await turn();
  assert.deepEqual(other.workers[1].got, []);
  other.workers[0].emit('exit', 1);
  await turn();
  assert.deepEqual(kinds(other.workers[1]), [JOIN], 'the join goes on at once');
});

test('carries: through two real workers, a reseat goes on with the carries its last worker handed back, on the wall clock', async (t) => {
  const dir = mkdtempSync(join(tmpdir(), 'gs-carries-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const pool = createRoomPool({ count: 2, setup: { places: dir }, log: () => {}, reportMs: 1e9, onEvent: () => {} });
  t.after(() => pool.close());
  const until = async (ok) => {
    for (let i = 0; i < 1000 && !ok(); i++) await new Promise((resolve) => setTimeout(resolve, 10));
    assert.ok(ok());
  };
  const sit = async (room) => {
    let closed = false;
    const seat = pool.join({ ws: { close: () => (closed = true) }, room, who: WHO, hello: { tok: 't' } });
    // a room with no walls closes its seat; the socket's close leaves
    await until(() => closed);
    seat.leave();
  };
  await sit(ROOMS[0]);
  await until(() => pool.carryOf(KEY) !== null);
  const first = pool.carryOf(KEY);
  assert.ok(Math.abs(first.swing.at - Date.now()) < 120_000, 'the first worker\'s start, on the wall clock');
  await sit(ROOMS[1]);
  await until(() => pool.carryOf(KEY) !== first);
  assert.ok(Math.abs(pool.carryOf(KEY).swing.at - first.swing.at) < 1, 'the same time, through the other worker\'s clock');
});
