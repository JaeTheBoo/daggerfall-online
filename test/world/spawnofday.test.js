// @ts-check
// A spawned dungeon past the Bay laid from its day's roll (src/world/dungeon/spawnOfDay.js): the roll picks its
// template and its Elite flag, names it and lays a plan as a lair's is laid, out of every block of its dungeon type.
// Until a day's roll comes it stands on a roll of its own off its pixel, and a record from before the rolls holds the
// world's own clone. The page's spawn hosts read the roll in force, ask for the spawns near the player, and lay a stood
// spawn again when its roll moves.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { ownSpawnEntryOf, spawnCloneOn, spawnTemplateOfRoll, OWN_ROLL_DAY } from '../../src/world/dungeon/spawnOfDay.js';
import { dayRollOf, dungeonDayOf, isDayRollFor, isLaidOn, rolledDayOf, rollSpawnDay, DEFAULT_DAY_ODDS, HUGE_DAY_SIZE } from '../../src/world/dungeon/dungeonDayRoll.js';
import {
  isEliteSpawn,
  pickTemplate,
  spawnedMapId,
  spawnsDungeon,
  synthesizeDungeonLocation,
  createSpawnLedger,
  WORLD_SALT,
} from '../../src/world/spawnedDungeons.js';
import { dungeonSizeFor, onlineDungeonSize } from '../../src/world/smallerDungeons.js';
import { interiorBlocksOfRoll, lairPlaceId, lairPools, planOfDayRoll } from '../../src/world/tamrielDungeons.js';
import { getSeed } from '../../src/formats/dfRandom.js';
import { CLIMATES } from '../../src/formats/mapsTables.js';
import { LOCATION_TYPES } from '../../src/formats/mapsFile.js';
import { isSpawnWorldId } from '../../src/net/madeDungeonIds.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { createSpawnGroundHost } from '../../src/scenes/spawnGroundHost.js';
import { createSpawnStand } from '../../src/scenes/spawnStandHost.js';
import { seededRng } from '../../src/systems/wind/wind.js';
import { DAY_ROLLS_GATHER_MS } from '../../src/net/dungeonDayBook.js';
import { answerFor, bookOn, fakeClock, fakeDoor } from '../net/dungeonDayFakes.mjs';

/** The day the rolls here stand for. */
const DAY = 20_800;

/**
 * A spawn template as spawnTemplates keeps one: a dungeon of four interior blocks in a ring of eight border blocks.
 * @param {number} n its map id and the stem of its blocks' names @param {number} [dungeonType]
 */
function template(n, dungeonType = 5) {
  const interior = [0, 1, 2, 3].map((i) => ({ blockName: `M${n}${i}.RDB`, x: i, z: 0, isStartingBlock: i === 0 }));
  const border = [0, 1, 2, 3, 4, 5, 6, 7].map((i) => ({ blockName: `B${n}${i}.RDB`, x: i, z: 1, isStartingBlock: false }));
  return {
    name: `Template ${n}`,
    hasDungeon: true,
    regionIndex: 17,
    mapTableData: { mapId: n, dungeonType, longitude: 0, latitude: 0 },
    exterior: { exteriorData: { width: 1, height: 1 } },
    dungeon: { header: { blockCount: 12 }, blocks: [...interior, ...border], recordElement: { header: {} } },
  };
}
/** Two dungeons of one type, whose blocks make one pool, and one of another. */
const TEMPLATES = [template(101), template(202), template(303, 8)];
/** A spawn's roll. @param {number} layoutSeed @param {string} size @param {boolean} [elite] */
const rollOf = (layoutSeed, size, elite = false) => ({ elite, size, richness: 'normal', layoutSeed });
/** The interior blocks of a plan. @param {any[]} blocks */
const interiorOf = (blocks) => blocks.filter((block) => !/^b/i.test(block.blockName));

/** The first pixel past the Bay at or east of (px, py) the world's roll stands a spawn on. */
function spawnPixel(px = 2500, py = -1200) {
  for (let x = px; ; x += 1) if (!inBay(x, py) && spawnsDungeon(WORLD_SALT, x, py)) return [x, py];
}

