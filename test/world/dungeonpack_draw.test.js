// Which of the day's dungeons a pack takes and what it lays (src/world/dungeonPacks/packDraw.js): the same from one roll
// on every machine, closed on every side, within its budget, under one name on the map and in the ground. Then the land
// an entrance shapes (packLand.js), the clock an animated model keeps (packAnimation.js), the bench's own days
// (src/scenes/dungeonPackBench.js) and the music a whole dungeon brings (src/scenes/dungeonPackAir.js).
import test from 'node:test';
import assert from 'node:assert/strict';
import { openPack } from '../../src/world/dungeonPacks/packBlocks.js';
import { openedPacks, _resetPacks } from '../../src/world/dungeonPacks/openPacks.js';
import { readDungeonPack } from '../../src/world/dungeonPacks/packFormat.js';
import { layPackDungeon, packChoice, packDungeonName, packNameOfDay, packOfDay, randomPackBlocks, withDayPack } from '../../src/world/dungeonPacks/packDraw.js';
import { advanceAnimation, animatedMatrix, animationClock, clockAtPart, roundPart } from '../../src/world/dungeonPacks/packAnimation.js';
import { packLandOf, shapePackLand } from '../../src/world/dungeonPacks/packLand.js';
import { DUNGEON_PACKS } from '../../src/world/dungeonPacks/packList.js';
import { PACK_ROOM_FROM } from '../../src/world/dungeonPacks/packNumbers.js';
import { benchDungeonDays, packBenchLocation, pagePackEntries } from '../../src/scenes/dungeonPackBench.js';
import { createPackScore } from '../../src/scenes/dungeonPackAir.js';
import { DAY_ROLL_SIZES, isDayRollFor } from '../../src/world/dungeon/dungeonDayRoll.js';
import { curatedTakes } from '../../src/world/dungeon/curatedSplice.js';
import { dungeonLocationFor, dungeonRoomSize } from '../../src/world/smallerDungeons.js';
import { HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, STREAMING_TERRAIN_SCALE } from '../../src/world/terrain/terrainSampler.js';
import { lairPlaceId } from '../../src/world/tamrielDungeons.js';
import { LOCATION_TYPES } from '../../src/formats/mapsFile.js';
import { trs } from '../../src/world/mat4.js';
import { fadingService } from '../fakeMusicService.mjs';
import { lairOf, packBlocks, packEntry, packJson } from './dungeonPackFixture.mjs';

test.afterEach(_resetPacks);

const NAMES = { starts: ['Bth'], middles: ['a', 'u'], ends: ['zak', 'ndur'], frames: ['%s', 'Halls of %s'] };
/** Opens the made-up pack. @param {any} [entry] @param {any} [json] */
const opened = (entry, json) => openPack(packEntry({ names: NAMES, ...entry }), readDungeonPack(packJson(json)), packBlocks());
/** A lair's roll. @param {number} layoutSeed @param {any} [more] */
const roll = (layoutSeed, more = {}) => ({ kind: LOCATION_TYPES.DungeonRuin, dungeonType: 0, size: 'medium', richness: 'normal', layoutSeed, nameSeed: 1, ...more });
const day = (layoutSeed, more) => ({ day: 20_900, roll: roll(layoutSeed, more) });
const seeds = Array.from({ length: 2000 }, (_, i) => Math.imul(i + 1, 2654435761) >>> 0);

test('a pack takes its share of the dungeons in its provinces from its first day on, and no other', () => {
  opened();
  const taken = (dayRoll, type = LOCATION_TYPES.DungeonRuin, province = 'Skyrim') => packOfDay(dayRoll, type, province, openedPacks());
  const share = seeds.filter((seed) => taken(day(seed))).length / seeds.length;
  assert.ok(share > 0.08 && share < 0.12, `one in ten: ${share}`);
  const seed = seeds.find((s) => taken(day(s)));
  assert.ok(taken({ ...day(seed), day: 20_000 }), 'its first day');
  assert.equal(taken({ ...day(seed), day: 19_999 }), null, 'the day before');
  assert.equal(taken(day(seed), LOCATION_TYPES.DungeonRuin, 'Elsweyr'), null, 'a province it does not name');
  assert.equal(taken(day(seed), LOCATION_TYPES.DungeonRuin, null), null, 'the Bay');
  assert.equal(taken(day(seed), LOCATION_TYPES.Graveyard), null, 'a graveyard');
  assert.equal(taken(day(seed, { elite: true })), null, 'an Elite dungeon');
  assert.equal(taken({ day: 20_900, roll: null }), null, 'a dungeon on its map id\'s own layout');
  assert.equal(taken(null), null);
});

