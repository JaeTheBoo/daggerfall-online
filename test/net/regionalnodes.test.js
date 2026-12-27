// @ts-check
// The regional layer (src/net/regionalNodes.js): the rare ores and woods each region is home to, at the chances and in
// the homes the gathering rates doc gives, and the tier 3 herbs that grow only in their homes; the code's own tables
// region by region; each resource on its own roll at its own chance; a main source by its chance. Each home is pinned
// by its region's name, so an index that moves is caught here.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  REGIONAL_MATERIALS, REGIONAL_TIER_CHANCE, FULL_SHARE, HALF_SHARE, SURVEYOR_REGIONAL_MULT,
  REGIONAL_DEFAULTS, homeShare, regionalDraws, mainSourceOres, regionHerbs, regionalTablesOf,
} from '../../src/net/regionalNodes.js';
import { herbPatches, herbTableAt, veins } from '../../src/net/nodeLaw.js';
import { HERB_TABLES } from '../../src/net/commonNodes.js';
import { HERB_LANDS, NATIVE_WEIGHT, growsEverywhere } from '../../src/net/herbLands.js';
import { oreAt, herbAt, regionHolding } from '../regionalTables.mjs';
import { KINGDOMS } from '../../src/net/kingdomLaw.js';
import { minedMaterial } from '../../src/net/professionLaw.js';
import { CLIMATES, REGION_NAMES, REGION_RACES, BAY_REGION_COUNT, regionOfTheatre } from '../../src/formats/mapsTables.js';

const EVERY_REGION = REGION_NAMES.length;
const SENTINEL_REGIONS = KINGDOMS.sentinel.regions.length;
const namesOf = (/** @type {readonly number[]} */ regions) => regions.map((region) => REGION_NAMES[region]);
const entryOf = (/** @type {string} */ material) => {
  const entry = REGIONAL_MATERIALS.find((candidate) => candidate.material === material);
  assert.ok(entry, material);
  return entry;
};

test('REGIONAL: every material\'s homes by name, as the rates doc lists them - a main source at the full chance, a lesser one at half', () => {
  assert.deepEqual(REGIONAL_MATERIALS.map((entry) => entry.material), [
    'ore:ebony', 'ore:orichalcum', 'ore:adamantium', 'log:ironwood', 'log:ghostwood', 'ore:mithril', 'metal:platinum', 'ore:stalhrim', 'log:mahogany', 'ore:dwarven', 'ore:moonstone',
  ], 'rolled highest tier first');
  const named = (material) => ({ full: namesOf(entryOf(material).full), half: namesOf(entryOf(material).half) });
  assert.deepEqual(named('ore:ebony'), { full: ['Morrowind'], half: ['Wrothgarian Mountains', 'Skyrim', 'High Rock'] });
  assert.deepEqual(named('ore:orichalcum'), { full: ['Wayrest'], half: ['Orsinium Area', 'Wrothgarian Mountains', 'Skyrim'] });
  assert.deepEqual(named('ore:adamantium'), { full: [], half: ['Isle of Balfiera', 'Morrowind'] });
  assert.deepEqual(named('log:ironwood'), { full: ['Totambu', 'Lainlyn', 'Valenwood'], half: ['Elsweyr'] });
  assert.deepEqual(named('log:ghostwood'), { full: ['Ykalon', 'Phrygias', 'High Rock'], half: [] });
  assert.deepEqual(named('log:mahogany'), { full: ['Mournoth', 'Satakalaam', 'Kozanset', 'Black Marsh', 'Elsweyr'], half: [] });
  assert.deepEqual(named('ore:mithril').full, ['Dragontail Mountains']);
  assert.deepEqual(named('ore:mithril').half.slice(BAY_REGION_COUNT), ['High Rock', 'Hammerfell', 'Skyrim', 'Cyrodiil', 'Valenwood'], 'past the Bay');
  assert.equal(entryOf('ore:mithril').half.filter((region) => region < BAY_REGION_COUNT).length, BAY_REGION_COUNT, 'and every Bay region');
  assert.deepEqual(named('ore:dwarven'), { full: [...namesOf(KINGDOMS.sentinel.regions), 'Hammerfell', 'Skyrim', 'Morrowind'], half: ['High Rock'] });
  assert.equal(SENTINEL_REGIONS, 19);
  assert.deepEqual(named('ore:moonstone').full, ['Sumurset Isle', 'Elsweyr']);
  assert.equal(entryOf('ore:moonstone').half.length, EVERY_REGION, 'Moonstone at half everywhere else');
  assert.equal(entryOf('metal:platinum').half.length, EVERY_REGION, 'Platinum at half everywhere');
  assert.deepEqual(entryOf('metal:platinum').climates, [CLIMATES.Mountain], 'on the Mountain alone');
  for (const entry of REGIONAL_MATERIALS) assert.equal(entry.tier, minedMaterial(entry.material)?.tier, `${entry.material}: its own tier`);
});

