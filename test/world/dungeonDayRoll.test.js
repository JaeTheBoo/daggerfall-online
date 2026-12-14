// @ts-check
// The day's roll of a dungeon that rerolls (src/world/dungeon/dungeonDayRoll.js) and the lair a page lays from it
// (src/world/tamrielDungeons.js lairOfDayRoll): the day's clock, the default odds, the draws, the checks a stored roll
// passes, and the plan. With ARENA2_PATH, tools/dungeonDayCensus.mjs lays lairs from the game's own blocks.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { join } from 'node:path';

import {
  DUNGEON_DAY_MS,
  dungeonDayOf,
  DAY_ROLL_SIZES,
  BAY_LAIR_MIX,
  DEFAULT_ELITE_SHARE,
  DEFAULT_DAY_ODDS,
  rollLairDay,
  rollSpawnDay,
  isLairDayRoll,
  isSpawnDayRoll,
  dayOddsOf,
} from '../../src/world/dungeon/dungeonDayRoll.js';
import { LAIR_TYPES, LAIR_INTERIOR_OF_SIZE, lairOfDayRoll, lairLayout } from '../../src/world/tamrielDungeons.js';
import { isBorderBlock } from '../../src/world/dungeon/dungeonFires.js';
import { ONLINE_DUNGEON_SIZES } from '../../src/world/dungeonSizeDraw.js';
import { MEDIUM_LAYOUT } from '../../src/world/smallerDungeons.js';
import { ELITE_CHANCE, ANY_SPAWN_CHANCE } from '../../src/world/spawnedDungeons.js';
import { LOCATION_TYPES, DUNGEON_TYPES } from '../../src/formats/mapsFile.js';
import { seededRng } from '../../src/systems/wind/wind.js';
import { getSeed, srand } from '../../src/formats/dfRandom.js';
import { censusDayRolls } from '../../tools/dungeonDayCensus.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const HAS_ARENA2 = !!ARENA2 && ['BLOCKS.BSA', 'ARCH3D.BSA', 'MAPS.BSA'].every((file) => existsSync(join(ARENA2, file)));

/** Draws enough that a share sits within a point and a half of its odds. */
const DRAWS = 20000;
const SHARE_TOLERANCE = 0.015;

/** Each value's share of `values`. @param {any[]} values */
const sharesOf = (values) => {
  /** @type {Record<string, number>} */
  const shares = {};
  for (const value of values) shares[value] = (shares[value] ?? 0) + 1 / values.length;
  return shares;
};
/** Each weight's share of its table's total. @param {Record<string, number>} weights */
const weightShares = (weights) => {
  const total = Object.values(weights).reduce((sum, weight) => sum + weight, 0);
  return Object.fromEntries(Object.entries(weights).map(([key, weight]) => [key, weight / total]));
};

test('the day: a roll stands from one UTC midnight to the next, counted in whole days from 1970', () => {
  assert.equal(DUNGEON_DAY_MS, 86_400_000);
  assert.equal(dungeonDayOf(0), 0);
  assert.equal(dungeonDayOf(DUNGEON_DAY_MS - 1), 0, 'the last millisecond of the first day');
  assert.equal(dungeonDayOf(DUNGEON_DAY_MS), 1);
  const midnight = Date.UTC(2026, 11, 14);
  assert.equal(dungeonDayOf(midnight), dungeonDayOf(midnight + DUNGEON_DAY_MS - 1), 'one day, midnight to midnight');
  assert.equal(dungeonDayOf(midnight) + 1, dungeonDayOf(midnight + DUNGEON_DAY_MS));
});

