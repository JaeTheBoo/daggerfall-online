// @ts-check
// The gems' law: the gem table (src/net/gemTables.js), where gem veins, Amber Trees and a dungeon's Diamond vein stand
// (src/net/gemNodes.js), and what one gives (src/net/gemVeins.js). A node stands only on ground the game server has
// read, both ends work it out from its id, and its quality and the gatherer's rank set its gem's grade in one roll. In
// the Bay and past it.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  GEM_CLIMATES,
  GEM_COUNT_MOST,
  GEM_DEFAULTS,
  GEM_WEIGHT_MOST,
  VEIN_GEM_KINDS,
  amberShare,
  gemRegionOf,
  gemTablesOf,
  gemsOnGround,
} from '../../src/net/gemTables.js';
import {
  AMBER_TREE,
  DEEP_GEM_VEIN,
  GEM_VEIN,
  amberTree,
  amberTreeCount,
  amberTrees,
  dungeonGemVein,
  gemVein,
  gemVeinCount,
  gemVeins,
  isGemNode,
} from '../../src/net/gemNodes.js';
import {
  GEM_QUALITIES,
  ODDS_RANKS,
  UNKNOWN_GEM_STEP,
  UNKNOWN_GEM_TYPES,
  gemFinds,
  gemsInVein,
  gemQualityAt,
  gemQualityOf,
  gemXpTier,
  gradeOdds,
  unknownGemChance,
  unknownGemFind,
} from '../../src/net/gemVeins.js';
import { NODE_KINDS, dungeonNodeKey, nodeKey, nodeSlots, parseNodeKey } from '../../src/net/nodeLaw.js';
import { REGIONAL_DEFAULTS, regionalTablesOf } from '../../src/net/regionalNodes.js';
import { PINE_WOOD } from '../../src/net/commonDraws.js';
import { richness } from '../../src/net/provinceNodes.js';
import { topTierOf } from '../../src/net/professionLaw.js';
import { GEM_GRADES, GEM_IDS } from '../../src/systems/loot/gemGrades.js';
import { BAY_REGION_COUNT, CLIMATES, REGION_NAMES, regionOfTheatre } from '../../src/formats/mapsTables.js';

const [HIGH_ROCK, HAMMERFELL, SKYRIM, MORROWIND, SUMURSET, VALENWOOD, ELSWEYR, BLACK_MARSH, CYRODIIL] = [
  1, 2, 3, 4, 5, 6, 7, 8, 9,
].map(regionOfTheatre);
const DRAGONTAIL = REGION_NAMES.indexOf('Dragontail Mountains');
const DAY = 20_800;
/** Pixels enough for a count's average to settle, in the Bay and past it. */
const SQUARES = 4000;
const pixels = (/** @type {number} */ left, /** @type {number} */ top) =>
  Array.from({ length: SQUARES }, (_, index) => ({ x: left + (index % 80), y: top + Math.floor(index / 80) }));
const PLACES = /** @type {const} */ ([
  ['in the Bay', { left: 200, top: 100, climate: CLIMATES.Mountain, region: DRAGONTAIL }, 'ruby'],
  ['past the Bay', { left: -160, top: 620, climate: CLIMATES.Mountain, region: SKYRIM }, 'sapphire'],
]);
/** Dice that answer `units` in turn, and fail past them. @param {...number} units */
const diceOf =
  (...units) =>
  () => {
    assert.ok(units.length > 0, 'a die past the ones a roll asks');
    return /** @type {number} */ (units.shift());
  };
const near = (
  /** @type {number} */ value,
  /** @type {number} */ wanted,
  /** @type {number} */ within,
  /** @type {string} */ what,
) => assert.ok(Math.abs(value - wanted) <= within, `${what}: ${value}, wanted ${wanted}`);

