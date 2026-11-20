// The crew exchange's cases (crates/dfo-sysb/src/naval/crew_trade.rs).
import * as X from '../../../src/systems/naval/crewTrade.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
for (const d of [0, 0.05, 0.1, 0.25, 0.5, -1, NaN]) {
  c.add('yardHandPrice', [d], X.yardHandPrice(d));
  c.add('crewPayMost', [d], X.crewPayMost(d));
}
const ports = [{ key: '207,213', crown: 'daggerfall' }, { key: '1500,-300', crown: null }, { key: 'ether:4', ether: true }, { key: '3000,1200', crown: 'wayrest' }];
for (const p of ports) for (const day of [0, 1, 400, 12345]) for (const disc of [0, 0.2]) for (const town of [null, { ask: 1.2, pay: 0.9 }])
  for (const dealt of [{}, { sold: { crew: 3 }, bought: { crew: 2 } }]) {
    const r = X.crewRowOf(p, day, { dealt, edge: 0.1, town, discount: disc });
    c.add('crewRowOf', [p, day, dealt, 0.1, town, disc], [r.id, r.sell, r.buy, r.sells, r.buys]);
  }
const hand = (name, role, o = {}) => ({ name, role, ...o });
const hands = [hand('Ada', 'Deckhand'), hand('Bo', 'First Mate', { fights: 9 }), hand('Cy', 'Gunner', { hall: true }), hand('Di', 'Deckhand', { fights: 3, boardings: 1 }),
  hand('Ed', 'Deckhand', { hall: true }), hand('Fa', 'Bard', { prior: 4 }), hand('Gi', 'Deckhand', { fights: 3, boardings: 1 })];
const aways = [[], ['Ada'], ['Bo', 'Cy'], ['Zed'], ['Ada', 'Bo', 'Cy', 'Di', 'Ed', 'Fa', 'Gi']];
for (const hull of [0, 1, 2, 3, 4]) for (const crew of [0, 1, 2, 3, 5, 12, 40, NaN, 2.7]) for (const aw of aways) for (const crossed of [false, true]) {
  const r = X.crewSpare({ hull, crew, hands, away: new Set(aw), crossed });
  c.add('crewSpare', [hull, crew, aw, crossed], r);
}
for (const aw of aways) c.add('signOffOrder', [aw], X.signOffOrder(hands, new Set(aw)).map((h) => h.name));
c.add('signOffOrder', [null], X.signOffOrder(hands, null).map((h) => h.name));
c.add('handsNamed', [], X.handsNamed(hands));
for (const [cr, mx] of [[1, 5], [5, 5], [7, 5], [NaN, 4], [1.5, 4], [0, NaN]]) c.add('crewRoom', [cr, mx], X.crewRoom({ crew: cr, maxCrew: mx }));
const T = X.CREW_TRADE_TEXT;
for (const nn of [1, 2, 0, 1234]) for (const g of [1, 90, 1500.5]) { c.add('bought', [nn, g], T.bought(nn, g)); c.add('sold', [nn, g], T.sold(nn, g)); }
for (const g of [1, 12000]) { c.add('short', [g], T.short(g)); c.add('buyAt', [g, 3], T.buyAt(g, 3)); c.add('sellAt', [g, 0], T.sellAt(g, 0)); }
for (const k of ['noneToday', 'noneWanted', 'full', 'noCrew', 'crossed', 'fighting', 'lastMan', 'charter', 'title', 'noneToBuy', 'noneTaken']) c.add('text', [k], T[k]);
c.add('ashore', ['Ada'], T.ashore('Ada'));
c.add('signedOn', ['A, B'], T.signedOn('A, B'));
c.add('paidOff', ['A'], T.paidOff('A'));
console.log(`sysb naval_crew: ${c.write('naval_crew.json')} cases`);
