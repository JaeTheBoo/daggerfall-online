// Every gem's grade as a material. Each graded gem (Chipped, Flawed, Flawless, Perfect: templates 1900 to 1931,
// systems/gems.js) has a key in the Stores that comes in by the loose door alone (net/bagLaw.js looseOrder). A craft sets
// one in a piece that takes gems, and an accessory of an older recipe that named its gem keeps that gem's points. The law,
// then the real Worker over node:sqlite.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { standService, T0 } from '../accountDb.mjs';
import {
  GEMS, GRADED_GEMS, GEM_DFU_PRICES, LOOSE_ONLY_KEYS, looseOnly, gemGradeOfKey, gemTierOfPrice, materialOf, minedMaterial,
  MINED_KEYS, withdrawable, PEARL, SIEGE_GEM,
} from '../../src/net/professionLaw.js';
import {
  JEWEL_GEMS, JEWELCRAFTING_RECIPES, RETIRED_JEWEL_RECIPES, recipeById, gemWord, gemPointsPct, jewelPointsPct, jewelPoints, firstCraftKey,
  firstCraftKin, GEM_POINTS, JEWEL_HAND_GEMCUTTER,
} from '../../src/net/recipeLaw.js';
import { GEM_IDS, GEM_ROW_GRADES, GEM_GRADE_PRICE, GEM_NAMES, gemId, gemTemplateOf, gradedGemPrice } from '../../src/systems/loot/gemGrades.js';
import { looseOrder, LOOSE_ORIGIN } from '../../src/net/bagLaw.js';
import { marketCatalogue } from '../../src/net/marketLaw.js';
import { writMaterialOk } from '../../src/net/writLaw.js';
import { templateByIndex } from '../../src/systems/item/itemTemplates.js';
import { GEM_GRADE_ROWS } from '../../src/systems/gems.js';
import { utcDay } from '../../src/net/marksLaw.js';
import { MINT_VERSION } from '../../src/net/productRecord.js';

const NOON = utcDay(T0) * 86_400 + 12 * 3600;

test('CLOTH-GEMS law: A MATERIAL KEY A GRADE - the thirty-two graded gems, `gem:<grade>-<kind>`, DFU\'s Gems group on the port\'s own rows (1900-1931), each its graded price\'s tier, its row\'s name; DFU\'s prices one home, pinned to its templates (mutants: a price, a key\'s spelling, a tier off the plain price)', () => {
  for (const [k, kind] of GEM_IDS.entries()) assert.equal(GEM_DFU_PRICES[kind], templateByIndex(k).basePrice, `${kind}: DFU's own price`);
  assert.deepEqual(GEMS.map((g) => [g.key, g.tier, g.templateIndex]), GEM_IDS.map((kind, k) => [`gem:${kind}`, gemTierOfPrice(GEM_DFU_PRICES[kind]), k]));
  assert.equal(GRADED_GEMS.length, 32);
  assert.deepEqual(GRADED_GEMS.map((g) => g.key), GEM_ROW_GRADES.flatMap((gr) => GEM_IDS.map((kind) => `gem:${gr}-${kind}`)));
  for (const g of GRADED_GEMS) {
    const id = g.key.slice('gem:'.length);
    assert.deepEqual([g.family, g.group, g.templateIndex, g.name], ['gems', 'Gems', gemTemplateOf(id), GEM_NAMES[id]], g.key);
    const kind = id.slice(id.indexOf('-') + 1), grade = id.slice(0, id.indexOf('-'));
    assert.equal(g.tier, gemTierOfPrice(gradedGemPrice(GEM_DFU_PRICES[kind], grade)), `${g.key}: its own price's band`);
    assert.equal(GEM_GRADE_ROWS.find((r) => r.index === g.templateIndex)?.name, g.name, `${g.key}: the row the loot mints`);
    assert.equal(gemWord(g.key), g.name);
    assert.equal(minedMaterial(g.key), g);
    assert.deepEqual(materialOf(g.key, () => null), { key: g.key, family: 'gems', tier: g.tier, value: [1, 2, 4, 6, 9, 14, 40][g.tier - 1], group: 'Gems', templateIndex: g.templateIndex });
  }
  assert.deepEqual(['gem:chipped-jade', 'gem:perfect-jade', 'gem:chipped-diamond', 'gem:perfect-diamond'].map((k) => minedMaterial(k).tier), [2, 3, 5, 6], 'a Chipped stone below its kind, a Perfect above');
  assert.deepEqual([gemGradeOfKey('gem:ruby'), gemGradeOfKey(PEARL.key), gemGradeOfKey(SIEGE_GEM.key), gemGradeOfKey('gem:flawed-amber'), gemGradeOfKey('metal:gold'), gemGradeOfKey(null)],
    ['plain', 'plain', 'plain', 'flawed', null, null]);
});

