// The dungeons the port makes on map ids of its own that the game server builds as their pages build them
// (game-server/src/madeDungeons.js): a spawned dungeon on a Bay pixel and a capital's castle. The relay's test of such an id is arithmetic
// on the id alone (src/net/madeDungeonIds.js), held equal here to the world's own lanes; the server's location is
// the page's clone of the template the world's roll picks; an Elite dungeon stands three foes at each record, as its
// page stands them; and every room the relay leaves to the server is one the server builds.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { isSpawnBayId, spawnBayPixel, madeDungeonId, SPAWN_BAY_LANE, CASTLE_CAPITALS, capitalOfCastleId, madeDungeonWhole, isSpawnWorldId, SPAWN_WORLD_STEPS } from '../../src/net/madeDungeonIds.js';
import { CAPITALS, capitalPlaceId, capitalCentrePixel, capitalSpan, ownBlockOf, synthesizeCapitalLocation } from '../../src/world/tamrielCapitals.js';
import { CAPITAL_CASTLE_HALLS, CASTLE_BLOCKS, capitalCastleDungeon, castleBlockOf } from '../../src/world/capitalCastles.js';
import { PROVINCE_CASTLE_MAP_IDS } from '../../src/net/instanceRoom.js';
import { regionOfTheatre, CYRODIIL_REGION } from '../../src/formats/mapsTables.js';
import { THEATRE_KEYS } from '../../src/world/worldWide/worldGrid.js';
import { REGION_NAMES, CLIMATES, getWorldClimateSettings } from '../../src/formats/mapsFile.js';
import { dungeonRespawnMsAt } from '../../src/systems/dungeon/dungeonRespawn.js';
import { spawnedMapId, WORLD_SALT, spawnsDungeon, ELITE_FOE_MULTIPLIER, pickTemplate, synthesizeDungeonLocation, isEliteSpawn } from '../../src/world/spawnedDungeons.js';
import { lairPlaceId } from '../../src/world/tamrielDungeons.js';
import { seaVaultRoomMapId, spawnedHallMapId } from '../../src/net/wire.js';
import { UNDERCROFT_MAP_ID } from '../../src/world/arena/arenaCity.js';
import { gsRunsLayout, gsDungeonRoom } from '../../server/src/gsDungeons.js';
import { roomKeyFor } from '../../src/net/online.js';
import { dungeonLocationFor, dungeonRoomSize } from '../../src/world/smallerDungeons.js';
import { collectDungeonEnemies, dungeonPlace } from '../../src/characters/dungeonEnemies.js';
import { loadGameFiles, dungeonLevel, createLevelSource } from '../../game-server/src/levels.js';
import { baySpawnAt, madeDungeonOf, spawnIndexOf, worldSpawnAt, pastTheBayRoom, pastTheBayMaps } from '../../game-server/src/madeDungeons.js';
import { tamrielTrace } from '../../src/world/tamriel/tamrielLand.js';
import { reliefStands } from '../../src/world/tamriel/tamrielRelief.js';
import { tamrielReady } from '../../game-server/src/serverTamriel.js';
import { judgePlaceFiles, composeMaps } from '../../game-server/src/judgePlaces.js';
import { SPAWN_WORLD_LANE, ABYSS_WORLD_LANE, WORLD_LANE_RUN, worldLaneMapId, worldLaneOf, worldLanePixel } from '../../src/world/worldWide/worldLanes.js';
import { countryPlaceId } from '../../src/world/tamrielCountry.js';
import { tamrielFit, inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { inEther, ETHER_BOX } from '../../src/world/ethericSea.js';
import { standElite } from '../../game-server/src/eliteStand.js';
import { stoodAsPage } from './pageLayout.mjs';
import { RoomFoes } from '../../game-server/src/foes.js';
import { cyrodiilMask } from '../../src/systems/wild/cyrodiilZone.js';
import { wildInside } from '../../src/systems/wild/wildMask.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** The relay's settings at the code's reach and at the beta's. */
const REACH = Object.freeze({ bay: { GAME_SERVER_FOES: 'wss://gs.example.test' }, all: { GAME_SERVER_FOES: 'wss://gs.example.test', GS_REACH: 'all' } });
let files = null;
const game = () => (files ??= loadGameFiles(ARENA2));
const keyOf = (loc, deps = { online: true }) => roomKeyFor({ mode: 'dungeon', mapId: loc.mapTableData.mapId, size: dungeonRoomSize(dungeonLocationFor(loc, deps)) });
/** A block's objects by their place and, a flat, its faction: what a castle's port copy keeps and re-seats. */
const courtOf = (blk) => (blk?.rdbBlock?.objectRootList ?? []).flatMap((g) => g.rdbObjects ?? [])
  .map((o) => [o.position, o.resources?.flatResource?.factionOrMobileId ?? null]);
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
  assert.deepEqual([madeDungeonId(abyss), spawnBayPixel(abyss)], [true, null], 'an abyss the port makes is no spawn');
  for (const id of [seaVaultRoomMapId(3, 4), 131233, 1548576, 0, -1, 1.5, 2 ** 40]) {
    assert.equal(madeDungeonId(id), false, String(id));
    assert.equal(spawnBayPixel(id), null, String(id));
  }
  // a curated block's tag names a spawn's drawn build at any size, but a MAPS.BSA dungeon's room only at its own size
  const spawn = spawnedMapId(WORLD_SALT, 193, 60);
  assert.deepEqual([`dungeon:m${spawn}.s.c2`, `dungeon:m${spawn}.m.c2`, 'dungeon:m22417712.c2', 'dungeon:m22417712.m.c2'].map(gsDungeonRoom), [true, true, true, false]);
});

