// @ts-check
// A spawned dungeon past the Bay rerolled for a day (src/world/dungeon/spawnOfDay.js), as the game server lays it: the
// spawn its page lays from the same roll, in a day's room of its own, built from the roll the server reads and from
// none without one. A spawn on its own roll is worked out by the server, which asks nobody. The clone from before the
// rolls keeps its room.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { spawnedMapId, spawnsDungeon, WORLD_SALT } from '../../src/world/spawnedDungeons.js';
import { ownSpawnEntryOf, spawnCloneOn, OWN_ROLL_DAY } from '../../src/world/dungeon/spawnOfDay.js';
import { rollSpawnDay, rolledDayOf, DEFAULT_DAY_ODDS, HUGE_DAY_SIZE } from '../../src/world/dungeon/dungeonDayRoll.js';
import { gsRunsLayout } from '../../server/src/gsDungeons.js';
import { roomKeyFor } from '../../src/net/online.js';
import { dungeonLocationFor, dungeonRoomSize } from '../../src/world/smallerDungeons.js';
import { loadGameFiles, createLevelSource } from '../../game-server/src/levels.js';
import { madeDungeonOf, spawnIndexOf, worldSpawnAt } from '../../game-server/src/madeDungeons.js';
import { tamrielReady } from '../../game-server/src/serverTamriel.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { seededRng } from '../../src/systems/wind/wind.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** The relay's settings at the beta's reach. */
const REACH_ALL = Object.freeze({ GAME_SERVER_FOES: 'wss://gs.example.test', GS_REACH: 'all' });
/** The first day the spawns' rolls here are laid for. */
const DAY = 20437;
/** The spawns laid here: one of them huge and Elite, the most a spawn can hold. */
const SPAWNS_LAID = 8;
const HUGE_STEP = 3;
/** @type {any} */
let files = null;
const game = () => (files ??= loadGameFiles(ARENA2));
/** The room a page enters a location by, its day's tag with it. @param {any} loc */
const keyOf = (loc) =>
  roomKeyFor({ mode: 'dungeon', mapId: loc.mapTableData.mapId, size: dungeonRoomSize(dungeonLocationFor(loc, { online: true })), day: rolledDayOf(loc) });

test("spawns: a day's room is laid from the roll its page laid it from and keyed by its day; the server builds that spawn from the roll it reads, and none without one", { skip, timeout: 300_000 }, async () => {
  assert.equal(await tamrielReady(game()), true, 'the continent stands from the game\'s files');
  const { templates } = spawnIndexOf(game().maps);
  const pixels = [];
  for (let py = -800; py < 1500 && pixels.length < SPAWNS_LAID; py += 37) for (let px = -1200; px < 3500 && pixels.length < SPAWNS_LAID; px += 53) {
    if (!inBay(px, py) && spawnsDungeon(WORLD_SALT, px, py) && worldSpawnAt(game().maps, px, py)) pixels.push([px, py]);
  }
  assert.equal(pixels.length, SPAWNS_LAID, 'spawns to lay');
  const random = seededRng(17);
  let moved = 0, elites = 0;
  for (const [step, [px, py]] of pixels.entries()) {
    const id = spawnedMapId(WORLD_SALT, px, py), day = DAY + step;
    const drawn = rollSpawnDay(DEFAULT_DAY_ODDS, random);
    assert.ok(drawn);
    const roll = step === HUGE_STEP ? { ...drawn, elite: true, size: HUGE_DAY_SIZE } : drawn;
    const own = worldSpawnAt(game().maps, px, py);
    const ours = worldSpawnAt(game().maps, px, py, { day, roll });
    const where = { regionIndex: own.regionIndex, regionName: own.regionName, politic: own.politic, climate: own.climate };
    assert.deepEqual(ours, spawnCloneOn(templates, { salt: WORLD_SALT, px, py, where, dayRoll: { day, roll } }), `${px},${py}: the page's spawn of the day`);
    assert.deepEqual(madeDungeonOf(game(), id, { day, roll }), ours, 'by its id');
    assert.equal(ours.elite, roll.elite);
    if (roll.elite) elites++;
    if (JSON.stringify(ours.dungeon.blocks) !== JSON.stringify(own.dungeon.blocks) || ours.name !== own.name) moved++;
    const key = keyOf(ours);
    assert.ok(key.endsWith(`.d${day}`), key);
    assert.ok(gsRunsLayout(REACH_ALL, key), `${key} is the server's`);
    /** @type {Array<[number, number]>} */
    const asks = [];
    const dayRolls = { rollOf: async (/** @type {number} */ askedId, /** @type {number} */ askedDay) => (asks.push([askedId, askedDay]), askedId === id && askedDay === day ? roll : null) };
    const level = await createLevelSource(ARENA2, undefined, { reach: 'all', loaded: game(), dayRolls })(key);
    assert.equal(level?.roomKey, key, `${key} built`);
    assert.deepEqual(level.location.dungeon.blocks, dungeonLocationFor(ours, { online: true }).dungeon.blocks, 'the day\'s plan');
    assert.equal(level.location.elite, roll.elite, 'Elite as the roll says');
    assert.deepEqual(asks, [[id, day]], 'its roll read once');
    assert.equal(await createLevelSource(ARENA2, undefined, { reach: 'all', loaded: game() })(key), null, 'no reader: no level');
    const unread = { rollOf: async () => null };
    assert.equal(await createLevelSource(ARENA2, undefined, { reach: 'all', loaded: game(), dayRolls: unread })(key), null, 'no roll kept: no level');
    assert.equal((await createLevelSource(ARENA2, undefined, { reach: 'all', loaded: game(), dayRolls: unread })(keyOf(own)))?.roomKey, keyOf(own), 'the map id\'s own spawn is built as ever');
  }
  assert.ok(moved >= 6 && elites > 0, `the rolls lay their own spawns: ${moved} moved, ${elites} Elite`);
});