test('CLOTH-GEMS law: THE LOOSE DOOR ALONE - a graded gem is a material a station spends and a withdrawal gives back, and in no market\'s catalogue, no writ\'s choice and no Stores form a pack listing is refused for (mutants: a graded key in MINED_KEYS, the wall lost)', () => {
  assert.deepEqual(LOOSE_ONLY_KEYS, [...GRADED_GEMS.map((g) => g.key), 'part:daedra-heart']);   // PIN MOVED (DAEDRIC-SMELT, Professions-Arc.md section 53): and the Daedra's Heart - loot's word, no door of the service counts one
  assert.ok(LOOSE_ONLY_KEYS.every((k) => looseOnly(k) && withdrawable(k) && !MINED_KEYS.includes(k)));
  assert.equal(looseOnly('gem:ruby'), false, 'DFU\'s own gems are the veins\', every door\'s');
  const catalogue = marketCatalogue().map((m) => m.key);
  assert.ok(LOOSE_ONLY_KEYS.every((k) => !catalogue.includes(k) && !writMaterialOk(k)), 'no buy order, no writ');
  assert.ok(catalogue.includes('gem:ruby') && writMaterialOk('gem:ruby'));
  assert.deepEqual([looseOrder('work'), looseOrder('spend'), looseOrder('all')], [true, false, false], 'a station\'s put-in alone moves what the service never handed out');
  assert.equal(LOOSE_ORIGIN, 'loose');
});

test("an accessory of an older recipe keeps its gem's points by its grade, whole beside a Gemcutter's; every recipe of a piece in a metal is one first craft", () => {
  assert.equal(JEWEL_GEMS.length, 41);
  for (const gem of GRADED_GEMS) {
    const word = gem.key.slice('gem:'.length);
    for (const id of [`ring:gold:${word}`, `mark:silver:${word}`, `amulet:platinum:${word}`, `clothamulet:linen:${word}`, `wand:ironwood:${word}`]) {
      const recipe = recipeById(id);
      assert.ok(recipe?.gem === gem.key && recipe.retired === true, id);
    }
  }
  assert.deepEqual(['name', 'madeOf', 'tier', 'rank'].map((field) => recipeById('ring:gold:flawless-ruby')[field]), ['Gold Flawless Ruby Ring', 'Gold Flawless Ruby', 3, 25]);
  const keys = new Set(JEWELCRAFTING_RECIPES.map(firstCraftKey));
  assert.equal(keys.size, 18, 'a first for each piece in each metal');
  const older = RETIRED_JEWEL_RECIPES.filter((recipe) => recipe.metal).map(firstCraftKey);
  assert.ok(older.every((key) => keys.has(key)), 'an older recipe made the same first');
  assert.deepEqual(firstCraftKin(recipeById('ring:gold:set')), ['ring:gold:set']);
  assert.deepEqual(GEM_GRADE_PRICE, { chipped: 0.25, flawed: 0.5, plain: 1, flawless: 2, perfect: 4 });
  assert.equal(GEM_POINTS, 10);
  assert.deepEqual(['chipped', 'flawed', 'plain', 'flawless', 'perfect'].map((grade) => gemPointsPct(`gem:${gemId('ruby', grade)}`)), [2.5, 5, 10, 20, 40]);
  assert.deepEqual([gemPointsPct(PEARL.key), gemPointsPct(SIEGE_GEM.key), gemPointsPct('metal:gold'), gemPointsPct(null)], [10, 10, 0, 0]);
  const share = (id, hand = null) => jewelPointsPct(recipeById(id), hand);
  assert.deepEqual(['chipped-ruby', 'flawed-ruby', 'ruby', 'flawless-ruby', 'perfect-ruby'].map((gem) => share(`ring:gold:${gem}`)), [12.5, 15, 20, 30, 50], "the metal's older 10 and the stone's");
  assert.deepEqual(['chipped-ruby', 'perfect-ruby'].map((gem) => share(`ring:silver:${gem}`, JEWEL_HAND_GEMCUTTER)), [12.5, 50], "a Gemcutter's 10, whole");
  assert.deepEqual(['ring:gold:chipped-jade', 'ring:gold:jade', 'ring:gold:perfect-jade'].map((id) => jewelPoints(recipeById(id), 1800)), [2025, 2160, 2700]);
});

