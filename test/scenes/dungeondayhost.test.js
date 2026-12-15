// @ts-check
// The day's dungeon rolls wired to the world (src/scenes/dungeonDayHost.js), on a real book over a fake clock and door:
// the lairs around the player asked for once a cell, a lair's door waiting for its roll and holding it inside, a save's
// roll held for its load, and each running quest's roll held while the quest keeps its site.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import {
  createDungeonDayHost,
  lairPixelKeysOf,
  questDayRolls,
  DAY_ROLL_ENTRY_WAIT_MS,
  SAVED_ROLL_HOLD_MS,
} from '../../src/scenes/dungeonDayHost.js';
import { DAY_ROLLS_GATHER_MS } from '../../src/net/dungeonDayBook.js';
import { DUNGEON_DAY_MS } from '../../src/world/dungeon/dungeonDayRoll.js';
import { LAIR_CELL, lairPlaceId, lairSite } from '../../src/world/tamrielDungeons.js';
import { answerFor, bookOn, fakeClock, fakeDoor, lairRoll, LAIRS, NOON } from '../net/dungeonDayFakes.mjs';
import { hostText } from '../hostText.mjs';

const TODAY = Math.floor(NOON / DUNGEON_DAY_MS);
/** A dungeon of the Bay's own rows, which never rerolls. */
const BAY_DUNGEON = 1_234;

/** A lair's door hit as the exterior stood it: its map id and its site. @param {number} cell */
const lairHit = (cell) => {
  const site = lairSite(cell);
  return { dfLocation: { mapTableData: { mapId: lairPlaceId(cell) }, country: { dungeon: true, px: site.px, py: site.py } } };
};

/** The host over a real book, every dependency the test's to move. */
function world({ answer = answerFor(TODAY, () => 5) } = {}) {
  const clock = fakeClock();
  const door = fakeDoor(answer);
  const book = bookOn(clock, door);
  const state = { pixel: { x: 2000, y: -300 }, inside: /** @type {?string} */ (null), machine: /** @type {any} */ (null) };
  /** @type {Array<[number, number, number]>} */
  const nearAsks = [];
  const laidAt = new Map();
  const host = createDungeonDayHost({
    book,
    lairIdsNear: (px, py, reach) => {
      nearAsks.push([px, py, reach]);
      return LAIRS;
    },
    lairLocationAt: (px, py) => laidAt.get(`${px},${py}`) ?? null,
    playerPixel: () => state.pixel,
    insideKey: () => state.inside,
    questMachine: () => state.machine,
    nowMs: clock.nowMs,
    every: () => 0,
    stopEvery: () => {},
  });
  return { clock, door, book, state, nearAsks, laidAt, host };
}

test('the pixel keys built again when rolls move are the lairs\' sites; any other dungeon has none', () => {
  const site = lairSite(42);
  assert.deepEqual(lairPixelKeysOf([lairPlaceId(42), BAY_DUNGEON]), [`${site.px},${site.py}`]);
});

test('the lairs around the player are asked for once each time the player comes into another cell', async () => {
  const { clock, door, state, nearAsks, host } = world();
  host.tick();
  host.tick();
  assert.equal(nearAsks.length, 1, 'once a cell');
  await clock.advance(DAY_ROLLS_GATHER_MS);
  assert.deepEqual(door.asks, [LAIRS]);
  state.pixel = { x: state.pixel.x + LAIR_CELL, y: state.pixel.y };
  host.tick();
  assert.equal(nearAsks.length, 2, 'the next cell asks again');
});

test('a lair\'s door waits for its roll, holds it while the player is inside, and hands the door the lair as the roll lays it', async () => {
  const { clock, book, state, laidAt, host } = world();
  const hit = lairHit(11);
  const laid = { laid: 'from the roll' };
  laidAt.set(`${hit.dfLocation.country.px},${hit.dfLocation.country.py}`, laid);
  const entering = host.enter(hit);
  await clock.advance(DAY_ROLLS_GATHER_MS);
  assert.equal(await entering, true);
  assert.equal(hit.dfLocation, laid, 'the door enters the lair its roll lays');
  state.inside = `dungeon:${lairPlaceId(11)}`;
  await clock.advance(DUNGEON_DAY_MS);
  host.tick();
  assert.deepEqual(book.inForce(lairPlaceId(11)), { day: TODAY, roll: lairRoll(5) }, 'inside: the day it was entered on');
  state.inside = null;
  host.tick();
  assert.deepEqual(book.inForce(lairPlaceId(11)), { day: TODAY + 1, roll: null }, 'out: today\'s, asked for again');
});