/** The first such pixel whose map id alone draws it smaller than whole online, so a size kept whole shows. */
function shrinkingSpawnPixel() {
  for (let [px, py] = spawnPixel(); ; [px, py] = spawnPixel(px + 1, py)) {
    if (onlineDungeonSize({ mapTableData: { mapId: spawnedMapId(WORLD_SALT, px, py) } }) !== 'full') return [px, py];
  }
}

test('with no roll asked for, a spawn is the world\'s own clone, and a held null roll is that clone kept as its day\'s', () => {
  const [px, py] = shrinkingSpawnPixel();
  const own = synthesizeDungeonLocation(pickTemplate(TEMPLATES, WORLD_SALT, px, py), { salt: WORLD_SALT, px, py, elite: isEliteSpawn(WORLD_SALT, px, py) });
  const offline = spawnCloneOn(TEMPLATES, { salt: WORLD_SALT, px, py });
  assert.deepEqual(offline, own);
  assert.equal('dayRoll' in offline, false, 'no roll was asked for: none kept');
  const unrolled = spawnCloneOn(TEMPLATES, { salt: WORLD_SALT, px, py, dayRoll: { day: DAY, roll: null } });
  assert.deepEqual(unrolled, { ...own, dayRoll: { day: DAY, roll: null } });
  assert.deepEqual([dayRollOf(unrolled), rolledDayOf(unrolled)], [{ day: DAY, roll: null }, null], 'the map id\'s layout: no day of its own');
  assert.notEqual(dungeonSizeFor(unrolled, { online: true }), 'full', 'sized by its map id, as ever');
  assert.equal(dungeonSizeFor(unrolled, { online: true }), onlineDungeonSize(unrolled));
  assert.equal(spawnCloneOn([], { salt: WORLD_SALT, px, py }), null, 'no templates, no spawn');
});

test('a spawn\'s roll picks its template and its Elite flag and lays its plan, the shared draw left as it was', () => {
  const [px, py] = shrinkingSpawnPixel();
  const pools = lairPools(new Map([[0, TEMPLATES]]));
  const picked = new Set();
  const elites = new Set();
  const names = new Set();
  const random = seededRng(5);
  for (let i = 0; i < 24; i += 1) {
    const roll = rollSpawnDay(DEFAULT_DAY_ODDS, random);
    assert.ok(roll);
    const dayRoll = { day: DAY, roll };
    const before = getSeed();
    const laid = spawnCloneOn(TEMPLATES, { salt: WORLD_SALT, px, py, dayRoll });
    assert.equal(getSeed(), before, 'the shared DFRandom is put back');
    const chosen = spawnTemplateOfRoll(TEMPLATES, roll);
    picked.add(chosen.mapTableData.mapId);
    elites.add(laid.elite);
    assert.match(laid.name, roll.elite ? /^Elite \S.* \(\d+,-\d+\)$/ : /^(?!Elite )\S.* \(\d+,-\d+\)$/);
    assert.ok(laid.name.endsWith(` (${px},${py})`), laid.name);
    assert.ok(!laid.name.includes(chosen.name), `${laid.name}: never the Bay dungeon's name`);
    names.add(laid.name);
    assert.equal(laid.mapTableData.mapId, spawnedMapId(WORLD_SALT, px, py), 'where it stands is never rolled');
    assert.equal(laid.dayRoll, dayRoll, 'the roll it was laid from, for a save and a quest to keep');
    assert.equal(rolledDayOf(laid), DAY);
    const blocks = laid.dungeon.blocks;
    assert.deepEqual(blocks, planOfDayRoll(chosen, roll, pools), 'a lair\'s plan, out of the spawns\' own pools');
    assert.equal(interiorOf(blocks).length, interiorBlocksOfRoll(chosen, roll), roll.size);
    assert.equal(laid.dungeon.header.blockCount, blocks.length, 'its header counts the plan');
    assert.equal(laid.dungeon.recordElement.header.locationId, laid.mapTableData.mapId);
    assert.deepEqual(spawnCloneOn(TEMPLATES, { salt: WORLD_SALT, px, py, dayRoll }), laid, 'the same roll lays the same spawn');
    assert.equal(dungeonSizeFor(laid, { online: true }), 'full', 'the online size draw never shrinks it again');
  }
  assert.deepEqual([picked.size, elites.size], [TEMPLATES.length, 2], 'the rolls move the template and the Elite flag');
  assert.ok(names.size > 18, `a name a roll: ${names.size} of 24`);
});

