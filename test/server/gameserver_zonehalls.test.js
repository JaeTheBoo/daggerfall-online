// Cyrodiil's elite halls on the game server: the relay leaves a hall's room to the server as it leaves every dungeon
// the server builds, and the server lays the page's own clone of the hall (src/world/zoneHallPlace.js). Its foes are
// the page's: each low tier swapped for its tier's high one, every foe but an ally wearing its tier, and its piles and
// bodies rolled at its tier's share. A hall's chest locks are keyed as the server keys them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { spawnedHallMapId, hallPixelOfMapId, isHallMapId, wdunHall, wdunHallOfRoom, WORLD_PIXEL_BOUND } from '../../src/net/wire.js';
import { madeDungeonId, isSpawnWorldId } from '../../src/net/madeDungeonIds.js';
import { gsRunsLayout } from '../../server/src/gsDungeons.js';
import { roomKeyFor } from '../../src/net/online.js';
import { onlineSizeOfId } from '../../src/world/dungeonSizeDraw.js';
import { dungeonLocationFor, dungeonRoomSize } from '../../src/world/smallerDungeons.js';
import { collectDungeonEnemies, dungeonPlace } from '../../src/characters/dungeonEnemies.js';
import { isMainStoryDungeon } from '../../src/world/dungeon/dungeonTextures.js';
import { WoodsFile } from '../../src/formats/woodsFile.js';
import { CYRODIIL_REGION } from '../../src/formats/mapsTables.js';
import { dungeonRespawnMsAt } from '../../src/systems/dungeon/dungeonRespawn.js';
import { cyrodiilMask } from '../../src/systems/wild/cyrodiilZone.js';
import { wildHallPicks, wildHallRingAt, wildHallKeeps, wildHallFoes } from '../../src/systems/wild/wildDungeons.js';
import { createZoneHalls } from '../../src/scenes/zoneHallsHost.js';
import { searchLockValue, searchableKind } from '../../src/systems/searchables.js';
import { refusesInstantDeath } from '../../src/systems/eliteFoes.js';
import { foeRankOf } from '../../src/characters/foeRank.js';
import { loadGameFiles, createLevelSource, boxLockOf } from '../../game-server/src/levels.js';
import { madeDungeonOf, pastTheBayRoom, spawnIndexOf, zoneHallAt } from '../../game-server/src/madeDungeons.js';
import { tamrielReady } from '../../game-server/src/serverTamriel.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { hallTier, askTier, hallLayoutFoes } from '../../game-server/src/tierFoes.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** The relay's settings at the code's own reach and at a realm's whole reach. */
const RELAY = Object.freeze({
  bay: { GAME_SERVER_FOES: 'wss://gs.example.test' },
  all: { GAME_SERVER_FOES: 'wss://gs.example.test', GS_REACH: 'all' },
  off: {},
});
/** A UTC day whose halls the tests walk. */
const DAY = 20444;
/** An instance's owner and epoch, as the relay spells them (net/instanceRoom.js). */
const INSTANCE_TAG = '.i0123456789abcdef.0000000a';
/** A chest's model (systems/searchables.js CHESTS): a lockable searchable. */
const CHEST_MODEL = 41811;
/** The tag of each size the online world draws a dungeon at (net/wire.js dungeonRoomTag). */
const SIZE_TAG = Object.freeze({ full: '', medium: '.m', small: '.s' });

let files = null;
const game = () => (files ??= loadGameFiles(ARENA2));
/** A hall's public room at the size the online world draws for its id, as the relay reads it. */
const drawnRoomOf = (/** @type {number} */ mapId) => `dungeon:m${mapId}${SIZE_TAG[onlineSizeOfId(mapId)]}`;
/** The room a page enters for a location at the online world's size. */
const enteredRoomOf = (/** @type {any} */ location) =>
  roomKeyFor({ mode: 'dungeon', mapId: location.mapTableData.mapId, size: dungeonRoomSize(dungeonLocationFor(location, { online: true })) });
/** A built level's layout records, as the page's build and the server's collect them. */
const recordsOf = (/** @type {any} */ level) => collectDungeonEnemies(
  level.dungeon.blocks.map((block) => ({ markers: block.layout.markers, waterLevel: block.layout.waterLevel, originX: block.originX, originZ: block.originZ })),
  { ...dungeonPlace(level.location), dungeonType: level.location.mapTableData.dungeonType, playerLevel: 20, alternate: false });

/** The page's hall host over the game's own files, its places none, its index the world's as its boot fills it. */
function pageHalls() {
  const woods = new WoodsFile();
  woods.load(game().bytes('WOODS.WLD'));
  return createZoneHalls({
    maps: game().maps, woods, places: { at: () => null }, locationIndex: new Map(spawnIndexOf(game().maps).index),
    isMainStory: isMainStoryDungeon, dayNow: () => DAY, indexMoved() {},
  });
}