test('the default odds: the lair kinds and their types in the Bay\'s own mix, the online world\'s sizes, the spawn bands\' Elite share', () => {
  assert.deepEqual(Object.keys(BAY_LAIR_MIX).map(Number).sort(), [...LAIR_TYPES].sort(), 'the four lair kinds');
  for (const kind of [LOCATION_TYPES.DungeonLabyrinth, LOCATION_TYPES.DungeonKeep, LOCATION_TYPES.DungeonRuin]) {
    assert.deepEqual(Object.keys(BAY_LAIR_MIX[kind]).map(Number), Array.from({ length: DUNGEON_TYPES.ScorpionNest + 1 }, (_, dungeonType) => dungeonType), 'every type, Crypt to Scorpion Nest');
  }
  assert.deepEqual(Object.keys(BAY_LAIR_MIX[LOCATION_TYPES.Graveyard]).map(Number), [DUNGEON_TYPES.Cemetery], 'a graveyard is a cemetery');
  for (const [kind, mix] of Object.entries(BAY_LAIR_MIX)) {
    assert.equal(DEFAULT_DAY_ODDS.kinds[kind], Object.values(mix).reduce((sum, count) => sum + count, 0), 'a kind weighs as many dungeons as the Bay has of it');
  }
  assert.equal(DEFAULT_DAY_ODDS.dungeonTypes, BAY_LAIR_MIX);
  assert.deepEqual(DEFAULT_DAY_ODDS.sizes, Object.fromEntries(ONLINE_DUNGEON_SIZES));
  assert.deepEqual(DAY_ROLL_SIZES, ['small', 'medium', 'full']);
  assert.equal(DEFAULT_ELITE_SHARE, ELITE_CHANCE / ANY_SPAWN_CHANCE);
  assert.equal(DEFAULT_DAY_ODDS.eliteShare, DEFAULT_ELITE_SHARE);
});

test('a lair\'s roll: drawn by the odds, kind first, then its type and its size, two seeds; the same draws the same roll; the game\'s own random stream untouched', () => {
  srand(4242);
  const streamBefore = getSeed();
  const random = seededRng(7);
  const rolls = Array.from({ length: DRAWS }, () => rollLairDay(DEFAULT_DAY_ODDS, random));
  assert.equal(getSeed(), streamBefore, 'DFRandom\'s stream is the game\'s; the roll never draws on it');
  assert.ok(rolls.every((roll) => isLairDayRoll(roll)), 'every roll one a page can lay');
  const kindShares = sharesOf(rolls.map((roll) => roll?.kind));
  for (const [kind, share] of Object.entries(weightShares(DEFAULT_DAY_ODDS.kinds))) assert.ok(Math.abs((kindShares[kind] ?? 0) - share) < SHARE_TOLERANCE, `kind ${kind}`);
  const sizeShares = sharesOf(rolls.map((roll) => roll?.size));
  for (const [size, share] of Object.entries(weightShares(DEFAULT_DAY_ODDS.sizes))) assert.ok(Math.abs((sizeShares[size] ?? 0) - share) < SHARE_TOLERANCE, size);
  const labyrinths = rolls.filter((roll) => roll?.kind === LOCATION_TYPES.DungeonLabyrinth);
  const typeShares = sharesOf(labyrinths.map((roll) => roll?.dungeonType));
  assert.ok(typeShares[DUNGEON_TYPES.Mine] > typeShares[DUNGEON_TYPES.DragonsDen] * 4, 'the Bay\'s mix: mines common, dragons\' dens rare');
  assert.ok(rolls.filter((roll) => roll?.kind === LOCATION_TYPES.Graveyard).every((roll) => roll?.dungeonType === DUNGEON_TYPES.Cemetery));
  assert.ok(new Set(rolls.map((roll) => roll?.layoutSeed)).size > DRAWS * 0.99, 'a fresh layout seed a roll');
  const replay = seededRng(7);
  assert.deepEqual(Array.from({ length: 50 }, () => rollLairDay(DEFAULT_DAY_ODDS, replay)), rolls.slice(0, 50));
});

