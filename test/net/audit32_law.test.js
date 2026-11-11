// AUDIT 32 (2026-09-30, Mac: "Audit this") - PROF7'S LAW AS THE AUDIT FOUND IT (src/net/recipeLaw.js): every garment
// takes a dye - DFU's "unchangeable" shirts are its variant's word (L3). S1 (Mac: "Whatever you think is best"): a
// recipe made wholly of goods only a counter sells pays no first-craft bonus. The skinning knife's own law is
// test/net/prof7_law.test.js's.
// bible/06-Systems/Online-Arc.md "AUDIT 32"; bible/06-Systems/Professions-Arc.md 29.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { COUNTER_ONLY, STOCKS, stockOf } from '../../src/net/professionLaw.js';
import { OUTFITTING_RECIPES, RECIPES, recipeById, dyeOk, GARMENT_DYES, firstCraftPays } from '../../src/net/recipeLaw.js';

test('AUDIT 32 L3: every garment takes a dye - DFU\'s "unchangeable" shirts (178, 179, 214, 215) are its variant\'s word, and its shelf dyes them', () => {
  const garments = OUTFITTING_RECIPES.filter((r) => r.kind === 'garment');
  assert.equal(garments.length, 76 * 4);
  assert.deepEqual(garments.filter((r) => !GARMENT_DYES.every((d) => dyeOk(r, d))).map((r) => r.id), []);
  for (const t of [178, 179, 214, 215]) {
    const r = recipeById(`garment-${t}:linen`);
    assert.ok(dyeOk(r, 2), `${t}`);
    assert.match(r.name, /unchangeable$/);
  }
  assert.equal(dyeOk(recipeById('rug-237:wool'), 2), false, 'furniture takes none');
});

test('AUDIT 32 S1 (Mac: "Whatever you think is best"): a recipe made wholly of goods only a counter sells - the Weavers\' Linen and Wool, never gathered - pays no first-craft bonus; a boot\'s Cured Leather, Silk, the planks and every gathered good keep 3.2\'s 500', () => {
  // PIN MOVED (PROF12): and the Apothecaries' sixteen after them (Professions-Arc 4.5, 37) - never gathered either
  assert.deepEqual([...COUNTER_ONLY].slice(0, 2), ['cloth:linen', 'cloth:wool']);
  assert.ok(COUNTER_ONLY.slice(2).length === 16 && COUNTER_ONLY.slice(2).every((k) => k.startsWith('reagent:')));
  // the smith's stock is gathered too (PROF4, PROF7): no counter good but the Weavers' (and PROF12's Apothecaries') is counter-only
  assert.deepEqual(STOCKS.map((s) => s.key).filter((k) => COUNTER_ONLY.includes(k) && !k.startsWith('reagent:')).sort(), ['cloth:linen', 'cloth:linen', 'cloth:wool'], 'the furnisher\'s Linen and the Weavers\' two');
  const unpaid = RECIPES.filter((r) => !firstCraftPays(r));
  assert.deepEqual([unpaid.length, unpaid.filter((r) => r.kind === 'garment').length], [151, 144]);   // the Fishing Rod, a plank in it, pays
  assert.ok(unpaid.every((r) => r.profession === 'outfitting' && r.inputs.length > 0 && r.inputs.every((i) => COUNTER_ONLY.includes(i.key))));
  for (const id of ['garment-141:linen', 'garment-141:wool', 'rug-237:wool', 'garment-142:linen']) assert.equal(firstCraftPays(recipeById(id)), false, id);
  for (const id of ['garment-149:linen', 'garment-141:silk', 'leather-helm:cured', 'staff:pine', 'table-small:oak', 'bed-plain-single:pine', 'knife:iron', 'fishingrod:linen']) {
    assert.equal(firstCraftPays(recipeById(id)), true, id);
  }
  assert.equal(firstCraftPays(null), false, 'no recipe, no bonus');
  assert.equal(firstCraftPays({ inputs: [] }), true, 'a recipe of nothing is no counter\'s');
  // what the counter could buy is what it no longer pays: 151 first crafts, 75,500 XP (Outfitting 86), all bought
  const marks = unpaid.reduce((sum, r) => sum + r.inputs.reduce((m, i) => m + i.n * stockOf(i.key).marks, 0), 0);
  // PIN MOVED (FIRST-BUDGET): the measure as it was taken, at the flat 500 a first paid then (recipeLaw firstCraftXp since)
  assert.deepEqual([unpaid.length * 500, Math.floor(Math.sqrt((unpaid.length * 500) / 10)), marks], [75_500, 86, 807]);   // less the net's two bolts
});
