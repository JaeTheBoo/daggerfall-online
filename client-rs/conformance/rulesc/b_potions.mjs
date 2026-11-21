// Brewing at a cauldron (systems/potions.js) against the Rust port.
import * as P from '../../../src/systems/potions.js';
import { rulescCases, mulberry32 } from './cases.mjs';

const { add, write } = rulescCases();
const name = (r) => (r ? r.displayName : null);
const keys = P.potionRecipeKeys();
add('potionRecipeKeys', [], keys);
for (const k of [...keys, 0, 12345]) {
  add('potionRecipeByKey', [k], name(P.potionRecipeByKey(k)));
  add('potionBundle', [k], P.potionBundle(k));
}
const r = mulberry32(9);
const ALL = [...new Set(P.POTION_RECIPES.flatMap((x) => x.ingredients))];
for (const rec of P.POTION_RECIPES) {
  const shuffled = [...rec.ingredients].sort(() => r() - 0.5);
  const m = P.mixCauldron(shuffled);
  add('mixCauldron', [shuffled], m.kind === 'mixed' ? [m.key, m.recipe.displayName] : null);
  const avail = ALL.filter(() => r() < 0.5).concat(rec.ingredients.slice(0, 1));
  add('gatherRecipe', [rec.ingredients, avail], P.gatherRecipe(rec, avail));
}
add('mixCauldron', [[1, 2, 3]], P.mixCauldron([1, 2, 3]).kind === 'failed' ? null : 'mixed');
for (let i = 0; i < 10; i++) {
  const ks = Array.from({ length: 1 + (i % 6) }, () => keys[Math.floor(r() * keys.length)]).concat(i % 3 ? [7] : []);
  add('knownRecipes', [ks], P.knownRecipes(ks).map(name));
}
for (const n of [0, 7, 8, 9]) add('cauldronAccepts', [n], P.cauldronAccepts(new Array(n)));
for (let i = 0; i < 8; i++) {
  const cauldron = Array.from({ length: 1 + (i % 4) }, (_, k) => ({ templateIndex: 200 + k, group: 'Ingredients' }));
  const pack = new Set(cauldron.filter(() => r() < 0.5).map((c) => c.templateIndex));
  const wagon = new Set(cauldron.filter(() => r() < 0.6).map((c) => c.templateIndex));
  add('consumeCauldron', [cauldron.map((c) => c.templateIndex), [...pack], [...wagon]], P.consumeCauldron(cauldron, { takeFromPack: (t) => pack.has(t), takeFromWagon: (t) => wagon.has(t) }));
}
// The realm's own rows over DFU's.
const first = P.POTION_RECIPES[0];
P.overridePotionRecipes([{ ...first, displayName: 'Realm Brew', settings: { chanceBase: 9 } }]);
add('override', [first.ingredients], [name(P.potionRecipeByKey(keys[0])), P.potionBundle(keys[0])]);
P.overridePotionRecipes([]);
console.log('b_potions', write('b_potions.json'));