/** The real Worker: a seated character, its Stores and track written as the service keeps them. */
async function stand() {
  const realNow = Date.now;
  Date.now = () => NOON * 1000;
  const s = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on', BOARD_OPEN: 'on' });
  const raw = s.env.DB._raw;
  const mac = await s.seated('Mac');
  let n = 0;
  const rid = () => `clgg-${String(++n).padStart(6, '0')}`;
  const stores = (m) => raw.prepare('SELECT origin, qty FROM prof_stores WHERE player = ? AND char_id = ? AND material = ? ORDER BY origin').all(mac.id, mac.character, m).map((r) => [r.origin, Number(r.qty)]);
  const give = (m, origin, qty) => raw.prepare(`INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, ?, ?, ?)
    ON CONFLICT (player, char_id, material, origin) DO UPDATE SET qty = excluded.qty`).run(mac.id, mac.character, m, origin, qty);
  const setXp = (xp, spec100 = null) => raw.prepare(`INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, spec100, updated_at) VALUES (?, ?, 'jewelcrafting', ?, NULL, ?, ?)
    ON CONFLICT (player, char_id, profession) DO UPDATE SET xp = excluded.xp, spec100 = excluded.spec100`).run(mac.id, mac.character, xp, spec100, NOON);
  const put = (material, qty, order = 'work') => s.call('/v1/stores/deposit', { character: mac.character, material, qty, held: qty, order, rid: rid() }, mac.secret);
  const cut = (recipe, extra = {}) => s.call('/v1/prof/craft', { character: mac.character, recipe, clean: false, name: 'Silverthorn', mint: MINT_VERSION, rid: rid(), ...extra }, mac.secret);
  const fund = (marks) => raw.prepare('INSERT INTO marks (account, balance) VALUES (?, ?) ON CONFLICT (account) DO UPDATE SET balance = excluded.balance').run(mac.id, marks);
  return { s, raw, mac, rid, stores, give, setXp, put, cut, fund, done: () => { Date.now = realNow; } };
}

test('the service: a Flawless Ruby from the pack comes in by the loose door and is set in a Gold Ring, a piece walled to gold as every loose good\'s and its first the Ring\'s in Gold; the counted doors move none; a withdrawal gives it back; no buy order and no Stores listing names a graded gem; an older recipe is refused', async () => {
  const w = await stand();
  try {
    const { raw, mac, stores, give, setXp, put, cut, fund, s, rid } = w;
    // the counted doors: the service never handed a graded gem out, so the Stores page's Put in and a writ's move none
    assert.deepEqual((await put('gem:flawless-ruby', 1, 'all')).body.error, 'carried-short');
    assert.deepEqual((await put('gem:flawless-ruby', 1, 'spend')).body.error, 'carried-short');
    // a station's shortfall: the pack's gem, loose
    const loose = await put('gem:flawless-ruby', 2);
    assert.deepEqual([loose.status, loose.body.loose, stores('gem:flawless-ruby')], [200, 2, [[LOOSE_ORIGIN, 2]]]);
    give('metal:gold', 'own', 3);
    setXp(26 * 26 * 10);
    const ring = await cut('ring:gold:set', { gems: ['gem:flawless-ruby'] });
    assert.equal(ring.status, 200, JSON.stringify(ring.body));
    assert.deepEqual([ring.body.recipe, ring.body.first, ring.body.firstPaid, stores('gem:flawless-ruby'), stores('metal:gold')], ['ring:gold:set', true, true, [[LOOSE_ORIGIN, 1]], [['own', 2]]]);
    const p = raw.prepare('SELECT recipe, bought_with, loose FROM products WHERE provenance = ?').get(ring.body.pieces[0].provenance);
    assert.deepEqual([p.recipe, p.bought_with, Number(p.loose)], ['ring:gold:set', 'gold', 1], 'a piece of loose goods: for gold alone');
    const again = await cut('ring:gold:set');
    assert.deepEqual([again.status, again.body.first], [200, false], 'the Ring in Gold was made: one first, whatever its gems');
    // a withdrawal gives the loose gem back to the pack, uncounted
    const back = await s.call('/v1/stores/withdraw', { character: mac.character, material: 'gem:flawless-ruby', qty: 1, held: 0, carry: true, rid: rid() }, mac.secret);
    assert.deepEqual([back.status, back.body.qty, stores('gem:flawless-ruby'), back.body.carried?.own ?? 0], [200, 1, [], 0]);
    // the market: no buy order, no Stores listing
    fund(1000);
    const DF = 17, HUBS = { [DF]: [207, 212], 23: [590, 166] };
    const order = await s.call('/v1/market/order', { character: mac.character, region: DF, material: 'gem:perfect-amber', units: 1, price: 5, hubs: HUBS, rid: rid() }, mac.secret);
    assert.equal(order.body.error, 'bad-material');
    const ruby = await s.call('/v1/market/order', { character: mac.character, region: DF, material: 'gem:ruby', units: 1, price: 5, hubs: HUBS, rid: rid() }, mac.secret);
    assert.equal(ruby.status, 200, 'a plain Ruby is every door\'s, as it was');
    await put('gem:chipped-jade', 1);
    const list = await s.call('/v1/market/list', { character: mac.character, region: DF, kind: 'material', material: 'gem:chipped-jade', units: 1, price: 5, hubs: HUBS, rid: rid() }, mac.secret);
    assert.equal(list.body.error, 'bad-material');
    // the recipes that named their gem are closed, and a Siege-cracked Gem is no gem a craft sets
    setXp(100 * 100 * 10, 'lapidary');
    give('gem:siege', 'own', 1);
    assert.equal((await cut('ring:gold:perfect-ruby')).body.error, 'bad-recipe');
    assert.equal((await cut('ring:gold:set', { gems: ['gem:siege'] })).body.error, 'prof-gems');
    assert.deepEqual(stores('gem:siege'), [['own', 1]]);
  } finally {
    w.done();
  }
});