test('REGIONAL: the chances - tier 4 1 in 10, tier 5 1 in 20, tier 6 1 in 40 at a main source; half at a lesser one; a main source wins where both name a region; a Surveyor twice; nothing off its climates or with no region', () => {
  assert.deepEqual({ ...REGIONAL_TIER_CHANCE }, { 4: 1 / 10, 5: 1 / 20, 6: 1 / 40 });
  assert.deepEqual([FULL_SHARE, HALF_SHARE, SURVEYOR_REGIONAL_MULT], [1, 0.5, 2]);
  const MORROWIND = regionOfTheatre(4), ELSWEYR = regionOfTheatre(7);
  assert.equal(homeShare(entryOf('ore:moonstone'), ELSWEYR), FULL_SHARE, 'Elsweyr: on both lists, the full chance');
  assert.equal(homeShare(entryOf('ore:moonstone'), null), 0);
  const draws = regionalDraws('vein', CLIMATES.Mountain, MORROWIND);
  assert.deepEqual(draws.map((draw) => [draw.material, draw.chance]), [
    ['ore:ebony', 1 / 40], ['ore:adamantium', 1 / 80], ['metal:platinum', 1 / 40], ['ore:dwarven', 1 / 10], ['ore:moonstone', 1 / 20],
  ]);
  const morrowind = REGIONAL_DEFAULTS.regions.find((home) => home.region === MORROWIND)?.resources ?? [];
  assert.deepEqual(draws.map((draw) => draw.index), draws.map((draw) => morrowind.findIndex((resource) => resource.kind === 'vein' && resource.material === draw.material)), 'each with its own roll: its place in the region\'s list');
  assert.deepEqual(regionalDraws('vein', CLIMATES.Mountain, MORROWIND, true).map((draw) => draw.chance), draws.map((draw) => draw.chance * SURVEYOR_REGIONAL_MULT), 'a Surveyor');
  assert.deepEqual(regionalDraws('vein', CLIMATES.Woodlands, MORROWIND).map((draw) => draw.material), ['ore:moonstone'], 'off Ebony\'s climates');
  assert.deepEqual(regionalDraws('vein', CLIMATES.Mountain, null), [], 'no region named');
  assert.deepEqual(regionalDraws('tree', CLIMATES.Rainforest, ELSWEYR).map((draw) => [draw.material, draw.chance]), [['log:ironwood', 1 / 80], ['log:mahogany', 1 / 20]]);
  assert.deepEqual(regionalDraws('vein', CLIMATES.Ocean, ELSWEYR), [], 'the sea holds no vein');
});

test('REGIONAL: a region\'s main sources are the ores it holds at the full chance - Wayrest Orichalcum, Morrowind Ebony and Dwarven Ore, Daggerfall none', () => {
  assert.deepEqual(mainSourceOres(23), ['ore:orichalcum']);
  assert.deepEqual(mainSourceOres(1), ['ore:mithril', 'ore:dwarven'], 'the Dragontail Mountains: the Dragon\'s Teeth, and Sentinel\'s');
  assert.deepEqual(mainSourceOres(regionOfTheatre(4)), ['ore:ebony', 'ore:dwarven']);
  assert.deepEqual(mainSourceOres(regionOfTheatre(7)), ['ore:moonstone'], 'Elsweyr: its woods are no ore');
  assert.deepEqual(mainSourceOres(KINGDOMS.sentinel.regions[0]), ['ore:dwarven']);
  assert.deepEqual(mainSourceOres(17), [], 'Daggerfall');
  assert.deepEqual(mainSourceOres(null), []);
});

