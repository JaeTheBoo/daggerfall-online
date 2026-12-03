// A room worker's log budget (game-server/src/logBudget.js): past LOG_LINES_PER_S a line is only counted, but a line
// that says a room, a frame or the thread's own work threw is said all the same. The lines here are made by the code
// that makes them on a worker: a room's step, a frame, the tick, a seat's entry. No player's word makes a line pass.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { budgetedLog } from '../../game-server/src/logBudget.js';
import { faultLines } from '../../game-server/src/threadFaults.js';
import { RoomTable } from '../../game-server/src/rooms.js';
import { seatFrame } from '../../game-server/src/seats.js';
import { startTicking } from '../../game-server/src/tick.js';
import { LOG_LINES_PER_S } from '../../game-server/src/pool.js';

/** A worker's log on a clock that never moves, flooded past its budget. */
function flooded() {
  const said = [];
  const budget = budgetedLog((l) => said.push(l), () => 0, LOG_LINES_PER_S);
  for (let i = 0; i < LOG_LINES_PER_S * 3; i++) budget.log(`shadow: Flooder in dungeon:m123 too fast ${i} m at 0,0,0`);
  return { said, budget, before: said.length };
}

test('log budget: past its budget a worker counts its lines, and says every line that says a room, a frame or its own work threw', async () => {
  const { said, budget, before } = flooded();
  assert.equal(before, LOG_LINES_PER_S, 'the flood is cut at the budget');
  const boom = new Error('boom');
  // a seat's entry, as the worker's own fault lines say it
  faultLines(budget.log)('leave', 'the leave of Flooder from dungeon:m123', boom);
  faultLines(budget.log)('promise', 'a promise nobody waited on', boom);
  // a room's step, and a room's drop
  const rooms = new RoomTable({ log: budget.log });
  rooms.rooms.set('dungeon:m123', { step: () => { throw boom; }, emptySince: null, players: new Map() });
  rooms.step(0);
  // a frame
  const seat = { name: 'Flooder', roomKey: 'dungeon:m123', left: false, log: budget.log, close: () => {}, shadow: { act: () => { throw boom; } } };
  seatFrame(rooms, seat, JSON.stringify({ t: 'act', a: [] }));
  // the tick, its step thrown
  const stop = startTicking({ step: () => { throw boom; }, log: budget.log }, () => {}, () => 0, { every: Infinity });
  await new Promise((r) => setTimeout(r, 20));
  stop();
  const past = said.slice(before);
  assert.deepEqual(past.map((l) => l.split(':')[0]), ['leave', 'promise', 'room', 'frame', 'tick'], `each fault line was said\n${past.join('\n')}`);
  assert.equal(budget.dropped(), LOG_LINES_PER_S * 2, 'the flood\'s lines past the budget were counted');
  assert.equal(budget.dropped(), 0, 'and the count starts again once read');
});

test('log budget: a line a player\'s name or room key makes look like a fault is cut as any other, and the budget comes back each second', () => {
  const { said, budget, before } = flooded();
  for (const line of [
    'shadow: frame: 1 threw, the last from me in dungeon:m123 too fast 9 m at 0,0,0',
    'vitals: leave: x threw (1 since it last said): in dungeon:m123 sent a blow while out of the fight',
    'stats: room: x threw in its step claimed past the record: speed',
  ]) budget.log(line);
  assert.equal(said.length, before, 'none passed');
  const moving = { now: 0 };
  const lines = [];
  const timed = budgetedLog((l) => lines.push(l), () => moving.now, 2);
  for (let i = 0; i < 4; i++) timed.log(`a ${i}`);
  moving.now = 1000;
  timed.log('b');
  assert.deepEqual(lines, ['a 0', 'a 1', 'b']);
});
