// Jewelcrafting's law: the six accessories a jeweler makes and the two no bench makes any more, their recipes, metals and
// enchantment points, the jeweler's four specialisations, the hand a record signs, the bench, and how hard each gem is to
// grind. The gems of a craft and their affixes are gemcraft_law.test.js's; the grinding itself is grindact.test.js's.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  JEWEL_METALS, JEWEL_GEMS, JEWEL_PIECES, EVERY_JEWEL_PIECE, JEWELCRAFTING_RECIPES, RETIRED_JEWEL_RECIPES, RETIRED_CHAIN_RECIPES, RECIPES, RECIPES_EVER, SOCKET_KIT_RECIPES, COOKING_RECIPES, recipeById, gemWord,
  GEMCUTTER, GOLDSMITH, MASTER_JEWELLER, LAPIDARY, GEM_POINTS, GEMCUTTER_POINTS, JEWEL_HAND_GOLDSMITH, JEWEL_HAND_GEMCUTTER,
  jewelHand, jewelHandOk, jewelPointsPct, jewelPoints, masterworkSpec, recipeInputs, qualityOdds, takesQuality, takesGems, gemPlaces,
  takesHeartwood, qualitySteps, craftXp, firstCraftPays, recipeOpen, craftCount, firstCraftXp, pieceLines,
  GRIND_ACT, grindBand, grindStone, HAND_CHEF,
} from '../../src/net/recipeLaw.js';
import { SPECIALISATIONS, specOk, specDiscipline, TIER_RANKS, JEWEL_FEE, MASON_FEE, GEMS, PEARL, SIEGE_GEM, ACT_BANDS, minedMaterial, GRADED_GEMS } from '../../src/net/professionLaw.js';
import { GROUP_TEMPLATE_INDICES } from '../../src/systems/item/itemTemplatesData.js';
import { templateByIndex } from '../../src/systems/item/itemTemplates.js';
import { mintProductRecord, readProductRecord, productRecordValid } from '../../src/net/productRecord.js';
import { CRAFTED_FAMILIES, pieceListable, auctionable } from '../../src/net/marketLaw.js';
import { commissionable, commissionTakesQuality } from '../../src/net/writLaw.js';
import { DECOR_STATIONS, DECOR_STATION_FEES, DECOR_STATION_NAMES, decorPlaceOf } from '../../src/net/decorLaw.js';
import { material } from '../../src/net/nodeLaw.js';

// ─── The pieces and their recipes ────────────────────────────────────

test("a jeweler makes six of DFU's eight pieces of jewellery, each in Silver, Gold and Platinum; the Cloth Amulet and the Wand are made no more", () => {
  assert.deepEqual([...GROUP_TEMPLATE_INDICES.Jewellery], [133, 134, 135, 136, 137, 138, 139, 140]);
  assert.deepEqual(JEWEL_PIECES.map((piece) => [piece.id, piece.word, piece.templateIndex, piece.n, piece.also.map(([key, n]) => `${n} ${key}`).join()]), [
    ['ring', 'Ring', 135, 1, ''], ['mark', 'Mark', 137, 1, ''], ['bracelet', 'Bracelet', 136, 2, ''],
    ['bracer', 'Bracer', 134, 2, '1 leather:cured'], ['amulet', 'Amulet', 133, 2, ''], ['torc', 'Torc', 138, 3, ''],
  ]);
  assert.deepEqual(EVERY_JEWEL_PIECE.slice(6).map((piece) => [piece.id, piece.word, piece.templateIndex]), [['clothamulet', 'Cloth Amulet', 139], ['wand', 'Wand', 140]]);
  for (const piece of EVERY_JEWEL_PIECE) assert.equal(templateByIndex(piece.templateIndex).name, piece.word, `${piece.id}: DFU's template's own name`);
  assert.deepEqual(JEWEL_METALS.map((metal) => [metal.id, metal.key, metal.tier, metal.points, metal.oldPoints]), [['silver', 'metal:silver', 1, 0, 0], ['gold', 'metal:gold', 3, 30, 10], ['platinum', 'metal:platinum', 5, 60, 20]]);
  assert.deepEqual(JEWEL_METALS.map((metal) => minedMaterial(metal.key)?.templateIndex), [73, 74, 75], "DFU's Silver, Gold and Platinum, the raw metals the Stores keep");
  assert.deepEqual(JEWEL_GEMS, [...GEMS.map((gem) => gem.key), PEARL.key, ...GRADED_GEMS.map((gem) => gem.key)]);
  assert.deepEqual([gemWord('gem:ruby'), gemWord('gem:flawless-ruby'), gemWord(PEARL.key), gemWord(null), gemWord('metal:gold')], ['Ruby', 'Flawless Ruby', 'Black Pearl', '', '']);
});