test("spawns: one on its own roll stands in a room of its own, which the server builds with no roll read, and lays no Bay dungeon's plan", { skip, timeout: 300_000 }, async () => {
  assert.equal(await tamrielReady(game()), true);
  const planOf = (/** @type {any[]} */ blocks) => JSON.stringify(blocks.map((block) => [block.x, block.z, block.blockName]));
  const { index, templates } = spawnIndexOf(game().maps);
  const bay = [...index.values()].filter((loc) => loc.hasDungeon);
  const bayPlans = new Set(bay.map((loc) => planOf(loc.dungeon.blocks)));
  const refuses = { rollOf: async () => assert.fail('the service is not asked') };
  const build = createLevelSource(ARENA2, undefined, { reach: 'all', loaded: game(), dayRolls: refuses });
  const unread = createLevelSource(ARENA2, undefined, { reach: 'all', loaded: game() });
  let laid = 0;
  for (let py = -800; py < 1500 && laid < SPAWNS_LAID; py += 41) for (let px = -1200; px < 3500 && laid < SPAWNS_LAID; px += 59) {
    const clone = !inBay(px, py) && spawnsDungeon(WORLD_SALT, px, py) ? worldSpawnAt(game().maps, px, py) : null;
    if (!clone) continue;
    laid++;
    const id = spawnedMapId(WORLD_SALT, px, py);
    const entry = ownSpawnEntryOf(id);
    const where = { regionIndex: clone.regionIndex, regionName: clone.regionName, politic: clone.politic, climate: clone.climate };
    const page = spawnCloneOn(templates, { salt: WORLD_SALT, px, py, where, dayRoll: entry });
    const key = keyOf(page);
    assert.ok(key.startsWith(`dungeon:m${id}.`) && key.endsWith(`.d${OWN_ROLL_DAY}`), key);
    assert.ok(gsRunsLayout(REACH_ALL, key), `${key} is the server's`);
    for (const source of [build, unread]) {
      const level = await source(key);
      assert.equal(level?.roomKey, key, `${key} built`);
      assert.deepEqual([level.location.name, level.location.elite], [page.name, clone.elite], 'as its page names it, Elite as it was');
      assert.deepEqual(level.location.dungeon.blocks, dungeonLocationFor(page, { online: true }).dungeon.blocks, 'the plan its page laid');
    }
    assert.ok(bayPlans.has(planOf(clone.dungeon.blocks)) && !bayPlans.has(planOf(page.dungeon.blocks)), `${page.name}: the clone is a Bay dungeon's, its own roll's is not`);
    assert.notEqual(keyOf(clone), key, 'the clone has a room apart');
    assert.equal((await unread(keyOf(clone)))?.roomKey, keyOf(clone), 'and the server still builds it');
  }
  assert.equal(laid, SPAWNS_LAID, 'spawns to lay');
});
