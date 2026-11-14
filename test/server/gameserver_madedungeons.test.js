// The dungeons the port makes on map ids of its own that the game server builds as their pages build them
// (game-server/src/madeDungeons.js): a spawned dungeon on a Bay pixel. The relay's test of such an id is arithmetic
// on the id alone (src/net/madeDungeonIds.js), held equal here to the world's own lanes; the server's location is
// the page's clone of the template the world's roll picks; an Elite dungeon stands three foes at each record, as its
// page stands them; and every room the relay leaves to the server is one the server builds.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { isSpawnBayId, spawnBayPixel, madeDungeonId, SPAWN_BAY_LANE } from '../../src/net/madeDungeonIds.js';
import { spawnedMapId, WORLD_SALT, spawnsDungeon, ELITE_FOE_MULTIPLIER } from '../../src/world/spawnedDungeons.js';
import { lairPlaceId } from '../../src/world/tamrielDungeons.js';
import { seaVaultRoomMapId } from '../../src/net/wire.js';
import { UNDERCROFT_MAP_ID } from '../../src/world/arena/arenaCity.js';
import { gsRunsLayout, gsDungeonRoom } from '../../server/src/gsDungeons.js';
import { roomKeyFor } from '../../src/net/online.js';
import { dungeonLocationFor, dungeonRoomSize } from '../../src/world/smallerDungeons.js';
import { collectDungeonEnemies, dungeonPlace } from '../../src/characters/dungeonEnemies.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { baySpawnAt, madeDungeonOf, spawnIndexOf } from '../../game-server/src/madeDungeons.js';
import { standElite } from '../../game-server/src/eliteStand.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** The relay's settings at the code's reach and at the beta's. */
const REACH = Object.freeze({ bay: { GAME_SERVER_FOES: 'wss://gs.example.test' }, all: { GAME_SERVER_FOES: 'wss://gs.example.test', GS_REACH: 'all' } });
let files = null;
const game = () => (files ??= loadGameFiles(ARENA2));
const keyOf = (loc, deps = { online: true }) => roomKeyFor({ mode: 'dungeon', mapId: loc.mapTableData.mapId, size: dungeonRoomSize(dungeonLocationFor(loc, deps)) });
/** The layout's records of a built level, as the server's foes and the page's build collect them. */
const recordsOf = (level) => collectDungeonEnemies(
  level.dungeon.blocks.map((b) => ({ markers: b.layout.markers, waterLevel: b.layout.waterLevel, originX: b.originX, originZ: b.originZ })),
  { ...dungeonPlace(level.location), dungeonType: level.location.mapTableData.dungeonType, playerLevel: 10, alternate: false });

test('made dungeons: a Bay spawn\'s id is the world\'s spawn lane over its pixel, and no other id the port makes is one', () => {
  assert.equal(SPAWN_BAY_LANE, WORLD_SALT, 'the lane is the world\'s one salt');
  for (const [px, py] of [[0, 0], [193, 60], [109, 156], [999, 499]]) {
    const id = spawnedMapId(WORLD_SALT, px, py);
    assert.equal(isSpawnBayId(id), true, `${px},${py}`);
    assert.deepEqual(spawnBayPixel(id), [px, py], `the id names its pixel ${px},${py}`);
  }
  const abyss = ((0x600 << 20) | 1234) >>> 0;
  for (const id of [spawnedMapId(WORLD_SALT, 2500, -1200), lairPlaceId(5), abyss, seaVaultRoomMapId(3, 4), UNDERCROFT_MAP_ID, 131233, 1548576, 0, -1, 1.5, 2 ** 40]) {
    assert.equal(madeDungeonId(id), false, String(id));
    assert.equal(spawnBayPixel(id), null, String(id));
  }
  // a curated block's tag names a spawn's drawn build at any size, but a MAPS.BSA dungeon's room only at its own size
  const spawn = spawnedMapId(WORLD_SALT, 193, 60);
  assert.deepEqual([`dungeon:m${spawn}.s.c2`, `dungeon:m${spawn}.m.c2`, 'dungeon:m22417712.c2', 'dungeon:m22417712.m.c2'].map(gsDungeonRoom), [true, true, true, false]);
});

test('made dungeons: the server\'s spawn is the page\'s clone of the template the world\'s roll picks', { skip }, () => {
  const { maps } = game();
  const farm = baySpawnAt(maps, 109, 156);
  assert.equal(farm.mapTableData.mapId, 1204685);
  assert.equal(farm.name, "Ruins of Old Cothba's Farm (109,156)", 'the template the field test of its foes reads (test/ai/nav/enhancedAI.test.js)');
  assert.deepEqual([farm.dungeon.blocks.length, farm.dungeon.blocks.find((b) => b.isStartingBlock)?.blockName], [10, 'W0000010.RDB']);
  assert.deepEqual([farm.regionIndex, farm.spawned, farm.elite], [maps.getRegionIndexAt(109, 156), true, false], 'dressed as where it stands');
  assert.deepEqual(madeDungeonOf({ maps }, 1204685), farm, 'and the id\'s location is the same');
  // a pixel where a location stands, and one where the roll stands no dungeon, have none
  const [stands] = [...spawnIndexOf(maps).index.keys()].filter((k) => spawnsDungeon(WORLD_SALT, ...k.split(',').map(Number)));
  assert.equal(baySpawnAt(maps, ...stands.split(',').map(Number)), null, `a location stands on ${stands}, though the roll there stands one`);
  let none = null;
  for (let px = 300; px < 400 && !none; px++) if (!spawnsDungeon(WORLD_SALT, px, 200)) none = px;
  assert.equal(baySpawnAt(maps, none, 200), null, 'no roll, no dungeon');
});

