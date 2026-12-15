// The lairs past the Bay the game server builds as their pages build them (game-server/src/pastTheBayLairs.js): the
// relay's test of a lair's id is arithmetic on the id alone (src/net/madeDungeonIds.js), held equal here to the
// lairs' own lane; the server's lair is the one its page's place host stands, the host handed what the world host
// hands it at boot, rebuilt here step for step from scenes/world.js; and every room the relay leaves to the server
// is one the server builds.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { lairCellOfId, LAIR_STEP, madeDungeonId, madeDungeonWhole, isSpawnWorldId, capitalOfCastleId } from '../../src/net/madeDungeonIds.js';
import { LAIR_LANE, countryPlaceId, countryTemplates, countryCounts } from '../../src/world/tamrielCountry.js';
import { lairPlaceId, lairPixelOfId, lairSite, lairCellOf, lairTemplates, lairPools, LAIR_COLS, LAIR_ROWS } from '../../src/world/tamrielDungeons.js';
import { capitalPlaceId } from '../../src/world/tamrielCapitals.js';
import { spawnedMapId, WORLD_SALT } from '../../src/world/spawnedDungeons.js';
import { MapsFile } from '../../src/formats/mapsFile.js';
import { WoodsFile } from '../../src/formats/woodsFile.js';
import { buildMapDict } from '../../src/systems/map/mapDirectory.js';
import { dilateCoastalClimate, smoothLocationNeighbourhood } from '../../src/world/terrain/terrainHelper.js';
import { groundWoods, groundMaps } from '../../src/world/tamriel/tamrielGround.js';
import { etherWoods, etherClimateIndex, etherPoliticIndex } from '../../src/world/ethericSea.js';
import { ETHER_REGION } from '../../src/world/etherPlaces.js';
import { filedClimate } from '../../src/world/land/landLayer.js';
import { isMainStoryDungeon } from '../../src/world/dungeon/dungeonTextures.js';
import { createTamrielPlaces } from '../../src/scenes/tamrielPlacesHost.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { gsRunsLayout } from '../../server/src/gsDungeons.js';
import { roomKeyFor } from '../../src/net/online.js';
import { dungeonLocationFor, dungeonRoomSize } from '../../src/world/smallerDungeons.js';
import { loadGameFiles, dungeonLevel, createLevelSource } from '../../game-server/src/levels.js';
import { madeDungeonOf, pastTheBayRoom } from '../../game-server/src/madeDungeons.js';
import { lairAt, pageGround } from '../../game-server/src/pastTheBayLairs.js';
import { tamrielReady } from '../../game-server/src/serverTamriel.js';
import { rollLairDay, rolledDayOf, DEFAULT_DAY_ODDS } from '../../src/world/dungeon/dungeonDayRoll.js';
import { seededRng } from '../../src/systems/wind/wind.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const REACH = Object.freeze({ bay: { GAME_SERVER_FOES: 'wss://gs.example.test' }, all: { GAME_SERVER_FOES: 'wss://gs.example.test', GS_REACH: 'all' } });
let files = null;
const game = () => (files ??= loadGameFiles(ARENA2));
const keyOf = (loc, deps = { online: true }) =>
  roomKeyFor({ mode: 'dungeon', mapId: loc.mapTableData.mapId, size: dungeonRoomSize(dungeonLocationFor(loc, deps)), day: rolledDayOf(loc) });
/** A day the lairs' rolls are laid for in these tests. */
const DAY = 20437;

/**
 * The page's place host as its world host makes it at boot (scenes/world.js), step for step: the maps and WOODS.WLD
 * read, the map dictionary, the coasts dilated, each location's neighbourhood smoothed, the continent's ground and
 * the Eltheric Ocean's round both, the game's own rows as MAPS.BSA holds them, and the lairs' templates, count and
 * pools off them under the countryside's.
 */