test('a spawn is named as a lair of its kind is: a keep a castle, a ruin the ruins of a place', () => {
  const [px, py] = spawnPixel();
  const kinds = [LOCATION_TYPES.DungeonKeep, LOCATION_TYPES.DungeonRuin];
  const [keeps, ruins] = kinds.map((locationType) => {
    const ofKind = template(505);
    Object.assign(ofKind.mapTableData, { locationType });
    return Array.from({ length: 12 }, (_, seed) => spawnCloneOn([ofKind], { salt: WORLD_SALT, px, py, dayRoll: { day: DAY, roll: rollOf(seed, 'small') } }).name);
  });
  assert.ok(ruins.every((name) => name.startsWith('Ruins of ')), ruins.join('; '));
  assert.ok(keeps.every((name) => /Castle|Tower|Guard|Hold|Fortress|Citadel/.test(name) && !name.startsWith('Ruins')), keeps.join('; '));
});

test('a spawn\'s own roll is its pixel\'s: Elite and sized as the world draws it, never huge or richer, and no other dungeon has one', () => {
  const layoutSeeds = new Set();
  const elites = new Set();
  let [px, py] = spawnPixel();
  for (let i = 0; i < 40; i += 1, [px, py] = spawnPixel(px + 1, py)) {
    const id = spawnedMapId(WORLD_SALT, px, py);
    const entry = ownSpawnEntryOf(id);
    assert.ok(entry && isDayRollFor(id, entry.roll), 'a roll a page can lay and a save can keep');
    assert.equal(entry.day, OWN_ROLL_DAY);
    assert.equal(entry.roll.elite, isEliteSpawn(WORLD_SALT, px, py));
    assert.equal(entry.roll.size, onlineDungeonSize({ mapTableData: { mapId: id } }));
    assert.notEqual(entry.roll.size, HUGE_DAY_SIZE);
    assert.equal(entry.roll.richness, 'normal');
    assert.deepEqual(ownSpawnEntryOf(id), entry, 'the same on every page and the server');
    layoutSeeds.add(entry.roll.layoutSeed);
    elites.add(entry.roll.elite);
  }
  assert.deepEqual([layoutSeeds.size, elites.size], [40, 2], 'a layout a pixel');
  assert.ok(OWN_ROLL_DAY > 0 && OWN_ROLL_DAY < DAY, 'a day its room can name and the service never draws');
  assert.equal(ownSpawnEntryOf(spawnedMapId(WORLD_SALT, 200, 100)), null, 'a Bay spawn');
  assert.equal(ownSpawnEntryOf(lairPlaceId(42)), null, 'a lair stands on its map id\'s own layout');
  assert.equal(ownSpawnEntryOf(187_853_213), null, 'a dungeon of MAPS.BSA\'s');
});

test('a spawn\'s plan takes the blocks of every template of its dungeon type and no other\'s, and a full one is no template\'s copy', () => {
  const [px, py] = spawnPixel();
  const layouts = new Set();
  const stems = new Set();
  for (let seed = 1; seed <= 60; seed += 1) {
    const roll = rollOf(seed, 'full');
    const chosen = spawnTemplateOfRoll(TEMPLATES, roll);
    const { blocks } = spawnCloneOn(TEMPLATES, { salt: WORLD_SALT, px, py, dayRoll: { day: DAY, roll } }).dungeon;
    assert.notDeepEqual(blocks, chosen.dungeon.blocks);
    assert.equal(interiorOf(blocks).length, 4, 'as many main blocks as its template');
    const names = blocks.map((/** @type {any} */ block) => block.blockName.slice(1, 4));
    const ownType = chosen.mapTableData.dungeonType === 8 ? ['303'] : ['101', '202'];
    assert.ok(names.every((/** @type {string} */ stem) => ownType.includes(stem)), `${names} of ${ownType}`);
    if (ownType.length > 1) stems.add([...new Set(names)].sort().join());
    layouts.add(JSON.stringify(blocks));
  }
  assert.ok(stems.has('101,202'), 'blocks of two dungeons in one plan');
  assert.ok(layouts.size > 50, `a layout a seed: ${layouts.size}`);
});

