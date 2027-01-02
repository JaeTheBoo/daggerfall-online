// Which of the day's dungeons a pack takes and what it lays (src/world/dungeonPacks/packDraw.js): the same from one roll
// on every machine, on the day's own plan, under one name on the map and in the ground. Then the land an entrance shapes (packLand.js), the clock an animated model keeps (packAnimation.js), the bench's own days
// (src/scenes/dungeonPackBench.js) and the music a whole dungeon brings (src/scenes/dungeonPackAir.js).
import test from 'node:test';
import assert from 'node:assert/strict';
import { openPack } from '../../src/world/dungeonPacks/packBlocks.js';
import { openedPacks, _resetPacks } from '../../src/world/dungeonPacks/openPacks.js';
import { readDungeonPack } from '../../src/world/dungeonPacks/packFormat.js';
import { isPackedAs, layLentCell, layPackDay, layPackDungeon, packChoice, packDayName, packDayOf, packDungeonName, withDayPack } from '../../src/world/dungeonPacks/packDraw.js';
import { advanceAnimation, animatedMatrix, animationClock, clockAtPart, roundPart } from '../../src/world/dungeonPacks/packAnimation.js';
import { packLandOf, shapePackLand } from '../../src/world/dungeonPacks/packLand.js';
import { DUNGEON_PACKS } from '../../src/world/dungeonPacks/packList.js';
import { PACK_ROOM_FROM } from '../../src/world/dungeonPacks/packNumbers.js';
import { benchDungeonDays, packBenchLocation, pagePackEntries } from '../../src/scenes/dungeonPackBench.js';
import { createPackScore } from '../../src/scenes/dungeonPackAir.js';
import { isDayRollFor } from '../../src/world/dungeon/dungeonDayRoll.js';
import { curatedTakes } from '../../src/world/dungeon/curatedSplice.js';
import { dungeonLocationFor, dungeonRoomSize } from '../../src/world/smallerDungeons.js';
import { HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, STREAMING_TERRAIN_SCALE } from '../../src/world/terrain/terrainSampler.js';
import { lairPlaceId } from '../../src/world/tamrielDungeons.js';
import { LOCATION_TYPES } from '../../src/formats/mapsFile.js';
import { standElite } from '../../game-server/src/eliteStand.js';
import { trs } from '../../src/world/mat4.js';
import { fadingService } from '../fakeMusicService.mjs';
import { lairOf, packBlocks, packEntry, packJson, plannedLair, seedList } from './dungeonPackFixture.mjs';

test.afterEach(_resetPacks);

const NAMES = { starts: ['Bth'], middles: ['a', 'u'], ends: ['zak', 'ndur'], frames: ['%s', 'Halls of %s'] };
/** Opens the made-up pack. @param {any} [entry] @param {any} [json] */
const opened = (entry, json) => openPack(packEntry({ names: NAMES, ...entry }), readDungeonPack(packJson(json)), packBlocks());
/** A lair's roll. @param {number} layoutSeed @param {any} [more] */
const roll = (layoutSeed, more = {}) => ({ kind: LOCATION_TYPES.DungeonRuin, dungeonType: 0, size: 'medium', richness: 'normal', layoutSeed, nameSeed: 1, ...more });
const day = (layoutSeed, more) => ({ day: 20_900, roll: roll(layoutSeed, more) });
const seeds = seedList(2000);
/** A place on the land, as a pack asks of it: on no zone unless one is named. @param {?string} province @param {?string} [zone] */
const place = (province, zone = null) => ({ province, zone });
const SKYRIM = place('Skyrim');
/** The pack a day's roll is taken by. @param {any} dayRoll */
const taker = (dayRoll, type = LOCATION_TYPES.DungeonRuin, where = SKYRIM) => packDayOf(dayRoll, type, where, openedPacks())?.open ?? null;
/** How many of `seeds` a draw takes, in parts of one. @param {(seed: number) => any} isTaken */
const shareOf = (isTaken) => seeds.filter(isTaken).length / seeds.length;

test('a pack takes its share of the dungeons in its provinces from its first day on, and no other', () => {
  opened();
  const share = shareOf((seed) => taker(day(seed)));
  assert.ok(share > 0.08 && share < 0.12, `one in ten: ${share}`);
  const seed = seeds.find((s) => taker(day(s)));
  assert.ok(taker({ ...day(seed), day: 20_000 }), 'its first day');
  assert.equal(taker({ ...day(seed), day: 19_999 }), null, 'the day before');
  assert.equal(taker(day(seed), LOCATION_TYPES.DungeonRuin, place('Elsweyr')), null, 'a province it does not name');
  assert.equal(taker(day(seed), LOCATION_TYPES.DungeonRuin, place(null)), null, 'the Bay');
  assert.equal(taker(day(seed), LOCATION_TYPES.Graveyard), null, 'a graveyard');
  assert.ok(taker(day(seed, { elite: true })), 'an Elite dungeon as any other');
  assert.equal(taker({ day: 20_900, roll: null }), null, 'a dungeon on its map id\'s own layout');
  assert.equal(taker(null), null);
});

