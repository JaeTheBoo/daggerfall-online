// @ts-check
// The day's dungeon rolls wired to the world (src/scenes/dungeonDayHost.js), on a real book over a fake clock and door:
// the lairs and spawned dungeons around the player asked for once a cell and the lairs found once each find, a door
// waiting for its dungeon's roll and holding it inside, a save's roll held for its load and an anchor's for its Recall,
// and the roll of each running quest and of each of the family's fallen held while the quest keeps its site and the
// remains lie.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import {
  createDungeonDayHost,
  dayPixelKeysOf,
  rerollingPixelOf,
  questDayRolls,
  remainsDayRolls,
  DAY_ROLL_ENTRY_WAIT_MS,
  SAVED_ROLL_HOLD_MS,
  SPAWN_ROLLS_REACH,
} from '../../src/scenes/dungeonDayHost.js';
import { DAY_ROLLS_GATHER_MS } from '../../src/net/dungeonDayBook.js';
import { DUNGEON_DAY_MS } from '../../src/world/dungeon/dungeonDayRoll.js';
import { LAIR_CELL, lairPlaceId, lairSite } from '../../src/world/tamrielDungeons.js';
import { countryPlaceId } from '../../src/world/tamrielCountry.js';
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

/** A quest machine whose one running quest has these resources. @param {any[]} resources @param {object} [quest] */
const machineOn = (resources, quest = {}) => ({
  quests: new Map([[7, { uid: 7, resources: new Map(resources.map((resource) => [resource.symbol.name, resource])), ...quest }]]),
});
/** A quest's Place at a dungeon. @param {string} name @param {number} mapId @param {any} [dayRoll] */
const dungeonPlace = (name, mapId, dayRoll) => ({ isPlace: true, symbol: { name }, siteDetails: { mapId, ...(dayRoll ? { dayRoll } : {}) } });