test('a hall\'s map id names its world pixel, past the Bay and on it, and is a dungeon the server builds, its room one of the port\'s past the Bay (mutants: the halls\' lane unmade, its room unseen)', () => {
  for (const [x, y] of [[1546, 810], [0, 0], [999, 499], [-1, -1], [-WORLD_PIXEL_BOUND, -WORLD_PIXEL_BOUND], [WORLD_PIXEL_BOUND - 1, WORLD_PIXEL_BOUND - 1]]) {
    const mapId = spawnedHallMapId(x, y);
    assert.deepEqual(hallPixelOfMapId(mapId), [x, y], `${x},${y}`);
    assert.equal(madeDungeonId(mapId), true, `${x},${y}: the server builds it`);
    assert.equal(isSpawnWorldId(mapId), false, 'never a spawn\'s');
    for (const room of [`dungeon:m${mapId}`, `dungeon:m${mapId}.m`, `dungeon:m${mapId}${INSTANCE_TAG}`]) assert.equal(pastTheBayRoom(room), true, room);
    assert.equal(wdunHallOfRoom(`dungeon:m${mapId}`), wdunHall(`${x},${y}`), 'the hub reads its hall back from its room, where its own law takes the key');
  }
  for (const other of [0, 1, 1204364665, 0xefffffff, 2 ** 32, -1, 1.5]) assert.equal(hallPixelOfMapId(other), null, String(other));
  assert.equal(isHallMapId(spawnedHallMapId(1546, 810)), true);
});

test('the relay leaves a hall\'s drawn room to the game server, and its instance where the realm\'s reach holds whole dungeons; with no game server, its seat keeps it (mutant: the halls\' lane unmade)', () => {
  for (const [x, y] of [[1546, 810], [834, 1054], [2062, 1218], [1670, 574]]) {
    const mapId = spawnedHallMapId(x, y);
    const drawn = drawnRoomOf(mapId);
    assert.equal(gsRunsLayout(RELAY.bay, drawn), true, `${drawn}: the server's at any reach`);
    assert.equal(gsRunsLayout(RELAY.all, `dungeon:m${mapId}${INSTANCE_TAG}`), true, 'a player\'s own instance of it, laid whole');
    assert.equal(gsRunsLayout(RELAY.off, drawn), false, 'no game server: the seat runs it');
  }
});

test('the server reads a hall\'s tier on the cell it stands on, the ring the day\'s picks give it, and no hall off a cell\'s hall pixel or off the tiers', { skip }, async () => {
  assert.equal(zoneHallAt(game().maps, spawnedHallMapId(1546, 810)), null, 'no continent installed, no hall');
  assert.equal(await tamrielReady(game()), true, 'the continent stands from the game\'s files');
  const mask = cyrodiilMask();
  assert.ok(mask, 'Cyrodiil\'s tiers stand');
  let read = 0;
  for (const day of [DAY, DAY + 1, DAY + 9]) {
    for (const hall of wildHallPicks(mask, () => true, day)) {
      assert.equal(wildHallRingAt(mask, hall.x, hall.y), hall.ring, `${hall.key} on day ${day}`);
      assert.equal(wildHallRingAt(mask, hall.x + 1, hall.y), 0, `${hall.key}: the pixel beside it is no hall's`);
      read += 1;
    }
  }
  assert.equal(read, 84, 'three days of twenty-eight halls');
  assert.equal(wildHallRingAt(mask, 1401, -124), 0, 'a pixel of Skyrim, off the tiers');
  assert.equal(madeDungeonOf(game(), spawnedHallMapId(1401, -124)), null, 'no hall there for the server to lay');
  assert.equal(await createLevelSource(ARENA2, undefined, { reach: 'all', loaded: game() })(drawnRoomOf(spawnedHallMapId(1401, -124))), null, 'nor any room');
});

test('the server\'s hall is the page\'s own: the same clone of the same template on the same id, dressed as Cyrodiil, elite, its tier on it (mutant: the hall unbuilt)', { skip }, async () => {
  assert.equal(await tamrielReady(game()), true);
  const mask = cyrodiilMask();
  const page = pageHalls();
  const active = page.activeOf(mask);
  assert.equal(active.length, 28, 'the day\'s twenty-eight halls on the page\'s own ground');
  for (const hall of active.filter((_, i) => i % 4 === 0)) {
    const { wildHallDay, ...theirs } = page.standOf(mask, hall.x, hall.y);
    assert.equal(wildHallDay, DAY);
    const ours = madeDungeonOf(game(), spawnedHallMapId(hall.x, hall.y));
    assert.deepEqual(ours, theirs, hall.key);
    assert.deepEqual([ours.regionIndex, ours.elite, ours.wildHall, ours.name.startsWith('Elite ')], [CYRODIIL_REGION, true, { ring: hall.ring, key: hall.key }, true], hall.key);
    assert.equal(enteredRoomOf(ours), enteredRoomOf(theirs), 'the room its page enters');
  }
});

