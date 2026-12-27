// ONE PLANT: a plant DFU keeps in both of its plant groups is one ingredient - the northern group's item, one name, one
// Stores row - wherever it is minted, loaded or carried.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { GROUP_TEMPLATE_INDICES, SHARED_PLANTS, plantItemGroup } from '../../src/systems/item/itemTemplatesData.js';
import { setItemFields } from '../../src/systems/item/itemTemplates.js';
import { itemLongName } from '../../src/systems/item/itemInfo.js';
import { materialKeyOfItem } from '../../src/systems/materialsBag.js';
import { mintMaterialItem } from '../../src/systems/professions/profItems.js';
import { recipeById } from '../../src/net/recipeLaw.js';
import { ingredientKeys, keyTemplate, smeltRecipe } from '../../src/net/professionLaw.js';

test('ONE PLANT: the shared plants are the nine DFU keeps in both groups', () => {
  assert.deepEqual(SHARED_PLANTS, [8, 9, 10, 11, 12, 13, 15, 16, 17]);
  for (const t of SHARED_PLANTS) {
    assert.ok(GROUP_TEMPLATE_INDICES.PlantIngredients1.includes(t) && GROUP_TEMPLATE_INDICES.PlantIngredients2.includes(t));
  }
});

test("ONE PLANT: a southern twin takes the northern group at a mint and at a save's load; a southern-only plant and any other item keep theirs", () => {
  assert.equal(plantItemGroup('PlantIngredients2', 16), 'PlantIngredients1');
  assert.equal(plantItemGroup('PlantIngredients2', 21), 'PlantIngredients2', 'Black Rose grows in the south alone');
  assert.equal(plantItemGroup('PlantIngredients1', 14), 'PlantIngredients1');
  assert.equal(plantItemGroup('Weapons', 16), 'Weapons');
  const loaded = setItemFields({ group: 'PlantIngredients2', templateIndex: 16, stackCount: 3 });
  assert.deepEqual([loaded.group, loaded.templateIndex, loaded.stackCount, loaded.name], ['PlantIngredients1', 16, 3, 'Red Berries']);
  const south = setItemFields({ group: 'PlantIngredients2', templateIndex: 21 });
  assert.equal(south.group, 'PlantIngredients2');
  const sword = { group: 'Weapons', templateIndex: 113, material: 1 };
  assert.ok(!('group' in setItemFields({ templateIndex: 113 })), 'an item with no group gets none');
  assert.equal(setItemFields(sword).group, 'Weapons');
});

test('ONE PLANT: one name and one Stores row, whichever group the item says', () => {
  const north = { group: 'PlantIngredients1', templateIndex: 8 };
  const southTwin = { group: 'PlantIngredients2', templateIndex: 8 };
  assert.deepEqual([itemLongName(north), itemLongName(southTwin)], ['Twigs', 'Twigs']);
  assert.equal(mintMaterialItem('p1:8').group, 'PlantIngredients1');
  assert.deepEqual([materialKeyOfItem(mintMaterialItem('p1:8')), materialKeyOfItem(southTwin)], ['p1:8', 'p1:8'], 'a twin an old save holds goes to the one row');
  assert.equal(materialKeyOfItem({ group: 'PlantIngredients2', templateIndex: 21 }), 'p2:21');
  assert.deepEqual([ingredientKeys(8), ingredientKeys(21), keyTemplate('p2:8'), keyTemplate('p2:21')], [['p1:8'], ['p2:21'], null, 21]);
  assert.equal(mintMaterialItem('p2:8'), null, 'the retired southern row mints nothing');
});

test('ONE PLANT: a retired southern recipe reads as the one recipe, so a craft kept under it still reads', () => {
  for (const [old, now] of [
    ['arrows:south', 'arrows:north'],
    ['stew:south', 'stew:north'],
    ['supper:south', 'supper:north'],
    ['tart:south', 'tart:north'],
  ]) {
    assert.ok(recipeById(now), now);
    assert.equal(recipeById(old), recipeById(now), old);
  }
  assert.equal(smeltRecipe('weave:linen-south'), smeltRecipe('weave:linen-north'));
  assert.equal(recipeById('feast:south'), null, 'no recipe the feast never had');
});
