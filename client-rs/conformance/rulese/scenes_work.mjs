// ui/workTab.js commissionPieceText against the Rust, over recipeLaw.js RECIPES' names.
import { commissionPieceText } from '../../../src/ui/workTab.js';
import { RECIPES } from '../../../src/net/recipeLaw.js';
import { ruleseCases } from './cases.mjs';

const { add, write } = ruleseCases();
// every recipe's name once, the Rust's lookup
add('recipes', [], RECIPES.map((r) => [r.id, r.name]));
const ids = [...RECIPES.filter((_, i) => i % 9 === 0).map((r) => r.id), 'no-such-recipe', 'Elf', '', 'oak:thing'];
for (const id of ids)
  for (const quality of [undefined, null, 0, 1, 2, 3, 4, 5, -1, 2.5])
    add('commissionPieceText', [id, quality ?? null], commissionPieceText({ recipe: id, quality }));
console.log(`rulese scenes_work: ${write('scenes_work.json')} cases`);