test('made dungeons: a capital\'s castle is its centre\'s id, and its one room is the dungeon whole', () => {
  assert.equal(CASTLE_CAPITALS, CAPITAL_CASTLE_HALLS.length);
  assert.equal(CASTLE_CAPITALS, CAPITALS.length, 'every capital a castle');
  for (let k = 0; k < CAPITALS.length; k++) {
    const id = capitalPlaceId(k, 0);
    assert.deepEqual([capitalOfCastleId(id), madeDungeonId(id), madeDungeonWhole(id)], [k, true, true], CAPITALS[k].key);
    assert.deepEqual([`dungeon:m${id}`, `dungeon:m${id}.m`, `dungeon:m${id}.s`, `dungeon:m${id}.c1`].map(gsDungeonRoom), [true, false, false, false], CAPITALS[k].key);
  }
  assert.ok(PROVINCE_CASTLE_MAP_IDS.every((id) => capitalOfCastleId(id) != null), 'the guilds\' castles among them');
  for (const id of [capitalPlaceId(0, 1), capitalPlaceId(CAPITALS.length, 0), lairPlaceId(5), spawnedMapId(WORLD_SALT, 193, 60)]) assert.equal(capitalOfCastleId(id), null, String(id));
  assert.equal(madeDungeonWhole(spawnedMapId(WORLD_SALT, 193, 60)), false, 'a spawn is drawn to the world\'s size');
});

