// PROF1 (2026-09-28, Mac: "Begin!") - THE PROFESSIONS' LAWS, pinned against the record (bible/06-Systems/
// Professions-Arc.md, PROF0 3, 4.3, 6, 11, 22 and Appendix B) and against DFU's own tables: src/net/professionLaw.js,
// src/net/nodeLaw.js, and the two pure modules both ends read (src/formats/mapsTables.js, src/systems/foraging/foragingCore.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  PROFESSIONS, RANK_NAMES, xpForRank, rankOfXp, rankName, TIER_RANKS, tierOpen, topTierOf, harvestXp, writXp, PROF_XP_MAX,
  SPECIALISATIONS, SPEC_RANKS, RESPEC, specOk, specsAt, STORES_MAX, HERB_ACT, BASKET_ACT, ACT_BANDS, actBand,
  basketStep, PLANT_GROUP_TEMPLATES, regionPlantGroup, plantGroupFor, herbKey, FOOD_KEYS, foodKey, TIER_VALUES, HERB_VALUES,
  HERB_KEYS, HERB_STORE_KEYS,
  courtWritCount, COURT_WRITS_PER_DAY, WRIT_UNITS, writPay, writRenown, profSwitchOf, PROF_RID_RE, professionOfFamily,
} from '../../../src/net/professionLaw.js';
import {
  NODE_COUNTS, NODE_TIER_WEIGHTS, HERB_TABLES, herbTier, material, WINTER_BARE, SPRING_BLOOM, AUTUMN_FRUIT, herbInSeason,
  herbSeasonMult, herbPatch, herbPatches, nodeKey, parseNodeKey, HERB_YIELD, FOOD_YIELD, MARCH_REGIONS, herbYield,
  foodYield, wholeYield, basketFood, WITNESS, witnessedFact, factConfirmed, regionWritTable, courtWrits, daySeason, dayMonth,
  utcDayOfMs, herbTableAt, COURT_HERB_TIER,
} from '../../../src/net/nodeLaw.js';
import { herbShares } from '../../../src/net/commonDraws.js';
import { herbLandOf, growsEverywhere } from '../../../src/net/herbLands.js';
import '../../../src/systems/professions/alchemyTemplates.js'; // the new herbs' names
import { drawEntry } from '../../../src/net/commonDraws.js';
import * as mapsFile from '../../../src/formats/mapsFile.js';
import * as mapsTables from '../../../src/formats/mapsTables.js';
import * as foragingLaw from '../../../src/systems/foraging/foragingLaw.js';
import * as foragingCore from '../../../src/systems/foraging/foragingCore.js';
import { GROUP_TEMPLATE_INDICES, SHARED_PLANTS } from '../../../src/systems/item/itemTemplatesData.js';
import { templateByIndex } from '../../../src/systems/item/itemTemplates.js';
import { SEASONS } from '../../../src/systems/gameDate.js';
import { MARKS_FAUCETS, MARKS_KINDS } from '../../../src/net/marksLaw.js';

const name = (i) => templateByIndex(i).name;
const names = (list) => list.map(name);

// TIME1 (bible/06-Systems/Online-Time-Arc.md): a UTC day's season and month are the SKY's (nodeLaw dayDate), which
// turns a year every 7.5 real days from its switch - so the winter day these pins stand on is FOUND, the first on or
// after the one they used to name whose month is 1 and whose season is winter, never named by its date.
const WINTER_DAY = (() => { let d = utcDayOfMs(Date.UTC(2027, 0, 15)); while (!(dayMonth(d) === 1 && daySeason(d) === SEASONS.Winter)) d++; return d; })();

test('PROF1 law: eleven professions - five that gather, six that craft, in the tab\'s order (PROF0 3.1)', () => {
  // Smithing with Jewelcrafting, Building of Carpentry and Masonry, Outfitting, Provisioning of Cooking, Alchemy on its own, Enchanting
  assert.deepEqual(PROFESSIONS.map((p) => [p.id, p.name, p.kind]), [
    ['mining', 'Mining', 'gathering'], ['logging', 'Logging', 'gathering'], ['herbalism', 'Herbalism', 'gathering'], ['hunting', 'Hunting', 'gathering'], ['fishing', 'Fishing', 'gathering'],
    ['smithing', 'Smithing', 'crafting'], ['building', 'Building', 'crafting'], ['outfitting', 'Outfitting', 'crafting'], ['provisioning', 'Provisioning', 'crafting'],
    ['alchemy', 'Alchemy', 'crafting'], ['enchanting', 'Enchanting', 'crafting'],
  ]);
  assert.equal(professionOfFamily('herbs'), 'herbalism');
  assert.equal(professionOfFamily('food'), 'herbalism', 'the Basket\'s food is Herbalism\'s second harvest (FORAGE0 14.6)');
});

