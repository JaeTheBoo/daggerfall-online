// The item maker window's rules (crates/dfo-scenerules ui/top/item_maker_window): the tab filter over real pieces, the
// enchanting share's bounds, the lists' row layout, the realm's picks and the enchant's name.
import { ItemMakerWindow, itemMakerFilter, rowLayout, enchContentH, TAB_PAGES } from '../../../src/ui/item/itemMakerWindow.js';
import { keptEnchantments, itemMakerRefuses } from '../../../src/systems/enchanting.js';
import { enchantmentParams, ENCHANTMENT_COSTS } from '../../../src/systems/enchantmentCatalogue.js';
import { createRandomWeapon, createRandomArmor, createRandomGem, createRandomJewellery } from '../../../src/systems/loot/loot.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
let seed = 11;
const rng = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
const items = [
  createRandomWeapon(4, rng), createRandomArmor(6, rng), createRandomGem(rng), createRandomJewellery(rng),
  { group: 'Weapons', name: 'Arrow', templateIndex: 131 }, { group: 'MensClothing', name: 'Shirt', templateIndex: 141 },
  { group: 'WomensClothing', name: 'Dress', templateIndex: 180 }, { group: 'UselessItems2', name: 'Rag' },
  { group: 'UselessItems1', name: 'Potion', potionRecipe: 5 }, { group: 'Armor', name: 'Plate', legacyMagic: [1, 2], flags: 1 },
  { group: 'Gems', name: 'Ruby', potionRecipe: null }, { group: 'Ingredients', name: 'Root' },
];
for (const [i, it] of items.entries())
  for (const tab of [...TAB_PAGES, 'Nope'])
    for (const sel of [false, true])
      c.add('filter', [it, tab, sel, !!keptEnchantments(it), !!itemMakerRefuses(it)], itemMakerFilter(it, tab, sel ? it : items[(i + 1) % items.length]));
for (const v of [undefined, null, 0, 1, 15, 99, 100, 12.5, -3, NaN, '20', 2 ** 53])
  c.add('discount', [v === undefined ? null : v], new ItemMakerWindow({ goldDiscountPct: () => v }).goldDiscountPct());
const types = Object.keys(ENCHANTMENT_COSTS).slice(0, 14);
for (const [list, px] of [[[], 0], [types.slice(0, 3), 0], [types, 8], [types.slice(4, 12), 30]]) {
  const rows = list.map((type) => ({ type }));
  c.add('rowLayout', [list.map((t) => enchantmentParams(t).length), px], [rowLayout(rows, px).map((r) => [r.y, r.h]), enchContentH(rows)]);
}
{
  const w = new ItemMakerWindow({});
  const [a, b, d, e] = [{ type: 1, param: 2 }, { type: 3, param: 4 }, { type: 5, param: 6 }, { type: 7, param: 8 }];
  w._chosen = [a, b, d, e];
  for (const [p, s] of [[[a], [b]], [[e, a], []], [[], [d, b]], [[], []]]) {
    w.powers = p;
    w.sideEffects = s;
    const ix = (xs) => xs.map((x) => w._chosen.indexOf(x));
    c.add('picks', [ix(p), ix(s)], w._picks().map((r) => [w._chosen.findIndex((x) => x.type === r[0]), r[2]]));
  }
}
console.log(`scenerules ui_itemmaker: ${c.write('ui_itemmaker.json')} cases`);
