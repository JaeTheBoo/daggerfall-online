// @ts-check
// The common layer's draw (src/net/commonDraws.js) and its tables (src/net/commonNodes.js): each share held to what the
// node law itself draws on read ground with no region's rare resources, counted over many pixels, for the code's own
// tables and for tables staff saved; a few worked by hand; the draw's tier bound; and the bounds a saved table is held to.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { commonShares, entryShares, woodShares, herbShares, drawEntry, drawHerb, pickByWeight, needsPine, PINE_WOOD, PINE_SHARE, COMMON_WEIGHT_MOST, HERB_RARITY_WEIGHTS } from '../../src/net/commonDraws.js';
import { herbLandOf, growsEverywhere } from '../../src/net/herbLands.js';
import { COMMON_DEFAULTS, COMMON_KINDS, VEIN_TABLES, WOOD_TABLES, HERB_TABLES, SURFACE_WEIGHT_SCALE, commonTablesOf, withZinc } from '../../src/net/commonNodes.js';
import { vein, veins, tree, herbPatch, regionWritTable, UNCONFIRMED_VEIN_TIER } from '../../src/net/nodeLaw.js';
import { REGIONAL_DEFAULTS, regionalTablesOf } from '../../src/net/regionalNodes.js';
import { CLIMATES, regionOfTheatre } from '../../src/formats/mapsTables.js';
import { theatreAt } from '../../src/world/worldWide/worldGrid.js';
import { GEM_DEFAULTS } from '../../src/net/gemTables.js';
import { asSaved } from '../regionalTables.mjs';

/** The pixels counted, across and down, and how far a counted share may stand from its law's. */
const ACROSS = 200;
const DOWN = 100;
const SHARE_SLACK = 0.015;
const MOUNTAIN = CLIMATES.Mountain;
const WOODLANDS = CLIMATES.Woodlands;
const SWAMP = CLIMATES.Swamp;

/**
 * How often each key comes up in a node's first slot over the counted pixels, as shares.
 * @param {(x: number, y: number) => ({ material?: string, herb?: number } | null)} nodeAt
 */
function countedShares(nodeAt) {
  /** @type {Map<string, number>} */
  const counts = new Map();
  let nodes = 0;
  for (let y = 0; y < DOWN; y++) {
    for (let x = 0; x < ACROSS; x++) {
      const node = nodeAt(x, y);
      if (!node) continue;
      const key = node.material ?? `herb ${node.herb}`;
      counts.set(key, (counts.get(key) ?? 0) + 1);
      nodes++;
    }
  }
  return new Map([...counts].map(([key, count]) => [key, count / nodes]));
}

/** Each share against the law's counted one, and nothing the law draws left out. */
function assertShares(label, shares, counted) {
  const keys = shares.map((share) => share.material ?? `herb ${share.herb}`);
  assert.deepEqual([...counted.keys()].filter((key) => !keys.includes(key)), [], `${label}: every draw the law makes is listed`);
  for (const [index, share] of shares.entries()) {
    const seen = counted.get(keys[index]) ?? 0;
    assert.ok(Math.abs(seen - share.share) <= SHARE_SLACK, `${label} ${keys[index]}: share ${share.share.toFixed(3)}, the law's ${seen.toFixed(3)}`);
  }
  const sum = shares.reduce((total, share) => total + share.share, 0);
  assert.ok(Math.abs(sum - 1) < 1e-9, `${label}: the shares make the whole`);
}

/** A node's place in the law on read ground with no region, by `tables`. @param {number} climate @param {any} [tables] */
const lawOf = (climate, tables = REGIONAL_DEFAULTS) => ({ day: 3, slot: 0, climate, region: null, confirmed: true, tables });

/** The first node of `kind` at a pixel, by the law. @type {Record<string, (x: number, y: number, place: any) => any>} */
const NODE_OF = {
  vein: (x, y, place) => vein({ x, y, ...place }),
  tree: (x, y, place) => tree({ x, y, ...place, jungle: false }),
  herb: (x, y, place) => herbPatch({ x, y, ...place, seasonalEye: true }),
};

/** Every kind's shares against the law's draws, climate by climate, over `tables`. @param {any} tables */
function assertEveryTable(tables) {
  for (const kind of COMMON_KINDS) {
    for (const [climate, entries] of Object.entries(tables.common[kind])) {
      assertShares(`${kind} ${climate}`, commonShares(kind, entries), countedShares((x, y) => NODE_OF[kind](x, y, lawOf(Number(climate), tables))));
    }
  }
}

