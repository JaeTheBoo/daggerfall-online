// The potion maker window's rules (crates/dfo-scenerules ui/top/potion_maker_window): the real PotionMakerWindow
// driven through scripted presses, its pot, label, scroll and box read back after each.
import { PotionMakerWindow } from '../../../src/ui/potionMakerWindow.js';
import { POTION_RECIPES, mixCauldron } from '../../../src/systems/potions.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const r0 = POTION_RECIPES[0];
const r1 = POTION_RECIPES[5];
const ing = (t, n = 1, extra = {}) => ({ templateIndex: t, group: 'Ingredients', stackCount: n, ...extra });
const pack0 = [...r0.ingredients.map((t) => ing(t, 2)), ing(31, 5), ing(40, 1), ing(41, 1), ing(42, 1), ing(43, 1), ing(44, 1), ing(45, 1), ing(46, 1), ing(47, 1), ing(48, 1)];
const runs = [
  { pack: pack0, stores: [ing(31, 3, { stores: 'ab' })], ops: [['add', 0], ['add', 0], ['add', 0], ['remove', 1], ['remove', 9], ['scroll', 1], ['scroll', 1], ['scroll', -5], ['fill', 0], ['mix']], spend: true },
  { pack: pack0, stores: [], ops: [['fill', 1], ['add', 2], ['add', 3], ['add', 4], ['add', 5], ['add', 6], ['add', 7], ['add', 8], ['add', 9], ['add', 10], ['add', 11], ['mix']], spend: false },
  { pack: pack0, stores: [], ops: [['mix'], ['fill', 0], ['mix']], door: 'refuse' },
  { pack: pack0, stores: [], ops: [['fill', 0], ['mix']], door: 'classic', spend: true },
  { pack: pack0, stores: [], ops: [['fill', 0], ['mix']], ask: true },
  { pack: [ing(31, 1), ing(32, 4)], stores: [ing(32, 2, { stores: 'k' }), ing(31, 1, { stores: 'k2' })], ops: [['add', 0], ['add', 0], ['add', 0], ['add', 0], ['add', 2], ['scroll', 1], ['remove', 0]] },
];
for (const run of runs) {
  let potions = 0;
  const w = new PotionMakerWindow({
    packItems: () => run.pack,
    wagonItems: () => [],
    storeItems: () => run.stores,
    addPotion: () => potions++,
    takeOne: () => !!run.spend,
    brew: () => (run.door === 'refuse' ? { ok: false, text: 'The station is cold.' } : run.door === 'classic' ? { classic: true, word: 'No XP offline.' } : null),
    mixAsk: () => (run.ask ? { text: 'Asking the realm.' } : null),
  });
  const start = w.ingredients();
  const states = [];
  const recipes = [r0, r1];
  for (const op of run.ops) {
    let result = null;
    if (op[0] === 'add') { const it = w.ingredients()[op[1]]; if (it) w._addToCauldron(it); }
    if (op[0] === 'remove') w._removeFromCauldron(op[1]);
    if (op[0] === 'scroll') w._scrollIngredients(op[1]);
    if (op[0] === 'fill') w._fillFrom(recipes[op[1]]);
    if (op[0] === 'mix') { result = w.cauldron.length ? mixCauldron(w.cauldron.map((i) => i.templateIndex)).kind : null; w._mix(); }
    states.push({
      result,
      cauldron: w.cauldron.map((i) => i.templateIndex),
      label: w.nameLabel,
      scroll: w.scroll,
      left: w.ingredients().map((i) => [i.templateIndex, i.stackCount ?? 1, i.stores ?? null]),
      box: w.box ? w.box.rows.map((r) => r.text) : null,
      potions,
    });
    w.box = null;
  }
  c.add('run', [start, run.ops, recipes.map((r) => [r.ingredients, r.displayName]), { spend: !!run.spend, door: run.door ?? null, ask: !!run.ask }], states);
}
console.log(`scenerules ui_potion: ${c.write('ui_potion.json')} cases`);