test('a second pack takes none of the first one\'s dungeons', () => {
  const first = opened({ number: 2, share: 0.5 });
  const alone = seeds.filter((seed) => packOfDay(day(seed), LOCATION_TYPES.DungeonRuin, 'Skyrim', openedPacks()) === first);
  opened({ number: 3, share: 0.5 });
  for (const seed of alone) assert.equal(packOfDay(day(seed), LOCATION_TYPES.DungeonRuin, 'Skyrim', openedPacks()), first);
});

test('a random dungeon is closed on every side, holds what its budget says, and begins where a player can arrive', () => {
  const { cells } = readDungeonPack(packJson());
  const cost = new Map(cells.map((cell) => [cell.block, cell]));
  const most = { triangles: 9000, monsters: 60 };
  const counts = new Set();
  for (const size of DAY_ROLL_SIZES)
    for (const layoutSeed of seeds.slice(0, 200)) {
      const laid = randomPackBlocks(cells, { size, layoutSeed }, most);
      const at = new Map(laid.map((b) => [`${b.x},${b.z}`, b]));
      assert.equal(at.size, laid.length, 'one cell a place');
      const starts = laid.filter((b) => b.isStartingBlock);
      assert.equal(starts.length, 1);
      assert.ok(cost.get(starts[0].blockName).start);
      for (const b of laid) if (b.blockName[0] === 'N') for (const [x, z] of [[0, 1], [1, 0], [0, -1], [-1, 0]]) assert.ok(at.has(`${b.x + x},${b.z + z}`), 'a side left open');
      for (const key of ['triangles', 'monsters']) assert.ok(laid.reduce((n, b) => n + cost.get(b.blockName)[key], 0) <= most[key], `${key} over the budget`);
      counts.add(laid.filter((b) => b.blockName[0] === 'N').length);
    }
  assert.deepEqual([...counts].sort(), [1, 2, 3], 'a larger roll lays more');
  assert.deepEqual(randomPackBlocks(cells, { size: 'huge', layoutSeed: 5 }, most), randomPackBlocks(cells, { size: 'huge', layoutSeed: 5 }, most));
});

test('a pack with no border of its own takes the dungeon\'s, and one with nothing to arrive in lays nothing', () => {
  const { cells } = readDungeonPack(packJson());
  const inner = cells.filter((cell) => cell.block[0] === 'N');
  const laid = randomPackBlocks(inner, { size: 'small', layoutSeed: 1 }, { triangles: 9000, monsters: 60, borders: ['B0000001.RDB'] });
  assert.equal(laid.filter((b) => b.blockName === 'B0000001.RDB').length, 4);
  assert.equal(randomPackBlocks(inner, { size: 'small', layoutSeed: 1 }, { triangles: 9000, monsters: 60 }), null);
  assert.equal(randomPackBlocks(cells.filter((cell) => !cell.start), { size: 'small', layoutSeed: 1 }, { triangles: 9000, monsters: 60 }), null);
});

test('the map\'s name for a dungeon is the name it is laid under, and a lair keeps all else it had', () => {
  opened({ share: 1 });
  for (const seed of seeds.slice(0, 200)) {
    const location = lairOf(roll(seed));
    const laid = withDayPack(location, 'Skyrim', openedPacks());
    assert.equal(laid.name, packNameOfDay(location.country.dayRoll, LOCATION_TYPES.DungeonRuin, 'Skyrim', openedPacks()));
    assert.equal(laid.mapTableData.mapId, location.mapTableData.mapId);
    assert.equal(laid.country, location.country);
    assert.equal(laid.dungeon.recordElement, location.dungeon.recordElement, 'its own id seeds its loot and foes');
    assert.equal(laid.dungeon.header.blockCount, laid.dungeon.blocks.length);
    assert.deepEqual(laid.exterior.exteriorData.blockNames.length, 1);
    assert.equal(laid.exterior.exteriorData.buildingCount, 0);
  }
  const away = lairOf(roll(seeds[0]));
  assert.equal(withDayPack(away, 'Elsweyr', openedPacks()), away, 'a dungeon no pack takes is itself');
  assert.match(packDungeonName({ names: NAMES }, 5), /^(Halls of )?Bth[au](zak|ndur)$/);
  assert.equal(packDungeonName({}, 5), null);
});