test('a door whose roll does not come enters on the map id\'s own layout, and a dungeon that never rerolls is let through untouched', async () => {
  const { clock, book, host } = world({ answer: () => ({ ok: false, error: 'down', status: 503 }) });
  const hit = lairHit(12);
  const stood = hit.dfLocation;
  const entering = host.enter(hit);
  await clock.advance(DAY_ROLL_ENTRY_WAIT_MS);
  assert.equal(await entering, true);
  assert.equal(hit.dfLocation, stood, 'no lair laid again: the one standing');
  assert.deepEqual(book.inForce(lairPlaceId(12)), { day: TODAY, roll: null });
  const bay = { dfLocation: { mapTableData: { mapId: BAY_DUNGEON }, country: null } };
  assert.equal(await host.enter(bay), true);
});

test('a load holds the roll its save kept, or the map id\'s own layout for a save made before rolls, until it is inside or the wait is past', async () => {
  const { clock, book, state, host } = world();
  host.holdSaved({ pixel: { x: 1, y: 2 }, mapId: lairPlaceId(12) });
  book.want([lairPlaceId(12)]);
  await clock.advance(DAY_ROLLS_GATHER_MS);
  assert.deepEqual(book.inForce(lairPlaceId(12)), { day: TODAY, roll: null }, 'the layout the save was made on, over today\'s roll');
  host.holdSaved({ pixel: { x: 1, y: 2 }, mapId: BAY_DUNGEON });
  assert.equal(book.inForce(BAY_DUNGEON), null, 'a dungeon that never rerolls holds nothing');
  const kept = { day: TODAY - 3, roll: lairRoll(9) };
  host.holdSaved({ pixel: { x: 1, y: 2 }, mapId: lairPlaceId(11), dayRoll: kept });
  assert.deepEqual(book.inForce(lairPlaceId(11)), kept);
  await clock.advance(DAY_ROLLS_GATHER_MS);
  assert.deepEqual(book.inForce(lairPlaceId(12)), { day: TODAY, roll: lairRoll(5) }, 'one save at a time: the last load\'s, the other asked for today\'s');
  state.inside = `dungeon:${lairPlaceId(11)}`;
  await clock.advance(SAVED_ROLL_HOLD_MS + 1);
  host.tick();
  assert.deepEqual(book.inForce(lairPlaceId(11)), kept, 'held while the player is in it');
  state.inside = null;
  host.tick();
  assert.deepEqual(book.inForce(lairPlaceId(11)), { day: TODAY, roll: null }, 'let go once out of it');
});

test('each running quest holds the roll its dungeon site was chosen on, and lets go of it when its site is gone', () => {
  const { book, state, host } = world();
  const kept = { day: TODAY - 1, roll: lairRoll(3) };
  const quest = { getPlace: () => ({ siteDetails: { dayRoll: kept } }) };
  state.machine = {
    siteLinks: [
      { questUID: 7, placeSymbol: { name: '_dungeon_' }, mapId: lairPlaceId(13) },
      { questUID: 8, placeSymbol: { name: '_bay_' }, mapId: BAY_DUNGEON },
    ],
    getQuest: () => quest,
  };
  assert.deepEqual(questDayRolls(state.machine), [{ holder: 'quest:7:_dungeon_', mapId: lairPlaceId(13), dayRoll: kept }]);
  host.tick();
  assert.deepEqual(book.inForce(lairPlaceId(13)), kept);
  state.machine = { siteLinks: [], getQuest: () => null };
  host.tick();
  assert.deepEqual(book.inForce(lairPlaceId(13)), { day: TODAY, roll: null });
});

test('the world wires the rolls online only: rolls that move build their lairs again, the door waits, a load holds its save\'s, and the save keeps the roll', () => {
  const world = hostText('src/scenes/world.js');
  assert.match(world, /const dungeonDayBook = params\.has\('online'\)\n\s*\? createDungeonDayBook\(/);
  assert.match(world, /onRolls: \(ids\) => \{ for \(const key of lairPixelKeysOf\(ids\)\) _sdLate\.add\(key\); \}/);
  assert.match(world, /\n\s*dungeonDayBook,\s*\/\/ a lair past the Bay laid from the day's roll in force/);
  assert.match(world, /wildDungeonGate: async \(hit, fromLoad\) => \(await wildDungeonGate\(hit, fromLoad\)\) && \(await \(dungeonDays\?\.enter\(hit\) \?\? true\)\),/);
  assert.match(world, /dungeonDays\?\.holdSaved\(extras\.dungeon\);[^\n]*\n\s*await _teleportToPixel\(pixel\.x, pixel\.y, null, \{ modEvent: 'load' \}\);/);
  assert.ok(world.indexOf('const dungeonDays = ') > world.indexOf('  const player = new PlayerMotor('), 'made below the bindings its tick reads');
  const modes = readFileSync(new URL('../../src/scenes/worldModes.js', import.meta.url), 'utf8');
  assert.match(modes, /\.\.\.\(dfLocation\.country\?\.dayRoll \? \{ dayRoll: dfLocation\.country\.dayRoll \} : \{\}\)/);
});