test('a lair\'s roll draws nothing when the odds leave nothing: no kind, no type for the kind, no size', () => {
  const random = seededRng(1);
  assert.equal(rollLairDay({ ...DEFAULT_DAY_ODDS, kinds: {} }, random), null);
  assert.equal(rollLairDay({ ...DEFAULT_DAY_ODDS, kinds: { [LOCATION_TYPES.DungeonKeep]: 0 } }, random), null, 'a weight of nothing');
  assert.equal(rollLairDay({ ...DEFAULT_DAY_ODDS, dungeonTypes: {} }, random), null);
  assert.equal(rollLairDay({ ...DEFAULT_DAY_ODDS, sizes: {} }, random), null);
  const onlyKeeps = { ...DEFAULT_DAY_ODDS, kinds: { [LOCATION_TYPES.DungeonKeep]: 1 }, sizes: { medium: 1 } };
  for (let n = 0; n < 50; n++) {
    const roll = rollLairDay(onlyKeeps, random);
    assert.equal(roll?.kind, LOCATION_TYPES.DungeonKeep);
    assert.equal(roll?.size, 'medium');
  }
});

test('a spawned dungeon\'s roll: Elite by the odds\' share, a size, a seed; no size, no roll', () => {
  const random = seededRng(11);
  const rolls = Array.from({ length: DRAWS }, () => rollSpawnDay(DEFAULT_DAY_ODDS, random));
  assert.ok(rolls.every((roll) => isSpawnDayRoll(roll)));
  const eliteShare = rolls.filter((roll) => roll?.elite).length / DRAWS;
  assert.ok(Math.abs(eliteShare - DEFAULT_ELITE_SHARE) < SHARE_TOLERANCE, `Elite ${eliteShare}`);
  assert.ok(rolls.filter((roll) => roll?.elite === false).length > 0);
  assert.equal(rollSpawnDay({ ...DEFAULT_DAY_ODDS, sizes: {} }, random), null);
  assert.ok(Array.from({ length: 100 }, () => rollSpawnDay({ ...DEFAULT_DAY_ODDS, eliteShare: 0 }, random)).every((roll) => roll?.elite === false));
});

test('a stored roll is laid only when it is one: a kind and type of the Bay\'s mix, a size the world has, whole seeds', () => {
  const lair = { kind: LOCATION_TYPES.DungeonRuin, dungeonType: DUNGEON_TYPES.Mine, size: 'full', layoutSeed: 0, nameSeed: 2 ** 32 - 1 };
  assert.equal(isLairDayRoll(lair), true);
  for (const bad of [
    null,
    'roll',
    { ...lair, kind: LOCATION_TYPES.TownCity },
    { ...lair, kind: LOCATION_TYPES.Graveyard },
    { ...lair, dungeonType: DUNGEON_TYPES.Cemetery },
    { ...lair, kind: String(lair.kind) },
    { ...lair, dungeonType: String(lair.dungeonType) },
    { ...lair, size: 'large' },
    { ...lair, layoutSeed: -1 },
    { ...lair, layoutSeed: 2 ** 32 },
    { ...lair, nameSeed: 1.5 },
    { kind: lair.kind, dungeonType: lair.dungeonType, size: lair.size, layoutSeed: 1 },
  ]) assert.equal(isLairDayRoll(bad), false, JSON.stringify(bad));
  const spawn = { elite: true, size: 'small', layoutSeed: 99 };
  assert.equal(isSpawnDayRoll(spawn), true);
  for (const bad of [null, { ...spawn, elite: 1 }, { ...spawn, size: 'huge' }, { ...spawn, layoutSeed: '99' }, { elite: false, size: 'small' }]) {
    assert.equal(isSpawnDayRoll(bad), false, JSON.stringify(bad));
  }
});

