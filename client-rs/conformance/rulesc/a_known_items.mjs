// item/knownItemsOnly.js against crates/dfo-rulesc/src/systems/item/known_only.rs: fixtures/rulesc/a_known_items.json.
import { dropUnknownItems } from '../../../src/systems/item/knownItemsOnly.js';
import { rulescCases } from './cases.mjs';

const { add, write } = rulescCases();
const snap = (v) => JSON.parse(JSON.stringify(v));
const K = (n) => ({ templateIndex: n, name: `k${n}` });
const U = { templateIndex: 9999, name: 'new' };

const saves = [
  {},
  { items: [K(1), U, K(513), { templateIndex: 2.5 }, { templateIndex: '9999' }, null, 9999], lightSourceIndex: 2 },
  { items: [U, U, K(2)], lightSourceIndex: 2, wagonItems: [U], bagItems: [K(3)], furnishings: 'x', otherItems: [U, K(5)] },
  { items: [K(1), U], lightSourceIndex: 1 },
  { items: [K(1), U], lightSourceIndex: null },
  { items: [K(1), U, K(4)], lightSourceIndex: 0 },
  { items: [K(1)], lightSourceIndex: 0, wagonItems: [U] },
  { items: [U], lightSourceIndex: 7 },
  {
    items: [K(1)],
    sceneCache: { scenes: [{ decorOwn: { a: [U], b: [K(1)], c: U }, guildShelves: { g: { items: [U, K(7)] } } }] },
    world: { foes: [{ items: [U] }, { dead: true, items: [U] }], guards: [{ items: [K(1), U] }] },
    quest: { machine: { quests: [{ resources: [{ resourceSpecific: { item: U, itemQueue: [U, K(8)] } }, { resourceSpecific: { item: K(1) } }] }] } },
  },
  { items: [K(1)], otherItems: [U], lightSourceIndex: 0 },
];
for (const s of saves) {
  const copy = snap(s);
  const gone = dropUnknownItems(copy);
  add('dropUnknownItems', [s], [gone, copy]);
}
console.log(`a_known_items: ${write('a_known_items.json')} cases`);