test('the gem table: each gem in its homes, a lesser home at half its weight, Diamond the scarcest, and Amber in trees alone', () => {
  const homesOf = (/** @type {string} */ gem) =>
    GEM_DEFAULTS.regions
      .filter((home) => home.gems.some((row) => row.gem === gem) && home.region >= BAY_REGION_COUNT)
      .map((home) => home.region);
  assert.deepEqual(homesOf('ruby'), [HAMMERFELL, SKYRIM]);
  assert.deepEqual(homesOf('emerald'), [HIGH_ROCK]);
  assert.deepEqual(homesOf('sapphire'), [HIGH_ROCK, SKYRIM]);
  assert.deepEqual(homesOf('diamond'), [SKYRIM, MORROWIND]);
  assert.deepEqual(homesOf('jade'), [VALENWOOD, BLACK_MARSH]);
  assert.deepEqual(homesOf('turquoise'), [HAMMERFELL, SKYRIM, ELSWEYR]);
  assert.deepEqual(homesOf('malachite'), [HAMMERFELL, SKYRIM, MORROWIND, BLACK_MARSH]);
  const bayHomesOf = (/** @type {string} */ gem) =>
    GEM_DEFAULTS.regions
      .filter((home) => home.gems.some((row) => row.gem === gem) && home.region < BAY_REGION_COUNT)
      .map((home) => REGION_NAMES[home.region]);
  assert.deepEqual(bayHomesOf('ruby'), ['Dragontail Mountains']);
  assert.deepEqual(bayHomesOf('emerald'), ['Wrothgarian Mountains', 'Glenumbra Moors']);
  assert.deepEqual(bayHomesOf('sapphire'), ['Wrothgarian Mountains']);
  assert.deepEqual(bayHomesOf('turquoise'), ["Alik'r Desert", "Dak'fron"]);
  assert.equal(bayHomesOf('jade').length, BAY_REGION_COUNT, "every Bay region's rainforest");
  const weightIn = (/** @type {number} */ region, /** @type {string} */ gem) =>
    gemRegionOf(GEM_DEFAULTS, region)?.gems.find((row) => row.gem === gem)?.weight;
  assert.equal(weightIn(MORROWIND, 'diamond'), 6);
  assert.equal(weightIn(SKYRIM, 'diamond'), 3, 'a lesser home at half');
  assert.equal(weightIn(DRAGONTAIL, 'ruby'), 12);
  assert.deepEqual(
    [...VEIN_GEM_KINDS, 'amber'].sort(),
    [...GEM_IDS].sort(),
    'every gem of the game has a home, Amber in a tree',
  );
  assert.ok(GEM_DEFAULTS.regions.every((home) => home.gems.every((row) => row.gem !== 'amber')));
  assert.equal(gemRegionOf(GEM_DEFAULTS, SUMURSET), null, 'Sumurset holds none');
});

test("a region's gems are drawn only on the climates they stand on, and Amber only in its regions' woods", () => {
  assert.deepEqual(
    gemsOnGround(GEM_DEFAULTS, MORROWIND, CLIMATES.Swamp).map((row) => row.gem),
    ['malachite'],
    "no Diamond in Morrowind's swamp",
  );
  assert.deepEqual(gemsOnGround(GEM_DEFAULTS, MORROWIND, CLIMATES.Ocean), []);
  assert.deepEqual(gemsOnGround(GEM_DEFAULTS, null, CLIMATES.Mountain), []);
  assert.equal(amberShare(GEM_DEFAULTS, CYRODIIL, CLIMATES.Woodlands), 1 / 8);
  assert.equal(amberShare(GEM_DEFAULTS, DRAGONTAIL, CLIMATES.Woodlands), 1 / 16, 'the Bay at half');
  assert.equal(amberShare(GEM_DEFAULTS, CYRODIIL, CLIMATES.Rainforest), 0);
  assert.equal(amberShare(GEM_DEFAULTS, VALENWOOD, CLIMATES.Rainforest), 1 / 16);
  assert.equal(amberShare(GEM_DEFAULTS, SKYRIM, CLIMATES.Woodlands), 0);
});