test('a pack that names zones takes each zone\'s own rate, whatever its province', () => {
  opened({ zones: { snow: 0.3, ash: 0.1 }, share: 1 });
  const rateIn = (/** @type {?string} */ zone, province = 'Skyrim') => shareOf((seed) => taker(day(seed), LOCATION_TYPES.DungeonRuin, place(province, zone)));
  assert.ok(Math.abs(rateIn('snow') - 0.3) < 0.04, `three in ten: ${rateIn('snow')}`);
  assert.ok(Math.abs(rateIn('ash', 'Morrowind') - 0.1) < 0.03, `one in ten: ${rateIn('ash', 'Morrowind')}`);
  assert.equal(rateIn('marsh'), 0, 'a zone it does not name');
  assert.equal(rateIn(null), 0, 'the Bay and the sea');
});

test('a second pack takes none of the first one\'s dungeons', () => {
  const first = opened({ number: 2, share: 0.5 });
  const alone = seeds.filter((seed) => taker(day(seed)) === first);
  opened({ number: 3, share: 0.5 });
  for (const seed of alone) assert.equal(taker(day(seed)), first);
});

test('a regular dungeon may be lent one cell: its name, its entrance and its enemies stay its own', () => {
  const open = opened({ share: 0.1, lends: { chance: 0.2, blocks: ['NTST1002.RDB', 'NTST1003.RDB', 'BTST1002.RDB'] }, foes: [1, 2, 3] });
  const dayOf = (/** @type {number} */ seed, type = LOCATION_TYPES.DungeonRuin, where = SKYRIM) => packDayOf(day(seed), type, where, openedPacks());
  const isLent = (/** @type {number} */ seed) => dayOf(seed)?.isOneCell;
  assert.ok(Math.abs(shareOf(isLent) - 0.18) < 0.03, `a fifth of the nine in ten it does not take: ${shareOf(isLent)}`);
  for (const seed of seeds.filter(isLent)) {
    for (const size of ['small', 'huge']) {
      const lair = plannedLair(roll(seed, { size }));
      const laid = withDayPack(lair, SKYRIM, openedPacks());
      const changed = laid.dungeon.blocks.filter((/** @type {any} */ block, /** @type {number} */ i) => block.blockName !== lair.dungeon.blocks[i].blockName);
      assert.equal(changed.length, 1, 'one cell of it');
      assert.ok(open.entry.lends.blocks.includes(changed[0].blockName));
      assert.equal(changed[0].isStartingBlock, false, 'the way in stays its own');
      assert.equal(changed[0].blockName[0], size === 'small' ? 'B' : 'N', 'an inner block where it has one to spare');
      assert.deepEqual(laid.dungeon.blocks.map((/** @type {any} */ b) => [b.x, b.z]), lair.dungeon.blocks.map((/** @type {any} */ b) => [b.x, b.z]));
      assert.deepEqual([laid.name, laid.exterior, laid.mapTableData], [lair.name, lair.exterior, lair.mapTableData]);
      assert.equal(laid.pack.foes, null);
      assert.equal(packDayName(dayOf(seed), roll(seed)), null, 'the map says its own name');
      assert.equal(curatedTakes(laid), false, 'a page without the pack asks for another room');
    }
  }
  const [seed] = seeds.filter(isLent);
  assert.equal(dayOf(seed, LOCATION_TYPES.Graveyard), null, 'never a graveyard');
  assert.equal(dayOf(seed, LOCATION_TYPES.DungeonRuin, place('Elsweyr')), null, 'never where the pack has no dungeons');
  assert.equal(packDayOf(day(seed, { elite: true }), LOCATION_TYPES.DungeonRuin, SKYRIM, openedPacks())?.isOneCell, true, 'an Elite one as any other');
});

