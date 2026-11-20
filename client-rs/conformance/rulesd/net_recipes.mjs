// The recipes' table (net/recipeLaw.js RECIPES) and the recipe rules the temper, master and product laws read.
// crates/dfo-rulesd/src/net/recipes.json is this table as written here; the test holds the two equal.
import * as R from '../../../src/net/recipeLaw.js';
import { rulesdCases } from './cases.mjs';

const { add, write } = rulesdCases();
add('RECIPES', [], R.RECIPES);
for (const id of ['dagger:iron', 'nope', 7, null, R.RECIPES[R.RECIPES.length - 1].id]) add('recipeById', [id], R.recipeById(id));
for (const r of R.RECIPES) {
  add('rollsQuality', [r.id], R.rollsQuality(r));
  if (r.kind === 'garment') for (const d of [null, 0, 9, 10, 1.5, -1]) add('dyeOk', [r.id, d], R.dyeOk(r, d));
  if (r.kind === 'jewel') for (const f of [0, 1, 2, 3, null]) add('jewelHandOk', [r.id, f], R.jewelHandOk(r, f));
}
for (const id of ['nope', 'dagger:iron']) for (const d of [null, 3]) add('dyeOk', [id, d], R.dyeOk(R.recipeById(id), d));
for (const t of [0, 1, 2, 3, 4, 5, 6, 7]) for (const rank of [0, 9, 10, 25, 40, 55, 70, 85, 100, 120]) add('craftXp', [t, rank], R.craftXp(t, rank));
add('QUALITY_EFFECTS', [], R.QUALITY_EFFECTS);
console.log(`rulesd net_recipes: ${write('net_recipes.json')} cases`);