/** The code's own tables with Mountain's veins Gold-rich, the Woodlands' woods Oak alone and the Swamp's herbs reweighed and moved a tier. */
function editedTables() {
  const saved = asSaved(REGIONAL_DEFAULTS);
  saved.common.vein[MOUNTAIN] = [{ material: 'metal:iron', weight: 1 }, { material: 'metal:silver', weight: 0.25 }, { material: 'metal:gold', weight: 3 }];
  saved.common.tree[WOODLANDS] = [{ material: 'log:oak', weight: 1 }];
  saved.common.herb[SWAMP] = [{ herb: 12, tier: 1, weight: 4 }, { herb: 9, tier: 1, weight: 1 }, { herb: 13, tier: 2, weight: 1 }, { herb: 28, tier: 2, weight: 2 }];
  return /** @type {any} */ (regionalTablesOf(saved));
}

test("the code's own common tables are the climates' base tables: Gold at its surface scale, each climate's everywhere herbs at their rarity", () => {
  assert.deepEqual(Object.keys(COMMON_DEFAULTS.vein), Object.keys(VEIN_TABLES));
  assert.deepEqual(Object.keys(COMMON_DEFAULTS.tree), Object.keys(WOOD_TABLES));
  assert.deepEqual(Object.keys(COMMON_DEFAULTS.herb), Object.keys(HERB_TABLES));
  assert.deepEqual(COMMON_DEFAULTS.vein[MOUNTAIN], [
    { material: 'metal:iron', tier: 1, weight: 1 },
    { material: 'metal:silver', tier: 3, weight: 1 },
    { material: 'metal:gold', tier: 4, weight: SURFACE_WEIGHT_SCALE['metal:gold'] },
  ]);
  assert.deepEqual(COMMON_DEFAULTS.herb[MOUNTAIN], [{ herb: 8, tier: 1, weight: 1 }, { herb: 13, tier: 1, weight: 1 }, { herb: 752, tier: 1, weight: 1 }, { herb: 1611, tier: 1, weight: 1 }], 'Twigs, Root Bulb, Kresh Fiber, the Egg');
  assert.ok(COMMON_DEFAULTS.herb[WOODLANDS].some((entry) => entry.herb === 783 && entry.tier === 3), 'the woods\' Rare Nightshade');
  for (const list of Object.values(COMMON_DEFAULTS.herb)) {
    assert.ok(list.every((entry) => growsEverywhere(/** @type {any} */ (herbLandOf(entry.herb))) && entry.tier === herbLandOf(entry.herb)?.rarity), 'every one an everywhere herb at its rarity');
  }
  assert.equal(REGIONAL_DEFAULTS.common, COMMON_DEFAULTS);
  assert.deepEqual(regionalTablesOf({ surveyor: 2, regions: [] })?.common, COMMON_DEFAULTS, "a version saved with none draws by the code's own");
});

test("each kind's common shares are what the law draws on read ground with no rare resource, by the code's own tables", () => {
  assertEveryTable(REGIONAL_DEFAULTS);
});

test('and by tables staff saved: each weight and tier as saved, Pine first in a forest left with no tier 1 wood', () => {
  const tables = editedTables();
  assertEveryTable(tables);
  const mountain = Object.fromEntries(commonShares('vein', tables.common.vein[MOUNTAIN]).map((share) => [share.material, share.share]));
  // Iron 40, Silver 15 x 0.25, Gold 10 x 3
  assert.ok(Math.abs(mountain['metal:gold'] - 30 / 73.75) < 1e-9);
  const woods = commonShares('tree', tables.common.tree[WOODLANDS]);
  assert.deepEqual(woods.map((share) => [share.material, share.share]), [['log:oak', 1 - PINE_SHARE], [PINE_WOOD, PINE_SHARE]]);
});