test("the bench's eighteen recipes: a piece in a metal, whatever its gems; Silver at rank 0 with one gem, Gold at 25 with two, Platinum at 55 with three", () => {
  assert.equal(JEWELCRAFTING_RECIPES.length, 18);
  assert.deepEqual(JEWELCRAFTING_RECIPES.slice(0, 3).map((r) => [r.id, r.name, r.rank, gemPlaces(r)]), [['ring:silver:set', 'Silver Ring', 0, 1], ['ring:gold:set', 'Gold Ring', 25, 2], ['ring:platinum:set', 'Platinum Ring', 55, 3]]);
  const row = (id) => { const r = recipeById(id); return [r.name, r.kind, r.family, r.profession, r.templateIndex, r.metal, r.gem, r.tier, r.rank, r.inputs.map((i) => `${i.n} ${i.key}`).join()]; };
  assert.deepEqual(row('bracer:silver:set'), ['Silver Bracer', 'jewel', 'jewellery', 'jewelcrafting', 134, 'metal:silver', null, 1, 0, '2 metal:silver,1 leather:cured']);
  assert.deepEqual(row('torc:platinum:set'), ['Platinum Torc', 'jewel', 'jewellery', 'jewelcrafting', 138, 'metal:platinum', null, 5, 55, '3 metal:platinum']);
  assert.deepEqual([TIER_RANKS[0], TIER_RANKS[2], TIER_RANKS[4]], [0, 25, 55]);
  for (const r of JEWELCRAFTING_RECIPES) {
    assert.ok(r.inputs.every((i) => material(i.key)), `${r.id}: Stores materials`);
    assert.ok(takesGems(r) && firstCraftPays(r) && takesQuality(r) && !takesHeartwood(r), r.id);
    assert.deepEqual([pieceListable(r.id), commissionable(r.id), commissionTakesQuality(r.id), auctionable(r.id, 4), auctionable(r.id, 3), craftCount(r, 'quartermaster', 'cook')], [true, true, true, true, false, 1], r.id);
  }
  assert.deepEqual(RECIPES.slice(-18), [...JEWELCRAFTING_RECIPES]);
  assert.deepEqual(RECIPES.slice(-22, -18), [...COOKING_RECIPES]);
  assert.deepEqual([recipeOpen(recipeById('ring:gold:set'), 24), recipeOpen(recipeById('ring:gold:set'), 25), recipeOpen(recipeById('torc:platinum:set'), 54), recipeOpen(recipeById('torc:platinum:set'), 55)], [false, true, false, true]);
  assert.deepEqual([craftXp(1, 0), craftXp(3, 25) + firstCraftXp(recipeById('ring:gold:set')), craftXp(1, 40), craftXp(5, 100)], [20, 60 + 2000, 5, 100], "a craft's experience by its tier, the first tier's quartered from rank 40");
  assert.deepEqual(CRAFTED_FAMILIES.at(-1), ['jewellery', 'Jewellery']);
  assert.deepEqual([qualitySteps(recipeById('ring:silver:set'), { clean: true, spec50: GOLDSMITH }), qualitySteps(recipeById('ring:silver:set'), { spec50: GEMCUTTER })], [1, 0], 'a clean cut its step; no specialisation one');
});

