// @ts-check
// The day's dungeon rolls wired to the world (src/scenes/dungeonDayHost.js), on a real book over a fake clock and door:
// the lairs and spawned dungeons around the player asked for once a cell, a door waiting for its dungeon's roll and
// holding it inside, a save's roll held for its load, and each running quest's roll held while the quest keeps its site.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import {
  createDungeonDayHost,
  dayPixelKeysOf,
  rerollingPixelOf,
  questDayRolls,
  DAY_ROLL_ENTRY_WAIT_MS,
  SAVED_ROLL_HOLD_MS,
  SPAWN_ROLLS_REACH,
} from '../../src/scenes/dungeonDayHost.js';
import { DAY_ROLLS_GATHER_MS } from '../../src/net/dungeonDayBook.js';
import { DUNGEON_DAY_MS } from '../../src/world/dungeon/dungeonDayRoll.js';
import { LAIR_CELL, lairPlaceId, lairSite } from '../../src/world/tamrielDungeons.js';
import { spawnedMapId, WORLD_SALT } from '../../src/world/spawnedDungeons.js';
import { answerFor, bookOn, fakeClock, fakeDoor, lairRoll, spawnRoll, LAIRS, NOON, SPAWNS, SPAWN_PIXELS } from '../net/dungeonDayFakes.mjs';
import { hostText } from '../hostText.mjs';

const TODAY = Math.floor(NOON / DUNGEON_DAY_MS);
/** A dungeon of the Bay's own rows, which never rerolls. */
const BAY_DUNGEON = 1_234;

/** A lair's door hit as the exterior stood it: its map id and its site. @param {number} cell */
const lairHit = (cell) => {
  const site = lairSite(cell);
  return { dfLocation: { mapTableData: { mapId: lairPlaceId(cell) }, country: { dungeon: true, px: site.px, py: site.py } } };
};
/** A spawned dungeon's door hit as the exterior stood it. @param {number} id */
const spawnHit = (id) => ({ dfLocation: { mapTableData: { mapId: id }, spawned: true } });

/** The host over a real book, every dependency the test's to move. */
function world({ answer = answerFor(TODAY, () => 5) } = {}) {
  const clock = fakeClock();
  const door = fakeDoor(answer);
  const book = bookOn(clock, door);
  const state = { pixel: { x: 2000, y: -300 }, inside: /** @type {?string} */ (null), machine: /** @type {any} */ (null) };
  /** @type {Array<[number, number, number]>} */
  const nearAsks = [];
  /** @type {Array<[number, number, number]>} */
  const spawnAsks = [];
  const laidAt = new Map();
  const host = createDungeonDayHost({
    book,
    lairIdsNear: (px, py, reach) => {
      nearAsks.push([px, py, reach]);
      return LAIRS;
    },
    spawnIdsNear: (px, py, reach) => {
      spawnAsks.push([px, py, reach]);
      return SPAWNS;
    },
    locationAt: (px, py) => laidAt.get(`${px},${py}`) ?? null,
    playerPixel: () => state.pixel,
    insideKey: () => state.inside,
    questMachine: () => state.machine,
    nowMs: clock.nowMs,
    every: () => 0,
    stopEvery: () => {},
  });
  return { clock, door, book, state, nearAsks, spawnAsks, laidAt, host };
}

test('the pixel keys built again when rolls move are the lairs\' sites and the spawns\' own pixels; any other dungeon has none', () => {
  const site = lairSite(42);
  const spawn = spawnedMapId(WORLD_SALT, 2500, -1200);
  assert.deepEqual(rerollingPixelOf(spawn), [2500, -1200]);
  assert.equal(rerollingPixelOf(BAY_DUNGEON), null);
  assert.equal(rerollingPixelOf(spawnedMapId(WORLD_SALT, 200, 100)), null, 'a Bay spawn never rerolls');
  assert.deepEqual(dayPixelKeysOf([lairPlaceId(42), BAY_DUNGEON, spawn]), [`${site.px},${site.py}`, '2500,-1200']);
});