test('PROF1 law: ranks 0-100 by 10 x n^2 XP, their five names; tiers by the rank ladder; XP 15 x tier, +50% clean, a quarter more than two tiers down; a writ twice its pay (PROF0 3.2, Appendix B)', () => {
  assert.deepEqual(RANK_NAMES.map(([n, at]) => [n, at]), [['Novice', 0], ['Apprentice', 25], ['Journeyman', 50], ['Expert', 75], ['Master', 100]]);
  assert.deepEqual([25, 50, 75, 100].map(xpForRank), [6250, 25000, 56250, 100000]);
  assert.equal(PROF_XP_MAX, 100000);
  assert.deepEqual([-5, 0, 9, 10, 999, 1000, 6249, 6250, 99999, 100000, 1e9, NaN].map(rankOfXp), [0, 0, 0, 1, 9, 10, 24, 25, 99, 100, 100, 0]);
  for (let n = 0; n <= 100; n++) { assert.equal(rankOfXp(xpForRank(n)), n); if (n) assert.equal(rankOfXp(xpForRank(n) - 1), n - 1); }
  assert.deepEqual([0, 24, 25, 49, 50, 74, 75, 99, 100].map(rankName), ['Novice', 'Novice', 'Apprentice', 'Apprentice', 'Journeyman', 'Journeyman', 'Expert', 'Expert', 'Master']);
  assert.deepEqual(TIER_RANKS, [0, 10, 25, 40, 55, 70, 90]);
  assert.deepEqual([0, 9, 10, 24, 25, 55, 89, 90, 100].map(topTierOf), [1, 1, 2, 2, 3, 5, 6, 7, 7]);
  assert.deepEqual([[0, 1], [0, 2], [10, 2], [24, 3], [25, 3], [100, 8], [100, 0]].map(([r, t]) => tierOpen(r, t)), [true, false, true, false, true, false, false]);
  assert.deepEqual([harvestXp(1, 0, false), harvestXp(1, 0, true), harvestXp(2, 10, true), harvestXp(3, 25, false)], [15, 22, 45, 45]);
  assert.deepEqual([harvestXp(1, 55, false), harvestXp(2, 55, false), harvestXp(3, 55, false), harvestXp(3, 55, true)], [3, 7, 45, 67], 'rank 55 works tier 5: tiers 1-2 are more than two below');
  assert.equal(writXp(72), 144);
});

test('PROF1 law: every profession offers two specialisations at 50 and two at 100 (a merged craft its two disciplines\' four, Alchemy three at 100), the record\'s names; a change is 1,000 Marks and a week, standing from its day (PROF0 3.3)', () => {
  assert.deepEqual(Object.keys(SPECIALISATIONS), PROFESSIONS.map((p) => p.id));
  // a track of one discipline offers its own two a rank, Alchemy three at 100; a merged craft (Smithing, Building) its two disciplines' four, in the discipline table's order
  const MERGED = ['smithing', 'building'];
  const cards = (p, r) => (MERGED.includes(p) ? 4 : p === 'alchemy' && r === 100 ? 3 : 2);
  for (const [p, by] of Object.entries(SPECIALISATIONS)) for (const r of SPEC_RANKS) assert.equal(by[r].length, cards(p, r), `${p} at ${r}`);
  const ids = (p) => SPEC_RANKS.map((r) => SPECIALISATIONS[p][r].map((s) => s.id));
  assert.deepEqual(ids('smithing'), [['weaponsmith', 'armoursmith', 'gemcutter', 'goldsmith'], ['masterwright', 'quartermaster', 'master-jeweller', 'lapidary']]);   // PIN MOVED (CRAFT3): Smithing's and Jewelcrafting's
  assert.deepEqual(ids('building'), [['bowyer', 'joiner', 'quarryman', 'builder'], ['siegewright', 'master-joiner', 'fortifier', 'sculptor']]);   // PIN MOVED (CRAFT3): Carpentry's and Masonry's
  assert.deepEqual(ids('provisioning'), [['cook', 'field-cook'], ['chef', 'provisioner']]);   // Cooking's alone
  assert.deepEqual(ids('alchemy'), [['brewer', 'distiller'], ['master-alchemist', 'transmuter', 'frugal']]);
  assert.deepEqual(SPECIALISATIONS.herbalism[50].map((s) => s.name).concat(SPECIALISATIONS.herbalism[100].map((s) => s.name)), ['Gardener', 'Botanist', 'Seasonal Eye', "Apothecary's Friend"]);
  assert.deepEqual(SPECIALISATIONS.fishing[50].map((s) => s.name), ['Angler', 'Netter']);
  assert.deepEqual(RESPEC, { marks: 1000, days: 7 });
  assert.equal(specOk('herbalism', 50, 'gardener'), true);
  assert.equal(specOk('herbalism', 100, 'gardener'), false, 'a 50 choice is not a 100 choice');
  assert.equal(specOk('logging', 50, 'gardener'), false);
  const row = { spec50: 'gardener', spec100: null, respec_rank: 50, respec_to: 'botanist', respec_at: 1000 };
  assert.deepEqual(specsAt(row, 999), { 50: 'botanist', 100: null });   // PIN MOVED (AUDIT PERK-TRIAL P8): a change still written as waiting - the older service's, across the deploy - stands at once (test/net/perktrial.test.js)
  assert.deepEqual(specsAt(row, 1000), { 50: 'botanist', 100: null });
  assert.deepEqual(specsAt(null, 5), { 50: null, 100: null });
});

