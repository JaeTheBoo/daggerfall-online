// @ts-check
// The page's book of the day's dungeon rolls (src/net/dungeonDayBook.js) on a fake clock and a fake service door: asks
// gathered and cut to the service's bound, kept for their day and asked again when it turns, a failed ask waited out,
// a held roll kept over the day's turn, and a wait for a dungeon's roll answered or given up.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { DAY_ROLLS_GATHER_MS, DAY_ROLLS_RETRY_MS } from '../../src/net/dungeonDayBook.js';
import { DAY_ROLLS_ASK_MAX, DUNGEON_DAY_MS } from '../../src/world/dungeon/dungeonDayRoll.js';
import { lairPlaceId } from '../../src/world/tamrielDungeons.js';
import { ownSpawnEntryOf } from '../../src/world/dungeon/spawnOfDay.js';
import { LAIRS, NOON, SPAWNS, answerFor, bookOn, fakeClock, fakeDoor, lairRoll, spawnRoll } from './dungeonDayFakes.mjs';

test('asks are gathered, cut to the bound the service takes, and the host told which rolls came', async () => {
  const clock = fakeClock();
  const door = fakeDoor(answerFor(20_000));
  const told = [];
  const book = bookOn(clock, door, { onRolls: (ids) => told.push(...ids) });
  book.want([LAIRS[0]]);
  book.want([LAIRS[1], LAIRS[0], 1234]);
  assert.equal(book.rollOf(LAIRS[0]), null, 'nothing before the answer');
  await clock.advance(DAY_ROLLS_GATHER_MS);
  assert.deepEqual(door.asks, [[LAIRS[0], LAIRS[1]]], 'one ask, each lair once, the Bay id left out');
  assert.deepEqual(book.rollOf(LAIRS[1]), lairRoll(1));
  assert.deepEqual(book.entryOf(LAIRS[1]), { day: 20_000, roll: lairRoll(1) });
  assert.deepEqual(told, [LAIRS[0], LAIRS[1]]);
  const many = Array.from({ length: DAY_ROLLS_ASK_MAX + 6 }, (_, cell) => lairPlaceId(100 + cell));
  book.want(many);
  await clock.advance(DAY_ROLLS_GATHER_MS);
  assert.deepEqual(door.asks.slice(1).map((ids) => ids.length), [DAY_ROLLS_ASK_MAX, 6]);
  book.want(LAIRS.slice(0, 2));
  await clock.advance(DAY_ROLLS_GATHER_MS);
  assert.equal(door.asks.length, 3, 'a roll held for today is not asked again');
});

test('a refused ask, or one a service a day behind answers, waits; a service a day ahead turns the page at once', async () => {
  const clock = fakeClock();
  let answer = () => ({ ok: false, error: 'rate' });
  const door = fakeDoor((ids) => answer(ids));
  const book = bookOn(clock, door);
  book.want([LAIRS[0]]);
  await clock.advance(DAY_ROLLS_GATHER_MS);
  await clock.advance(DAY_ROLLS_RETRY_MS - 1);
  assert.equal(door.asks.length, 1, 'not before the wait');
  answer = answerFor(19_999);
  await clock.advance(1);
  assert.equal(door.asks.length, 2);
  assert.equal(book.rollOf(LAIRS[0]), null, "yesterday's roll is not kept for today");
  answer = answerFor(20_001);
  await clock.advance(DAY_ROLLS_RETRY_MS);
  assert.equal(book.day(), 20_001, "the service's day is the law's");
  assert.deepEqual(book.rollOf(LAIRS[0]), lairRoll(1));
});

test("the day's turn drops today's rolls, tells the host, and asks them again; a held roll stays", async () => {
  const clock = fakeClock();
  let day = 20_000;
  const door = fakeDoor((ids) => answerFor(day, () => day)(ids));
  const told = [];
  const book = bookOn(clock, door, { onRolls: (ids) => told.push(...ids) });
  book.want(LAIRS);
  await clock.advance(DAY_ROLLS_GATHER_MS);
  assert.ok(book.hold(LAIRS[2], book.entryOf(LAIRS[2]), 'quest-1'));
  told.length = 0;
  day = 20_001;
  await clock.advance(DUNGEON_DAY_MS / 2 + 1);
  assert.equal(book.day(), 20_001);
  assert.deepEqual(told.slice(0, 2), [LAIRS[0], LAIRS[1]], 'the held lair is not told: its roll in force did not move');
  await clock.advance(DAY_ROLLS_GATHER_MS);
  assert.deepEqual(book.rollOf(LAIRS[0]), lairRoll(20_001));
  assert.deepEqual(book.entryOf(LAIRS[2]), { day: 20_000, roll: lairRoll(20_000) }, "the quest keeps yesterday's");
  book.release(LAIRS[2], 'quest-1');
  assert.deepEqual(book.entryOf(LAIRS[2]), { day: 20_001, roll: lairRoll(20_001) });
  assert.ok(clock.pending() >= 1, "the next day's turn is armed");
});