test('REGIONAL: a province\'s own herbs grow on its climates at NATIVE_WEIGHT; the Bay\'s regions grow the Bay\'s plants at their tiers and their side\'s natives as equals', () => {
  const MORROWIND = regionOfTheatre(4), HIGH_ROCK = regionOfTheatre(1), ANTICLERE = 21, SENTINEL = REGION_NAMES.indexOf('Sentinel');
  assert.deepEqual([REGION_RACES[ANTICLERE], REGION_RACES[SENTINEL]], [0, 1], 'a Breton region, a Redguard one');
  assert.equal(NATIVE_WEIGHT, 3);
  const woods = regionHerbs(CLIMATES.Woodlands, MORROWIND);
  assert.ok(woods.length > 10 && woods.every((entry) => entry.weight === NATIVE_WEIGHT), 'Morrowind\'s own, three times');
  assert.deepEqual(woods.find((entry) => entry.herb === 749), { herb: 749, tier: 3, weight: 3 }, 'its Rare Hackle-Lo Leaf');
  assert.ok(!woods.some((entry) => entry.herb === 752), 'never an everywhere herb: Kresh Fiber is the climate\'s');
  assert.ok(!regionHerbs(CLIMATES.Swamp, MORROWIND).some((entry) => entry.herb === 749), 'not on a climate it grows on');
  assert.ok(regionHerbs(CLIMATES.Woodlands, HIGH_ROCK).some((entry) => entry.herb === 19 && entry.tier === 2 && entry.weight === 3), 'a DFU plant a province is home to: High Rock\'s Red Rose');
  const bay = (region, climate) => regionHerbs(climate, region).map((entry) => [entry.herb, entry.tier, entry.weight]);
  const plants = (region, climate) => new Set(bay(region, climate).filter(([herb]) => herb <= 32).map(([herb, tier]) => `${herb}:${tier}`));
  const today = (climate) => new Set(HERB_TABLES[climate].flatMap((herbs, index) => herbs.map((herb) => `${herb}:${index + 1}`)));
  for (const climate of Object.keys(HERB_TABLES).map(Number)) {
    assert.deepEqual(plants(ANTICLERE, climate), today(climate), `the Bay's plants at today's tiers on climate ${climate}`);
    assert.deepEqual(plants(SENTINEL, climate), today(climate), 'either side');
  }
  assert.deepEqual(bay(ANTICLERE, CLIMATES.Woodlands).filter(([herb]) => herb > 32), [[784, 4, 1], [808, 2, 1]], 'High Rock\'s side: Nirnroot and Shamrock as equals');
  assert.deepEqual(bay(SENTINEL, CLIMATES.Mountain).filter(([herb]) => herb > 32), [[804, 5, 1], [807, 1, 1]], 'Hammerfell\'s side: Jarrin Root and Angelica');
  assert.deepEqual(bay(SENTINEL, CLIMATES.Rainforest).filter(([herb]) => herb > 32), [[796, 1, 1]], 'Turmeric on both sides\' rainforest');
  assert.deepEqual(bay(ANTICLERE, CLIMATES.Rainforest).filter(([herb]) => herb > 32), [[796, 1, 1]]);
  assert.deepEqual(regionHerbs(CLIMATES.Woodlands, null), []);
  assert.ok(HERB_LANDS.every((land) => land.rarity >= 1 && land.rarity <= 5 && land.climates.length > 0 && land.homes.length > 0), 'every herb grows somewhere, at a rarity');
  assert.equal(HERB_LANDS.length, 107);
});