test('a saved gem table reads back whole, and one with any part out of bounds is refused', () => {
  /** @returns {any} */
  const saved = () => JSON.parse(JSON.stringify(GEM_DEFAULTS));
  assert.deepEqual(gemTablesOf(saved()), GEM_DEFAULTS);
  const regional = JSON.parse(JSON.stringify(REGIONAL_DEFAULTS));
  assert.deepEqual(regionalTablesOf(regional)?.gems, GEM_DEFAULTS, 'the whole gathering tables carry it');
  delete regional.gems;
  assert.equal(regionalTablesOf(regional)?.gems, GEM_DEFAULTS, "tables saved before the gems take the code's own");
  regional.gems = { ...saved(), dungeon: 2 };
  assert.equal(regionalTablesOf(regional), null);
  const spoiled = /** @type {[string, (table: any) => void][]} */ ([
    ['a count past the most', (table) => (table.counts[CLIMATES.Mountain] = GEM_COUNT_MOST + 1)],
    ['a count below 0', (table) => (table.counts[CLIMATES.Mountain] = -1)],
    ['a climate left out', (table) => delete table.counts[CLIMATES.Mountain]],
    ['a climate too many', (table) => (table.counts[CLIMATES.Ocean] = 1)],
    ['a dungeon chance past 1', (table) => (table.dungeon = 1.01)],
    ['no regions', (table) => delete table.regions],
    ['a region twice', (table) => table.regions.push(table.regions[0])],
    ["a region past the map's", (table) => (table.regions[0].region = REGION_NAMES.length)],
    [
      'a gem of no vein',
      (table) => (table.regions.find((/** @type {any} */ home) => home.gems.length).gems[0].gem = 'amber'),
    ],
    [
      'a gem twice in a region',
      (table) => {
        const { gems } = table.regions.find((/** @type {any} */ home) => home.gems.length);
        gems.push(gems[0]);
      },
    ],
    [
      'a weight of 0',
      (table) => (table.regions.find((/** @type {any} */ home) => home.gems.length).gems[0].weight = 0),
    ],
    [
      'a weight past the most',
      (table) =>
        (table.regions.find((/** @type {any} */ home) => home.gems.length).gems[0].weight = GEM_WEIGHT_MOST + 1),
    ],
    [
      'a climate no gem count is kept for',
      (table) =>
        (table.regions.find((/** @type {any} */ home) => home.gems.length).gems[0].climates = [CLIMATES.Ocean]),
    ],
    [
      'an Amber share past 1',
      (table) => (table.regions.find((/** @type {any} */ home) => home.amber).amber.share = 1.5),
    ],
  ]);
  for (const [what, spoil] of spoiled) {
    const table = saved();
    spoil(table);
    assert.equal(gemTablesOf(table), null, what);
  }
  for (const nothing of [null, undefined, 4, 'gems', []]) assert.equal(gemTablesOf(nothing), null);
  const bare = saved();
  bare.regions = [{ region: SKYRIM, gems: [], amber: null }];
  assert.deepEqual(gemTablesOf(bare)?.regions, [], 'a region with nothing is left out');
});

test("the gems' node ids: each kind its own number, a dungeon's vein by its whole id, and each reads back", () => {
  assert.equal(new Set(Object.values(NODE_KINDS)).size, Object.keys(NODE_KINDS).length);
  for (const [, { left, top }] of PLACES) {
    for (const kind of [GEM_VEIN, AMBER_TREE]) {
      const node = { kind, x: left, y: top, day: DAY, slot: 1, w: 9 };
      assert.deepEqual(parseNodeKey(nodeKey(node)), node);
      assert.equal(isGemNode(kind), true);
    }
  }
  const BAY_DUNGEON = 1234,
    RUIN = 0x80000 + 4321;
  for (const dungeon of [BAY_DUNGEON, RUIN]) {
    const key = dungeonNodeKey(DEEP_GEM_VEIN, { dungeon, day: DAY, slot: 0 });
    assert.deepEqual(parseNodeKey(key), { kind: DEEP_GEM_VEIN, dungeon, day: DAY, slot: 0 });
  }
  assert.equal(isGemNode(DEEP_GEM_VEIN), true);
  for (const kind of ['vein', 'dvein', 'tree', 'body', null]) assert.equal(isGemNode(kind), false);
});

