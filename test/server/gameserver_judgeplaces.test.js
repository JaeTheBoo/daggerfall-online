// The judge's place reader (game-server/src/judgePlaces.js): a seat's town, building, dungeon or world cell read from
// the game's files, in the Bay and past it, and the ground a journey prices with. A fake file set pins the reads; the
// files themselves need ARENA2_PATH.
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { composeMaps, createJudgePlaces, judgePlaceFiles, judgePlacesSetup, judgeSeaTide } from '../../game-server/src/judgePlaces.js';
import { mapPixelToLongitudeLatitude } from '../../src/formats/mapsFile.js';
import { countryOrdinal, countryPlaceId } from '../../src/world/tamrielCountry.js';
import { worldLaneMapId, SPAWN_WORLD_LANE } from '../../src/world/worldWide/worldLanes.js';
import { actPlaceOf, setActPlaces } from '../../src/systems/actPlace.js';
import { setJourneyGround } from '../../src/systems/travel/journeyAct.js';
import { setSeaTide } from '../../src/systems/travel/travel.js';
import { tideAt, TIDE_EFFECTS } from '../../src/net/tideLaw.js';
import { SEAT_WEEK0_MS, SEAT_WEEK_MS } from '../../src/net/townSeatLaw.js';
import { SERVICE_RULES, SERVICE_BUILDINGS, summonWay } from '../../src/systems/serviceActs.js';
import { playerEntity } from '../../src/characters/playerEntity.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;

after(() => {
  setActPlaces(null);
  setJourneyGround(null);
  setSeaTide(null);
});

/** A place row at pixel (x, y). */
const row = (mapId, x, y, locationType = 0) => {
  const ll = mapPixelToLongitudeLatitude(x, y);
  return { mapId, longitude: ll.x, latitude: ll.y, locationType };
};
/** Two regions of the Bay, a town in each, the town's one block holding two buildings. */
function fakeFiles() {
  const regions = [
    { mapTable: [row(1001, 200, 150, 0)], mapNames: ['Daggerwood'] },
    { mapTable: [row(1002, 400, 300, 2), row(1003, 401, 300, 7)], mapNames: ['Northmoor', 'Old Crypt'] },
  ];
  const buildings = [
    { buildingType: 2, quality: 11, factionId: 0 },
    { buildingType: 4, quality: 17, factionId: 42 },
    { buildingType: 2, quality: 9, factionId: 0 },
  ];
  const otherNames = [null, null, 'KRAVE01.HS2'];
  const maps = {
    regionCount: regions.length,
    getRegion: (r) => regions[r] ?? null,
    getLocation: () => ({ exterior: { exteriorData: { width: 2, height: 2 } } }),
    getRmbBlockName: (_l, x, y) => `TVRNAL${x}${y}.RMB`,
    getRegionIndexAt: (x, y) => (x < 0 ? 64 : x >= 300 ? 1 : 0),
    getClimateIndex: (x) => (x < 0 ? 226 : 231),
  };
  const blocks = {
    checkName: (n) => n,
    getBlockByName: (n) => (n === 'TVRNAL11.RMB' ? { rmbBlock: { fldHeader: { buildingDataList: buildings, otherNames } } } : null),
  };
  const factions = { factionDict: new Map([[368, { region: 1 }], [411, { region: 99 }]]) };
  return { maps, blocks, factions };
}
/** A building key: block (x, y) and record. @param {number} x @param {number} y @param {number} rec @param {number} [tag] */
const bkey = (x, y, rec, tag = 0) => tag * 0x1000000 + ((x << 16) | (y << 8) | rec);
/** Both town packs' layout tag, as the online lane lays its towns out. */
const PACKS = 3;
/** A place's building type, its quality and guild unread. @param {number} type */
const typeOnly = (type) => ({ type, quality: null, factionId: null });

/**
 * Whether a room, a gift and a named summoning are served at `at` (map `m`, building `b` as the page keys its rooms,
 * with no layout tag) with `placeOf` as the judge's reader: each rule run on its own character.
 * @param {(room: string) => any} placeOf @param {string} at @param {number} m @param {number} b
 */
function served(placeOf, at, m, b) {
  setActPlaces(placeOf);
  const who = () => Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), { goldPieces: 100000, items: [] });
  try {
    const room = SERVICE_RULES.rentRoom(who(), { m, b, d: 1, q: 10, k: 0, at });
    const gift = SERVICE_RULES.donate(who(), { g: 10, at });
    return [room.ok, gift.ok, summonWay({ t: 35 }, actPlaceOf({ at }))];
  } finally {
    setActPlaces(null);
  }
}