function pageLairHost() {
  const bytes = (name) => new Uint8Array(readFileSync(join(ARENA2, name)));
  const maps = new MapsFile();
  maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
  let woods = new WoodsFile();
  woods.load(bytes('WOODS.WLD'));
  const mapDict = buildMapDict(maps);
  dilateCoastalClimate(maps, 2);
  smoothLocationNeighbourhood(mapDict, woods);
  woods = groundWoods(woods);
  groundMaps(maps);
  woods = etherWoods(woods);
  maps.getClimateIndex = etherClimateIndex(maps.getClimateIndex.bind(maps));
  maps.getPoliticIndex = etherPoliticIndex(maps.getPoliticIndex.bind(maps), ETHER_REGION);
  const hub = [];
  for (let r = 0; r < maps.regionCount; r++) {
    const region = maps.getRegion(r);
    if (!region) continue;
    for (let l = 0; l < region.locationCount; l++) {
      const loc = maps.getLocation(r, l);
      if (loc?.exterior?.exteriorData && l < maps.baseLocationCount(r)) hub.push(loc);
    }
  }
  const rows = hub.map((row) => (maps.locationReplaced(row.regionIndex, row.locationIndex) ? maps.readClassicLocation(row.regionIndex, row.locationIndex) : row)).filter(Boolean);
  const climate = (x, y) => filedClimate(x, y, maps.getClimateIndex(x, y));
  const _countryTemplates = countryTemplates(rows, isMainStoryDungeon);
  const _lairTemplates = lairTemplates(rows, isMainStoryDungeon);
  let gen = 0;
  const places = createTamrielPlaces({
    _arenaTemplates: null, _capitalBase: null, _capitalNames: null, _countryTemplates, _countryCounts: countryCounts(_countryTemplates, climate),
    _lairTemplates, _lairCounts: countryCounts(_lairTemplates, climate), _lairPools: lairPools(_lairTemplates),
    arenaJoinLand: null, arenaRoadsLanded: null, blocks: game().blocks, locationIndex: new Map(), maps, tamrielLand: null, terrainGen: null, woodsBytes: null,
    get _locIndexGen() { return gen; }, set _locIndexGen(v) { gen = v; }, get woods() { return woods; },
  });
  return { maps, woods, places };
}

test('lairs: a lair\'s id is the lairs\' lane over its cell, every cell one, and no other id the port makes is one', () => {
  assert.equal(LAIR_STEP, LAIR_LANE, 'the lane is the lairs\' own');
  for (const c of [0, 1, 4242, LAIR_COLS * LAIR_ROWS - 1, lairCellOf(1344, -393)]) {
    const id = lairPlaceId(c);
    assert.deepEqual([lairCellOfId(id), madeDungeonId(id), madeDungeonWhole(id), isSpawnWorldId(id), capitalOfCastleId(id)], [c, true, false, false, null], String(c));
    assert.deepEqual([`dungeon:m${id}`, `dungeon:m${id}.s`, `dungeon:m${id}.m.c4`].map(pastTheBayRoom), [true, true, true]);
    assert.deepEqual(lairPixelOfId(id), { x: lairSite(c).px, y: lairSite(c).py }, 'its cell\'s site');
  }
  for (const id of [countryPlaceId(0), countryPlaceId(5), capitalPlaceId(1, 0), capitalPlaceId(0, 3), spawnedMapId(WORLD_SALT, 193, 60), spawnedMapId(WORLD_SALT, 2500, -1200),
    (LAIR_LANE << 20) | 1234, 22417712, 0, -1, 1.5, 2 ** 40]) assert.equal(lairCellOfId(id), null, String(id));
});

test('lairs: the server\'s lair is the one its page\'s place host stands, cell for cell, and the server builds it', { skip, timeout: 300_000 }, async () => {
  // the world host composes its maps and heights in this order, before its places are made
  const W = readFileSync(new URL('../../src/scenes/world.js', import.meta.url), 'utf8');
  const order = ['const mapDict = buildMapDict(maps);', 'dilateCoastalClimate(maps, 2);', 'smoothLocationNeighbourhood(mapDict, woods);', 'woods = groundWoods(woods);', 'groundMaps(maps);',
    'woods = etherWoods(woods);', 'maps.getClimateIndex = etherClimateIndex(maps.getClimateIndex.bind(maps));', 'maps.getPoliticIndex = etherPoliticIndex(maps.getPoliticIndex.bind(maps), ETHER_REGION);',
    'const _lairCounts = _lairTemplates ? countryCounts(_lairTemplates, (x, y) => filedClimate(x, y, maps.getClimateIndex(x, y))) : null;'];
  const at = order.map((line) => W.indexOf(line));
  assert.ok(at.every((i, k) => i > 0 && (k === 0 || i > at[k - 1])), `the boot's order: ${at}`);
  assert.equal(lairAt(game(), lairCellOf(1344, -393)), null, 'no continent installed, no lair');
  // the level source waits for the continent before it builds a lair's room: the Ruins of Tower Aleld, in Skyrim
  const asked = 'dungeon:m873022787';
  assert.equal((await createLevelSource(ARENA2, undefined, { reach: 'all', loaded: game() })(asked))?.roomKey, asked, 'the level source builds it');
  assert.equal(await tamrielReady(game()), true);
  const { maps, woods, places: page } = pageLairHost();
  // the server's maps and heights are the page's: on every Bay pixel, and on a sweep past it
  const ground = pageGround(game());
  const differ = [];
  for (let y = -600; y < 1400; y += 1) for (let x = -900; x < 3300; x += y >= 0 && y < 500 ? 1 : 7) {
    if (ground.maps.getClimateIndex(x, y) !== maps.getClimateIndex(x, y) || ground.woods.getHeightMapValue(x, y) !== woods.getHeightMapValue(x, y)) differ.push(`${x},${y}`);
    if (differ.length > 3) break;
  }
  assert.deepEqual(differ, [], 'the same climate and heights');
  let stood = 0, none = 0;
  const regions = new Set();
  for (let py = -600; py < 1400; py += 8 * 13) for (let px = -900; px < 3300; px += 8 * 17) {
    if (inBay(px, py)) continue;
    const c = lairCellOf(px, py);
    const site = lairSite(c);
    const theirs = page.lairLocationAt(site.px, site.py);
    const ours = lairAt(game(), c);
    assert.deepEqual(ours, theirs, `cell ${c} at ${site.px},${site.py}`);
    if (!ours) { none++; continue; }
    stood++;
    regions.add(ours.regionIndex);
    assert.deepEqual(madeDungeonOf(game(), lairPlaceId(c)), ours, 'by its id');
    // each room the relay leaves to the server, at either reach, is one it builds
    const entered = keyOf(ours);
    assert.ok(gsRunsLayout(REACH.all, entered), `${entered} is the server's`);
    for (const [reach, env] of Object.entries(REACH)) {
      for (const key of new Set([entered, keyOf(ours, { online: true, whole: true })])) {
        if (gsRunsLayout(env, key)) assert.equal(dungeonLevel(game(), key, undefined, { reach })?.roomKey, key, `${key} at reach ${reach}`);
      }
    }
  }
  assert.ok(stood >= 40 && none > 0 && regions.size >= 4, `a sample across the provinces, some cells bare: ${stood}, ${none}, ${[...regions]}`);
});