test('made dungeons: no MAPS.BSA id in the spawns\' lane names a spawn the world stands', { skip }, () => {
  const { maps } = game();
  const clashes = [];
  let lane = 0;
  for (let region = 0; region < maps.regionCount; region++) {
    for (const [id, index] of maps.getRegion(region)?.mapIdLookup ?? []) {
      const pixel = spawnBayPixel(id >>> 0);
      if (!pixel) continue;
      lane++;
      if (baySpawnAt(maps, pixel[0], pixel[1])) clashes.push([id >>> 0, maps.getLocation(region, index)?.name]);
    }
  }
  assert.equal(lane, 44, 'MAPS.BSA\'s ids in the lane, below the Bay\'s pixel ids');
  assert.deepEqual(clashes, [], 'the server finds a MAPS.BSA row first, so none may stand for a spawn');
});

test('made dungeons: an Elite spawn stands three foes at each record, the record first, as its page stands them', { skip }, () => {
  const level = dungeonLevel(game(), 'dungeon:m1108769.s');
  assert.ok(level, 'Elite Castle Ashham (193,60) is built');
  assert.equal(level.location.elite, true);
  const records = recordsOf(level);
  const stood = standElite(records.slice(), level.location, level.collider);
  assert.equal(stood.length, ELITE_FOE_MULTIPLIER * records.length);
  assert.equal(records.length, 30, 'the playtour\'s count (test/tooling/playtour_spawned.test.js)');
  records.forEach((r, k) => {
    assert.deepEqual(stood[k * ELITE_FOE_MULTIPLIER], { ...r, elite: true }, `record ${k} leads its copies, on its marker`);
    for (let c = 1; c < ELITE_FOE_MULTIPLIER; c++) {
      const copy = stood[k * ELITE_FOE_MULTIPLIER + c];
      assert.deepEqual([copy.mobileType, copy.elite, copy.y], [r.mobileType, true, r.y], `record ${k}'s copy ${c} is its foe`);
      assert.ok(Math.hypot(copy.x - r.x, copy.z - r.z) <= 1.5, `and stands by its marker: ${copy.x}, ${copy.z}`);
    }
  });
  const plain = dungeonLevel(game(), keyOf(baySpawnAt(game().maps, 109, 156)));
  const list = recordsOf(plain);
  assert.equal(standElite(list.slice(), plain.location, plain.collider).length, list.length, 'any other dungeon\'s list as it is');
});

test('made dungeons: every Bay spawn room the relay leaves to the server is one the server builds, curated blocks and all', { skip }, () => {
  const { maps } = game();
  const refused = [];
  let spawns = 0;
  let curated = 0;
  let elites = 0;
  for (let py = 40; py < 480; py += 37) for (let px = 20; px < 990; px += 41) {
    const loc = baySpawnAt(maps, px, py);
    if (!loc) continue;
    spawns++;
    const entered = keyOf(loc);
    if (/\.c\d+$/.test(entered)) curated++;
    if (loc.elite) elites++;
    // under the beta's reach the room a page enters is the server's; under either, each room the relay leaves to the
    // server, the one entered, the whole one a quest's place enters and an instance of it, is one the server builds
    if (!gsRunsLayout(REACH.all, entered)) refused.push(`${entered}: the relay keeps a seat`);
    const whole = keyOf(loc, { online: true, whole: true });
    for (const [reach, env] of Object.entries(REACH)) {
      for (const key of new Set([entered, whole, `${whole}.i0123456789abcdef.01234567`])) {
        if (gsRunsLayout(env, key) && dungeonLevel(game(), key, undefined, { reach })?.roomKey !== key) refused.push(`${key}: the server builds none at reach ${reach}`);
      }
    }
  }
  assert.ok(spawns >= 40 && curated > 0 && elites > 0, `a sample with curated and Elite spawns: ${spawns}, ${curated}, ${elites}`);
  assert.deepEqual(refused, []);
  const level = dungeonLevel(game(), 'dungeon:m1108650.m.c1');
  assert.equal(level.dungeon.blocks[1].name, 'NDLV0001.RDB', 'a curated block is laid from the port\'s own blocks');
  assert.ok(level.dungeon.blocks[1].layout.markers.length > 0, 'with its markers');
});