test("JUDGE-PLACES a seat's town, building and dungeon are read from the Bay's map tables and blocks", () => {
  const { placeOf } = createJudgePlaces(fakeFiles());
  assert.deepEqual(placeOf('town:m1001'), {
    room: 'town:m1001', kind: 'town', regionIndex: 0, mapPixel: { x: 200, y: 150 }, mapId: 1001, locationType: 0, name: 'Daggerwood', building: null,
  });
  const inn = placeOf(`interior:m1002.${bkey(1, 1, 1)}`);
  // a named building's guild and quality are the town's draw, not its block's
  assert.deepEqual([inn.kind, inn.regionIndex, inn.mapPixel, inn.name, inn.building], ['interior', 1, { x: 400, y: 300 }, 'Northmoor', typeOnly(4)]);
  assert.deepEqual(placeOf(`interior:m1002.${bkey(1, 1, 0)}.2`).building, typeOnly(2), "a floor's key past the building's");
  assert.deepEqual(placeOf(`interior:m1002.${bkey(1, 1, 2)}`).building, typeOnly(SERVICE_BUILDINGS.guildHall), "the Raven's block is a guild hall");
  assert.equal(placeOf(`interior:m1002.${bkey(0, 1, 0)}`).building, null, 'another block: none');
  assert.equal(placeOf(`interior:m1002.${bkey(1, 1, 9)}`).building, null, 'no such record');
  assert.equal(placeOf(`interior:m1002.${bkey(3, 1, 0)}`).building, null, 'off the grid');
  assert.equal(placeOf(`interior:m1002.${bkey(1, 1, 1, 2)}`).building, null, "a town pack's layout is not the block's");
  const crypt = placeOf('dungeon:m1003');
  assert.deepEqual([crypt.kind, crypt.mapPixel, crypt.locationType, crypt.name], ['dungeon', { x: 401, y: 300 }, 7, 'Old Crypt']);
  assert.equal(placeOf('town:m4242'), null, 'an id no table holds and none made');
  const spawn = placeOf(`dungeon:m${worldLaneMapId(SPAWN_WORLD_LANE, 1500, 320)}`);
  assert.deepEqual([spawn?.kind, spawn?.mapPixel], ['dungeon', { x: 1500, y: 320 }], "a spawned dungeon past the Bay is read off its world lane's pixel");
  assert.equal(placeOf('tavern:m1001'), null);
});

test('JUDGE-PLACES past the Bay a made place is found by the pixel its id names, and a world cell anywhere', () => {
  const { placeOf, regionAt } = createJudgePlaces(fakeFiles());
  const id = countryPlaceId(countryOrdinal(-300, 40));
  const far = placeOf(`town:m${id}`);
  assert.deepEqual([far.kind, far.regionIndex, far.mapPixel, far.mapId, far.name], ['town', 64, { x: -300, y: 40 }, id, null]);
  assert.equal(placeOf(`interior:m${id}.5`).building, null, 'no block past the Bay');
  assert.deepEqual(placeOf('world:12,9'), { room: 'world:12,9', kind: 'world', regionIndex: 0, mapPixel: null, mapId: null });
  assert.deepEqual(placeOf('world:-3,4'), { room: 'world:-3,4', kind: 'world', regionIndex: 64, mapPixel: null, mapId: null });
  assert.equal(placeOf('world:999,0'), null, 'past the world');
  assert.deepEqual(placeOf('town:64.vel-anor'), { room: 'town:64.vel-anor', kind: 'town', regionIndex: 64, mapPixel: null, mapId: null }, 'a name key: its region alone');
  assert.equal(placeOf('town:99.vel-anor'), null);
  assert.equal(regionAt(-1, 0), 64);
});

test("JUDGE-PLACES a building the files do not name, in a town pack's layout or past the Bay, serves a room, a gift and a summoning on the page's word", () => {
  const { placeOf } = createJudgePlaces(fakeFiles());
  const far = countryPlaceId(countryOrdinal(-300, 40));
  assert.deepEqual(served(placeOf, `interior:m1002.${bkey(1, 1, 1, PACKS)}`, 1002, bkey(1, 1, 1)), [true, true, 'named']);
  assert.deepEqual(served(placeOf, `interior:m${far}.5`, far, 5), [true, true, 'named']);
  assert.deepEqual(served(placeOf, `interior:m1002.${bkey(1, 1, 0)}`, 1002, bkey(1, 1, 0)), [false, false, null], 'a classic block of another type');
});

test("JUDGE-PLACES the ground a journey reads: the maps' climate, a place's region by its pixel, an order's home region", () => {
  const { ground } = createJudgePlaces(fakeFiles());
  assert.deepEqual([ground.climateAt(200, 150), ground.climateAt(-40, 70)], [231, 226]);
  assert.deepEqual([ground.placeRegionAt(400, 300), ground.placeRegionAt(200, 150), ground.placeRegionAt(250, 150), ground.placeRegionAt(-300, 40)], [1, 0, 0, 0]);
  assert.deepEqual([ground.orderRegion(368), ground.orderRegion(411), ground.orderRegion(1)], [1, null, null]);
  assert.equal(createJudgePlaces({ maps: fakeFiles().maps }).ground.orderRegion(368), null, 'no factions read');
});

