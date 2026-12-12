// @ts-check
// The regional layer (src/net/regionalNodes.js): the rare ores and woods each region is home to, at the chances and in
// the homes the gathering rates doc gives, and the tier 3 herbs that grow only in their homes. Each home is pinned by its
// region's name, so an index that moves is caught here.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  REGIONAL_MATERIALS, REGIONAL_TIER_CHANCE, FULL_SHARE, HALF_SHARE, SURVEYOR_REGIONAL_MULT, HOME_HERB_CHANCE, HERB_HOMES,
  homeShare, regionalDraws, mainSourceOres, homeHerbs,
} from '../../src/net/regionalNodes.js';
import { KINGDOMS } from '../../src/net/kingdomLaw.js';
import { minedMaterial } from '../../src/net/professionLaw.js';
import { CLIMATES, REGION_NAMES, BAY_REGION_COUNT, regionOfTheatre } from '../../src/formats/mapsTables.js';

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
    'ore:ebony', 'ore:orichalcum', 'ore:adamantium', 'log:ironwood', 'log:ghostwood', 'ore:mithril', 'metal:platinum', 'log:mahogany', 'ore:dwarven', 'ore:moonstone',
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
  assert.deepEqual(draws.map((draw) => draw.index), draws.map((draw) => REGIONAL_MATERIALS.findIndex((entry) => entry.material === draw.material)), 'each with its own roll');
  assert.deepEqual(regionalDraws('vein', CLIMATES.Mountain, MORROWIND, true).map((draw) => draw.chance), draws.map((draw) => draw.chance * SURVEYOR_REGIONAL_MULT), 'a Surveyor');
  assert.deepEqual(regionalDraws('vein', CLIMATES.Woodlands, MORROWIND).map((draw) => draw.material), ['ore:moonstone'], 'off Ebony\'s climates');
  assert.deepEqual(regionalDraws('vein', CLIMATES.Mountain, null), [], 'no region named');
  assert.deepEqual(regionalDraws('tree', CLIMATES.Rainforest, ELSWEYR).map((draw) => [draw.material, draw.chance]), [['log:ironwood', 1 / 80], ['log:mahogany', 1 / 20]]);
  assert.deepEqual(regionalDraws('vein', CLIMATES.Ocean, ELSWEYR), [], 'the sea holds no vein');
});

test('REGIONAL: a region\'s main sources are the ores it holds at the full chance - Wayrest Orichalcum, Morrowind Ebony and Dwarven Scrap, Daggerfall none', () => {
  assert.deepEqual(mainSourceOres(23), ['ore:orichalcum']);
  assert.deepEqual(mainSourceOres(1), ['ore:mithril', 'ore:dwarven'], 'the Dragontail Mountains: the Dragon\'s Teeth, and Sentinel\'s');
  assert.deepEqual(mainSourceOres(regionOfTheatre(4)), ['ore:ebony', 'ore:dwarven']);
  assert.deepEqual(mainSourceOres(regionOfTheatre(7)), ['ore:moonstone'], 'Elsweyr: its woods are no ore');
  assert.deepEqual(mainSourceOres(KINGDOMS.sentinel.regions[0]), ['ore:dwarven']);
  assert.deepEqual(mainSourceOres(17), [], 'Daggerfall');
  assert.deepEqual(mainSourceOres(null), []);
});

test('REGIONAL: the tier 3 herbs grow only in their homes, on their own climates; a home patch grows one at 1 in 6', () => {
  assert.equal(HOME_HERB_CHANCE, 1 / 6);
  const homes = Object.fromEntries(HERB_HOMES.map((home) => [home.herb, namesOf(home.homes)]));
  assert.deepEqual(homes[25], [...namesOf(KINGDOMS.daggerfall.regions), ...namesOf(KINGDOMS.wayrest.regions), 'Sumurset Isle', 'Elsweyr'], 'Golden Poppy');
  assert.deepEqual([KINGDOMS.daggerfall.regions.length, KINGDOMS.wayrest.regions.length], [8, 11]);
  assert.deepEqual(homes[26], [...namesOf(KINGDOMS.sentinel.regions), 'Hammerfell'], 'White Poppy');
  assert.deepEqual(homes[22], ['Lainlyn', 'Totambu', 'Satakalaam', 'Kozanset', 'Mournoth', 'Morrowind', 'Valenwood'], 'White Rose');
  assert.deepEqual(homes[24], ['Tigonus', 'Black Marsh'], 'Black Poppy');
  assert.deepEqual(homes[27], ['Ykalon', 'Phrygias', 'High Rock'], 'Ginkgo Leaves');
  assert.deepEqual(homeHerbs(CLIMATES.Woodlands, 17), [25], 'Daggerfall\'s woods: Golden Poppy');
  assert.deepEqual(homeHerbs(CLIMATES.Swamp, 17), [], 'not on a climate it grows on');
  assert.deepEqual(homeHerbs(CLIMATES.Woodlands, null), []);
});