test("on ground the game server could not read the saved tables are held to their tiers too: a vein's to Silver, a tree's to 2", () => {
  const saved = asSaved(REGIONAL_DEFAULTS);
  saved.common.vein[MOUNTAIN] = [{ material: 'metal:gold', weight: 1 }];
  saved.common.tree[MOUNTAIN] = [{ material: 'log:teak', weight: 1 }];
  const tables = regionalTablesOf(saved);
  const unread = { day: 3, slot: 0, climate: MOUNTAIN, region: null, confirmed: false, tables };
  assert.equal(vein({ x: 4, y: 5, ...unread }), null, 'Gold is past the unread bound');
  assert.equal(vein({ x: 4, y: 5, ...unread, confirmed: true })?.material, 'metal:gold');
  const trees = Array.from({ length: 50 }, (_, x) => tree({ x, y: 9, ...unread, jungle: false }));
  assert.ok(trees.every((node) => node === null || node.material === PINE_WOOD), 'unread, a Teak forest stands its Pine alone');
  const writs = regionWritTable(0, [{ climate: MOUNTAIN, confirmed: false }], 0, tables).map((row) => row.material);
  assert.ok(!writs.includes('metal:gold') && !writs.includes('log:teak') && writs.includes(PINE_WOOD), 'a Court asks what unread ground gives');
  const readWrits = regionWritTable(0, [{ climate: MOUNTAIN, confirmed: true }], 0, tables).map((row) => row.material);
  assert.ok(readWrits.includes('metal:gold') && readWrits.includes('log:teak') && !readWrits.includes('metal:iron'), 'and on read ground the saved tables');
  assert.ok(UNCONFIRMED_VEIN_TIER < 4);
});

test('the shares worked by hand: Gold at half its tier on the Mountain, Pine before the Woodlands own, herbs by rarity', () => {
  const mountain = Object.fromEntries(entryShares(COMMON_DEFAULTS.vein[MOUNTAIN]).map((share) => [share.material, share.share]));
  // Iron 40, Silver 15, Gold half of 10
  assert.ok(Math.abs(mountain['metal:gold'] - 5 / 60) < 1e-9);
  assert.ok(Math.abs(mountain['metal:iron'] - 40 / 60) < 1e-9);
  assert.deepEqual(entryShares(COMMON_DEFAULTS.vein[MOUNTAIN]).map((share) => share.tier), [4, 3, 1], 'highest tier first');
  const woods = woodShares(COMMON_DEFAULTS.tree[WOODLANDS]);
  assert.equal(woods.find((share) => share.material === PINE_WOOD)?.share, PINE_SHARE);
  // Oak 25 and Cherry 15 share what Pine leaves
  assert.ok(Math.abs((woods.find((share) => share.material === 'log:oak')?.share ?? 0) - (1 - PINE_SHARE) * (25 / 40)) < 1e-9);
  assert.deepEqual(woodShares(COMMON_DEFAULTS.tree[MOUNTAIN]), [{ material: PINE_WOOD, tier: 1, share: 1 }], 'a forest with its own tier 1 stands no extra Pine');
  const herbs = commonShares('herb', COMMON_DEFAULTS.herb[MOUNTAIN]);
  assert.ok(herbs.every((share) => Math.abs(share.share - 1 / 4) < 1e-9), 'four Commons alike');
  assert.deepEqual(HERB_RARITY_WEIGHTS, [40, 20, 8, 3, 1]);
  // a Common 40, a Rare 8, an Uncommon three times 60: 108 in all
  const hand = herbShares([{ herb: 1, tier: 1, weight: 1 }, { herb: 2, tier: 3, weight: 1 }, { herb: 3, tier: 2, weight: 3 }, { herb: 4, tier: 6, weight: 1 }]);
  assert.deepEqual(hand.map((share) => [share.herb, Math.round(share.share * 108 * 1e6) / 1e6]), [[2, 8], [3, 60], [1, 40]], 'rarest first; none past Fabled');
  assert.deepEqual(entryShares([]), []);
  assert.ok(needsPine([]) && !needsPine(COMMON_DEFAULTS.tree[MOUNTAIN]));
});