test('REGIONAL: a patch\'s herbs are its climate\'s everywhere herbs and its region\'s; a region\'s row stands in for its climate\'s; unread ground the everywhere herbs alone, Uncommon at most', () => {
  const ANTICLERE = 21, MORROWIND = regionOfTheatre(4);
  const at = (region, climate, read) => herbTableAt(climate, region, read);
  const roots = at(ANTICLERE, CLIMATES.MountainWoods, true).filter((entry) => entry.herb === 12);
  assert.deepEqual(roots, [{ herb: 12, tier: 2, weight: 1 }], 'the Bay\'s Root Tendrils at its tier there, once');
  assert.deepEqual(at(MORROWIND, CLIMATES.MountainWoods, true).filter((entry) => entry.herb === 12), [{ herb: 12, tier: 1, weight: 1 }], 'Common past the Bay');
  const unread = at(MORROWIND, CLIMATES.Woodlands, false);
  assert.ok(unread.length > 0 && unread.every((entry) => entry.tier <= 2 && growsEverywhere(/** @type {any} */ (HERB_LANDS.find((land) => land.herb === entry.herb)))));
  assert.ok(!unread.some((entry) => entry.herb === 783), 'no Rare Nightshade there');
  assert.equal(at(MORROWIND, CLIMATES.Ocean, true), null, 'the sea grows none');
});

test('REGIONAL: the code\'s own tables region by region - each material at its tier\'s chance times its share, on its climates, then its herbs', () => {
  assert.equal(REGIONAL_DEFAULTS.surveyor, SURVEYOR_REGIONAL_MULT);
  assert.deepEqual(REGIONAL_DEFAULTS.regions.map((home) => home.region), REGION_NAMES.map((_, region) => region), 'every region holds Platinum at least, in map order');
  for (const home of REGIONAL_DEFAULTS.regions) {
    const materials = REGIONAL_MATERIALS.filter((entry) => homeShare(entry, home.region) > 0).map((entry) => ({
      kind: entry.kind, material: entry.material, tier: entry.tier, chance: REGIONAL_TIER_CHANCE[/** @type {4 | 5 | 6} */ (entry.tier)] * homeShare(entry, home.region), climates: entry.climates,
    }));
    assert.deepEqual(home.resources.slice(0, materials.length), materials, REGION_NAMES[home.region]);
    assert.ok(home.resources.slice(materials.length).every((resource) => resource.kind === 'herb'), `${REGION_NAMES[home.region]}: then its herbs`);
  }
  assert.deepEqual(regionalTablesOf(JSON.parse(JSON.stringify(REGIONAL_DEFAULTS))), REGIONAL_DEFAULTS, 'as staff would save them');
});

test('REGIONAL: a region is an ore\'s main source where it holds it at its tier\'s chance at a main source or more; a draw at no chance is none; draws highest tier first', () => {
  const WAYREST = 23;
  const held = (/** @type {object[]} */ resources) => /** @type {NonNullable<ReturnType<typeof regionalTablesOf>>} */ (regionalTablesOf(regionHolding(WAYREST, resources)));
  const mountain = [CLIMATES.Mountain];
  assert.deepEqual(mainSourceOres(WAYREST, held([oreAt('ore:ebony', REGIONAL_TIER_CHANCE[6], mountain)])), ['ore:ebony'], 'at its tier\'s chance');
  assert.deepEqual(mainSourceOres(WAYREST, held([oreAt('ore:ebony', 0.5, [])])), ['ore:ebony'], 'past it, on no climate');
  assert.deepEqual(mainSourceOres(WAYREST, held([oreAt('ore:ebony', REGIONAL_TIER_CHANCE[6] * 0.99, mountain)])), [], 'under it: a lesser source');
  assert.deepEqual(mainSourceOres(WAYREST, held([oreAt('ore:dwarven', 0.1, mountain), oreAt('ore:ebony', 0.025, mountain)])), ['ore:ebony', 'ore:dwarven'], 'highest tier first');
  assert.deepEqual(mainSourceOres(23 + 1, held([oreAt('ore:ebony', 1, mountain)])), [], 'another region');
  const draws = regionalDraws('vein', CLIMATES.Mountain, WAYREST, false, held([oreAt('ore:moonstone', 0.2, mountain), oreAt('ore:ebony', 0, mountain), oreAt('ore:orichalcum', 0.3, mountain)]));
  assert.deepEqual(draws.map((draw) => [draw.material, draw.chance, draw.index]), [['ore:orichalcum', 0.3, 2], ['ore:moonstone', 0.2, 0]], 'no Ebony at no chance; each its place in the list');
});