test('PROF1 law: the Stores - 5,000 a material (CAP-OFF: the day\'s 60 harvests a gathering profession are gone - test/net/cap_off.test.js); the Herbalism acts\' numbers; the bands; the Basket\'s step (PROF0 5.2, FORAGE0 14.4, 14.6, Appendix B)', () => {
  assert.equal(STORES_MAX, 5000);
  assert.deepEqual(HERB_ACT, { commonS: 0.8, steadyS: 2.5, steadyDeg: 3, moveM: 0.25, botanist: 1.5, wet: 0.8 });   // PIN MOVED (AUDIT GATHER F7): rain's -20%
  assert.deepEqual([BASKET_ACT.finds, BASKET_ACT.glintS, BASKET_ACT.masterGlintS], [3, 1.0, 1.4]);
  assert.deepEqual(ACT_BANDS, [0.85, 1.0, 1.15, 1.3]);
  assert.deepEqual([39, 40, 59, 60, 79, 80].map(actBand), [0.85, 1.0, 1.0, 1.15, 1.15, 1.3]);
  assert.deepEqual([0, 1, 2, 3].map(basketStep), [1, 1, 1.25, 1.5]);
  assert.deepEqual(['on', 'dev', 'off', 'ON', undefined].map(profSwitchOf), ['on', 'dev', 'off', 'off', 'off']);
  assert.ok(PROF_RID_RE.test('prof-000001') && !PROF_RID_RE.test('a:b-000001'), 'a client id never carries the service\'s `:`');
});