/** A block of a pool, named `name`. @param {string} name @param {boolean} [isStartingBlock] */
const poolBlock = (name, isStartingBlock = false) => ({ blockName: name, x: 0, z: 0, isStartingBlock, blockIndex: 1, blockNumber: 1 });
/** A pool of `interiorCount` interior blocks, three starting blocks and four border blocks. @param {number} interiorCount */
const fakePool = (interiorCount) => ({
  interior: Array.from({ length: interiorCount }, (_, i) => poolBlock(`N${i}.RDB`)),
  start: Array.from({ length: 3 }, (_, i) => poolBlock(`S${i}.RDB`, true)),
  border: Array.from({ length: 4 }, (_, i) => poolBlock(`B${i}.RDB`)),
});
/**
 * A template of a kind and dungeon type whose own dungeon has `interiorBlocks` interior blocks and a border block.
 * @param {number} mapId @param {number} kind @param {number} dungeonType @param {number} interiorBlocks
 */
const fakeTemplate = (mapId, kind, dungeonType, interiorBlocks) => ({
  name: `D${mapId}`,
  mapTableData: { mapId, locationType: kind, dungeonType },
  dungeon: { blocks: [...Array.from({ length: interiorBlocks }, (_, i) => poolBlock(`N${i}.RDB`, i === 0)), poolBlock('B0.RDB')] },
});

const KEEP = LOCATION_TYPES.DungeonKeep;
const sources = {
  templates: new Map([
    [KEEP, [fakeTemplate(1, KEEP, DUNGEON_TYPES.Crypt, 3), fakeTemplate(2, KEEP, DUNGEON_TYPES.Mine, 4), fakeTemplate(3, KEEP, DUNGEON_TYPES.Crypt, 4), fakeTemplate(4, KEEP, DUNGEON_TYPES.Prison, 1)]],
  ]),
  pools: new Map([[DUNGEON_TYPES.Crypt, fakePool(12)], [DUNGEON_TYPES.Mine, fakePool(12)], [DUNGEON_TYPES.Prison, fakePool(12)]]),
};
/** A keep's roll. @param {number} dungeonType @param {string} size @param {number} layoutSeed */
const keepRoll = (dungeonType, size, layoutSeed) => ({ kind: KEEP, dungeonType, size, layoutSeed, nameSeed: 1 });

test("staff's odds are read only when a roll can be drawn by them, and answered as a fresh copy", () => {
  const checked = dayOddsOf(DEFAULT_DAY_ODDS);
  assert.deepEqual(checked, DEFAULT_DAY_ODDS);
  assert.notEqual(checked?.kinds, DEFAULT_DAY_ODDS.kinds, 'never the object it was handed');
  const keep = String(LOCATION_TYPES.DungeonKeep);
  const keepsOnly = { kinds: { [keep]: 3 }, dungeonTypes: { [keep]: { 0: 1, 17: 2 } }, sizes: { medium: 1 }, eliteShare: 0 };
  assert.deepEqual(dayOddsOf(keepsOnly), keepsOnly, 'a kind weighted 0 or left out needs no types');
  /** @type {Record<string, any>} */
  const refused = {
    'not an object': [],
    'a kind no lair is': { ...keepsOnly, kinds: { 5: 1 } },
    'a fraction': { ...keepsOnly, kinds: { [keep]: 0.5 } },
    'a weight below 0': { ...keepsOnly, sizes: { medium: 1, small: -1 } },
    'a weight past the most': { ...keepsOnly, sizes: { medium: 1_000_001 } },
    'every kind at 0': { ...keepsOnly, kinds: { [keep]: 0 } },
    'a size the world has not': { ...keepsOnly, sizes: { huge: 1 } },
    'no size': { ...keepsOnly, sizes: {} },
    'a share past 1': { ...keepsOnly, eliteShare: 1.5 },
    'no share': { ...keepsOnly, eliteShare: undefined },
    'a weighted kind with no types': { ...keepsOnly, dungeonTypes: {} },
    'a type the kind has no dungeon of': { ...keepsOnly, dungeonTypes: { [keep]: { 18: 1 } } },
    'a graveyard that is not a cemetery': {
      ...keepsOnly,
      dungeonTypes: { ...keepsOnly.dungeonTypes, [LOCATION_TYPES.Graveyard]: { 0: 1 } },
    },
  };
  for (const [why, odds] of Object.entries(refused)) assert.equal(dayOddsOf(odds), null, why);
});

