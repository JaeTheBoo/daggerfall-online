// The relay's pass as the door into a room's fight (game-server/src/seatPassGate.js), on the seat itself: what holds
// a seat out, what lets it in, and what a pass leaves as it found it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { openPassGate, holdUnpassed } from '../../game-server/src/seatPassGate.js';

/** A seat as seatPlayer makes it: `rid` the hello's id, and a reader of passes that opens `good` alone. */
const seatOf = (rid, { keyed = true, unserved = undefined } = {}) => ({
  name: 'Tester', roomKey: 'dungeon:m123', rid, left: false, unserved, log: () => {},
  passOf: keyed ? async (/** @type {unknown} */ pass) => (pass === 'good' ? 'relay0001' : null) : null,
});
const clock = () => 1000;

test('pass gate: a seat whose hello opened no pass is held out at its welcome and let in by a pass that opens, not by one that does not', async () => {
  const lines = [];
  const seat = seatOf(null);
  openPassGate(seat, clock);
  holdUnpassed(seat, clock, (l) => lines.push(l));
  assert.equal(seat.unserved, true);
  assert.equal(lines.length, 1);
  assert.equal(await seat.passOf('forged'), null);
  assert.equal(seat.unserved, true, 'a pass that does not open lets it into nothing');
  assert.equal(await seat.passOf('good'), 'relay0001', 'the reader answers as it did');
  assert.equal(seat.unserved, false);
  holdUnpassed(seat, clock, (l) => lines.push(l));
  assert.equal(seat.unserved, false, 'a seat let in is not held again');
});

test('pass gate: a hello that opened a pass is never held, nor a seat on a server with no key; a pass that came before the welcome counts', async () => {
  const named = seatOf('relay0001');
  openPassGate(named, clock);
  holdUnpassed(named, clock, () => {});
  assert.equal(named.unserved, undefined);
  const open = seatOf(null, { keyed: false });
  openPassGate(open, clock);
  holdUnpassed(open, clock, () => {});
  assert.equal(open.unserved, undefined, 'no key: the client\'s word, as before');
  const early = seatOf(null);
  openPassGate(early, clock);
  await early.passOf('good');
  holdUnpassed(early, clock, () => {});
  assert.equal(early.unserved, undefined, 'its id frame beat its welcome');
});

test('pass gate: a seat held out for want of a health count stays out once its pass opens', async () => {
  const seat = seatOf(null, { unserved: true });
  openPassGate(seat, clock);
  holdUnpassed(seat, clock, () => {});
  await seat.passOf('good');
  assert.equal(seat.unserved, true);
  const gone = seatOf(null);
  openPassGate(gone, clock);
  holdUnpassed(gone, clock, () => {});
  gone.left = true;
  await gone.passOf('good');
  assert.equal(gone.unserved, true, 'a seat that left is let into nothing');
});