test('a dungeon made whole stands as it was made, with its music, its sky and its entrance', () => {
  const open = opened();
  const seed = seeds.find((s) => packChoice(open, { layoutSeed: s }).whole);
  const laid = layPackDungeon(lairOf(roll(seed)), open, roll(seed));
  assert.equal(laid.name, 'The Whole One');
  assert.deepEqual(laid.dungeon.blocks.map((b) => [b.x, b.z, b.blockName, b.isStartingBlock]), [[0, 0, 'NTST1002.RDB', true], [0, -1, 'BTST1001.RDB', false]]);
  assert.equal(laid.mapTableData.dungeonType, 9);
  assert.deepEqual(laid.exterior.exteriorData.blockNames, ['DTST1002.RMB'], 'an entrance no random dungeon takes may be a whole one\'s');
  assert.deepEqual({ ...laid.pack }, { number: 7, land: [], song: 'DUNGEON5.HMI', music: 'music/0.ogg', sky: 'sky/0.png' });
  const random = seeds.find((s) => !packChoice(open, { layoutSeed: s }).whole);
  const drawn = layPackDungeon(lairOf(roll(random)), open, roll(random));
  assert.deepEqual([drawn.pack.song, drawn.pack.music, drawn.pack.sky], [null, null, null]);
  assert.deepEqual([...drawn.pack.land[0]], [8, 8, 250]);
});

test('a pack\'s dungeon has a room of its own, is built whole, and takes no curated block', () => {
  const open = opened();
  const laid = layPackDungeon(lairOf(roll(3)), open, roll(3));
  assert.equal(curatedTakes(laid), false);
  assert.equal(curatedTakes(lairOf(roll(3))), true);
  const built = dungeonLocationFor(laid, { online: true });
  assert.equal(built.dungeon.blocks.length, laid.dungeon.blocks.length, 'the online size leaves none of its cells out');
  assert.match(String(JSON.stringify(dungeonRoomSize(built))), new RegExp(String(PACK_ROOM_FROM + 3)), 'its room says whose cells and which files');
});

test('a spawned dungeon keeps its square in its name, and its distance from the player\'s own', () => {
  const open = opened();
  const spawn = { ...lairOf(roll(3)), spawned: true, name: 'Ruins of Nobody (1120,-204)', country: undefined, dayRoll: day(3) };
  const laid = layPackDungeon(spawn, open, roll(3), { whole: null, entrance: open.pack.entrances[0], name: 'Bthazak' });
  assert.equal(laid.name, 'Bthazak (1120,-204)');
  const wide = { ...open.pack.dungeons[0], exterior: { width: 8, height: 8, blocks: Array(64).fill('DTST1002.RMB') } };
  assert.equal(layPackDungeon(spawn, open, roll(3), { whole: wide, entrance: null, name: 'Wide' }).exterior, spawn.exterior, 'too wide to stand beside a player');
  assert.equal(layPackDungeon(lairOf(roll(3)), open, roll(3), { whole: wide, entrance: null, name: 'Wide' }).exterior.exteriorData.width, 8);
});

test('an entrance raises and lowers the corners of its own ground, and never its pixel\'s edge', () => {
  const metres = (/** @type {number} */ v) => v * MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE;
  const samples = new Float32Array(HEIGHTMAP_DIMENSION ** 2).fill(0.1);
  const land = packLandOf({ pack: { land: [[0, 0, 250], [3, 1, -100], [16, 16, 300]] } }, () => ({ x: 56, y: 60 }));
  shapePackLand(samples, land);
  const at = (/** @type {number} */ x, /** @type {number} */ y) => Math.round((metres(samples[x * HEIGHTMAP_DIMENSION + y]) - metres(0.1)) * 100) / 100;
  assert.deepEqual([at(56, 60), at(59, 61), at(72, 76), at(57, 60)], [2.5, -1, 3, 0]);
  const edge = new Float32Array(HEIGHTMAP_DIMENSION ** 2).fill(0.1);
  shapePackLand(edge, { x: 0, y: 112, corners: [[0, 3, 500], [4, 16, 500]] });
  assert.ok(edge.every((v) => v === edge[0]), 'the next pixel meets it');
  assert.equal(packLandOf({ pack: { land: [] } }, () => ({ x: 0, y: 0 })), null);
  assert.equal(packLandOf({}, () => ({ x: 0, y: 0 })), null);
});