test('PROF1 law: the Bay\'s plant tables by DFU\'s own names; an herb\'s own tier is its commonest place\'s; its value 40 over its rarity\'s weight, Common 1 to Fabled 40', () => {
  const byName = (c) => HERB_TABLES[c].map(names);
  const C = mapsFile.CLIMATES;
  assert.deepEqual(byName(C.Woodlands), [['Green Leaves', 'Clover', 'Red Flowers', 'Yellow Flowers'], ['Red Berries', 'Yellow Berries', 'Red Rose', 'Yellow Rose', 'Red Poppy']]);
  assert.deepEqual(byName(C.MountainWoods), [['Pine Branch', 'Clover', 'Green Berries'], ['Root Tendrils']]);
  assert.deepEqual(byName(C.Mountain), [['Pine Branch', 'Twigs'], ['Root Bulb']]);
  assert.deepEqual(byName(C.HauntedWoodlands), [['Twigs', 'Root Tendrils'], ['Black Rose', 'Black Poppy']]);
  assert.deepEqual(byName(C.Swamp), [['Root Tendrils', 'Root Bulb', 'Green Leaves'], ['Bamboo']]);
  assert.deepEqual(byName(C.Rainforest), [['Bamboo', 'Green Berries'], ['Ginkgo Leaves', 'Fig', 'Red Flowers']]);
  assert.deepEqual(byName(C.Subtropical), [['Palm', 'Aloe', 'Yellow Flowers'], ['Fig', 'Bamboo']]);
  assert.deepEqual(byName(C.Desert), [['Cactus', 'Twigs'], ['Aloe', 'Palm']]);
  assert.deepEqual(HERB_TABLES[C.Desert2], HERB_TABLES[C.Desert]);
  assert.equal(HERB_TABLES[C.Ocean], undefined, 'the sea grows no herbs');
  const tiers = Object.fromEntries(Array.from({ length: 25 }, (_, i) => [name(i + 8), herbTier(i + 8)]));
  assert.deepEqual(tiers, {
    Twigs: 1, 'Green Leaves': 1, 'Red Flowers': 1, 'Yellow Flowers': 1, 'Root Tendrils': 1, 'Root Bulb': 1, 'Pine Branch': 1, 'Green Berries': 1,
    'Red Berries': 1, 'Yellow Berries': 1, Clover: 1, 'Red Rose': 2, 'Yellow Rose': 2, 'Black Rose': 2, 'White Rose': 2, 'Red Poppy': 2,
    'Black Poppy': 2, 'Golden Poppy': 3, 'White Poppy': 2, 'Ginkgo Leaves': 2, Bamboo: 1, Palm: 1, Aloe: 1, Fig: 2, Cactus: 1,
  }, 'common past the Bay, the berries are; the white rose and poppy uncommon where they grow');
  assert.deepEqual([745, 749, 755, 786].map(herbTier), [1, 3, 4, 5], 'a new herb at its rarity: Corkbulb Root, Hackle-Lo Leaf, Moon Sugar, Hist Sap');
  assert.deepEqual(HERB_VALUES, [1, 2, 5, 13, 40]);
  assert.deepEqual(TIER_VALUES, [1, 2, 4, 6, 9, 14, 40]);
  assert.deepEqual(material('p1:25'), { key: 'p1:25', family: 'herbs', tier: 3, value: 5, group: 'PlantIngredients1', templateIndex: 25 });
  assert.deepEqual(material('herb:745'), { key: 'herb:745', family: 'herbs', tier: 1, value: 1, templateIndex: 745 });
  assert.deepEqual(material('herb:786'), { key: 'herb:786', family: 'herbs', tier: 5, value: 40, templateIndex: 786 });
  assert.equal(HERB_KEYS.length, 77, 'every herb of the lands but Daggerfall\'s plants and Resin');
  assert.deepEqual(HERB_KEYS.filter((key) => !HERB_STORE_KEYS.includes(key)), [], 'each new herb has its Stores row');
  assert.deepEqual(material('food:egg'), { key: 'food:egg', family: 'food', tier: 1, value: 1 });
  assert.deepEqual(['p1:21', 'p3:8', 'p1:7', 'food:bread', 8, null, 'herb:16', 'herb:653', 'herb:0745', 'herb:720'].map(material), Array(10).fill(null), 'a plant\'s key is its group\'s, Resin\'s the woods\', Bonemeal no herb');
});

test('PROF1 law: north and south - a plant of both of DFU\'s groups is one ingredient, the northern; a plant one group holds is that group\'s', () => {
  assert.deepEqual(PLANT_GROUP_TEMPLATES.p1, GROUP_TEMPLATE_INDICES.PlantIngredients1);
  assert.deepEqual(PLANT_GROUP_TEMPLATES.p2, [21, 22, 24, 26, 27, 28, 29, 30, 31, 32], 'DFU\'s southern group, its shared plants the northern\'s');
  assert.deepEqual(SHARED_PLANTS, [8, 9, 10, 11, 12, 13, 15, 16, 17]);
  const regions = mapsTables.REGION_NAMES;
  assert.equal(regionPlantGroup(regions.indexOf('Anticlere')), 'p1', 'a Breton region: northern');
  assert.equal(regionPlantGroup(regions.indexOf('Sentinel')), 'p2', 'a Redguard region: southern');
  assert.deepEqual([herbKey(8, 21), herbKey(8, 20), herbKey(19, 20), herbKey(26, 21), herbKey(33, 21)], ['p1:8', 'p1:8', 'p1:19', 'p2:26', null], 'Twigs is one row north and south');
  assert.deepEqual([herbKey(745, 21), herbKey(745, 20), herbKey(653, 21), herbKey(720, 21)], ['herb:745', 'herb:745', 'wood:resin', null], 'a new herb\'s own row either side; Resin the woods\'');
  assert.equal(plantGroupFor(14, 20), 'p1', 'Pine Branch is northern only');
  assert.deepEqual(FOOD_KEYS, ['food:apple', 'food:orange', 'food:mushroom', 'food:egg', 'food:meat', 'food:fish']);   // PROF7 moved it: a body's butchery
  assert.deepEqual([foodKey(2, 'Apple'), foodKey(2, 'Orange'), foodKey(3, 'Apple'), foodKey(4, 'Orange'), foodKey(5, 'Apple')], ['food:apple', 'food:orange', 'food:mushroom', 'food:egg', null]);
});