test('the recipes that named their one gem are closed: no bench lists one, none takes gems, and each is still read by its id for the pieces made by it', () => {
  assert.equal(RETIRED_JEWEL_RECIPES.length, 504);
  assert.ok(RETIRED_JEWEL_RECIPES.every((r) => r.retired === true && !takesGems(r) && gemPlaces(r) === 0 && !commissionable(r.id) && recipeById(r.id) === r));
  assert.deepEqual(RETIRED_JEWEL_RECIPES.filter((r) => RECIPES.includes(r)), []);
  assert.equal(RECIPES_EVER.length, RECIPES.length + 504 + RETIRED_CHAIN_RECIPES.length + SOCKET_KIT_RECIPES.length, 'and the plain chain, and the Socket Kits, on a tab of their own');
  assert.equal(new Set(RECIPES_EVER.map((r) => r.id)).size, RECIPES_EVER.length, 'every id its own');
  const names = (id) => { const r = recipeById(id); return [r.name, r.tier, r.rank, r.inputs.map((i) => `${i.n} ${i.key}`).join()]; };
  assert.deepEqual(names('ring:platinum:pearl'), ['Platinum Black Pearl Ring', 5, 55, '1 metal:platinum,1 gem:pearl']);
  assert.deepEqual(names('clothamulet:linen:amber'), ['Amber Cloth Amulet', 1, 0, '1 cloth:linen,1 gem:amber']);
  assert.deepEqual(names('wand:ghostwood:ruby'), ['Ghostwood Ruby Wand', 6, 70, '2 plank:ghostwood,1 gem:ruby']);
  assert.deepEqual(['bracelet:gold:ruby', 'mark:gold', 'clothamulet:linen', 'wand:oak:ruby', 'wand:ironwood:set'].map(recipeById), [null, null, null, null, null], 'only the recipes that were');
});

// ─── The specialisations and the points ──────────────────────────────

test("Jewelcrafting's four: the Gemcutter and the Goldsmith at 50, the Master Jeweler and the Lapidary at 100, each chosen on its own track alone", () => {
  const choices = (track, rank) => SPECIALISATIONS[track][rank].map((choice) => [choice.id, choice.name, choice.later ?? null]);
  assert.deepEqual(choices('jewelcrafting', 50), [['gemcutter', 'Gemcutter', null], ['goldsmith', 'Goldsmith', null]]);
  assert.deepEqual(choices('jewelcrafting', 100), [['master-jeweller', 'Master Jeweler', null], ['lapidary', 'Lapidary', null]]);
  assert.deepEqual([GEMCUTTER, GOLDSMITH, MASTER_JEWELLER, LAPIDARY].map(specDiscipline), ['jewelcrafting', 'jewelcrafting', 'jewelcrafting', 'jewelcrafting']);
  assert.deepEqual([[50, GEMCUTTER], [50, GOLDSMITH], [100, MASTER_JEWELLER], [100, LAPIDARY]].map(([rank, choice]) => [specOk('jewelcrafting', rank, choice), specOk('smithing', rank, choice)]), [[true, false], [true, false], [true, false], [true, false]]);
});

test("a piece's enchantment points: Silver its template's, Gold 30% more, Platinum 60% more, a Goldsmith's Silver as Gold; a piece of an older recipe keeps the points it was made with, and what a piece breaks down into did not rise", () => {
  const share = (id, hand = null, how = {}) => jewelPointsPct(recipeById(id), hand, how);
  assert.deepEqual(['ring:silver:set', 'ring:gold:set', 'ring:platinum:set'].map((id) => share(id)), [0, 30, 60]);
  assert.deepEqual([share('ring:silver:set', JEWEL_HAND_GOLDSMITH), share('ring:gold:set', JEWEL_HAND_GOLDSMITH)], [30, 30]);
  assert.deepEqual(['ring:silver:set', 'ring:gold:set', 'ring:platinum:set'].map((id) => share(id, null, { essence: true })), [0, 10, 20]);
  assert.deepEqual([GEM_POINTS, GEMCUTTER_POINTS], [10, 10]);
  assert.deepEqual(['ring:silver', 'ring:gold', 'ring:platinum', 'ring:silver:ruby', 'ring:gold:ruby', 'ring:platinum:diamond', 'clothamulet:linen:jade', 'wand:ironwood:pearl'].map((id) => share(id)), [0, 10, 20, 10, 20, 30, 10, 10]);
  assert.deepEqual([share('ring:silver', JEWEL_HAND_GOLDSMITH), share('ring:gold:ruby', JEWEL_HAND_GEMCUTTER), share('ring:platinum:diamond', JEWEL_HAND_GEMCUTTER)], [10, 30, 40]);
  assert.deepEqual([share('longsword:iron'), share('stew:north', 1), jewelPointsPct(null)], [0, 0, 0], "no other piece's");
  assert.deepEqual(['ring', 'mark', 'bracelet', 'bracer', 'amulet', 'torc'].map((id) => templateByIndex(EVERY_JEWEL_PIECE.find((piece) => piece.id === id).templateIndex).enchantmentPoints), [1800, 800, 1750, 1500, 2300, 2050]);
  assert.deepEqual([jewelPoints(recipeById('ring:gold:set'), 1800), jewelPoints(recipeById('torc:platinum:set'), 2050), jewelPoints(recipeById('bracelet:gold:set'), 1752), jewelPoints(recipeById('ring:gold:ruby'), 1800),
    jewelPoints(recipeById('amulet:platinum:diamond'), 2300, JEWEL_HAND_GEMCUTTER), jewelPoints(recipeById('ring:gold:set'), 'x'), jewelPoints(recipeById('ring:gold:set'), -5)], [2340, 3280, 2277, 2160, 3220, 0, 0]);
});