test('made dungeons: the server\'s castle is the page\'s clone in all its room reads, and the server builds it', { skip }, () => {
  const { maps } = game();
  // world/worldWide/ww7_castles.test.js's fixture: a town row, every plan's kinds two blocks each, one house a block
  const base = { name: 'Base', regionIndex: 1, mapTableData: { mapId: 5, locationType: 0, dungeonType: 0 }, exterior: { exteriorData: { blockNames: ['X'], width: 1, height: 1 }, buildings: [] }, climate: { worldClimate: 230 }, hasDungeon: false, dungeon: null };
  const planOf = (cap) => cap.plan ?? Array.from({ length: capitalSpan(cap) ** 2 }, (_, s) => cap.slicePlan(s)).flat();
  const kinds = [...new Set(CAPITALS.flatMap((cap) => planOf(cap).flat().filter((c) => c !== 'L' && c !== 'G' && c !== 'O' && !ownBlockOf(cap, c))))];
  const names = new Map(kinds.map((c) => [c, [`${c}AA00.RMB`, `${c}AA01.RMB`]]));
  const fh = { rmbBlock: { fldHeader: { numBlockDataRecords: 1, buildingDataList: [{ buildingType: 9, factionId: 0, quality: 5 }] } } };
  for (let k = 0; k < CAPITALS.length; k++) {
    const cap = CAPITALS[k];
    const { px, py } = capitalCentrePixel(k);
    // the page's clone, with the region its host names (scenes/tamrielPlacesHost.js capitalCloneOf)
    const regionIndex = regionOfTheatre(THEATRE_KEYS.indexOf(cap.province));
    const page = synthesizeCapitalLocation({ cap, k }, { base, names, blockOf: (nm) => (nm.startsWith('TES') ? null : fh), px, py, where: { regionIndex, regionName: REGION_NAMES[regionIndex], politic: 128 + regionIndex, climate: base.climate } });
    const ours = madeDungeonOf({ maps }, capitalPlaceId(k, 0));
    const reads = (loc) => [loc.name, loc.hasDungeon, loc.dungeon, loc.regionIndex, loc.politic, loc.mapTableData.mapId, loc.mapTableData.dungeonType, loc.capital.k, loc.capital.s, keyOf(loc), keyOf(loc, { online: true, whole: true }), dungeonRespawnMsAt(loc)];
    assert.deepEqual(reads(ours), reads(page), cap.key);
    const level = dungeonLevel(game(), `dungeon:m${capitalPlaceId(k, 0)}`);
    assert.ok(level, `the server builds ${cap.key}'s castle`);
    assert.equal(level.dungeon.blocks[0].name, capitalCastleDungeon(k, 0).blocks[0].blockName, 'from its halls\' port copies');
    // each hall the page's port copy: its court re-seated and its quest markers gone, as the page's door holds it
    for (const b of level.dungeon.blocks.filter((x) => CASTLE_BLOCKS.some((c) => c.name === x.name))) {
      const copy = CASTLE_BLOCKS.find((c) => c.name === b.name);
      assert.deepEqual(courtOf(b.dfBlock), courtOf(castleBlockOf(game().blocks.getBlockByName(copy.from), copy)), `${cap.key}'s ${b.name}`);
      assert.notDeepEqual(courtOf(b.dfBlock), courtOf(game().blocks.getBlockByName(copy.from)), `${b.name} is no Bay palace block`);
    }
    assert.ok(recordsOf(level).filter((r) => r.reaction === 'hostile').length > 0, 'with foes that fight');
    for (const [reach, env] of Object.entries(REACH)) {
      for (const key of [`dungeon:m${capitalPlaceId(k, 0)}`, `dungeon:m${capitalPlaceId(k, 0)}.i0123456789abcdef.01234567`]) {
        if (gsRunsLayout(env, key)) assert.equal(dungeonLevel(game(), key, undefined, { reach })?.roomKey, key, `${key} at reach ${reach}`);
      }
    }
  }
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

test('made dungeons: an Elite spawn\'s room stands three kinds at each marker, as its page\'s list has them', { skip }, async () => {
  const LEVEL = 20;
  const level = dungeonLevel(game(), 'dungeon:m1108769.s');
  const foes = new RoomFoes({ level, log: () => {} });
  await foes.stand(LEVEL);
  const laid = collectDungeonEnemies(
    level.dungeon.blocks.map((b) => ({ markers: b.layout.markers, waterLevel: b.layout.waterLevel, originX: b.originX, originZ: b.originZ })),
    { ...dungeonPlace(level.location), dungeonType: level.location.mapTableData.dungeonType, playerLevel: LEVEL, alternate: false },
  );
  const page = stoodAsPage(standElite(laid, level.location, level.collider), level.location, LEVEL);
  assert.deepEqual(foes.foes.map((foe) => foe.t), page.map((record) => record.mobileType), 'the page\'s list, by index');
  const markers = Array.from({ length: page.length / ELITE_FOE_MULTIPLIER }, (_, marker) =>
    new Set(foes.foes.slice(marker * ELITE_FOE_MULTIPLIER, (marker + 1) * ELITE_FOE_MULTIPLIER).map((foe) => foe.t)).size);
  const mixed = markers.filter((kinds) => kinds === ELITE_FOE_MULTIPLIER).length;
  assert.ok(mixed >= markers.length * 0.8, `${mixed} of ${markers.length} markers stand three kinds`);
  assert.ok(markers.every((kinds) => kinds > 1), `kinds at each marker: ${markers}`);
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

test('made dungeons: a spawn past the Bay\'s id is the world\'s spawn lane over its world pixel, and no other id the port makes is one', () => {
  assert.deepEqual(SPAWN_WORLD_STEPS, [SPAWN_WORLD_LANE, SPAWN_WORLD_LANE + WORLD_LANE_RUN], 'the lane\'s run is the world\'s');
  for (const [px, py] of [[2500, -1200], [-1, 0], [1000, 0], [-8191, -8191], [8191, 8191], [1344, -393]]) {
    const id = spawnedMapId(WORLD_SALT, px, py);
    assert.deepEqual([isSpawnWorldId(id), madeDungeonId(id), madeDungeonWhole(id), worldLanePixel(id), spawnBayPixel(id)], [true, true, false, [px, py], null], `${px},${py}`);
    assert.deepEqual([`dungeon:m${id}`, `dungeon:m${id}.m`, `dungeon:m${id}.s.c2`].map(pastTheBayRoom), [true, true, true]);
  }
  const others = [worldLaneMapId(ABYSS_WORLD_LANE, 2500, -1200), worldLaneMapId(ABYSS_WORLD_LANE, -8191, -8191), lairPlaceId(5), countryPlaceId(0), countryPlaceId(0x41 * 0x80000),
    spawnedMapId(WORLD_SALT, 193, 60), capitalPlaceId(1, 0), seaVaultRoomMapId(3, 4), spawnedHallMapId(2500, -1200), UNDERCROFT_MAP_ID, 22417712, 0, -1, 1.5, 2 ** 40];
  for (const id of others) assert.equal(isSpawnWorldId(id), false, String(id));
  assert.equal(pastTheBayRoom(`dungeon:m${spawnedMapId(WORLD_SALT, 193, 60)}.s`), false, 'a Bay spawn\'s room is the Bay\'s');
  // the lane's every id, by the world's own law, at its edges
  for (const step of [0x37f, 0x380, 0x57f, 0x580]) for (const low of [0x7ffff, 0x80000, 0xfffff]) {
    const id = step * 0x100000 + low;
    assert.equal(isSpawnWorldId(id), worldLaneOf(id) === SPAWN_WORLD_LANE, id.toString(16));
  }
});

/** World pixels past the Bay the world's roll stands a spawn on and the server builds, in a sweep round the Bay. */
function pastTheBaySpawns(limit) {
  const out = [];
  for (let py = -800; py < 1500 && out.length < limit; py += 37) for (let px = -1200; px < 3500 && out.length < limit; px += 53) {
    if (!inBay(px, py) && spawnsDungeon(WORLD_SALT, px, py) && worldSpawnAt(game().maps, px, py)) out.push([px, py]);
  }
  return out;
}

test('made dungeons: the server\'s spawn past the Bay is the page\'s clone, dressed off the continent the page traces, and the server builds it', { skip }, async () => {
  assert.equal(worldSpawnAt(game().maps, 1401, -124), null, 'no continent installed, no spawn past the Bay, where the roll stands one on Skyrim');
  // the level source waits for the continent before it builds such a room
  const asked = 'dungeon:m1204364665.s';
  assert.equal((await createLevelSource(ARENA2, undefined, { reach: 'all', loaded: game() })(asked))?.roomKey, asked, 'the level source builds it');
  assert.equal(await tamrielReady(game()), true, 'the continent stands from the game\'s files');
  assert.deepEqual(tamrielFit(), { ox: 65.125 * 15.458937, oy: 79.375 * 15.458937, ppu: 15.458937 }, "the Bay where the lore land stands it, as on the page");
  assert.ok(tamrielTrace() && reliefStands(), 'the picture\'s trace installed, its relief on it');
  // the page's maps, composed as its world host composes them
  const page = composeMaps(judgePlaceFiles(ARENA2).maps);
  const { templates } = spawnIndexOf(game().maps);
  const spawns = pastTheBaySpawns(40);
  const regions = new Set();
  for (const [px, py] of spawns) {
    const ours = worldSpawnAt(game().maps, px, py);
    const r = page.getRegionIndexAt(px, py);
    const where = { regionIndex: r, regionName: REGION_NAMES[r], politic: page.getPoliticIndex(px, py), climate: getWorldClimateSettings(page.getClimateIndex(px, py)) };
    const theirs = synthesizeDungeonLocation(pickTemplate(templates, WORLD_SALT, px, py), { salt: WORLD_SALT, px, py, where, elite: isEliteSpawn(WORLD_SALT, px, py) });
    assert.deepEqual(ours, theirs, `${px},${py}`);
    assert.equal(ours.mapTableData.mapId, spawnedMapId(WORLD_SALT, px, py));
    assert.ok(ours.regionIndex >= 62, `${ours.name} in a province's region: ${ours.regionIndex}`);
    regions.add(ours.regionIndex);
    // the room its page enters is the server's at the beta's reach; each room the relay leaves to it, it builds
    const entered = keyOf(ours);
    assert.ok(gsRunsLayout(REACH.all, entered), `${entered} is the server's`);
    for (const [reach, env] of Object.entries(REACH)) {
      for (const key of new Set([entered, keyOf(ours, { online: true, whole: true })])) {
        if (gsRunsLayout(env, key)) assert.equal(dungeonLevel(game(), key, undefined, { reach })?.roomKey, key, `${key} at reach ${reach}`);
      }
    }
  }
  const elites = spawns.filter(([px, py]) => isEliteSpawn(WORLD_SALT, px, py)).length;
  assert.ok(spawns.length === 40 && regions.size >= 3 && elites > 0, `a sample across the provinces, Elite ones among them: ${[...regions]}, ${elites}`);
});

test('made dungeons: past the Bay the server stands no spawn where its page stands none: the sea, Cyrodiil\'s tiers (their halls stand there), past the Veil, a Bay pixel - and on every other province\'s land it stands them', { skip }, async () => {
  await tamrielReady(game());
  const asked = (px, py) => madeDungeonOf({ maps: game().maps }, worldLaneMapId(SPAWN_WORLD_LANE, px, py));
  // each pixel of a sweep the roll stands a spawn on is built unless its page refuses it
  const page = composeMaps(judgePlaceFiles(ARENA2).maps);
  const seen = { sea: 0, tiers: 0, built: 0 };
  const tiers = cyrodiilMask();
  for (let py = -800; py < 1500; py += 23) for (let px = -1200; px < 3500; px += 29) {
    if (inBay(px, py) || inEther(px, py) || !spawnsDungeon(WORLD_SALT, px, py)) continue;
    const sea = page.getClimateIndex(px, py) === CLIMATES.Ocean, sealed = !sea && wildInside(tiers, px, py);
    assert.equal(!!asked(px, py), !sea && !sealed, `${px},${py}: sea ${sea}, tiers ${sealed}`);
    if (sea) seen.sea++;
    else if (sealed) { seen.tiers++; assert.equal(page.getRegionIndexAt(px, py), CYRODIIL_REGION, `${px},${py}: a tier is Cyrodiil's`); }
    else seen.built++;
  }
  assert.ok(seen.sea > 0 && seen.tiers > 0 && seen.built > seen.tiers, JSON.stringify(seen));
  // an isle's land past the Veil the roll stands a spawn on, and land past the Bay it stands none on
  const view = pastTheBayMaps(game().maps);
  const land = (x, y) => view.getClimateIndex(x, y) !== CLIMATES.Ocean;
  let isle = null, bare = null;
  for (let y = ETHER_BOX.y0; y < ETHER_BOX.y1 && !isle; y += 7) for (let x = ETHER_BOX.x0; x < ETHER_BOX.x1 && !isle; x += 7) if (spawnsDungeon(WORLD_SALT, x, y) && land(x, y)) isle = [x, y];
  for (let x = 1385; x < 1485 && !bare; x++) if (!spawnsDungeon(WORLD_SALT, x, -124) && land(x, -124)) bare = [x, -124];
  assert.ok(isle && bare, 'the sweep finds both');
  assert.equal(worldSpawnAt(game().maps, isle[0], isle[1]), null, `past the Veil: ${isle}`);
  assert.equal(worldSpawnAt(game().maps, bare[0], bare[1]), null, `where the roll stands none: ${bare}`);
  assert.equal(madeDungeonOf({ maps: game().maps }, worldLaneMapId(SPAWN_WORLD_LANE, 193, 60)), null, 'a Bay pixel in the world\'s lane');
});