test("holds: a roll that is not the dungeon's is refused; holders let go one at a time; the host told of a change", () => {
  const clock = fakeClock();
  const told = [];
  const book = bookOn(clock, fakeDoor(answerFor(20_000)), { onRolls: (ids) => told.push(...ids) });
  assert.equal(book.hold(LAIRS[0], { day: 19_990, roll: { elite: true, size: 'full', richness: 'normal', layoutSeed: 3 } }, 'save'), false);
  assert.equal(book.hold(LAIRS[0], { day: 1.5, roll: lairRoll(3) }, 'save'), false);
  assert.ok(book.hold(LAIRS[0], { day: 19_990, roll: lairRoll(3) }, 'save'));
  assert.ok(book.hold(LAIRS[0], { day: 19_995, roll: lairRoll(4) }, 'inside'));
  assert.deepEqual(book.rollOf(LAIRS[0]), lairRoll(3), 'the first held is in force');
  book.release(LAIRS[0], 'save');
  assert.deepEqual(book.rollOf(LAIRS[0]), lairRoll(4));
  book.release(LAIRS[0], 'inside');
  assert.equal(book.rollOf(LAIRS[0]), null);
  assert.deepEqual(book.inForce(LAIRS[0]), { day: 20_000, roll: null }, "none come yet: the map id's own layout");
  assert.equal(book.inForce(1234), null, 'a dungeon that does not reroll keeps nothing');
  assert.ok(book.hold(LAIRS[0], { day: 20_000, roll: null }, 'quest-2'), "the map id's own layout held");
  assert.equal(book.hold(1234, { day: 20_000, roll: null }, 'quest-2'), false);
  book.want([LAIRS[0]]);
  book.release(LAIRS[0], 'quest-2');
  assert.deepEqual(told, [LAIRS[0], LAIRS[0], LAIRS[0]], 'a held map-id layout moves nothing the host stands');
  book.stop();
  assert.equal(clock.pending(), 0);
});

test("a wait for a dungeon's roll is answered when it comes, and given up when it does not", async () => {
  const clock = fakeClock();
  let answer = answerFor(20_000);
  const book = bookOn(clock, fakeDoor((ids) => answer(ids)));
  assert.equal(await book.ready(1234, 1000), null, 'a dungeon that does not reroll waits for nothing');
  const coming = book.ready(LAIRS[0], 5000);
  await clock.advance(0);
  assert.deepEqual(await coming, { day: 20_000, roll: lairRoll(1) });
  assert.deepEqual(await book.ready(LAIRS[0], 5000), { day: 20_000, roll: lairRoll(1) }, 'held now: at once');
  answer = () => ({ ok: false, error: 'offline' });
  const lost = book.ready(LAIRS[1], 5000);
  await clock.advance(5000);
  assert.equal(await lost, null);
});

test("a spawned dungeon no roll has come for stands on its own, one object, until one comes; the host is told only of a change", async () => {
  const clock = fakeClock();
  const told = [];
  const door = fakeDoor(answerFor(20_000));
  const book = bookOn(clock, door, { onRolls: (ids) => told.push(...ids) });
  const [spawn] = SPAWNS;
  const own = book.inForce(spawn);
  assert.deepEqual(own, ownSpawnEntryOf(spawn));
  assert.equal(book.inForce(spawn), own, 'the same object, so what is laid on it is kept');
  assert.equal(book.rollOf(spawn), own.roll);
  assert.equal(book.entryOf(spawn), null, 'none has come');
  assert.ok(book.hold(spawn, own, 'inside'), 'held as any roll is');
  assert.deepEqual(told, [], 'entered on the roll it stood on: nothing to stand again');
  book.release(spawn, 'inside');
  assert.deepEqual(told, [], 'and left so');
  await clock.advance(DAY_ROLLS_GATHER_MS);
  assert.deepEqual(book.inForce(spawn), { day: 20_000, roll: spawnRoll(1) }, "the day's, asked for as it was let go");
  assert.deepEqual(told, [spawn]);
  assert.ok(book.hold(spawn, { day: 20_000, roll: null }, 'quest-1'), 'a record from before the rolls');
  assert.equal(book.rollOf(spawn), null, "the clone it was made in, not the spawn's own roll");
  assert.deepEqual(told, [spawn, spawn]);
  book.stop();
});

test("a page turns its day at its own moment past midnight, not at midnight", async () => {
  const clock = fakeClock();
  const turnMs = 5 * 60_000;
  const book = bookOn(clock, fakeDoor(answerFor(20_000)), { turnMs });
  await clock.advance(DUNGEON_DAY_MS / 2 + 1);
  assert.equal(book.day(), 20_000, 'past midnight, before its moment');
  await clock.advance(turnMs);
  assert.equal(book.day(), 20_001);
});