test('PROF1 law: the pure tables both ends read are the same objects their old homes export (one home, re-exported)', () => {
  for (const k of ['REGION_NAMES', 'REGION_RACES', 'CLIMATES', 'MAX_MAP_PIXEL_X', 'MAX_MAP_PIXEL_Y']) assert.equal(mapsFile[k], mapsTables[k], k);
  for (const k of ['pickOneOf', 'attributeAverage', 'attributeBand', 'isForagingDaylight', 'isDesertClimate', 'isWinterMonth', 'basketBlock', 'BASKET_BLOCKS']) {
    assert.equal(foragingLaw[k], foragingCore[k], k);
  }
});

test('PROF1 law: the seasons - winter bares the flowers, petals and berries; spring\'s blooms and autumn\'s berries +50%; roots, leaves, lichens and saps grow all year', () => {
  const dfu = (list) => list.filter((t) => t <= 32);
  assert.deepEqual(names(dfu(WINTER_BARE)).sort(), ['Black Poppy', 'Black Rose', 'Golden Poppy', 'Green Berries', 'Red Berries', 'Red Flowers', 'Red Poppy', 'Red Rose', 'White Poppy', 'White Rose', 'Yellow Berries', 'Yellow Flowers', 'Yellow Rose']);
  assert.deepEqual(names(AUTUMN_FRUIT), ['Green Berries', 'Red Berries', 'Yellow Berries', 'Comberry', 'Belladonna Berries', 'Holly Berries']);
  assert.deepEqual(SPRING_BLOOM.filter((t) => AUTUMN_FRUIT.includes(t)), []);
  assert.deepEqual([...SPRING_BLOOM, ...AUTUMN_FRUIT].sort(), [...WINTER_BARE].sort(), 'what winter bares blooms in spring or fruits in autumn');
  assert.deepEqual([9, 18, 8, 12, 13, 14, 27, 28, 29, 30, 31, 32, 745, 786].map((t) => herbInSeason(t, SEASONS.Winter)), Array(14).fill(true));
  assert.deepEqual([19, 16, 737, 744].map((t) => herbInSeason(t, SEASONS.Winter)), [false, false, false, false], 'Bittergreen Petals and Comberry are bare');
  assert.deepEqual([herbSeasonMult(19, SEASONS.Spring), herbSeasonMult(16, SEASONS.Spring), herbSeasonMult(16, SEASONS.Fall), herbSeasonMult(19, SEASONS.Fall), herbSeasonMult(9, SEASONS.Spring)], [1.5, 1, 1.5, 1, 1]);
  assert.deepEqual([herbSeasonMult(737, SEASONS.Spring), herbSeasonMult(744, SEASONS.Fall), herbSeasonMult(745, SEASONS.Spring)], [1.5, 1.5, 1]);
});

test('PROF1 law: how many nodes a pixel holds a day, by climate (PROF0 6); the tier weights; a node\'s id', () => {
  const C = mapsFile.CLIMATES;
  const row = (c) => { const n = NODE_COUNTS[c]; return [n.tree, n.herb, n.vein, n.boulder]; };
  assert.deepEqual([C.Woodlands, C.MountainWoods, C.Mountain, C.HauntedWoodlands, C.Swamp, C.Rainforest, C.Subtropical, C.Desert, C.Desert2].map(row),
    [[12, 8, 4, 3], [10, 6, 6, 4], [4, 4, 12, 5], [8, 8, 4, 3], [6, 10, 2, 0], [12, 10, 2, 0], [8, 8, 4, 3], [0, 6, 10, 5], [0, 6, 10, 5]]);   // PIN MOVED (BOULDERS, acct47): the boulders 1/2/3 -> 3/4/5, the Swamp and the Rainforest none still; (MORE-NODES, acct48): the trees, patches and veins doubled
  assert.equal(NODE_COUNTS[C.Ocean], undefined);
  assert.deepEqual(NODE_TIER_WEIGHTS, [40, 25, 15, 10, 6, 4]);
  const oneATier = [1, 2, 3].map((tier) => ({ herb: tier, tier, weight: 1 }));
  assert.deepEqual([0, 0.4999, 0.5, 0.8124, 0.8125, 0.9999].map((u) => drawEntry(oneATier, u, 0)?.tier), [1, 1, 2, 2, 3, 3], 'three tiers: 40 : 25 : 15 renormalised (8 : 5 : 3)');
  const id = nodeKey({ kind: 'herb', x: 412, y: 188, day: 20724, slot: 2 });
  assert.equal(id, 'herb:412:188:20724:2');
  assert.deepEqual(parseNodeKey(id), { kind: 'herb', x: 412, y: 188, day: 20724, slot: 2 });
  assert.deepEqual(['herb:8192:1:1:0', 'herb:1:8192:1:0', 'rock:1:1:1:0', 'herb:1:1:1', 7].map(parseNodeKey), [null, null, null, null, null]);   // PIN MOVED (WW-C1, bible/03-World/World-Wide.md WW-C): past the world's grid, where the Bay's map's edge was
  assert.deepEqual(parseNodeKey('herb:1000:1:1:0'), { kind: 'herb', x: 1000, y: 1, day: 1, slot: 0 }, 'WW-C1: a province\'s pixel past the Bay\'s map is ground');
});