test('the map\'s name for a dungeon is the name it is laid under, and a lair keeps all else it had', () => {
  opened({ share: 1, foes: [5, 6, 7] });
  for (const seed of seeds.slice(0, 200)) {
    const location = plannedLair(roll(seed));
    const laid = withDayPack(location, SKYRIM, openedPacks());
    assert.equal(laid.name, packDayName(packDayOf(location.country.dayRoll, LOCATION_TYPES.DungeonRuin, SKYRIM, openedPacks()), roll(seed)));
    assert.equal(laid.mapTableData.mapId, location.mapTableData.mapId);
    assert.equal(laid.country, location.country);
    assert.equal(laid.dungeon.recordElement, location.dungeon.recordElement, 'its own id seeds its loot and foes');
    assert.equal(laid.dungeon.header.blockCount, laid.dungeon.blocks.length);
    assert.deepEqual(laid.exterior.exteriorData.blockNames.length, 1);
    assert.equal(laid.exterior.exteriorData.buildingCount, 0);
    assert.deepEqual(laid.pack.foes, [5, 6, 7], 'who lives in it is the pack\'s to say');
  }
  const away = lairOf(roll(seeds[0]));
  assert.equal(withDayPack(away, place('Elsweyr'), openedPacks()), away, 'a dungeon no pack takes is itself');
  assert.match(packDungeonName({ names: NAMES }, 5), /^(Halls of )?Bth[au](zak|ndur)$/);
  assert.equal(packDungeonName({}, 5), null);
});

test('a dungeon is laid again when the draw\'s answer for it moves, and kept while it does not', () => {
  opened({ share: 1 });
  const lair = plannedLair(roll(seeds[0]));
  const ask = (where = SKYRIM) => packDayOf(lair.country.dayRoll, LOCATION_TYPES.DungeonRuin, where, openedPacks());
  const laid = layPackDay(lair, ask());
  assert.ok(isPackedAs(laid, ask()), 'the same answer, asked again');
  assert.equal(isPackedAs(laid, ask(place('Elsweyr'))), false, 'its land turned out to be elsewhere');
  assert.equal(isPackedAs(laid, { ...ask(), isOneCell: true }), false);
  assert.equal(isPackedAs(laid, { ...ask(), open: opened({ number: 8 }) }), false, 'another pack takes it now');
  assert.ok(isPackedAs(lair, null) && !isPackedAs(lair, ask()), 'one no pack was asked for');
});

test('a dungeon made whole stands as it was made, with its music, its sky and its entrance', () => {
  const open = opened();
  const seed = seeds.find((s) => packChoice(open, { layoutSeed: s }).whole);
  const laid = layPackDungeon(lairOf(roll(seed)), open, roll(seed));
  assert.equal(laid.name, 'The Whole One');
  assert.deepEqual(laid.dungeon.blocks.map((b) => [b.x, b.z, b.blockName, b.isStartingBlock]), [[0, 0, 'NTST1002.RDB', true], [0, -1, 'BTST1001.RDB', false]]);
  assert.equal(laid.mapTableData.dungeonType, 9);
  assert.deepEqual(laid.exterior.exteriorData.blockNames, ['DTST1002.RMB'], 'an entrance no random dungeon takes may be a whole one\'s');
  assert.deepEqual({ ...laid.pack }, { number: 7, land: [], song: 'DUNGEON5.HMI', music: 'music/0.ogg', sky: 'sky/0.png', foes: null, eliteCopies: null });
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
  const elite = { ...spawn, elite: true, name: `Elite ${spawn.name}` };
  assert.equal(layPackDungeon(elite, open, roll(3), { whole: null, entrance: null, name: 'Bthazak' }).name, 'Elite Bthazak (1120,-204)', 'an Elite one still says so');
  const wide = { ...open.pack.dungeons[0], exterior: { width: 8, height: 8, blocks: Array(64).fill('DTST1002.RMB') } };
  assert.equal(layPackDungeon(spawn, open, roll(3), { whole: wide, entrance: null, name: 'Wide' }).exterior, spawn.exterior, 'too wide to stand beside a player');
  assert.equal(layPackDungeon(lairOf(roll(3)), open, roll(3), { whole: wide, entrance: null, name: 'Wide' }).exterior.exteriorData.width, 8);
});

test('an Elite dungeon of a pack stands three monsters a marker, and two where it is huge; with one cell of it, always three', () => {
  const open = opened({ lends: { chance: 1, blocks: ['BTST1002.RDB'] } });
  const standsOf = (/** @type {any} */ location) => standElite([{ x: 0, y: 0, z: 0 }], { ...location, elite: true }, { raycast: () => 0 }).length;
  for (const size of ['small', 'medium', 'full', 'huge']) {
    const sized = roll(3, { size });
    assert.equal(standsOf(layPackDungeon(plannedLair(sized), open, sized)), size === 'huge' ? 2 : 3, size);
    assert.equal(standsOf(layLentCell(plannedLair(sized), open, sized)), 3, `${size}, one cell`);
  }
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
  assert.deepEqual([entry.number, entry.fromDay, entry.zones, entry.share, entry.provinces.length], [DUNGEON_PACKS[0].number, 0, undefined, 1, 9]);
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
