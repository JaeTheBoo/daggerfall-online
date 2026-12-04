// The Iridescent Pearl: Fishing's find on a template of its own (679), kept apart from DFU's Pearl (77), which the
// Apothecaries sell and Cure Poison takes. Each has its own item, its own Stores card and its own name.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PEARL, APOTHECARY_STOCK, COUNTER_ONLY, STOCKS, ingredientKeys, keyTemplate, materialOf, MINED_KEYS } from '../../src/net/professionLaw.js';
import { herbTier, haulFinds } from '../../src/net/nodeLaw.js';
import { ERRAND_PLACES } from '../../src/systems/revenant/revenantErrands.js';
import { SIEGE_SPOILS } from '../../src/net/townSeatLaw.js';
import { MOTHERLODE_ORES } from '../../src/net/motherlodeLaw.js';
import { GROUP_TEMPLATE_INDICES, customItemsForGroup } from '../../src/systems/item/itemTemplates.js';
import { mintMaterialItem, materialLabel, materialCountLabel } from '../../src/systems/professions/profItems.js';
import { materialKeyOfItem } from '../../src/systems/materialsBag.js';
import { addItem } from '../../src/systems/inventory.js';
import { recipeById, JEWEL_GEMS } from '../../src/net/recipeLaw.js';
import { potionById, brewKeys, brewSpends } from '../../src/net/alchemyLaw.js';

test('IRIDESCENT PEARL the sea\'s find is named apart from DFU\'s Pearl, in the Stores and counted', () => {
  assert.equal(PEARL.key, 'gem:pearl', 'the key stays, so the Stores, listings and recipes that hold it keep it');
  assert.equal(materialLabel(PEARL.key), 'Iridescent Pearl');
  assert.equal(materialCountLabel(PEARL.key, 3), 'Iridescent Pearls');
  assert.equal(materialLabel('reagent:pearl'), 'Pearl');
  assert.deepEqual([materialOf(PEARL.key, herbTier)?.family, materialOf('reagent:pearl', herbTier)?.family], ['gems', 'essences'],
    'each on a Stores tab of its own');
  assert.ok(MINED_KEYS.includes(PEARL.key) && MINED_KEYS.includes('reagent:pearl'));
});

test('IRIDESCENT PEARL the two pearls are two items: each mints its own template and puts back in under its own key, and they never stack', () => {
  const iridescent = mintMaterialItem(PEARL.key);
  const plain = mintMaterialItem('reagent:pearl');
  assert.deepEqual([iridescent?.group, iridescent?.templateIndex], ['UselessItems2', 679]);
  assert.deepEqual([plain?.group, plain?.templateIndex], ['MiscellaneousIngredients2', 77]);
  assert.deepEqual([materialKeyOfItem(iridescent), materialKeyOfItem(plain)], [PEARL.key, 'reagent:pearl']);
  const pack = [];
  for (const it of [iridescent, plain, mintMaterialItem(PEARL.key), mintMaterialItem('reagent:pearl')]) addItem(pack, it, 'back');
  assert.deepEqual(pack.map((it) => [it.templateIndex, it.stackCount]), [[679, 2], [77, 2]]);
});

test('IRIDESCENT PEARL DFU\'s Pearl is the Apothecaries\' at 30 Marks and Cure Poison\'s; the Iridescent one is no potion\'s', () => {
  assert.deepEqual(APOTHECARY_STOCK.find((s) => s.key === 'reagent:pearl'), { key: 'reagent:pearl', marks: 30, counter: 'apothecaries' });
  assert.ok(COUNTER_ONLY.includes('reagent:pearl') && !COUNTER_ONLY.includes(PEARL.key));
  assert.deepEqual([ingredientKeys(77), keyTemplate('reagent:pearl'), keyTemplate(PEARL.key)], [['reagent:pearl'], 77, null]);
  const cure = potionById('curePoison');
  assert.ok(cure?.ingredients.includes(77));
  const keys = brewKeys(cure);
  assert.ok(keys.includes('reagent:pearl') && !keys.includes(PEARL.key));
  assert.ok(brewSpends(cure, keys));
  assert.equal(brewSpends(cure, keys.map((k) => (k === 'reagent:pearl' ? PEARL.key : k))), null, 'an Iridescent Pearl brews nothing');
});

test('IRIDESCENT PEARL the jeweller sets the Iridescent Pearl by name, never DFU\'s Pearl', () => {
  assert.ok(JEWEL_GEMS.includes(PEARL.key) && !JEWEL_GEMS.includes('reagent:pearl'));
  const ring = recipeById('ring:silver:pearl');
  assert.deepEqual([ring?.name, ring?.madeOf], ['Silver Iridescent Pearl Ring', 'Silver Iridescent Pearl']);
  assert.ok(ring?.inputs.some((i) => i.key === PEARL.key && i.n === 1));
});

test('IRIDESCENT PEARL its sources are Fishing and an errand to Sumurset or Black Marsh: no counter, spoil, motherlode, shelf or loot pile gives one', () => {
  assert.equal(haulFinds({ sea: true, confirmed: true }, () => 0).pearl, PEARL.key, 'a haul at sea on witnessed ground gives one');
  assert.deepEqual(ERRAND_PLACES.filter((p) => p.goods.includes(PEARL.key)).map((p) => p.key), ['Sumurset', 'BlackMarsh'],
    'an errand to Sumurset or Black Marsh may bring one back, and an errand anywhere else none');
  assert.ok(!STOCKS.some((s) => s.key === PEARL.key), 'no counter sells one');
  assert.ok(!SIEGE_SPOILS.includes(PEARL.key) && !MOTHERLODE_ORES.includes(PEARL.key), 'no siege or motherlode gives one');
  for (const [group, indices] of Object.entries(GROUP_TEMPLATE_INDICES))
    assert.ok(![...indices, ...customItemsForGroup(group)].includes(PEARL.templateIndex), `no ${group} shelf or loot pile mints one`);
});