test('PROF1 law: a pixel\'s patches are the clock\'s - the same for every asker; each draws one herb of its ground by its rarity\'s weight; a province\'s own only on its read ground; Uncommon at most on unread ground; a bare first draw draws again among what is in season; a Seasonal Eye keeps it, off-season', () => {
  const C = mapsFile.CLIMATES;
  const T = WINTER_DAY;   // winter on the shared clock - TIME1: the sky's, found rather than named by its date
  assert.equal(daySeason(T), SEASONS.Winter);
  const a = herbPatches({ x: 400, y: 200, day: T, climate: C.Woodlands, confirmed: true });
  assert.deepEqual(a, herbPatches({ x: 400, y: 200, day: T, climate: C.Woodlands, confirmed: true }), 'pure');
  assert.equal(a.length, 8, 'PIN MOVED (MORE-NODES): the Woodlands\' eight');
  for (const p of a) {
    assert.ok(p.u >= 0.04 && p.u <= 0.96 && p.v >= 0.04 && p.v <= 0.96);
    assert.ok(herbInSeason(p.herb, SEASONS.Winter), 'winter: only what grows');
    assert.ok(herbTableAt(C.Woodlands, null, true).some((e) => e.herb === p.herb && e.tier === p.tier), 'a herb of the ground, at its rarity');
  }
  // a game year is 7.5 real days on the sky (TIME1: 360 game days of thirty minutes), so a summer day is found by walking forward
  let S = T;
  while (daySeason(S) !== SEASONS.Summer) S++;
  const MORROWIND = mapsTables.regionOfTheatre(4), ANTICLERE = 21;
  const native = (herb) => { const land = herbLandOf(herb); return !growsEverywhere(land) && land.homes.includes(4); };
  const expected = herbShares(herbTableAt(C.Woodlands, MORROWIND, true)).filter((e) => native(e.herb)).reduce((sum, e) => sum + e.share, 0);
  let natives = 0, eyeOff = 0;
  for (let x = 0; x < 400; x++) {
    for (let slot = 0; slot < 4; slot++) {
      const conf = herbPatch({ x, y: 7, day: S, slot, climate: C.Woodlands, region: MORROWIND, confirmed: true });
      if (native(conf.herb)) natives++;
      const bay = herbPatch({ x, y: 7, day: S, slot, climate: C.Woodlands, region: ANTICLERE, confirmed: true });
      assert.ok(herbTableAt(C.Woodlands, ANTICLERE, true).some((e) => e.herb === bay.herb), 'the Bay grows its own');
      assert.ok(!native(bay.herb), 'never Morrowind\'s away from Morrowind');
      const unconf = herbPatch({ x, y: 7, day: S, slot, climate: C.Woodlands, region: MORROWIND, confirmed: false });
      assert.ok(unconf.tier <= 2 && growsEverywhere(herbLandOf(unconf.herb)), 'an unread pixel: the everywhere herbs, Uncommon at most');
      const eye = herbPatch({ x, y: 7, day: T, slot, climate: C.Woodlands, confirmed: true, seasonalEye: true });
      if (eye.offSeason) { eyeOff++; assert.equal(herbInSeason(eye.herb, SEASONS.Winter), false); }
    }
  }
  assert.ok(expected > 0.5 && Math.abs(natives / 1600 - expected) < 0.04, `Morrowind's own about ${expected.toFixed(2)} of its patches (${natives} of 1600)`);
  assert.ok(eyeOff > 0, 'a Seasonal Eye sees the bare herbs');
  assert.equal(herbPatch({ x: 1, y: 1, day: T, slot: 0, climate: C.Ocean }), null);
  assert.deepEqual([dayMonth(T), daySeason(T)], [1, SEASONS.Winter]);
});