test('a lair laid from a roll: a template of its kind and type off the layout seed; its size\'s interior blocks, never more than the template\'s own; lairLayout\'s plan on the layout seed', () => {
  assert.deepEqual(LAIR_INTERIOR_OF_SIZE, { small: 1, medium: 2 });
  assert.equal(MEDIUM_LAYOUT.filter(([, , isBorder]) => !isBorder).length, LAIR_INTERIOR_OF_SIZE.medium, 'the Bay\'s medium size lays two');
  const picked = new Set();
  for (let layoutSeed = 1; layoutSeed <= 40; layoutSeed++) {
    for (const size of DAY_ROLL_SIZES) {
      const lair = lairOfDayRoll(keepRoll(DUNGEON_TYPES.Crypt, size, layoutSeed), sources);
      assert.ok(lair, `${size} ${layoutSeed}`);
      assert.equal(lair.pick.type, KEEP);
      assert.equal(lair.dungeonType, DUNGEON_TYPES.Crypt);
      assert.equal(lair.pick.template.mapTableData.dungeonType, DUNGEON_TYPES.Crypt, 'a crypt\'s template, never the mine\'s');
      picked.add(lair.pick.template.mapTableData.mapId);
      const own = lair.pick.template.dungeon.blocks.filter((/** @type {any} */ block) => !isBorderBlock(block.blockName)).length;
      const interior = size === 'full' ? own : Math.min(own, LAIR_INTERIOR_OF_SIZE[size]);
      assert.equal(lair.blocks.filter((block) => !isBorderBlock(block.blockName)).length, interior);
      assert.deepEqual(lair.blocks, lairLayout(sources.pools.get(DUNGEON_TYPES.Crypt), interior, layoutSeed), 'lairLayout\'s plan');
      assert.deepEqual(lairOfDayRoll(keepRoll(DUNGEON_TYPES.Crypt, size, layoutSeed), sources), lair, 'the same roll, the same lair');
    }
  }
  assert.deepEqual([...picked].sort(), [1, 3], 'both crypts are picked, off the seed');
  const oneBlock = lairOfDayRoll(keepRoll(DUNGEON_TYPES.Prison, 'medium', 5), sources);
  assert.equal(oneBlock?.blocks.filter((block) => !isBorderBlock(block.blockName)).length, 1, 'never more than the template\'s own');
});

test('a lair laid from a roll: none for a kind and type no template has, or a type with no blocks', () => {
  assert.equal(lairOfDayRoll(keepRoll(DUNGEON_TYPES.Coven, 'full', 1), sources), null, 'no keep is a coven');
  assert.equal(lairOfDayRoll({ ...keepRoll(DUNGEON_TYPES.Crypt, 'full', 1), kind: LOCATION_TYPES.Graveyard }, sources), null, 'no graveyard template');
  const empty = { ...sources, pools: new Map([[DUNGEON_TYPES.Crypt, fakePool(0)]]) };
  assert.equal(lairOfDayRoll(keepRoll(DUNGEON_TYPES.Crypt, 'full', 1), empty), null, 'no interior blocks to lay');
});

test('the census (ARENA2): lairs laid from rolls of every kind, type and size and on the default odds, each one walkable', { skip: !HAS_ARENA2 && 'ARENA2_PATH not set' }, () => {
  const { counts, problems } = censusDayRolls(String(ARENA2), { rollsEach: 1, defaultRolls: 200 });
  assert.deepEqual(problems, []);
  assert.ok(counts.laid >= 200 + 55 * DAY_ROLL_SIZES.length, `${counts.laid} lairs laid`);
  assert.ok(counts.questUsable > counts.laid / 2, 'most lairs hold a quest marker');
});