test('a draw: its tier by the weights up to its bound, then its entry by weight; none where no tier is in bounds', () => {
  const entries = [{ material: 'a', tier: 1, weight: 1 }, { material: 'b', tier: 1, weight: 3 }, { material: 'c', tier: 4, weight: 1 }];
  // tier 1 weighs 40 x 4 / 2 = 80, tier 4 weighs 10: 80 / 90 of draws are tier 1
  assert.equal(drawEntry(entries, 0, 0)?.material, 'a');
  assert.equal(drawEntry(entries, 79.9 / 90, 0.99)?.material, 'b');
  assert.equal(drawEntry(entries, 80.1 / 90, 0)?.material, 'c');
  assert.equal(drawEntry(entries, 0.999, 0.99, 3)?.material, 'b', 'bounded at tier 3: tier 1 alone');
  assert.equal(drawEntry([{ material: 'c', tier: 4, weight: 1 }], 0.5, 0.5, 3), null);
  assert.equal(drawEntry([{ material: 'x', tier: 0, weight: 1 }], 0.5, 0.5), null, 'an entry of no tier is never drawn');
  assert.equal(pickByWeight(entries, 0.19)?.material, 'a', 'a fifth of the weight');
  assert.equal(pickByWeight(entries, 0.2)?.material, 'b');
  assert.equal(pickByWeight(entries, 0.99)?.material, 'c');
});

test('a herb\'s draw: one herb by its rarity\'s weight times its own; none past Fabled or of no weight', () => {
  const herbs = [{ herb: 1, tier: 1, weight: 1 }, { herb: 2, tier: 5, weight: 10 }, { herb: 3, tier: 2, weight: 1 }];
  // 40, then 10, then 20: 70 in all
  assert.equal(drawHerb(herbs, 0)?.herb, 1);
  assert.equal(drawHerb(herbs, 39.9 / 70)?.herb, 1);
  assert.equal(drawHerb(herbs, 40.1 / 70)?.herb, 2);
  assert.equal(drawHerb(herbs, 50.1 / 70)?.herb, 3);
  assert.equal(drawHerb(herbs, 0.9999)?.herb, 3);
  assert.equal(drawHerb([{ herb: 9, tier: 6, weight: 1 }, { herb: 8, tier: 1, weight: 0 }], 0.5), null);
  assert.equal(drawHerb([], 0.5), null);
});

test("saved common tables: every climate the code's own hold and no other, an entry at least, none twice, each in bounds", () => {
  const base = asSaved(COMMON_DEFAULTS);
  assert.deepEqual(commonTablesOf(base), COMMON_DEFAULTS, 'each tier read off its material');
  /** `base` with one climate's list of `kind` made `entries`. @param {string} kind @param {number} climate @param {unknown} entries */
  const withList = (kind, climate, entries) => ({ ...base, [kind]: { ...base[kind], [climate]: entries } });
  const refused = {
    'no tables': null,
    'a kind missing': { vein: base.vein, tree: base.tree },
    'a climate missing': { ...base, vein: Object.fromEntries(Object.entries(base.vein).slice(1)) },
    'a climate the code holds none of': { ...base, tree: { ...base.tree, [CLIMATES.Desert]: [{ material: 'log:oak', weight: 1 }] } },
    'an empty table': withList('vein', MOUNTAIN, []),
    'a list that is no list': withList('vein', MOUNTAIN, { material: 'metal:iron', weight: 1 }),
    'a material twice': withList('vein', MOUNTAIN, [{ material: 'metal:iron', weight: 1 }, { material: 'metal:iron', weight: 2 }]),
    'a herb twice': withList('herb', MOUNTAIN, [{ herb: 13, tier: 1, weight: 1 }, { herb: 13, tier: 2, weight: 1 }]),
    'a tier 5 ore': withList('vein', MOUNTAIN, [{ material: 'ore:mithril', weight: 1 }]),
    'a smelted metal': withList('vein', MOUNTAIN, [{ material: 'metal:brass', weight: 1 }]),
    'an ingot': withList('vein', MOUNTAIN, [{ material: 'ingot:iron', weight: 1 }]),
    'a log in a vein': withList('vein', MOUNTAIN, [{ material: 'log:oak', weight: 1 }]),
    'an ore in a tree': withList('tree', MOUNTAIN, [{ material: 'metal:iron', weight: 1 }]),
    'a weight of 0': withList('vein', MOUNTAIN, [{ material: 'metal:iron', weight: 0 }]),
    'a weight past the most': withList('vein', MOUNTAIN, [{ material: 'metal:iron', weight: COMMON_WEIGHT_MOST + 1 }]),
    'a weight as text': withList('vein', MOUNTAIN, [{ material: 'metal:iron', weight: '1' }]),
    'a herb past Fabled': withList('herb', MOUNTAIN, [{ herb: 13, tier: 6, weight: 1 }]),
    'a herb at tier 0': withList('herb', MOUNTAIN, [{ herb: 13, tier: 0, weight: 1 }]),
    'a herb at no tier': withList('herb', MOUNTAIN, [{ herb: 13, weight: 1 }]),
    'no plant': withList('herb', MOUNTAIN, [{ herb: 7, tier: 1, weight: 1 }]),
  };
  for (const [why, raw] of Object.entries(refused)) assert.equal(commonTablesOf(raw), null, why);
  assert.equal(regionalTablesOf({ surveyor: 2, regions: [], common: refused['an empty table'] }), null, 'tables whose common part is out of bounds');
  const taken = commonTablesOf(withList('vein', MOUNTAIN, [{ material: 'metal:gold', weight: COMMON_WEIGHT_MOST }, { material: 'ore:dwarven', weight: 0.01 }]));
  assert.deepEqual(taken?.vein[MOUNTAIN], [{ material: 'metal:gold', tier: 4, weight: COMMON_WEIGHT_MOST }, { material: 'ore:dwarven', tier: 4, weight: 0.01 }], 'tier 4 ores, at the bounds');
  assert.ok(Object.isFrozen(taken?.vein[MOUNTAIN]) && Object.isFrozen(taken?.vein), 'frozen');
  assert.deepEqual(commonTablesOf(withList('herb', MOUNTAIN, [{ herb: 786, tier: 5, weight: 1 }]))?.herb[MOUNTAIN], [{ herb: 786, tier: 5, weight: 1 }], 'a new herb, Fabled');
});