test("JUDGE-PLACES the judge's Tide: a Storm Season's sea while a Season is counted and the seats are open, else calm", () => {
  let week = 0;
  while (tideAt(week, 17, true) !== 'storms' && week < 5000) week++;
  assert.ok(week < 5000, 'a storm week');
  const now = () => SEAT_WEEK0_MS + week * SEAT_WEEK_MS + 1000;
  const region = () => 17;
  assert.equal(judgeSeaTide(region, { zero: 0, open: true }, now)({ x: 1, y: 1 }), TIDE_EFFECTS.stormsSea);
  assert.equal(judgeSeaTide(region, { zero: 0, open: false }, now)({ x: 1, y: 1 }), 1, 'seats shut');
  assert.equal(judgeSeaTide(region, { zero: null, open: true }, now)({ x: 1, y: 1 }), 1, 'no Season');
  assert.equal(judgeSeaTide(region, { zero: week + 1, open: true }, now)({ x: 1, y: 1 }), 1, 'before Season 0');
});

test('JUDGE-PLACES with no files the doors are left as they stand', () => {
  const fake = () => null;
  setActPlaces(fake);
  assert.equal(judgePlacesSetup({ arena2: null }), null);
  assert.equal(actPlaceOf({ at: 'town:m1' }), false, 'the reader set before still answers');
  setActPlaces(null);
});

test("JUDGE-PLACES on the game files: Daggerfall's tavern's type is its block's, and in the packs' layout or past the Bay a room, a gift and a summoning take the page's word", { skip }, () => {
  const files = judgePlaceFiles(/** @type {string} */ (ARENA2));
  composeMaps(files.maps);
  const { placeOf } = createJudgePlaces(files);
  const DAGGERFALL = 17;
  const region = files.maps.getRegion(DAGGERFALL);
  const index = region.mapNames.indexOf('Daggerfall');
  assert.ok(index >= 0, 'Daggerfall city');
  const m = region.mapTable[index].mapId >>> 0;
  const location = files.maps.getLocation(DAGGERFALL, index);
  const grid = location.exterior.exteriorData;
  let key = -1;
  for (let y = 0; y < grid.height && key < 0; y++) {
    for (let x = 0; x < grid.width && key < 0; x++) {
      const block = files.blocks.getBlockByName(files.blocks.checkName(files.maps.getRmbBlockName(location, x, y)));
      const list = block?.rmbBlock?.fldHeader?.buildingDataList ?? [];
      const rec = list.findIndex((/** @type {any} */ b) => b.buildingType === SERVICE_BUILDINGS.tavern);
      if (rec >= 0) key = bkey(x, y, rec);
    }
  }
  assert.ok(key >= 0, "a tavern in Daggerfall's blocks");
  assert.deepEqual(placeOf(`interior:m${m}.${key}`).building, typeOnly(SERVICE_BUILDINGS.tavern));
  const packed = key + PACKS * 0x1000000;
  assert.equal(placeOf(`interior:m${m}.${packed}`).building, null);
  assert.deepEqual(served(placeOf, `interior:m${m}.${packed}`, m, key), [true, true, 'named']);
  assert.deepEqual(served(placeOf, `interior:m${m}.${key}`, m, key), [true, false, null], "the classic tavern's type is read");
  const far = countryPlaceId(countryOrdinal(-300, 40));
  const farPlace = placeOf(`interior:m${far}.5`);
  assert.deepEqual([farPlace.kind, farPlace.building], ['interior', null], 'past the Bay');
  assert.deepEqual(served(placeOf, `interior:m${far}.5`, far, 5), [true, true, 'named']);
});

test('JUDGE-PLACES on the game files: world cells in the Bay and past it, a journey priced, and what the thread paid', { skip }, async () => {
  const cost = judgePlacesSetup({ arena2: ARENA2, env: {} });
  console.log(`judgePlaces: ${cost.ms} ms, ${cost.heapMb} MB a thread`);
  // a collection while the files are read can leave the heap smaller than before, so the readout may fall below 0
  assert.ok(cost.ms >= 0 && Number.isFinite(cost.heapMb));
  for (const at of ['world:12,9', 'world:-3,4']) {
    const cell = actPlaceOf({ at });
    assert.equal(cell.kind, 'world', at);
    assert.ok(cell.regionIndex >= 0 && cell.regionIndex < 71, at);
  }
  const { journeyRule } = await import('../../src/systems/travel/journeyAct.js');
  const { asOnlinePage } = await import('../../game-server/src/lootRolls.js');
  const e = { goldPieces: 100000, items: [] };
  const r = asOnlinePage(() => journeyRule(e, { i: '00000000000000a1', at: 'world:-3,4', o: [-40, 70], to: [200, 150], sp: 1, inn: 1, ship: 1, w: 0 }));
  assert.equal(r.ok, true, r.text);
  assert.ok(r.minutes > 0 && e.goldPieces < 100000, 'from past the Bay into it');
});

test("JUDGE-PLACES on the game files: a made town's building laid under a pack's layout is typed as the game server's room types it", { skip }, async () => {
  const { judgeSetup } = await import('../../game-server/src/actVerdict.js');
  await judgeSetup({ arena2: ARENA2 });
  // two Arena places' tavern and general store under the villages' pack, a capital's house under the cities'
  const rooms = ['interior:m175612212.16777226', 'interior:m175612211.16908288', 'interior:m873988097.33751814'];
  assert.deepEqual(rooms.map((at) => actPlaceOf({ at }).building?.type), [SERVICE_BUILDINGS.tavern, 9, 18]);
});