test('PROF1 law: the yields - an herb 1-3, the Basket by its block; the order base, season, the bruise, a march +25%, the fraction a chance (PROF0 6, FORAGE0 14.6)', () => {
  assert.deepEqual(HERB_YIELD, [1, 3]);
  assert.deepEqual(FOOD_YIELD, { A: [1, 1], B: [1, 2], C: [1, 3], D: [1, 2], E: [1, 3] });
  assert.deepEqual(MARCH_REGIONS.map((r) => mapsTables.REGION_NAMES[r]), ['Betony', 'Anticlere', 'Lainlyn']);
  assert.deepEqual([wholeYield(2, 0.99), wholeYield(1.5, 0.49), wholeYield(1.5, 0.5), wholeYield(3.75, 0.7), wholeYield(3.75, 0.8)], [2, 2, 1, 4, 3]);
  assert.equal(herbYield({ roll: 2 }, 0), 2);
  assert.equal(herbYield({ roll: 1, common: true, gardener: true }, 0.9), 2, 'a Gardener\'s common herb +1');
  assert.equal(herbYield({ roll: 1, common: false, gardener: true }, 0.9), 1, '...only a common herb');
  assert.equal(herbYield({ roll: 1, bruised: true }, 0.9), 1, 'a bruise never takes the last');
  assert.equal(herbYield({ roll: 3, bruised: true }, 0.9), 2);
  assert.equal(herbYield({ roll: 1, bruised: true, march: true }, 0.1), 2, 'the bruise stops at one BEFORE the march: 1.25, a coin for the second');
  assert.equal(herbYield({ roll: 2, seasonMult: 1.5 }, 0.9), 3);
  assert.equal(herbYield({ roll: 2, offSeason: true }, 0.9), 1);
  assert.equal(herbYield({ roll: 2, march: true }, 0.49), 3, '2.5: a coin for the third');
  assert.equal(herbYield({ roll: 2, march: true }, 0.5), 2);
  assert.equal(foodYield({ roll: 2, step: 1.5 }, 0.9), 3);
  assert.equal(foodYield({ roll: 1, step: 1.25 }, 0.2), 2);
  assert.equal(foodYield({ roll: 1, step: 1.25 }, 0.3), 1);
  const C = mapsFile.CLIMATES;
  const T = WINTER_DAY;   // TIME1: the sky's winter, month 1
  assert.deepEqual(basketFood(C.Desert, T, 0), { block: 'A', material: 'food:orange' });
  assert.deepEqual(basketFood(C.Woodlands, T, 0), { block: 'D', material: 'food:apple' }, 'winter months: block D');
  assert.deepEqual(basketFood(C.Swamp, T, 0.99), { block: 'C', material: 'food:egg' });
});

test('PROF1 law: the witnessed pixel - three agreeing confirm, and the confirmed answer stands; two agreeing after it dispute it; unconfirmed, the most-given answer; a week\'s registration witnesses (SEAT0 3.2)', () => {
  assert.deepEqual(WITNESS, { ageS: 604800, confirm: 3, dispute: 2 });
  const r = (account, report, at) => ({ account, report, at });
  /** A report of a climate and a region, as a kind's own parse reads it. @param {string} report */
  const read = (report) => { const m = /^(\d{3}),(\d{1,2})$/.exec(report); return m ? { climate: Number(m[1]), region: Number(m[2]) } : null; };
  assert.deepEqual(witnessedFact([], read), { state: 'none', climate: null, region: null });
  assert.deepEqual(witnessedFact([r('a', '231,21', 1), r('b', '230,21', 2), r('c', '230,21', 3)], read), { state: 'unconfirmed', climate: 230, region: 21 });
  assert.deepEqual(witnessedFact([r('a', '231,21', 1), r('b', '231,21', 2), r('c', '231,21', 3)], read), { state: 'confirmed', climate: 231, region: 21 });
  const disputed = witnessedFact([r('a', '231,21', 1), r('b', '231,21', 2), r('c', '231,21', 3), r('d', '230,21', 4), r('e', '230,21', 5)], read);
  assert.deepEqual(disputed, { state: 'disputed', climate: 231, region: 21 });
  assert.equal(factConfirmed(disputed), true, 'a disputed pixel keeps its confirmed worth');
  assert.deepEqual(witnessedFact([r('d', '230,21', 1), r('e', '230,21', 2), r('a', '231,21', 3), r('b', '231,21', 4), r('c', '231,21', 5)], read).state, 'confirmed', 'two before three is no dispute - there was nothing to dispute');
  assert.deepEqual(witnessedFact([r('a', 'nonsense', 1)], read).state, 'none');
});