test("the jeweler's hand: a Goldsmith's on a Silver piece, signed into the record; an older recipe's gemmed piece keeps its Gemcutter's; refused where it cannot stand", async () => {
  const r = (id) => recipeById(id);
  assert.deepEqual([JEWEL_HAND_GOLDSMITH, JEWEL_HAND_GEMCUTTER], [1, 2]);
  assert.deepEqual([jewelHand(r('ring:silver:set'), GOLDSMITH), jewelHand(r('torc:silver:set'), GOLDSMITH), jewelHand(r('ring:gold:set'), GOLDSMITH), jewelHand(r('ring:gold:set'), GEMCUTTER)], [1, 1, null, null]);
  assert.deepEqual([jewelHand(r('longsword:iron'), GOLDSMITH), jewelHand(null, GOLDSMITH), jewelHand(r('ring:silver:set'), MASTER_JEWELLER)], [null, null, null]);
  assert.deepEqual([jewelHandOk(r('ring:silver:set'), 1), jewelHandOk(r('ring:gold:set'), 1), jewelHandOk(r('ring:gold:set'), 2), jewelHandOk(r('ring:gold:ruby'), 2), jewelHandOk(r('ring:gold'), 2), jewelHandOk(r('ring:silver:ruby'), 3), jewelHandOk(r('stew:north'), 2)],
    [true, false, false, true, false, false, false]);
  const base = { p: '0123456789abcdef', s: 'acct_0000000001', h: 'char-0001', q: 2, m: 'Ann', c: 7, i: 5 };
  assert.deepEqual([['ring:silver:set'], ['ring:silver:set', 1], ['ring:gold:set', 1], ['ring:gold:set', 2], ['ring:gold:ruby', 2], ['ring:gold', 2]].map(([recipe, f]) => productRecordValid({ ...base, r: recipe, ...(f ? { f } : {}) })), [true, true, false, false, true, false]);
  assert.equal(productRecordValid({ ...base, r: 'ring:gold:set', q: -1 }), false, 'a piece of jewellery takes a quality');
  assert.equal(productRecordValid({ ...base, r: 'feast:hearth', q: -1, f: HAND_CHEF }), true, "the cook's hand still the feast's");
  const env = { subtle: globalThis.crypto.subtle, nowS: 9 };
  assert.equal(readProductRecord(await mintProductRecord({ ...base, r: 'amulet:silver:set', f: 1 }, null, env)).f, 1);
  await assert.rejects(mintProductRecord({ ...base, r: 'amulet:gold:set', f: 1 }, null, env), /refused/);
});

