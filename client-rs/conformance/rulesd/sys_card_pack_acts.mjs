// systems/card/cardPackActs.js against the Rust: a pack bought at a seat and a pack opened off a list.
import { CARD_PACK_RULES, packHaggleOf } from '../../../src/systems/card/cardPackActs.js';
import { setActPlaces } from '../../../src/systems/actPlace.js';
import { cardPackPrice } from '../../../src/systems/card/cardSources.js';
import { mintCardPack } from '../../../src/systems/iliac/iliacItems.js';
import { rulesdCases } from './cases.mjs';

const { add, write } = rulesdCases();
const clone = (v) => JSON.parse(JSON.stringify(v ?? null));
const PLACES = { tav: { kind: 'interior', building: { type: 15, quality: 14 } }, tavx: { kind: 'interior', building: { type: 15, quality: 3.5 } },
  shop: { kind: 'interior', building: { type: 2, quality: 10 } }, out: { kind: 'exterior' }, bare: { kind: 'interior' } };
setActPlaces((room) => { if (room === 'boom') throw new Error('x'); return PLACES[room] ?? null; });
for (const q of [1, 10, 20]) for (const [m, p] of [[0, 0], [50, 50], [100, 100], [150, 120]]) add('cardPackPrice', [q, m, p], cardPackPrice(q, { mercantile: m, personality: p }));
for (const at of [undefined, 'tav', 'tavx', 'shop', 'out', 'bare', 'nowhere', 'boom']) for (const gold of [0, 30, 5000]) for (const q of [5, 17]) {
  const entity = { goldPieces: gold, items: [], skills: Array(35).fill(40), stats: { personality: 60 } };
  const a = { k: 'cardPackBuy', q, ...(at ? { at } : {}) };
  const h = packHaggleOf(entity);
  const r = CARD_PACK_RULES.cardPackBuy(entity, a);
  add('cardPackBuy', [at ?? null, PLACES[at] ?? (at === 'nowhere' ? null : at === 'boom' ? false : null), q, gold, h.mercantile, h.personality], [r, entity.goldPieces, entity.items]);
}
const R = 'ab'.repeat(32);
const pack = (n, x = {}) => ({ ...mintCardPack(), stackCount: n, ...x });
for (const [w, r, lists] of [['i', R, { items: [pack(1)] }], ['i', R, { items: [pack(3), { group: 'Books', templateIndex: 1 }] }], ['w', R, { wagonItems: [pack(1, { questItem: true }), pack(2)] }],
  ['b', 'cd'.repeat(32), { bagItems: [pack(1)] }], ['i', 'short', { items: [pack(1)] }], ['x', R, { items: [pack(1)] }], ['i', R, { items: [] }], ['i', R, {}], ['i', 'ef'.repeat(32), { items: [pack(1)] }]]) {
  const entity = clone(lists);
  const res = CARD_PACK_RULES.cardPackOpen(entity, { k: 'cardPackOpen', w, r });
  add('cardPackOpen', [lists, { w, r }], [res, entity]);
}
console.log(`rulesd sys_card_pack_acts: ${write('sys_card_pack_acts.json')} cases`);