for (const [where, { left, top, climate, region }, gemOfTheRegion] of PLACES) {
  test(`gem veins ${where}: as many as the climate's count, on read ground alone, each the same from its id at both ends`, () => {
    const ground = { day: DAY, climate, region, confirmed: true };
    const squares = pixels(left, top);
    const veins = squares.flatMap((pixel) => gemVeins({ ...pixel, ...ground }));
    const counts = squares.map((pixel) => gemVeinCount({ ...pixel, ...ground }));
    assert.equal(
      veins.length,
      counts.reduce((sum, count) => sum + count, 0),
    );
    assert.ok(new Set(counts).size <= 2, 'the average, or one more');
    near(veins.length / SQUARES, GEM_DEFAULTS.counts[climate] * richness(region, 'vein'), 0.05, 'the average');
    assert.ok(veins.some((vein) => vein.gem === gemOfTheRegion));
    const allowed = gemsOnGround(GEM_DEFAULTS, region, climate).map((row) => row.gem);
    assert.ok(veins.every((vein) => allowed.includes(vein.gem)));
    for (const [index, share] of [0.7, 0.24, 0.06].entries())
      near(
        veins.filter((vein) => vein.quality === GEM_QUALITIES[index]).length / veins.length,
        share,
        0.03,
        GEM_QUALITIES[index].id,
      );
    const pixel = squares.find((square) => gemVeinCount({ ...square, ...ground }) > 0);
    assert.ok(pixel);
    const [first] = gemVeins({ ...pixel, ...ground });
    assert.deepEqual(gemVein({ ...pixel, ...ground, slot: 0 }), first);
    assert.ok(first.u > 0 && first.u < 1 && first.v > 0 && first.v < 1);
    for (const slot of [-1, 1.5, 99, NaN]) assert.equal(gemVein({ ...pixel, ...ground, slot }), null);
    assert.equal(gemVeinCount({ ...pixel, ...ground, confirmed: false }), 0, 'a claimed ground stands none');
    assert.equal(gemVeinCount({ ...pixel, ...ground, region: null }), 0);
    const seeded = squares.flatMap((square) => gemVeins({ ...square, ...ground, seed: 77 }));
    assert.notDeepEqual(seeded, veins, "a character's own roll is its own veins");
  });

  test(`Amber Trees ${where}: the region's share of a square's trees, each a Pine that holds Amber`, () => {
    const home = region === SKYRIM ? CYRODIIL : region;
    const ground = { day: DAY, climate: CLIMATES.Woodlands, region: home, confirmed: true };
    const squares = pixels(left, top);
    const trees = squares.flatMap((pixel) => amberTrees({ ...pixel, ...ground }));
    const wanted =
      squares.reduce((sum, pixel) => sum + nodeSlots('tree', { ...pixel, ...ground, jungle: false }), 0) *
      amberShare(GEM_DEFAULTS, home, CLIMATES.Woodlands);
    near(trees.length / wanted, 1, 0.05, 'the share');
    assert.ok(trees.every((tree) => tree.gem === 'amber' && tree.material === PINE_WOOD));
    assert.equal(amberTreeCount({ ...squares[0], ...ground, confirmed: false }), 0);
    assert.equal(amberTreeCount({ ...squares[0], ...ground, region: SKYRIM }), 0);
    assert.equal(amberTree({ ...squares[0], ...ground, slot: 99 }), null);
  });
}

test("a table of staff's own moves the veins: its counts, its gems and its dungeons", () => {
  const { climate, region } = PLACES[1][1];
  /** @type {any} */
  const saved = JSON.parse(JSON.stringify(GEM_DEFAULTS));
  saved.counts[climate] = 0;
  saved.dungeon = 1;
  const tables = { gems: /** @type {any} */ (gemTablesOf(saved)) };
  const ground = { x: -120, y: 640, day: DAY, climate, region, confirmed: true };
  assert.equal(gemVeinCount({ ...ground, tables }), 0);
  assert.ok(dungeonGemVein({ dungeon: 1234, day: DAY, confirmed: true, tables }));
  saved.counts[climate] = 4;
  saved.regions = [{ region, gems: [{ gem: 'jade', weight: 1, climates: [climate] }], amber: null }];
  const jade = { gems: /** @type {any} */ (gemTablesOf(saved)) };
  const veins = gemVeins({ ...ground, tables: jade });
  assert.ok(veins.length >= 4 && veins.every((vein) => vein.gem === 'jade'));
});

test("a dungeon's Diamond vein: about one dungeon in thirty-two a day, never one the server does not know, one at most", () => {
  for (const base of [1000, 0x80000]) {
    const found = Array.from({ length: SQUARES }, (_, index) =>
      dungeonGemVein({ dungeon: base + index, day: DAY, confirmed: true }),
    ).filter((vein) => vein !== null);
    near(found.length / SQUARES, 1 / 32, 0.006, 'the share');
    assert.ok(found.every((vein) => vein.gem === 'diamond' && vein.slot === 0 && vein.marker >= 0 && vein.marker < 1));
    for (let index = 0; index < SQUARES; index++)
      assert.equal(
        dungeonGemVein({ dungeon: base + index, day: DAY, confirmed: true, slot: 1 }),
        null,
        'no second vein',
      );
    const known = Array.from({ length: SQUARES }, (_, index) => base + index).find((dungeon) =>
      dungeonGemVein({ dungeon, day: DAY, confirmed: true }),
    );
    assert.ok(known);
    assert.equal(dungeonGemVein({ dungeon: known, day: DAY, confirmed: false }), null);
    assert.equal(dungeonGemVein({ dungeon: known, day: DAY, confirmed: true, slot: 1 }), null);
  }
  assert.equal(dungeonGemVein({ dungeon: -1, day: DAY, confirmed: true }), null);
});

