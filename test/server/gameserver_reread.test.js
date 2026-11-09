// A seat reads its record again when its character's home asks (game-server/src/seatReread.js): the uses it counted on
// the old sheet go out first, what it counts while the read is out waits for the new sheet, and the ask reaches the
// seat from the home feed's answer through the main thread and the pool.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { EventEmitter } from 'node:events';
import { rereadSeat } from '../../game-server/src/seatReread.js';
import { openSeatEvents, tallyUse, sendUses, seatLeft } from '../../game-server/src/seatEvents.js';
import { CharacterSeats } from '../../game-server/src/rooms.js';
import { createRoomPool, workerOf, JOIN, REREAD, PUPIL_LOST, FORWARD_MS } from '../../game-server/src/pool.js';
import { stockSheet } from '../../game-server/src/character.js';
import { SKILLS } from '../../src/systems/skills.js';

const CI = `r${'d'.repeat(20)}`;
const N = '0123456789abcdef';
const L = SKILLS.LongBlade;

/** A sheet whose Long Blade stands at `long`. */
function sheetAt(long) {
  const sheet = stockSheet();
  sheet.skills = new Array(35).fill(20);
  sheet.skills[L] = long;
  return sheet;
}
/** A seat on its record, its events kept, and a seat source whose read waits until `answer` is called. */
function stood(long = 40) {
  const events = [];
  const logs = [];
  const seat = { account: 'acct', name: 'Ann', roomKey: 'dungeon:m1', ci: CI, sheet: sheetAt(long), sheetFrom: 'record', nonce: N, log: (l) => logs.push(l) };
  openSeatEvents(seat, (ev) => events.push(ev));
  const asked = [];
  let answer = () => {};
  const seatOf = {
    reread: (ci, nonce, account) => {
      asked.push([ci, nonce, account]);
      return new Promise((resolve) => (answer = resolve));
    },
  };
  return { seat, events, logs, asked, seatOf, answer: (read) => answer(read) };
}
const usesOf = (events) => events.filter((e) => e.k === 'use').map((e) => [e.u[L], e.w[L][0]]);

test('reread: the old sheet\'s uses go out before the read, those made meanwhile wait, and the new sheet weighs them', async () => {
  const { seat, events, asked, seatOf, answer } = stood(40);
  tallyUse(seat, L, 1, false, 1_000);
  const reading = rereadSeat(seat, N, { seatOf, clock: () => 2_000 });
  assert.deepEqual(asked, [[CI, N, 'acct']], 'its own character, nonce and account: a sealed read needs no token');
  assert.deepEqual(usesOf(events), [[1, 40]], 'sent at once, weighed at 40');
  assert.equal(tallyUse(seat, L, 1, false, 2_100), 0, 'a use while the read is out waits');
  const twice = rereadSeat(seat, N, { seatOf });
  assert.equal(asked.length, 1, 'one read at a time');
  assert.equal(await twice, false);
  const next = sheetAt(41);
  answer({ sheet: next, companions: ['wolf'] });
  assert.equal(await reading, true);
  assert.equal(seat.sheet, next);
  assert.deepEqual(seat.companions, ['wolf']);
  sendUses(seat, 3_000, true);
  assert.deepEqual(usesOf(events), [[1, 40], [1, 41]], 'the use made while it read is weighed on the new sheet');
  assert.ok(events[1].m >= events[0].m, 'and sent after');
});

test('reread: only the seat the home named, on its record, reads; the same save leaves its sheet, and a seat that leaves meanwhile says why its uses went', async () => {
  const one = stood();
  // a source that answers at once, so a refusal that asked anyway fails on what it asked
  const quick = { reread: (/** @type {any[]} */ ...a) => (one.asked.push(a), Promise.resolve(null)) };
  assert.equal(await rereadSeat(one.seat, 'fedcba9876543210', { seatOf: quick }), false, 'another seat\'s nonce');
  assert.equal(await rereadSeat(one.seat, N, { seatOf: {} }), false, 'a source that cannot read again');
  one.seat.sheetFrom = 'claim';
  assert.equal(await rereadSeat(one.seat, N, { seatOf: quick }), false, 'a seat on no record');
  assert.equal(await rereadSeat({ ...one.seat, events: null }, N, { seatOf: quick }), false, 'a seat with no realm character');
  assert.deepEqual(one.asked, []);
  const same = stood();
  const sheet = same.seat.sheet;
  const reading = rereadSeat(same.seat, N, { seatOf: same.seatOf });
  tallyUse(same.seat, L, 1, false, 10);
  same.answer({ sheet });
  assert.equal(await reading, false, 'the record kept: the sheet stays');
  assert.equal(same.seat.events.held.size, 0, 'and what waited is counted');
  const failed = stood();
  const lost = rereadSeat(failed.seat, N, { seatOf: failed.seatOf });
  failed.answer(null);
  assert.equal(await lost, false, 'a read that found nothing keeps the sheet');
  assert.equal(failed.seat.events.reading, false);
  const gone = stood();
  const leaving = rereadSeat(gone.seat, N, { seatOf: gone.seatOf });
  tallyUse(gone.seat, L, 1, false, 10);
  // as seats.js seatLeave leaves
  gone.seat.left = true;
  seatLeft(gone.seat);
  gone.answer({ sheet: sheetAt(50) });
  assert.equal(await leaving, false, 'a seat that left takes no sheet');
  assert.ok(gone.logs.some((l) => l.includes('uses held while its record was read again')), gone.logs.join('\n'));
});

test("reread: the home feed's ask, and its word that the home holds no pupil state, reach the character's seat by the main thread, and a pool posts each to the seat's worker", async (t) => {
  const characters = new CharacterSeats();
  const asked = [];
  const lost = [];
  characters.take(CI, { close: () => {} }, () => {}, (nonce) => asked.push(nonce), () => lost.push(CI));
  characters.reread(CI, N);
  characters.reread(`r${'e'.repeat(20)}`, N);
  characters.pupilLost(CI);
  characters.pupilLost(`r${'e'.repeat(20)}`);
  assert.deepEqual(asked, [N], 'its own seat, once; a character seated nowhere here hears nothing');
  assert.deepEqual(lost, [CI], 'the pupil state lost, the same');
  const workers = [];
  const pool = createRoomPool({
    count: 1,
    log: () => {},
    reportMs: 1e9,
    start: () => {
      const w = Object.assign(new EventEmitter(), { got: [], postMessage: (q) => { for (let i = 0; i < q.length; i += 3) w.got.push(q.slice(i, i + 3)); }, terminate: async () => {} });
      workers.push(w);
      return w;
    },
  });
  t.after(() => pool.close());
  assert.equal(workerOf('dungeon:m1', 1), 0);
  const seat = pool.join({ ws: { close: () => {} }, room: 'dungeon:m1', who: { s: 'acct', n: 'Ann', rc: 1, ci: CI }, hello: { tok: 't' } });
  seat.reread(N);
  seat.pupilLost();
  await new Promise((resolve) => setTimeout(resolve, FORWARD_MS + 10));
  const id = workers[0].got[0][1];
  assert.deepEqual(workers[0].got.map(([k, i, p]) => [k, i, k === REREAD ? p : null]), [[JOIN, id, null], [REREAD, id, N], [PUPIL_LOST, id, null]]);
  seat.leave();
  seat.reread(N);
  seat.pupilLost();
  await new Promise((resolve) => setTimeout(resolve, FORWARD_MS + 10));
  assert.equal(workers[0].got.filter(([k]) => k === REREAD || k === PUPIL_LOST).length, 2, 'a seat that left is asked nothing');
});