/** The host over a real book, every dependency the test's to move. */
function world({ answer = answerFor(TODAY, () => 5) } = {}) {
  const clock = fakeClock();
  const door = fakeDoor(answer);
  const book = bookOn(clock, door);
  const state = { pixel: { x: 2000, y: -300 }, inside: /** @type {?string} */ (null), machine: /** @type {any} */ (null), remains: /** @type {any[]} */ ([]),
    found: /** @type {number[]} */ ([]), foundGeneration: 0 };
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
    remains: () => state.remains,
    foundPlaces: () => state.found.map((mapId) => ({ mapId })),
    foundGeneration: () => state.foundGeneration,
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

test('every lair the player has found is asked for, however far, once each time the found places move, so the map names it as the day does', async () => {
  const { clock, door, book, state, host } = world();
  const [far, later] = [lairPlaceId(90_000), lairPlaceId(90_001)];
  state.found = [far, SPAWNS[0] + 1, countryPlaceId(5)];
  host.tick();
  await clock.advance(DAY_ROLLS_GATHER_MS);
  assert.deepEqual(door.asks, [[...LAIRS, ...SPAWNS, far]], 'the lair alone: no spawn, no countryside place');
  assert.deepEqual(book.rollOf(far), lairRoll(5));
  state.found.push(later);
  host.tick();
  await clock.advance(DAY_ROLLS_GATHER_MS);
  assert.equal(door.asks.length, 1, 'the found places have not moved: not read again');
  state.foundGeneration += 1;
  host.tick();
  await clock.advance(DAY_ROLLS_GATHER_MS);
  assert.deepEqual(door.asks[1], [later], 'one more found: it alone is asked for');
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

test('a dungeon still building as the host ticks keeps the roll it was entered on, over the day\'s turn too; an entry that never stands lets go', async () => {
  const { clock, book, state, host } = world();
  const [id] = SPAWNS;
  const entering = host.enter(spawnHit(id));
  await clock.advance(DAY_ROLLS_GATHER_MS);
  await entering;
  host.tick();
  assert.deepEqual(book.entryOf(id), { day: TODAY, roll: spawnRoll(5) });
  await clock.advance(DUNGEON_DAY_MS / 2);
  assert.deepEqual(book.inForce(id), { day: TODAY, roll: spawnRoll(5) }, 'the day turned while it built: still held');
  state.inside = `dungeon:${id}`;
  host.tick();
  state.inside = null;
  host.tick();
  assert.notEqual(book.inForce(id)?.day, TODAY, 'been in and out: let go');
  const [, other] = SPAWNS;
  const refused = host.enter(spawnHit(other));
  await clock.advance(DAY_ROLL_ENTRY_WAIT_MS);
  await refused;
  const stood = book.inForce(other);
  host.tick();
  assert.equal(book.hold(other, { day: TODAY - 1, roll: spawnRoll(9) }, 'quest'), true);
  assert.deepEqual(book.inForce(other), stood, 'the entry holds before the quest');
  await clock.advance(SAVED_ROLL_HOLD_MS + 1);
  host.tick();
  assert.deepEqual(book.inForce(other), { day: TODAY - 1, roll: spawnRoll(9) }, 'never stood in: let go after the wait');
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

test('each running quest holds the roll its dungeon site was chosen on from its start, with nothing placed there yet, and lets go of it when the quest ends or is set aside', () => {
  const { book, state, host } = world();
  const kept = { day: TODAY - 1, roll: lairRoll(3) };
  const lair = lairPlaceId(13);
  const resources = [
    dungeonPlace('_dungeon_', lair, kept),
    dungeonPlace('_bay_', BAY_DUNGEON),
    { isPlace: true, symbol: { name: '_unchosen_' }, siteDetails: null },
    { isPlace: false, symbol: { name: '_foe_' } },
  ];
  state.machine = machineOn(resources);
  assert.deepEqual(questDayRolls(state.machine), [{ holder: 'quest:7:_dungeon_', mapId: lair, dayRoll: kept }]);
  host.tick();
  assert.deepEqual(book.inForce(lair), kept);
  for (const over of [{ questTombstoned: true }, { shelvedAt: 1 }]) assert.deepEqual(questDayRolls(machineOn(resources, over)), [], Object.keys(over)[0]);
  assert.deepEqual(questDayRolls(null), [], 'no machine yet');
  state.machine = machineOn(resources, { questTombstoned: true });
  host.tick();
  assert.deepEqual(book.inForce(lair), { day: TODAY, roll: null });
});

test('a quest whose site kept no roll, from before them or from before its dungeon\'s came, holds the map id\'s own layout its markers stand on', async () => {
  const { clock, book, state, host } = world();
  const lair = lairPlaceId(13);
  state.machine = machineOn([dungeonPlace('_dungeon_', lair)]);
  assert.deepEqual(questDayRolls(state.machine), [{ holder: 'quest:7:_dungeon_', mapId: lair, dayRoll: null }]);
  host.tick();
  await clock.advance(DAY_ROLLS_GATHER_MS);
  assert.deepEqual(book.inForce(lair), { day: TODAY, roll: null }, 'over today\'s roll');
});

/** Where one of the fallen lies (scenes/world.js legacyHere): the dungeon's key, and the roll it was laid from. */
const remainsIn = (id, mapId, dayRoll) => ({ line: 'fam', id, place: { mapId, dungeon: { key: `dungeon:${mapId}`, size: 'full', ...(dayRoll ? { dayRoll } : {}) } } });

test('the remains of the fallen hold the layout they fell in over the days that follow, until they are taken', async () => {
  const { clock, book, state, host } = world();
  const [lair, oldLair, spawn] = [lairPlaceId(12), lairPlaceId(13), SPAWNS[0]];
  const fell = { day: TODAY - 2, roll: lairRoll(4) };
  const fellInSpawn = { day: TODAY - 1, roll: spawnRoll(6) };
  state.remains = [
    remainsIn('r1', lair, fell),
    remainsIn('r2', oldLair),
    remainsIn('r3', spawn, fellInSpawn),
    remainsIn('r4', BAY_DUNGEON),
    { line: 'fam', id: 'r5', place: { mapId: lairPlaceId(11), mode: 'exterior', dungeon: null } },
  ];
  assert.deepEqual(remainsDayRolls(state.remains), [
    { holder: 'remains:fam:r1', mapId: lair, dayRoll: fell },
    { holder: 'remains:fam:r2', mapId: oldLair, dayRoll: null },
    { holder: 'remains:fam:r3', mapId: spawn, dayRoll: fellInSpawn },
  ], 'a Bay dungeon and a fall outdoors hold none');
  host.tick();
  await clock.advance(DAY_ROLLS_GATHER_MS);
  assert.deepEqual(book.inForce(lair), fell);
  assert.deepEqual(book.inForce(spawn), fellInSpawn);
  assert.deepEqual(book.inForce(oldLair), { day: TODAY, roll: null }, 'one who fell before the rolls lies in the map id\'s own layout');
  await clock.advance(DUNGEON_DAY_MS);
  host.tick();
  assert.deepEqual(book.inForce(lair), fell, 'the day turned: theirs still');
  state.remains = state.remains.slice(1);
  host.tick();
  assert.notDeepEqual(book.inForce(lair), fell, 'taken: the dungeon is the day\'s again');
  assert.deepEqual(book.inForce(spawn), fellInSpawn, 'the others lie there yet');
});

test('a row from before its dungeon\'s key was kept names the dungeon by its map id', () => {
  const row = { line: 'fam', id: 'r1', place: { mapId: lairPlaceId(12), dungeon: { regionIndex: 1, locationIndex: -1 } } };
  assert.deepEqual(remainsDayRolls([row]), [{ holder: 'remains:fam:r1', mapId: lairPlaceId(12), dayRoll: null }]);
});

test('a Recall holds the roll its anchor was set on, over the one the player came in on, until the player is out of the dungeon again', async () => {
  const { clock, book, state, laidAt, host } = world();
  const hit = lairHit(42);
  const lair = lairPlaceId(42);
  const site = lairSite(42);
  laidAt.set(`${site.px},${site.py}`, hit.dfLocation);
  book.want([lair]);
  await clock.advance(DAY_ROLLS_GATHER_MS);
  await host.enter(hit);
  state.inside = `dungeon:${lair}`;
  host.tick();
  const set = { day: TODAY - 1, roll: lairRoll(8) };
  const anchor = { pixel: { x: site.px, y: site.py }, insideDungeon: true, dungeon: { whole: true, dayRoll: set } };
  state.inside = null;   // the Recall leaves the dungeon first
  host.holdAnchor(anchor);
  assert.deepEqual(book.inForce(lair), set);
  await host.enter(hit);
  state.inside = `dungeon:${lair}`;
  await clock.advance(SAVED_ROLL_HOLD_MS + 1);
  host.tick();
  assert.deepEqual(book.inForce(lair), set, 'held inside');
  state.inside = null;
  host.tick();
  assert.deepEqual(book.inForce(lair), { day: TODAY, roll: lairRoll(5) }, 'out of it: the day\'s');
  host.holdAnchor({ ...anchor, dungeon: { whole: true } });
  assert.deepEqual(book.inForce(lair), { day: TODAY, roll: null }, 'an anchor from before the rolls: the map id\'s own layout');
  host.holdAnchor({ ...anchor, pixel: { x: 1, y: 2 } });
  assert.equal(book.inForce(BAY_DUNGEON), null, 'a pixel with no dungeon that rerolls holds nothing');
});

test('the world wires the rolls online only: rolls that move build their dungeons again, the door waits, a load holds its save\'s, and the save keeps the roll', () => {
  const world = hostText('src/scenes/world.js');
  assert.match(world, /const dayRollDoor = params\.has\('online'\) \? accountDungeonDays\(\{[^\n]*\}\) : benchDungeonDays\(params\);/, 'offline, a dungeon pack\'s bench alone (dungeonPackBench.js), which answers null without `?pack=`');
  assert.match(world, /const dungeonDayBook = dayRollDoor\n\s*\? createDungeonDayBook\(\{ door: dayRollDoor,/);
  assert.match(world, /onRolls: \(ids\) => \{ for \(const key of dayPixelKeysOf\(ids\)\) _sdLate\.add\(key\); \}/);
  assert.match(world, /\n\s*dungeonDayBook,\s*\/\/ a lair past the Bay laid from the day's roll in force/);
  assert.match(world, /createSpawnStand\(\{[^]*?\n\s*dungeonDayBook,\s*\/\/ a spawn past the Bay stood on another day's roll is laid again\n[^]*?\}\);/);
  assert.match(world, /spawnIdsNear, tvLocationAt, tvSpawnAt, tvSpawnGone \} = createSpawnGroundHost\(\{[^]*?\n\s*dungeonDayBook,\s*\/\/ a spawn past the Bay laid from the day's roll in force\n/);
  assert.match(world, /createDungeonDayHost\(\{ book: dungeonDayBook, lairIdsNear, spawnIdsNear, locationAt: _locationToBuild,/);
  assert.match(world, /wildDungeonGate: async \(hit, fromLoad\) => \(await wildDungeonGate\(hit, fromLoad\)\) && \(await \(dungeonDays\?\.enter\(hit\) \?\? true\)\),/);
  assert.match(world, /dungeonDays\?\.holdSaved\(extras\.dungeon\);[^\n]*\n\s*await _teleportToPixel\(pixel\.x, pixel\.y, null, \{ modEvent: 'load' \}\);/);
  assert.ok(world.indexOf('const dungeonDays = ') > world.indexOf('  const player = new PlayerMotor('), 'made below the bindings its tick reads');
  assert.match(world, /questMachine: \(\) => questBridge\?\.machine \?\? null, remains: \(\) => legacyHost\?\.remainsWhere\(\) \?\? \[\] \}\) : null;/, 'the fallen\'s rolls held with the quests\'');
  const modes = readFileSync(new URL('../../src/scenes/worldModes.js', import.meta.url), 'utf8');
  assert.match(modes, /\.\.\.\(dayRollOf\(dfLocation\) \? \{ dayRoll: dayRollOf\(dfLocation\) \} : \{\}\)/);
});