test('the code stands about one gem vein for every sixteen ore veins of a climate', () => {
  for (const [, { left: x, top: y, region }] of PLACES)
    for (const climate of [CLIMATES.Mountain, CLIMATES.Desert, CLIMATES.MountainWoods, CLIMATES.Woodlands]) {
      const ore = nodeSlots('vein', { x, y, climate, region, confirmed: true, jungle: false });
      assert.equal(ore / (GEM_DEFAULTS.counts[climate] * richness(region, 'vein')), 16);
    }
  assert.equal(GEM_DEFAULTS.dungeon, 1 / 32);
});

test('a Prospector finds twice as many veins on the surface and in a dungeon, every one another miner sees among them', () => {
  for (const [where, { left, top, climate, region }] of PLACES) {
    const [plain, prospected] = [false, true].map((prospector) =>
      pixels(left, top).map((square) =>
        gemVeins({ ...square, day: DAY, climate, region, confirmed: true, prospector }),
      ),
    );
    const sum = (/** @type {any[][]} */ squares) => squares.reduce((total, veins) => total + veins.length, 0);
    near(sum(prospected) / sum(plain), 2, 0.1, `${where}: the share`);
    plain.forEach((veins, at) => assert.deepEqual(prospected[at].slice(0, veins.length), veins, where));
    const square = { ...pixels(left, top)[0], day: DAY, climate, region, prospector: true };
    assert.equal(gemVeinCount({ ...square, confirmed: false }), 0, `${where}: none on ground the server does not know`);
  }
  const dungeons = Array.from({ length: SQUARES }, (_, index) => ({
    dungeon: 1000 + index,
    day: DAY,
    confirmed: true,
  }));
  const found = dungeons.map((dungeon) => dungeonGemVein({ ...dungeon, prospector: true }));
  near(found.filter(Boolean).length / SQUARES, 1 / 16, 0.012, "a dungeon's share");
  dungeons.forEach((dungeon, at) => {
    const vein = dungeonGemVein(dungeon);
    if (vein) assert.deepEqual(found[at], vein);
  });
});

test('the qualities: Sparse, Plentiful and Bountiful by weight, each rank odds that add to a hundred and a rank between two on the line between them', () => {
  assert.deepEqual(
    GEM_QUALITIES.map(({ id, weight, extras, unknown, actTier }) => [id, weight, extras, unknown, actTier]),
    [
      ['sparse', 70, 0, 0.025, 1],
      ['plentiful', 24, 1, 0.05, 3],
      ['bountiful', 6, 2, 0.1, 5],
    ],
  );
  for (const vein of GEM_QUALITIES) {
    assert.equal(gemQualityOf(vein.id), vein);
    for (const rank of [0, 17, 50, 73, 100])
      near(
        gradeOdds(vein, rank).reduce((sum, odds) => sum + odds, 0),
        100,
        1e-9,
        `${vein.id} at ${rank}`,
      );
    ODDS_RANKS.forEach((rank, index) => assert.deepEqual(gradeOdds(vein, rank), vein.odds[index]));
    assert.deepEqual(gradeOdds(vein, 250), vein.odds[2]);
    assert.deepEqual(gradeOdds(vein, -5), vein.odds[0]);
  }
  assert.equal(gemQualityOf('rich'), null);
  assert.equal(gradeOdds(GEM_QUALITIES[0], 25)[0], (65 + 48) / 2);
  assert.equal(gradeOdds(GEM_QUALITIES[0], 75)[4], (0.75 + 3) / 2);
  assert.deepEqual(
    [0, 0.69, 0.71, 0.93, 0.95].map((unit) => gemQualityAt(unit).id),
    ['sparse', 'sparse', 'plentiful', 'plentiful', 'bountiful'],
  );
});