test('a hall\'s room on the server stands its tier\'s high foes, each wearing its tier, at an elite hall\'s respawn, its loot at its tier\'s share (mutants: no swap, no tier worn, plain respawn, plain loot)', { skip }, async () => {
  assert.equal(await tamrielReady(game()), true);
  const mask = cyrodiilMask();
  const halls = wildHallPicks(mask, () => true, DAY);
  const source = createLevelSource(ARENA2, undefined, { reach: 'all', loaded: game() });
  for (const ring of [1, 4]) {
    // the ring's first hall whose template lays a low tier, which its page swaps
    let found = null;
    for (const candidate of halls.filter((hall) => hall.ring === ring)) {
      const mapId = spawnedHallMapId(candidate.x, candidate.y);
      const room = enteredRoomOf(madeDungeonOf(game(), mapId));
      const level = await source(room);
      assert.equal(level?.roomKey, room, `${candidate.key}: the server builds the room its page enters`);
      const records = recordsOf(level);
      if (records.some((record) => !wildHallKeeps(record.mobileType))) {
        found = { hall: candidate, mapId, level, records };
        break;
      }
    }
    assert.ok(found, `a hall of tier ${ring} whose template lays low tiers`);
    const { hall, mapId, level, records } = found;
    assert.deepEqual(hallTier(level), { ring, ground: 'cyrodiil' });
    assert.deepEqual(hallLayoutFoes(records, level, mapId), wildHallFoes(records, ring, mapId), 'the page\'s swap, by the seed of the room\'s foes');
    assert.deepEqual(hallLayoutFoes(records, level, mapId + 1), wildHallFoes(records, ring, mapId + 1), 'another seed\'s');
    const foes = new RoomFoes({ level, log: () => {} });
    await foes.stand(20);
    assert.ok(foes.foes.length > 0, `${hall.key}: foes stand`);
    for (const foe of foes.foes) {
      assert.equal(wildHallKeeps(foe.t), true, `${hall.key}: species ${foe.t} is a high tier`);
      assert.deepEqual([foe.entity.wildFoe, foe.entity.wildRing], [true, ring], `${hall.key}: foe ${foe.i} wears its tier`);
      if (foeRankOf(foe.t) > 0) assert.equal(refusesInstantDeath(foe.entity, { kind: 'spell', whole: true }), true, `${hall.key}: a strong ${foe.t} takes no instant death`);
    }
    assert.equal(foes.respawnMs, dungeonRespawnMsAt(level.location, { wild: true }), 'an elite hall\'s respawn');
    assert.notEqual(foes.respawnMs, dungeonRespawnMsAt(level.location), 'never a plain dungeon\'s');
    assert.deepEqual([foes.loot.place.wild, foes.loot.place.ring], [true, ring], 'its piles and bodies at its tier\'s share');
    assert.deepEqual(askTier(level, null, {}), { ring, ground: 'cyrodiil' }, 'a foe asked in it wears its tier');
    assert.equal(askTier(level, null, { ally: true }), null, 'an ally stands as its maker made it');
  }
});

test('a hall\'s chest locks are keyed by its map id alone, as the server keys them; its searches keep its reset\'s epoch (mutant: the lock keyed by the epoch)', () => {
  const source = readFileSync(new URL('../../src/scenes/dungeonContext.js', import.meta.url), 'utf8');
  const declared = /\n {2}function searchLocationKey\([^)]*\) \{\n[\s\S]*?\n {2}\}\n/.exec(source);
  assert.ok(declared, 'dungeonContext.js declares searchLocationKey');
  const keyOf = (/** @type {any} */ dfLocation) => new Function('dfLocation', `${declared[0]} return searchLocationKey;`)(dfLocation);
  const mapId = spawnedHallMapId(1546, 810);
  const hall = keyOf({ mapTableData: { mapId }, wildEpoch: 3 });
  assert.deepEqual([hall(), hall(false)], [`d${mapId}e3`, `d${mapId}`]);
  assert.match(source, /sb\.lock = searchLockValue\(sb\.kind, searchLocationKey\(false\), sb\.key\)/, 'the lock reads the key without the epoch');
  // every chest of the hall's blocks, locked or not alike on the page and the server, where the epoch's key would differ
  let differed = 0;
  for (let position = 0; position < 200; position++) {
    const placement = { action: null, modelIdNum: CHEST_MODEL, position };
    const objectKey = `2:${position}`;
    assert.equal(searchLockValue(searchableKind(CHEST_MODEL), hall(false), objectKey), boxLockOf(placement, 2, mapId), objectKey);
    if (searchLockValue('chest', hall(), objectKey) !== boxLockOf(placement, 2, mapId)) differed += 1;
  }
  assert.ok(differed > 0, 'the epoch\'s key locks other chests than the server\'s');
});