test("a Master Jeweler's Masterwork points are a jewel's alone, a Masterwright's every other piece's; what a craft spends is its goods and each gem set", () => {
  const ring = recipeById('ring:gold:set'), sword = recipeById('longsword:iron'), staff = recipeById('staff:cherry');
  assert.deepEqual([masterworkSpec(MASTER_JEWELLER, ring), masterworkSpec('masterwright', ring), masterworkSpec(LAPIDARY, ring), masterworkSpec(null, ring)], [true, false, false, false]);
  assert.deepEqual([masterworkSpec('masterwright', sword), masterworkSpec(MASTER_JEWELLER, sword), masterworkSpec('masterwright'), masterworkSpec(null)], [true, false, true, false]);
  assert.deepEqual([qualityOdds(100, { masterwright: masterworkSpec(MASTER_JEWELLER, ring) }), qualityOdds(100, { masterwright: masterworkSpec(LAPIDARY, ring) })], [[0, 0, 35, 52, 13], [0, 0, 40, 52, 8]]);
  assert.deepEqual(recipeInputs(ring), [{ key: 'metal:gold', n: 1 }]);
  assert.deepEqual(recipeInputs(ring, { gems: ['gem:ruby', 'gem:ruby'] }), [{ key: 'metal:gold', n: 1 }, { key: 'gem:ruby', n: 2 }], 'two of one gem in one row');
  assert.deepEqual(recipeInputs(staff, { heartwood: true, gems: ['gem:jade'] }), [{ key: 'plank:cherry', n: 2 }, { key: 'wood:heartwood', n: 1 }, { key: 'gem:jade', n: 1 }]);
  assert.equal(SIEGE_GEM.key, 'gem:siege');
});

test('PROF10 law: a piece of jewellery\'s card says its quality, its maker and its enchantment points; the bench is a Pawn Shop\'s or a Gem Store\'s at 9.3\'s 50 gold, or a home\'s jeweller\'s bench - the eighth station, the workbench\'s 50,000', () => {
  assert.deepEqual(pieceLines({ provenance: '0123456789abcdef', recipe: 'ring:gold:set', quality: 2, maker: 'Ann', enchantmentPoints: 2340 }), ['Fine', 'Made by Ann', '2,340 enchantment points']);
  assert.deepEqual(pieceLines({ provenance: '0123456789abcdef', recipe: 'ring:gold:ruby', quality: 2 }), ['Fine']);
  assert.deepEqual(pieceLines({ provenance: '0123456789abcdef', recipe: 'longsword:iron', quality: 2, enchantmentPoints: 900 }), ['Fine'], 'a sword says none');
  assert.deepEqual([JEWEL_FEE, MASON_FEE], [50, 50]);
  assert.equal(DECOR_STATIONS.at(-2), 'jeweller');   // PIN MOVED (HOME-VENDOR): the hired trader a ninth after it
  assert.deepEqual([DECOR_STATION_FEES.jeweller, DECOR_STATION_NAMES.jeweller], [50_000, 'Jeweller\'s bench']);
  assert.equal(decorPlaceOf({ pos: [0, 0, 0], rot: [0, 0, 0], scale: 1, paid: 120, station: 'jeweller' })?.station, 'jeweller');
});

// ─── The grinding ────────────────────────────────────────────────────

test('a gem is ground from a rough stone, and each stone of a piece is harder: four facets, then six, then eight, each in less light; the light is wider by the two attributes and by the rank', () => {
  assert.deepEqual(GRIND_ACT.stones.map((stone) => stone.facets), [4, 6, 8]);
  for (const [easier, harder] of [[0, 1], [1, 2]]) {
    const [first, second] = [GRIND_ACT.stones[easier], GRIND_ACT.stones[harder]];
    assert.ok(second.speed > first.speed && second.lightS < first.lightS && second.spareS[1] < first.spareS[1], `stone ${harder + 1}`);
  }
  const near = (value, wanted) => assert.ok(Math.abs(value - wanted) < 1e-9, `${value} for ${wanted}`);
  near(grindStone(0, 0).light, 36 * 0.17);
  near(grindStone(0, 100).light, 36 * 0.17 * 1.5);
  near(grindStone(0, 250).light, 36 * 0.17 * 1.5);
  near(grindStone(2, 50, 1.3).light, 60 * 0.09 * 1.3 * 1.25);
  assert.deepEqual([grindStone(1, 0).facets, grindStone(1, 0).speed], [6, 48]);
  assert.deepEqual(grindStone(1, 0).spare.map(Math.round), [12, 29]);
  assert.deepEqual([[39, 39], [50, 60], [70, 60], [100, 60], [30, 51]].map(([willpower, luck]) => grindBand({ willpower, luck })), [ACT_BANDS[0], ACT_BANDS[1], ACT_BANDS[2], ACT_BANDS[3], ACT_BANDS[1]]);
});