test('an animated model comes to the same pose however its time is cut up', () => {
  const animation = { active: true, steps: [{ do: 'move', by: [3, 0, 0], seconds: 2 }, { do: 'turn', by: [0, 90, 0], seconds: 1 }, { do: 'wait', by: [0, 0, 0], seconds: 0.5 }] };
  const base = trs(10, 5, 0, 0, 0, 0, 1, 2, 4);
  const poseAfter = (/** @type {number[]} */ parts) => {
    const clock = animationClock();
    for (const seconds of parts) advanceAnimation(animation, clock, seconds);
    return { clock, matrix: [...animatedMatrix(animation, clock, base)].map((v) => Math.round(v * 1e4) / 1e4 + 0) };
  };
  const once = poseAfter([5]);
  assert.deepEqual(poseAfter(Array(500).fill(0.01)).matrix, once.matrix);
  assert.deepEqual([once.matrix[12], once.matrix[13]], [15.25, 5], 'one round of 3 m, then a second and a half of the next');
  const size = (/** @type {number} */ c) => Math.round(Math.hypot(once.matrix[c], once.matrix[c + 1], once.matrix[c + 2]) * 1000) / 1000;
  assert.deepEqual([size(0), size(4), size(8)], [1, 2, 4], 'a turn keeps its size');
  const clock = animationClock();
  clockAtPart(animation, clock, 0.75);
  assert.ok(Math.abs(roundPart(animation, clock) - 0.75) < 1e-9, 'a save\'s part of its round is where it stands');
  const late = animationClock();
  advanceAnimation(animation, late, 1e7);
  assert.ok(late.elapsed < 2, 'a page that slept for months goes on at once');
});

test('the bench opens one pack for every dungeon past the Bay, and never on an online page', async () => {
  assert.equal(pagePackEntries(''), DUNGEON_PACKS);
  assert.equal(pagePackEntries('?online&pack=dwemer-ruin'), DUNGEON_PACKS);
  const [entry, ...more] = pagePackEntries('?world&pack=dwemer-ruin');
  assert.equal(more.length, 0);
  assert.deepEqual([entry.number, entry.fromDay, entry.share, entry.provinces.length], [DUNGEON_PACKS[0].number, 0, 1, 9]);
  assert.equal(pagePackEntries('?pack=mine')[0].slug, 'mine', 'one no list names yet');
  assert.equal(benchDungeonDays(new URLSearchParams('online&pack=x')), null);
  assert.equal(benchDungeonDays(new URLSearchParams('world')), null);
  const door = benchDungeonDays(new URLSearchParams('world&pack=x'));
  const ids = [lairPlaceId(137_484), lairPlaceId(5)];
  const { data } = await door.days(ids);
  for (const id of ids) {
    assert.ok(isDayRollFor(id, data.rolls[id]), 'a roll the book takes');
    assert.notEqual(data.rolls[id].kind, LOCATION_TYPES.Graveyard);
  }
  assert.deepEqual((await door.days(ids)).data, data, 'the same all day');
});

test('the dungeon page\'s bench stands a cell among its borders, or says there is no such name', () => {
  opened();
  const template = lairOf(roll(1), { climate: {} });
  const maps = { regionCount: 1, getRegion: () => ({ locationCount: 1 }), baseLocationCount: () => 1, getLocation: () => template };
  const benched = (/** @type {string} */ query) => packBenchLocation(new URLSearchParams(query), maps)?.location;
  const names = (/** @type {any} */ location) => location.dungeon.blocks.map((/** @type {any} */ b) => b.blockName);
  assert.deepEqual(names(benched('dungeon=hall&pack=test-pack')), ['NTST1001.RDB', ...Array(4).fill('BTST1001.RDB')]);
  assert.deepEqual(names(benched('dungeon=Heavy Edge&pack=test-pack')), ['NTST1001.RDB', ...Array(4).fill('BTST1002.RDB')], 'a border round a cell');
  assert.equal(benched('dungeon=The Whole One&pack=test-pack').pack.sky, 'sky/0.png');
  assert.ok(names(benched('dungeon=&seed=4&pack=test-pack')).length >= 2);
  assert.equal(benched('dungeon=Hall'), undefined);
  assert.throws(() => benched('dungeon=Nowhere&pack=test-pack'), /no dungeon and no cell named Nowhere/);
  assert.throws(() => benched('dungeon=&pack=other'), /no pack is open/);
});

test('a whole dungeon\'s music plays while the player is in it, its song where its file would not', async () => {
  const { svc, log, flush, filePlayer } = await fadingService();
  svc._audioPlayer = null;
  svc._ensureAudioPlayer = () => (svc._audioPlayer ??= filePlayer());
  opened();
  const pack = { number: 7, land: [], song: 'RAIN', music: 'music/0.ogg', sky: null };
  /** @type {any} */
  let place = null;
  const score = createPackScore({ music: svc, place: () => place });
  assert.equal(score.frame(), false, 'nothing is held outside it');
  place = { pack: { ...pack, music: null } };
  assert.equal(score.frame(), true);
  flush();
  assert.ok(log.some((line) => line.includes('play RAIN')), log.join(', '));
  assert.equal(svc.registerTrack('pack:broken', async () => null), true);
  svc._tracks.set('pack:broken', null);
  assert.equal(svc.registerTrack('pack:broken', async () => null), false, 'one that would not play is not asked for every frame');
  place = {};
  assert.equal(score.frame(), false, 'let go at the door');
});