test('the lairs and spawns around the player are asked for in one ask, once each time the player comes into another cell', async () => {
  const { clock, door, state, nearAsks, spawnAsks, host } = world();
  host.tick();
  host.tick();
  assert.equal(nearAsks.length, 1, 'once a cell');
  const middle = (at) => Math.floor(at / LAIR_CELL) * LAIR_CELL + LAIR_CELL / 2;
  assert.deepEqual(spawnAsks, [[middle(state.pixel.x), middle(state.pixel.y), SPAWN_ROLLS_REACH]], 'the spawns round the cell\'s middle');
  assert.ok(SPAWN_ROLLS_REACH >= LAIR_CELL, 'the cells beside the player\'s are asked for too');
  await clock.advance(DAY_ROLLS_GATHER_MS);
  assert.deepEqual(door.asks, [[...LAIRS, ...SPAWNS]]);
  state.pixel = { x: state.pixel.x + LAIR_CELL, y: state.pixel.y };
  host.tick();
  assert.deepEqual([nearAsks.length, spawnAsks.length], [2, 2], 'the next cell asks again');
});

test('a lair\'s door waits for its roll, holds it while the player is inside, and hands the door the lair as the roll lays it', async () => {
  const { clock, book, state, laidAt, host } = world();
  const hit = lairHit(11);
  const laid = { mapTableData: { mapId: lairPlaceId(11) }, laid: 'from the roll' };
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

test('a spawn\'s door waits for its roll, holds it while the player is inside, and hands the door the spawn its pixel stands on that roll', async () => {
  const { clock, book, state, laidAt, host } = world();
  const [id] = SPAWNS;
  const hit = spawnHit(id);
  const laid = { mapTableData: { mapId: id }, laid: 'from the roll' };
  laidAt.set(SPAWN_PIXELS[0].join(','), laid);
  const entering = host.enter(hit);
  await clock.advance(DAY_ROLLS_GATHER_MS);
  assert.equal(await entering, true);
  assert.equal(hit.dfLocation, laid, 'the door enters the spawn its roll lays');
  state.inside = `dungeon:${id}`;
  await clock.advance(DUNGEON_DAY_MS);
  host.tick();
  assert.deepEqual(book.inForce(id), { day: TODAY, roll: spawnRoll(5) }, 'inside: the day it was entered on');
  const other = spawnHit(SPAWNS[1]);
  const stood = other.dfLocation;
  laidAt.set(SPAWN_PIXELS[1].join(','), { mapTableData: { mapId: BAY_DUNGEON } });
  const enteringOther = host.enter(other);
  await clock.advance(DAY_ROLL_ENTRY_WAIT_MS);
  assert.equal(await enteringOther, true);
  assert.equal(other.dfLocation, stood, 'a pixel that stands another place now leaves the door its own');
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

test('the world wires the rolls online only: rolls that move build their dungeons again, the door waits, a load holds its save\'s, and the save keeps the roll', () => {
  const world = hostText('src/scenes/world.js');
  assert.match(world, /const dungeonDayBook = params\.has\('online'\)\n\s*\? createDungeonDayBook\(/);
  assert.match(world, /onRolls: \(ids\) => \{ for \(const key of dayPixelKeysOf\(ids\)\) _sdLate\.add\(key\); \}/);
  assert.match(world, /\n\s*dungeonDayBook,\s*\/\/ a lair past the Bay laid from the day's roll in force/);
  assert.match(world, /createSpawnStand\(\{[^]*?\n\s*dungeonDayBook,\s*\/\/ a spawn past the Bay stood on another day's roll is laid again\n[^]*?\}\);/);
  assert.match(world, /spawnIdsNear, tvLocationAt, tvSpawnAt, tvSpawnGone \} = createSpawnGroundHost\(\{[^]*?\n\s*dungeonDayBook,\s*\/\/ a spawn past the Bay laid from the day's roll in force\n/);
  assert.match(world, /createDungeonDayHost\(\{ book: dungeonDayBook, lairIdsNear, spawnIdsNear, locationAt: _locationToBuild,/);
  assert.match(world, /wildDungeonGate: async \(hit, fromLoad\) => \(await wildDungeonGate\(hit, fromLoad\)\) && \(await \(dungeonDays\?\.enter\(hit\) \?\? true\)\),/);
  assert.match(world, /dungeonDays\?\.holdSaved\(extras\.dungeon\);[^\n]*\n\s*await _teleportToPixel\(pixel\.x, pixel\.y, null, \{ modEvent: 'load' \}\);/);
  assert.ok(world.indexOf('const dungeonDays = ') > world.indexOf('  const player = new PlayerMotor('), 'made below the bindings its tick reads');
  const modes = readFileSync(new URL('../../src/scenes/worldModes.js', import.meta.url), 'utf8');
  assert.match(modes, /\.\.\.\(dayRollOf\(dfLocation\) \? \{ dayRoll: dayRollOf\(dfLocation\) \} : \{\}\)/);
});