test('a spawn whose dungeon type has no blocks to plan from keeps its template\'s own', () => {
  const [px, py] = spawnPixel();
  const borderless = template(404);
  borderless.dungeon.blocks = borderless.dungeon.blocks.slice(0, 4);
  const laid = spawnCloneOn([borderless], { salt: WORLD_SALT, px, py, dayRoll: { day: DAY, roll: rollOf(9, 'small') } });
  assert.deepEqual(laid.dungeon.blocks, borderless.dungeon.blocks);
});

test('a location is laid on a roll when it is that roll, or both are the map id\'s own layout', () => {
  const roll = rollOf(3, 'small');
  const laid = { dayRoll: { day: DAY, roll } };
  assert.equal(isLaidOn(laid, { day: DAY, roll }), true);
  assert.equal(isLaidOn(laid, { day: DAY + 1, roll: { ...roll } }), false, 'another roll, even one alike, lays it again');
  assert.equal(isLaidOn({ dayRoll: { day: DAY, roll: null } }, { day: DAY + 1, roll: null }), true);
  assert.equal(isLaidOn({}, null), true, 'no roll either side');
  assert.equal(isLaidOn({ country: { dayRoll: { day: DAY, roll } } }, { day: DAY, roll }), true, 'a lair keeps its roll in its countryside record');
});

/**
 * The page's two spawn hosts over fakes, the world host's handles each a test's to move: the map files all land but
 * where `sea` says, a book whose rolls in force the test sets unless it hands `dayBook`, and no tiers, places or roads.
 */
function spawnHosts({ sea = () => false, booked = true, dayBook = /** @type {any} */ (null) } = {}) {
  /** @type {Map<number, { day: number, roll: any }>} */
  const inForce = new Map();
  const book = { inForce: (/** @type {number} */ id) => inForce.get(id) ?? { day: DAY, roll: null } };
  const locationIndex = new Map();
  const maps = {
    getRegionIndexAt: () => 62,
    getPoliticIndex: () => 190,
    getClimateIndex: (/** @type {number} */ x, /** @type {number} */ y) => (sea(x, y) ? CLIMATES.Ocean : 231),
  };
  const params = new Set(['online']);
  const terrainGen = { roads: () => null };
  const ledger = createSpawnLedger();
  let gen = 0;
  /** @type {any} */
  let ground = null;
  const handles = {
    _arenaTemplates: null, _capitalBase: null, _countryTemplates: [], _insideSpawn: () => false, _spawnGround: () => true,
    _spawnLedger: ledger, _spawnSalt: WORLD_SALT, _spawnUnroaded: new Set(), etherPlaceAt: () => null, etherSea: false,
    locationIndex, maps, params, terrainGen, zoneHalls: { standIn: () => null }, dungeonDayBook: booked ? (dayBook ?? book) : null,
    provinceQuestPlaces: { placeOnPixel: () => false }, _spawnTemplates: TEMPLATES, built: new Map(),
    get _locIndexGen() { return gen; }, set _locIndexGen(v) { gen = v; },
    _spawnClock: () => NaN,
    get _spawnCloneAt() { return ground._spawnCloneAt; },
    arenaLocationAt: () => null, capitalLocationAt: () => null, countryLocationAt: () => null, lairLocationAt: () => null,
  };
  const { _locationToBuild } = createSpawnStand(handles);
  ground = createSpawnGroundHost(Object.assign(handles, { _locationToBuild }));
  return { inForce, locationIndex, ground, _locationToBuild };
}

