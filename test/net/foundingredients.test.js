// Every mixing ingredient has a Stores row, so a mix may name it: the found ones a body, a pile or a shelf gives sit in
// the Essences at their mixing tier, a pack's piece goes in as its row and comes out as the same piece.
import '../modsOff.js';
import '../../src/systems/professions/profTemplates.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { FOUND_INGREDIENTS, FOUND_KEYS, COUNTER_ONLY, DAEDRA_HEART, LOOSE_ONLY_KEYS, MINED_KEYS, materialOf, ingredientKeys, keyTemplate } from '../../src/net/professionLaw.js';
import { MIX_INGREDIENTS } from '../../src/net/mixTables.js';
import { mixKeysOf, mixTemplateOfKey } from '../../src/net/mixLaw.js';
import { mintMaterialItem } from '../../src/systems/professions/profItems.js';
import { materialKeyOfItem } from '../../src/systems/materialsBag.js';

test('every mixing ingredient has a Stores key, and its key names it back (mutants: a found row dropped; the template lookup unread)', () => {
  for (const ingredient of MIX_INGREDIENTS) {
    const keys = mixKeysOf(ingredient.template);
    assert.ok(keys.length > 0, `${ingredient.name} has a key`);
    for (const key of keys) assert.equal(mixTemplateOfKey(key), ingredient.template, key);
  }
});

test("a found ingredient sits in the Essences at its mixing tier, in the market's catalogue and no counter's (mutants: another family; the tier unread)", () => {
  assert.equal(FOUND_INGREDIENTS.length, 27);
  for (const row of FOUND_INGREDIENTS) {
    const ingredient = MIX_INGREDIENTS.find((i) => i.template === row.templateIndex);
    assert.equal(row.key, `ingredient:${row.templateIndex}`);
    assert.equal(materialOf(row.key, () => null)?.family, 'essences');
    assert.equal(row.tier, ingredient?.tier, `${ingredient?.name}'s tier`);
    assert.ok(MINED_KEYS.includes(row.key) && !COUNTER_ONLY.includes(row.key));
    assert.deepEqual(ingredientKeys(row.templateIndex), [row.key]);
    assert.equal(keyTemplate(row.key), row.templateIndex);
  }
});

test("a pack's found piece goes into the Stores as its row and comes out the same piece; the Daedra's Heart mixes and stays the loose door's (mutants: unminted; the heart unkeyed)", () => {
  for (const row of FOUND_INGREDIENTS) {
    const item = /** @type {any} */ (mintMaterialItem(row.key));
    assert.equal(item?.templateIndex, row.templateIndex, row.key);
    assert.equal(materialKeyOfItem(item), row.key);
  }
  assert.deepEqual(mixKeysOf(DAEDRA_HEART.templateIndex), [DAEDRA_HEART.key]);
  assert.ok(LOOSE_ONLY_KEYS.includes(DAEDRA_HEART.key) && !MINED_KEYS.includes(DAEDRA_HEART.key));
});

test('a found key is no craft\'s: every found row and the Daedra\'s Heart, nothing a craft gathers (mutants: the heart left out)', () => {
  assert.deepEqual(FOUND_KEYS, [...FOUND_INGREDIENTS.map((row) => row.key), DAEDRA_HEART.key]);
});