test("a vein's gem: its grade off one roll, its extras Chipped or Flawed off one more, never a grade with no chance", () => {
  const [sparse, plentiful, bountiful] = GEM_QUALITIES;
  assert.deepEqual(gemFinds({ kind: 'ruby', vein: sparse, rank: 0 }, diceOf(0, 0.999)), {
    gem: 'gem:chipped-ruby',
    extra: 'gem:flawed-ruby',
    extraQty: 1,
  });
  assert.equal(
    gemFinds({ kind: 'ruby', vein: sparse, rank: 0 }, diceOf(0.999999, 0)).gem,
    'gem:flawless-ruby',
    'no Perfect at rank 0 of a Sparse vein',
  );
  assert.equal(gemFinds({ kind: 'ruby', vein: sparse, rank: 100 }, diceOf(0.98, 0)).gem, 'gem:perfect-ruby');
  assert.deepEqual(gemFinds({ kind: 'amber', vein: plentiful, rank: 100 }, diceOf(0.6, 0.999)), {
    gem: 'gem:amber',
    extra: 'gem:flawed-amber',
    extraQty: 1,
  });
  assert.deepEqual(gemFinds({ kind: 'jade', vein: bountiful, rank: 100 }, diceOf(0.95, 0)), {
    gem: 'gem:perfect-jade',
    extra: 'gem:chipped-jade',
    extraQty: 3,
  });
  assert.deepEqual(
    gemFinds({ kind: 'amber', vein: sparse, rank: 0 }, diceOf(0)),
    { gem: 'gem:chipped-amber', extra: null, extraQty: 0 },
    'a Sparse Amber Tree gives its Amber alone',
  );
  assert.deepEqual(
    GEM_QUALITIES.map((vein) => [gemsInVein('jade', vein), gemsInVein('amber', vein)]),
    [
      [2, 1],
      [3, 2],
      [4, 3],
    ],
    'every vein holds one low gem more than a tree of its quality',
  );
  assert.equal(GEM_GRADES.length, sparse.odds[0].length);
  for (const rank of [0, 40, 100]) assert.equal(gemXpTier(rank), topTierOf(rank));
});

test('an Unknown Gem: its quality chance and a tenth of a percent more for each vein without one, each type as likely', () => {
  const [sparse, , bountiful] = GEM_QUALITIES;
  assert.equal(UNKNOWN_GEM_STEP, 0.001);
  assert.deepEqual(
    GEM_QUALITIES.map((vein) => unknownGemChance(vein, 0)),
    [0.025, 0.05, 0.1],
  );
  near(unknownGemChance(sparse, 25), 0.05, 1e-12, '25 misses');
  assert.equal(unknownGemChance(bountiful, 1000), 1);
  assert.equal(unknownGemChance(sparse, -5), 0.025);
  assert.deepEqual(UNKNOWN_GEM_TYPES, ['weapon', 'technique', 'armour', 'accessory']);
  UNKNOWN_GEM_TYPES.forEach((type, index) =>
    assert.equal(unknownGemFind({ vein: sparse, misses: 0 }, diceOf(0.0249, (index + 0.5) / 4)), type),
  );
  assert.equal(unknownGemFind({ vein: sparse, misses: 0 }, diceOf(0.025, 0.5)), null, 'the chance itself is a miss');
  assert.equal(unknownGemFind({ vein: sparse, misses: 1 }, diceOf(0.0259, 0)), 'weapon');
});

test('about one gem vein in 20 gives an Unknown Gem', () => {
  const weights = GEM_QUALITIES.reduce((sum, vein) => sum + vein.weight, 0);
  let veins = 0;
  let without = 1;
  for (let misses = 0; without > 1e-9; misses++) {
    veins += without;
    without *= 1 - GEM_QUALITIES.reduce((sum, vein) => sum + (vein.weight / weights) * unknownGemChance(vein, misses), 0);
  }
  near(veins, 20, 0.5, 'veins for each');
});

test('the climates a gem count is kept for are the ones veins stand on', () => {
  assert.deepEqual(
    [...GEM_CLIMATES].sort((first, second) => first - second),
    [
      CLIMATES.Desert,
      CLIMATES.Desert2,
      CLIMATES.Mountain,
      CLIMATES.Rainforest,
      CLIMATES.Swamp,
      CLIMATES.Subtropical,
      CLIMATES.MountainWoods,
      CLIMATES.Woodlands,
      CLIMATES.HauntedWoodlands,
    ].sort((first, second) => first - second),
  );
});