test('PROF1 law: Court writs - 6 x max(1, ceil(active / 100)) a region a day; the pay units x value x 1.2, the Renown 25 x tier x units / 10 (Appendix A: 30 Red Poppies, 72 Marks and 150 Renown); three an account a day, the Marks\' second faucet', () => {
  assert.deepEqual([0, 1, 100, 101, 250, 300, 301].map(courtWritCount), [6, 6, 6, 12, 18, 18, 24]);
  assert.equal(COURT_WRITS_PER_DAY, 3);
  assert.deepEqual([writPay(30, 2), writRenown(2, 30)], [72, 112]);   // MERGE 2: the Renown at main's RENOWN-ACCOUNT rate - 150 at the full rate, three quarters floored (renown.js renownRate)
  assert.deepEqual(MARKS_FAUCETS.writ, { perDay: 3 });
  assert.equal(MARKS_KINDS.writ, 'mint');
  assert.equal(MARKS_KINDS.respec, 'burn');
  for (const [t, [lo, hi]] of Object.entries(WRIT_UNITS)) assert.ok(lo % 10 === 0 && hi % 10 === 0 && lo >= 10 && hi <= 50 && lo <= hi, `tier ${t}`);
});

test('PROF1 law: a region\'s writs ask what its ground grows in the season, up to Rare - the everywhere herbs to Uncommon on any pixel, its own where the ground was read; the day\'s first the highest tier; units in tens', () => {
  const C = mapsFile.CLIMATES;
  const table = regionWritTable(21, [{ climate: C.Woodlands, confirmed: false }], SEASONS.Summer);
  const herbsOf = (t) => t.filter((m) => /^(p[12]|herb):/.test(m.material));   // PROF2: the ground's metal and stone beside them (prof2_law)
  const herbName = (m) => name(m.material.split(':')[1] * 1);
  assert.deepEqual(herbsOf(table).map(herbName).sort(), ['Green Leaves', 'Kresh Fiber', 'Red Berries', 'Red Flowers', 'Violet Coprinus', 'Yellow Berries', 'Yellow Flowers']);
  const read = herbsOf(regionWritTable(21, [{ climate: C.Woodlands, confirmed: true }], SEASONS.Summer));
  assert.ok(read.every((m) => m.tier <= COURT_HERB_TIER), 'Rare at most');
  assert.deepEqual(['p1:18', 'p1:19', 'herb:783', 'herb:808', 'herb:784'].map((k) => read.some((m) => m.material === k)), [true, true, true, true, false], 'the Bay\'s Clover and Red Rose, Nightshade, its Shamrock - never its Very rare Nirnroot');
  assert.deepEqual(herbsOf(regionWritTable(21, [{ climate: C.Woodlands, confirmed: true }], SEASONS.Winter)).map((m) => m.material), ['herb:752', 'herb:765', 'herb:783', 'herb:808', 'p1:18', 'p1:9'], 'winter: what stands all year');
  assert.deepEqual(regionWritTable(21, [], SEASONS.Summer), []);
  assert.deepEqual(courtWrits(20000, 21, 6, []), []);
  const MORROWIND = mapsTables.regionOfTheatre(4);
  const confirmed = regionWritTable(MORROWIND, [{ climate: C.Woodlands, confirmed: true }], SEASONS.Summer);
  assert.ok(herbsOf(confirmed).some((m) => m.material === 'herb:749' && m.tier === 3), 'its Rare Hackle-Lo Leaf once the ground is read');
  const writs = courtWrits(20000, MORROWIND, 12, herbsOf(confirmed));
  assert.equal(writs.length, 12);
  assert.equal(writs[0].tier, 3, 'the day\'s first: the highest the herbs reach');
  for (let day = 20001; day < 20031; day++) assert.equal(courtWrits(day, MORROWIND, 4, herbsOf(confirmed))[0].tier, 3, `day ${day}'s first`);
  for (const w of writs) {
    const m = confirmed.find((x) => x.material === w.material);
    assert.ok(m && m.tier === w.tier);
    const [lo, hi] = WRIT_UNITS[w.tier];
    assert.ok(w.units % 10 === 0 && w.units >= lo && w.units <= hi);
    assert.equal(w.pay, writPay(w.units, m.value));
    assert.ok(Number.isInteger(w.pay) && Number.isInteger(w.renown));
  }
  assert.deepEqual(courtWrits(20000, MORROWIND, 12, herbsOf(confirmed)), writs, 'a pure function of the day, the region and the count');
});