test('tables staff saved before Zinc give it where the code\'s own do, at its weight; a list that holds it, and tables saved since, stand as they were saved', () => {
  const old = asSaved(COMMON_DEFAULTS);
  for (const climate of Object.keys(old.vein)) old.vein[climate] = old.vein[climate].filter((/** @type {any} */ entry) => entry.material !== 'metal:zinc');
  const isZinc = (/** @type {any} */ entry) => entry.material === 'metal:zinc';
  const read = regionalTablesOf({ surveyor: 2, regions: [], common: old });
  assert.deepEqual(read?.common, COMMON_DEFAULTS, 'the code\'s own again');
  assert.deepEqual(Object.keys(VEIN_TABLES).filter((climate) => read?.common.vein[Number(climate)].some(isZinc)).map(Number).sort(), [CLIMATES.MountainWoods, CLIMATES.HauntedWoodlands, CLIMATES.Rainforest].sort());
  const saved = commonTablesOf({ ...old, vein: { ...old.vein, [CLIMATES.Rainforest]: [{ material: 'metal:zinc', weight: 5 }] } });
  assert.deepEqual(saved && withZinc(saved).vein[CLIMATES.Rainforest], [{ material: 'metal:zinc', tier: 1, weight: 5 }], 'once');
  const since = regionalTablesOf({ surveyor: 2, regions: [], common: old, gems: asSaved(GEM_DEFAULTS) });
  assert.equal(since?.common.vein[CLIMATES.Rainforest].some(isZinc), false, 'staff took it out');
});

test('a Zinc vein stands in the Mountain Woods and the Rainforest, on a square of the Bay and on one past it, read by the game server or not', () => {
  const squares = {
    'the Bay': { x: 300, y: 150, region: 21, climate: CLIMATES.MountainWoods },
    Skyrim: { x: 1550, y: 0, region: regionOfTheatre(3), climate: CLIMATES.MountainWoods },
    Valenwood: { x: 1050, y: 1450, region: regionOfTheatre(6), climate: CLIMATES.Rainforest },
  };
  assert.deepEqual([squares.Skyrim, squares.Valenwood].map(({ x, y }) => theatreAt(x, y)), [3, 6], 'each square is its province\'s');
  for (const [name, square] of Object.entries(squares)) {
    for (const confirmed of [true, false]) {
      const stood = Array.from({ length: 60 }, (_, day) => veins({ ...square, day, confirmed })).flat();
      assert.ok(stood.some((node) => node.material === 'metal:zinc' && node.tier === 1), `${name}, read ${confirmed}`);
      assert.ok(!stood.some((node) => node.material === 'metal:tin'), `${name}: Tin is the Woodlands' and the Subtropics'`);
    }
  }
});
