// net/patronLaw.js against the Rust: the draws, the odds and caps, the worth and an hour's buys.
import * as P from '../../../src/net/patronLaw.js';
import { rulesdCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesdCases();
const rng = mulberry32(3);
// the worth the test hands in, the same on both sides
const worthOf = (it) => (it.templateIndex ?? 0) * 3 + (it.rarity ? 50 : 0) + (it.provenance ? 7 : 0) + (it.quality ?? 0) * 11;
for (const [m, s] of [[1, 2], [-1, 4294967297], [1.5, 0]]) add('patronMark', [m, s], P.patronMark(m, s));
for (const id of ['a', 'l-12', 'é✓', '']) for (const h of [0, 1, 491234, -3]) for (const salt of ['', 'x'])
  add('draws', [id, h, salt], [P.patronDraw(id, h, salt), P.patronSeed(id, h), P.patronMinute(id, h)]);
for (const r of [-1, 0, 0.5, 0.51, 0.75, 1, 1.01, NaN, Infinity]) add('patronOdds', [r], P.patronOdds(r));
for (const w of [-5, 0, 1, 99, 1e6, 1.7]) add('patronCap', [w], P.patronCap(w));
const ITEMS = [null, 5, {}, { questItem: 1 }, { livingKeepsake: true }, { templateIndex: 1800 }, { counterBought: true }, { counterBought: 1 }, { stolen: true }, { stolen: 1 },
  { templateIndex: 10, value: 100 }, { templateIndex: 10, value: 100, stackCount: 3 }, { templateIndex: 10, value: 100, stackCount: 2.5 }, { templateIndex: 10, value: -1 },
  { templateIndex: 40, value: 1000, quality: 3, provenance: 'abc', rarity: 'rare' }, { templateIndex: 40, value: 1000, quality: 3, rarity: 'rare' },
  { templateIndex: 40, value: 1000, currentCondition: 50, maxCondition: 100 }, { templateIndex: 40, value: 1000, currentCondition: 50, maxCondition: 100, foundCondition: 80 }];
for (const it of ITEMS) { add('patronTakes', [it], P.patronTakes(it)); if (it && typeof it === 'object') add('patronWorth', [it], P.patronWorth(it, worthOf)); }
const listings = Array.from({ length: 300 }, (_, i) => ({ id: `L${i}`, seller: `s${i % 7}`, price: Math.floor(rng() * 400), worth: Math.floor(rng() * 900), ...(i % 11 === 0 ? { takes: false } : {}) }));
add('listings', [], listings);
for (let h = 490000; h < 490040; h++) {
  add('patronCands', [h, ''], P.patronCands(listings, h).map((c) => [c.l.id, c.draw]));
  const sellerHour = new Map([['s1', 2], ['s2', 1]]), sellerDay = new Map([['s3', 19_900]]);
  add('patronHour', [h, h % 3, [...sellerHour], [...sellerDay], h % 2 ? 'k' : ''], P.patronHour(listings, h, { sold: h % 3, sellerHour, sellerDay, salt: h % 2 ? 'k' : '' }));
}
for (const [l, f, n] of [[null, 0, 7200 * 10], [5, 0, 3600 * 9.5], [null, 3600 * 100, 3600 * 300], [200, 0, 3600 * 300], [10, 0, 3600 * 5]]) add('patronHours', [l, f, n], P.patronHours(l, f, n));
console.log(`rulesd net_patron: ${write('net_patron.json')} cases`);
