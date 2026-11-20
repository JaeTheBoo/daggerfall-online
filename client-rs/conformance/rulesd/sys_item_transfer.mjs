// systems/item/itemTransfer.js against the Rust: the take, store and gold-drop plans, the split box, the quest twin
// and refusal tests, and the move. getQuest is null (the quest machine's answer is the host's) and claims are none.
import * as T from '../../../src/systems/item/itemTransfer.js';
import { entityMaxEncumbrance } from '../../../src/combat/formulas.js';
import { markRoomCarried } from '../../../src/systems/loot/roomCarriedList.js';
import { REMAINS_LIST } from '../../../src/systems/legacy/heirloom.js';
import { rulesdCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesdCases();
const rng = mulberry32(5);
const clone = (v) => JSON.parse(JSON.stringify(v ?? null));
const W = (kg, n = 1, x = {}) => ({ group: 'Weapons', templateIndex: 113, weightInKg: kg, stackCount: n, ...x });
const gold = (n) => ({ group: 'Currency', templateIndex: 276, name: 'Gold Pieces', value: 1, stackCount: n });
const PIECES = [W(2), W(0.5, 7), W(40), { group: 'Transportation', templateIndex: 0 }, { group: 'MiscItems', templateIndex: 132 },
  { group: 'MiscItems', templateIndex: 132, questItem: true }, W(1, 1, { timeForItemToDisappear: 5 }), { group: 'Maps', templateIndex: 287, stackCount: 2 },
  { group: 'MiscItems', templateIndex: 287 }, { group: 'UselessItems2', templateIndex: 600, weightInKg: 1 }, W(1, 1, { legacyRemains: { of: 'acct1' } }),
  W(1, 1, { questItem: true, questUID: 7, questSymbol: { name: 'X' } }), gold(500), { group: 'Ingredients', templateIndex: 3, weightInKg: 0.1, stackCount: 30 }];
const CAPS = [null, { kg: 50, name: 'Rex' }, { kg: 3, name: '' }, { kg: 50, gone: true, name: 'Rex' }];
const REMOTES = [[], [W(30)], [gold(65000)], [W(700)]];
for (let p = 0; p < PIECES.length; p++) for (let r = 0; r < REMOTES.length; r++) for (const usingWagon of [false, true]) for (let c = 0; c < CAPS.length; c++) {
  const opts = { remote: clone(REMOTES[r]), usingWagon, capacity: CAPS[c], bagLoaded: rng() < 0.3, chooseOne: rng() < 0.15 ? {} : null, dryRun: rng() < 0.2, wagonKg: rng() < 0.3 ? 120 : undefined };
  const remains = rng() < 0.5 ? (rng() < 0.5 ? 'acct1' : 'acct2') : null;
  if (remains) opts.remote[REMAINS_LIST] = remains;
  add('planStore', [PIECES[p], { ...opts, remains, chooseOne: !!opts.chooseOne }], T.planStore(clone(PIECES[p]), opts));
}
add('planStore', [null, {}], T.planStore(null, {}));
for (const store of ['', 'The fight holds your hands.']) add('planStore', [W(1), { storeRefusal: store || null, groundRefusal: store ? null : 'Not here.' }], T.planStore(W(1), { storeRefusal: store || null, groundRefusal: store ? null : 'Not here.' }));
const ENT = (str, goldPieces, x = {}) => ({ stats: { live: { strength: str } }, items: [], goldPieces, ...x });
for (let p = 0; p < PIECES.length; p++) for (const str of [10, 50, 100]) for (const gp of [0, 40000]) for (const shape of [0, 1, 2, 3]) {
  const bag = [W(3), clone(PIECES[p]), ...(shape === 2 ? [{ group: 'UselessItems2', templateIndex: 600 }] : [])];
  const twin = W(1, 1, { questItem: true, questUID: 7, questSymbol: { name: 'X' } });
  const entity = shape === 0 ? null : ENT(str, gp, { items: shape === 3 ? [twin] : [], wagonItems: shape === 1 ? [{ group: 'UselessItems2', templateIndex: 600 }] : [] });
  const o = { bag, entity, mode: shape === 1 ? 'equip' : 'remove', chooseOne: shape === 2 ? {} : null, usingWagon: str === 100 };
  const maxKg = entity ? entityMaxEncumbrance(entity) : null;
  add('planTake', [clone(bag), 1, entity && { items: clone(entity.items), wagonItems: clone(entity.wagonItems), maxKg, extraKg: gp * 0.0025 }, o.mode === 'equip', !!o.chooseOne, o.usingWagon], T.planTake(bag[1], o));
}
for (const text of ['10', '0', '', 'abc', '99999', '1e3', ' 5', '5000', '70000']) for (const carried of [100, 80000]) for (const k of [0, 1, 2, 3, 4]) {
  const remote = k === 2 ? markRoomCarried([gold(65000)]) : k === 3 ? markRoomCarried([]) : [W(k === 4 ? 749 : 1)];
  const o = { carried, usingWagon: k === 4 || k === 1, remote, capacity: k === 1 ? null : k === 0 ? { kg: 2, name: 'Rex' } : null };
  add('planDropGold', [text, { ...o, remote: clone(remote), shared: k === 2 || k === 3 }], T.planDropGold(text, o));
}
add('planDropGold', ['5', { carried: 9, remote: [], groundRefusal: 'No.', usingWagon: false }], T.planDropGold('5', { carried: 9, groundRefusal: 'No.' }));
add('planDropGold', ['5', { carried: 9, remote: [], capacity: { kg: 9, gone: true, name: '' } }], T.planDropGold('5', { carried: 9, capacity: { kg: 9, gone: true, name: '' } }));
for (const t of ['5', ' 7 ', '+3', '-0', '0', '9', '10', '3.0', '', null, 'x', '00004', ' 6']) for (const max of [9, 4]) add('parseSplitAmount', [t, max], T.parseSplitAmount(t, max));
for (const [it, a, c] of [[null, 1, false], [W(1, 5), 5, false], [W(1, 5), 4, false], [W(1, 5), 5, true], [W(1, 1), 1, true]]) add('splitRequired', [it, a, c], T.splitRequired(it, a, c));
for (const n of [0, 1, 999, 1000, 65535, 1234567]) add('texts', [n], [T.sharedGoldText(n), T.wagonFullGoldText(n), T.packFullGoldText('', n), T.HOW_MANY_ITEMS(n)]);
// the move: a whole stack, a part, onto a stack, into an unstacked list, a quest piece to the front
for (const [piece, amount, toList, unstacked] of [[W(1, 5), 5, [W(2)], false], [W(1, 5), 2, [W(1, 3)], false], [gold(10), 4, [gold(6)], false], [W(1, 5), 2, [W(1, 3)], true], [W(1, 1, { questItem: true, questUID: 2, questSymbol: { name: 'A' } }), 1, [W(2)], false]]) {
  const from = [W(9), clone(piece)], to = clone(toList);
  if (unstacked) to.unstacked = true;
  const moved = T.applyTransfer(from[1], { amount }, from, to, { rolls: () => 0.5 });
  // splitStack's minted part is the host's: the test hands the JS's own back through the closure
  add('applyTransfer', [[W(9), piece], 1, amount, toList, unstacked, amount < (piece.stackCount ?? 1) ? moved : null], [moved, from, to]);
}
// questTransferRefused over a quest that has the item, or none; the marks it writes
const QI = W(1, 1, { questItem: true, questUID: 4, questSymbol: { name: 'S' } });
for (const q of [null, { allowDrop: true }, { allowDrop: false }, { allowDrop: true, madePermanent: true }, { allowDrop: false, shelved: true }, { allowDrop: false, shelved: true, madePermanent: true }])
  for (const [fromLocal, toWagon, trade] of [[true, false, false], [true, true, false], [false, false, false], [true, false, true]]) for (const it of [QI, W(1)]) {
    const qi = q && { allowDrop: !!q.allowDrop, madePermanent: !!q.madePermanent, playerDropped: null };
    const quest = q && { shelvedAt: q.shelved ? 5 : null, getItem: () => qi };
    const piece = clone(it);
    const r = T.questTransferRefused(piece, { fromLocal, toWagon, trade, getQuest: q ? () => quest : null });
    add('questTransferRefused', [it, q, fromLocal, toWagon, trade], [r, qi?.playerDropped ?? null, !!piece.questMadePermanent || !!piece.madePermanent || piece.questItem === false]);
  }
console.log(`rulesd sys_item_transfer: ${write('sys_item_transfer.json')} cases`);