test('REGIONAL: a saved herb draws at its rarity and weight; a herb row with a chance, from before, is left out and the rest of its version stands; a herb out of bounds refuses the version', () => {
  const WAYREST = 23;
  const woods = [CLIMATES.Woodlands];
  const tables = /** @type {NonNullable<ReturnType<typeof regionalTablesOf>>} */ (regionalTablesOf(regionHolding(WAYREST, [herbAt(25, 3, 50, woods), herbAt(26, 2, 1, [])])));
  assert.deepEqual(regionHerbs(CLIMATES.Woodlands, WAYREST, tables), [{ herb: 25, tier: 3, weight: 50 }]);
  const pixel = { y: 200, region: WAYREST, climate: CLIMATES.Woodlands, confirmed: true, seasonalEye: true, tables };
  let poppies = 0, patches = 0;
  for (let x = 0; x < 80; x++) {
    for (const patch of herbPatches({ ...pixel, x, day: 20_000 })) {
      patches++;
      if (patch.herb === 25) poppies++;
    }
  }
  const everywhere = herbTableAt(CLIMATES.Woodlands, null, true) ?? [];
  const expected = 400 / (400 + everywhere.reduce((sum, entry) => sum + [40, 20, 8, 3, 1][entry.tier - 1] * entry.weight, 0));
  assert.ok(Math.abs(poppies / patches - expected) < 0.08, `the poppy at 8 x 50 of the draw (${expected.toFixed(2)}): ${poppies} of ${patches}`);
  assert.ok(herbPatches({ ...pixel, x: 5, day: 20_000, confirmed: false }).every((patch) => patch.herb !== 25), 'unread ground: none');
  const stale = regionalTablesOf(regionHolding(WAYREST, [oreAt('ore:ebony', 0.5, woods), { kind: 'herb', herb: 25, chance: 1 / 6, climates: woods }]));
  assert.deepEqual(stale?.regions[0].resources.map((resource) => resource.kind), ['vein'], 'the old row left out, the ore kept');
  for (const bad of [herbAt(25, 0, 1, woods), herbAt(25, 6, 1, woods), herbAt(25, 1, 0, woods), herbAt(25, 1, 101, woods), herbAt(7, 1, 1, woods), herbAt(25, 1.5, 1, woods)]) {
    assert.equal(regionalTablesOf(regionHolding(WAYREST, [bad])), null, JSON.stringify(bad));
  }
  assert.equal(regionalTablesOf(regionHolding(WAYREST, [herbAt(25, 1, 1, woods), herbAt(25, 1, 2, [])])), null, 'a herb twice at one rarity');
  assert.ok(regionalTablesOf(regionHolding(WAYREST, [herbAt(28, 1, 1, [CLIMATES.Rainforest]), herbAt(28, 2, 1, [CLIMATES.Swamp])])), 'a herb at two rarities, the Bay\'s Bamboo');
  assert.ok(regionalTablesOf(regionHolding(WAYREST, [herbAt(745, 1, 1, woods)])), 'a new herb');
});

test('REGIONAL: each regional material a vein rolls on its own roll: the second of two at a half is half of what the first left', () => {
  const WAYREST = 23;
  const mountain = [CLIMATES.Mountain];
  const tables = /** @type {NonNullable<ReturnType<typeof regionalTablesOf>>} */ (regionalTablesOf(regionHolding(WAYREST, [oreAt('ore:orichalcum', 0.5, mountain), oreAt('ore:ebony', 0.5, mountain)])));
  const found = { 'ore:orichalcum': 0, 'ore:ebony': 0, base: 0 };
  let count = 0;
  for (let x = 0; x < 120; x++) {
    for (const vein of veins({ x, y: 200, day: 20_000, climate: CLIMATES.Mountain, region: WAYREST, confirmed: true, tables })) {
      count++;
      found[vein.regional ? /** @type {'ore:orichalcum' | 'ore:ebony'} */ (vein.material) : 'base']++;
    }
  }
  const share = (/** @type {number} */ seen) => seen / count;
  assert.ok(share(found['ore:orichalcum']) > 0.4 && share(found['ore:orichalcum']) < 0.6, `the first at a half: ${found['ore:orichalcum']} of ${count}`);
  assert.ok(share(found['ore:ebony']) > 0.15 && share(found['ore:ebony']) < 0.35, `the second on its own roll: ${found['ore:ebony']} of ${count}`);
});
