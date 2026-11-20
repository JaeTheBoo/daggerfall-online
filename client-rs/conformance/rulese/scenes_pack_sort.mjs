// ui/packSort.js sortedItems against the Rust: lists of made-up pieces, each piece's facts (its page, tier, value,
// quest mark, horse, quickslot kind and the row's name) read by the JS's own readers, and the order a Sort gives.
import { sortedItems, sortInPlace, SORT_STORE_KINDS } from '../../../src/ui/packSort.js';
import { PAGE_IDS, pageOf } from '../../../src/ui/packPages.js';
import { RARITY_ORDER, rarityOf } from '../../../src/systems/loot/lootRarity.js';
import { itemValueOf } from '../../../src/systems/item/itemTemplates.js';
import { isHorseItem } from '../../../src/systems/horse/horseCoats.js';
import { quickslotKey } from '../../../src/systems/quickslots.js';
import { ruleseCases, mulberry32 } from './cases.mjs';

const { add, write } = ruleseCases();
const rnd = mulberry32(51);
const pick = (xs) => xs[Math.floor(rnd() * xs.length)];
add('SORT_STORE_KINDS', [], [...SORT_STORE_KINDS]);
const NAMES = [
  'Iron Dagger', 'iron dagger', 'Iron  Dagger', 'Steel Longsword', 'Potion of Healing', 'Arrow', 'Arrows (20)', 'Dagger 9',
  'Dagger 10', 'Dagger 010', "Silas' Key", 'Ebony Long-sword', 'Ebony Longsword', 'Élan Ring', 'Elan Ring', 'Æther', 'zebra hide',
  'Zebra Hide', '', 'Map', 'Map of Daggerfall', 'Book: Tales', 'Book (1)', 'Ruby', 'ruby', 'Ring 2b', 'Ring 2a', 'Ring 12',
];
const GROUPS = [
  ['Weapons', 113], ['Weapons', 114], ['Armor', 102], ['MensClothing', 140], ['Gems', 0], ['Jewellery', 133], ['UselessItems2', 1701],
  ['Books', 0], ['Transportation', 0], ['Transportation', 2], ['Ingredients', 3], ['UselessItems1', 83], ['MiscItems', 9],
];
const piece = () => {
  const [group, templateIndex] = pick(GROUPS);
  const it = { group, templateIndex, value: pick([0, 5, 5, 40, 1000, NaN]), stackCount: pick([1, 1, 3]) };
  if (rnd() < 0.15) it.questItem = true;
  if (rnd() < 0.3) it.rarity = pick(['magic', 'rare', 'legendary', 'aetheric', 'artifact']);
  if (rnd() < 0.15) it.enchantments = [{ type: pick([1, 2]) }];
  if (group === 'UselessItems1') it.potionRecipeKey = pick([1, 2]);
  return it;
};
const facts = (it, nameOf) =>
  it == null
    ? null
    : {
        quest: !!it.questItem,
        page: PAGE_IDS.indexOf(pageOf(it)),
        rank: RARITY_ORDER.indexOf(rarityOf(it)),
        horse: isHorseItem(it),
        name: String(nameOf(it) ?? ''),
        value: itemValueOf(it),
        quickslot: quickslotKey(it),
      };
for (let run = 0; run < 300; run++) {
  const n = run < 10 ? run : 2 + Math.floor(rnd() * 14);
  const items = Array.from({ length: n }, () => (rnd() < 0.05 ? null : piece()));
  // a few twins: the same record's kind twice, so a quickslot kind keeps its order
  if (n > 3 && rnd() < 0.5) items[n - 1] = { ...items[0] };
  const names = new Map(items.map((it) => [it, pick(NAMES)]));
  const nameOf = (it) => names.get(it);
  const order = sortedItems(items, { nameOf }).map((it) => items.indexOf(it));
  // an object twice keeps both places: map duplicates by first unused index
  const used = new Set();
  const places = sortedItems(items, { nameOf }).map((it) => {
    let i = items.findIndex((x, k) => x === it && !used.has(k));
    used.add(i);
    return i;
  });
  const list = [...items];
  const moved = sortInPlace(list, { nameOf });
  add('sortedItems', [items.map((it) => facts(it, nameOf))], [places, moved, order.length]);
}
console.log(`rulese scenes_pack_sort: ${write('scenes_pack_sort.json')} cases`);
