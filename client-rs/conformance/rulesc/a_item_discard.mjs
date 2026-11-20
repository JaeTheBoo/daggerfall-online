// item/itemDiscard.js against crates/dfo-rulesc/src/systems/item/discard.rs: fixtures/rulesc/a_item_discard.json. Every
// template registrar loaded first (knownItemsOnly.js imports them).
import '../../../src/systems/item/knownItemsOnly.js';
import * as D from '../../../src/systems/item/itemDiscard.js';
import { setRealmLocked } from '../../../src/systems/item/itemBound.js';
import { rulescCases } from './cases.mjs';

const { add, write } = rulescCases();
const snap = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));

const pieces = [
  null, 7, [], {}, { group: 'Weapons' }, { bound: true }, { bound: true, stonesPaid: 4 }, { bound: true, stonesPaid: 4, uid: 'r1' },
  { bound: true, stonesPaid: 0, questItem: true }, { bound: true, equipSlot: 0 }, { bound: true, equipSlot: null, locked: true },
  { templateIndex: 570, stackCount: 3 }, { templateIndex: 580 }, { group: 'UselessItems2', templateIndex: 2000, stackCount: 5 },
  { group: 'UselessItems2', templateIndex: 2001 }, { group: 'UselessItems2', templateIndex: '2000', locked: true },
  { group: 'UselessItems1', templateIndex: 2000 }, { group: 'UselessItems2', templateIndex: 2000, equipSlot: 3 },
  { bound: true, stackCount: 0 }, { bound: true, stackCount: '4' }, { bound: true, stackCount: null }, { bound: true, stonesPaid: 1.5 },
];
for (const locked of [[], ['r1']]) {
  setRealmLocked(locked);
  pieces.forEach((p, i) => {
    add('refusal', [locked, p], [D.discardRefusal(p), D.discardable(p), D.countedKind(p)]);
    for (const inPack of [true, false]) {
      for (const fn of ['discardItem', 'destroyPiece']) {
        const items = [{ a: 1 }, snap(p), { b: 2 }];
        const it = inPack ? items[1] : snap(p);
        const got = D[fn](it, { items });
        add(fn, [locked, p, inPack], [got instanceof Promise ? 'promise' : snap(got), snap(items)]);
      }
    }
  });
}
add('words', [], [
  D.destroyAct(), ...[0, 1, 2, 1000, 1234567, 1.5, -3].map((n) => [D.destroyAsk('Axe', n), D.destroyInstead(n)]), D.destroyedText('Axe'),
  ['locked', 'worn', 'gone', 'quest', undefined].map((w) => D.destroyRefusalText('Axe', w)),
]);
console.log(`a_item_discard: ${write('a_item_discard.json')} cases`);