test('the page lays a spawn past the Bay from the roll in force, and a stood spawn is laid again when its roll moves', () => {
  const [px, py] = spawnPixel();
  const id = spawnedMapId(WORLD_SALT, px, py);
  const { inForce, locationIndex, ground, _locationToBuild } = spawnHosts();
  const first = _locationToBuild(px, py);
  assert.deepEqual(first.dayRoll, { day: DAY, roll: null }, 'not asked for yet: the map id\'s own, kept as the day\'s');
  assert.equal(locationIndex.get(`${px},${py}`), first);
  assert.equal(_locationToBuild(px, py), first, 'the roll in force is the one it stands on: kept');
  const roll = rollOf(42, 'small', true);
  inForce.set(id, { day: DAY, roll });
  const again = _locationToBuild(px, py);
  assert.notEqual(again, first, 'a roll that came lays it again');
  assert.equal(again.dayRoll.roll, roll);
  assert.deepEqual(again, spawnCloneOn(TEMPLATES, { salt: WORLD_SALT, px, py, where: { regionIndex: 62, regionName: again.regionName, politic: 190, climate: again.climate }, dayRoll: { day: DAY, roll } }));
  assert.equal(locationIndex.get(`${px},${py}`), again, 'stood in the index');
  assert.equal(_locationToBuild(px, py), again);
  assert.equal(ground.tvSpawnAt(px, py).dayRoll.roll, roll, 'the Overworld marks the spawn the roll lays');
  const bay = [200, 120];
  assert.equal('dayRoll' in (ground._spawnCloneAt(bay[0], bay[1]) ?? {}), false, 'a Bay spawn never rerolls');
});

test('a spawn whose roll has not come stands on its own, kept as it is until one does; a record from before the rolls holds the Bay\'s clone', async () => {
  const [px, py] = spawnPixel();
  const id = spawnedMapId(WORLD_SALT, px, py);
  const clock = fakeClock();
  const today = dungeonDayOf(clock.nowMs());
  const dayBook = bookOn(clock, fakeDoor(answerFor(today)));
  const { _locationToBuild } = spawnHosts({ dayBook });
  const first = _locationToBuild(px, py);
  assert.deepEqual(dayRollOf(first), ownSpawnEntryOf(id));
  assert.equal(rolledDayOf(first), OWN_ROLL_DAY, 'a room of its own, never the clone\'s');
  const copied = TEMPLATES.some((bayDungeon) => bayDungeon.dungeon.blocks === first.dungeon.blocks || first.name.includes(bayDungeon.name));
  assert.equal(copied, false, 'no Bay dungeon\'s plan or name');
  assert.equal(_locationToBuild(px, py), first, 'built again with none come: the same spawn');
  dayBook.want([id]);
  await clock.advance(DAY_ROLLS_GATHER_MS);
  const rolled = _locationToBuild(px, py);
  assert.equal(rolledDayOf(rolled), today, 'the day\'s roll came');
  dayBook.hold(id, { day: today, roll: null }, 'quest:1:_place_');
  const before = _locationToBuild(px, py);
  const { climate, regionName } = before;
  assert.deepEqual(before, { ...synthesizeDungeonLocation(pickTemplate(TEMPLATES, WORLD_SALT, px, py), { salt: WORLD_SALT, px, py, elite: isEliteSpawn(WORLD_SALT, px, py), where: { regionIndex: 62, regionName, politic: 190, climate } }), dayRoll: { day: today, roll: null } });
  assert.equal(rolledDayOf(before), null, 'in the room it was made in');
  dayBook.stop();
});

test('the spawns asked for near the player are those past the Bay the roll stands, on land, and none without a book', () => {
  const [px, py] = spawnPixel(2600, -1100);
  const sea = (/** @type {number} */ x) => x > px + 2;
  const { ground } = spawnHosts({ sea });
  const reach = 4;
  const ids = ground.spawnIdsNear(px, py, reach);
  const expected = [];
  for (let y = py - reach; y <= py + reach; y += 1) {
    for (let x = px - reach; x <= px + reach; x += 1) if (!sea(x) && spawnsDungeon(WORLD_SALT, x, y)) expected.push(spawnedMapId(WORLD_SALT, x, y));
  }
  assert.ok(expected.length >= 5, `a few to ask for: ${expected.length}`);
  assert.deepEqual(ids, expected);
  assert.ok(ids.every(isSpawnWorldId));
  assert.deepEqual(ground.spawnIdsNear(400, 200, reach), [], 'the Bay\'s spawns never reroll');
  assert.deepEqual(spawnHosts({ booked: false }).ground.spawnIdsNear(px, py, reach), [], 'offline: no book, nothing asked');
});