test("lairs: a day's room is laid from the roll its page laid it from and keyed by its day; the server builds that lair from the roll it reads, and none without one", { skip, timeout: 300_000 }, async () => {
  assert.equal(await tamrielReady(game()), true);
  const { places: page } = pageLairHost();
  const cells = [];
  for (let py = -600; py < 1400 && cells.length < 8; py += 8 * 13) for (let px = -900; px < 3300 && cells.length < 8; px += 8 * 17) {
    if (!inBay(px, py) && lairAt(game(), lairCellOf(px, py))) cells.push(lairCellOf(px, py));
  }
  assert.equal(cells.length, 8, 'lairs to lay');
  const random = seededRng(11);
  let laid = 0, moved = 0;
  for (const [step, c] of cells.entries()) {
    const site = lairSite(c), id = lairPlaceId(c), day = DAY + step;
    const roll = rollLairDay(DEFAULT_DAY_ODDS, random);
    const ours = lairAt(game(), c, { day, roll });
    assert.deepEqual(ours, page.lairLocationOn(site.px, site.py, { day, roll }), `cell ${c}: the page's lair of the day`);
    assert.deepEqual(madeDungeonOf(game(), id, { day, roll }), ours, 'by its id');
    if (rolledDayOf(ours) === null) continue;   // a roll no template lays: the map id's own layout, keyed as ever
    laid++;
    const mapIdLair = lairAt(game(), c);
    if (JSON.stringify(ours.dungeon.blocks) !== JSON.stringify(mapIdLair.dungeon.blocks) || ours.name !== mapIdLair.name) moved++;
    const key = keyOf(ours);
    assert.ok(key.endsWith(`.d${day}`), key);
    assert.ok(gsRunsLayout(REACH.all, key), `${key} is the server's`);
    const asks = [];
    const dayRolls = { rollOf: async (askedId, askedDay) => (asks.push([askedId, askedDay]), askedId === id && askedDay === day ? roll : null) };
    const level = await createLevelSource(ARENA2, undefined, { reach: 'all', loaded: game(), dayRolls })(key);
    assert.equal(level?.roomKey, key, `${key} built`);
    assert.deepEqual(level.location.dungeon.blocks, dungeonLocationFor(ours, { online: true }).dungeon.blocks, 'the day\'s plan');
    assert.deepEqual(asks, [[id, day]], 'its roll read once');
    assert.equal(await createLevelSource(ARENA2, undefined, { reach: 'all', loaded: game() })(key), null, 'no reader: no level');
    const unread = { rollOf: async () => null };
    assert.equal(await createLevelSource(ARENA2, undefined, { reach: 'all', loaded: game(), dayRolls: unread })(key), null, 'no roll kept: no level');
    assert.equal((await createLevelSource(ARENA2, undefined, { reach: 'all', loaded: game(), dayRolls: unread })(keyOf(mapIdLair)))?.roomKey, keyOf(mapIdLair), 'the map id layout is built as ever');
  }
  assert.ok(laid >= 6 && moved >= 4, `the rolls lay their own lairs: ${laid} laid, ${moved} moved`);
});
