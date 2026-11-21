// The market's law (src/net/marketLaw.js) for crates/dfo-economy/src/market.rs: every bound, fee, tax, courier,
// wear, median, search and refusal over sweeps of inputs, past the Bay's pixels too. The recipes, the material
// registry's rows and the Stores' forms are written as data the Rust reads (they belong to the professions' rules).
import * as L from '../../../src/net/marketLaw.js';
import { RECIPES } from '../../../src/net/recipeLaw.js';
import { MINED_KEYS, FOOD_KEYS, PLANT_GROUP_TEMPLATES } from '../../../src/net/professionLaw.js';
import { material } from '../../../src/net/nodeLaw.js';
import { economyCases } from './cases.mjs';

const c = economyCases();
const add = (name, args, fn) => c.add(name, args, fn(...args));

// the data the Rust reads
c.add('recipes', [], RECIPES.map((r) => [r.id, r.name, r.family, r.kind ?? '']));
const herbs = Object.entries(PLANT_GROUP_TEMPLATES).flatMap(([g, ts]) => ts.map((t) => `${g}:${t}`));
const mats = [...MINED_KEYS, ...FOOD_KEYS, ...herbs].map((k) => material(k)).filter(Boolean);
c.add('materials', [], mats);
c.add('marketCatalogue', [], L.marketCatalogue().map((m) => m.key ?? m.id ?? m.name));
const forms = [...new Set([...MINED_KEYS, ...herbs].map((k) => material(k)).filter((m) => m && Number.isSafeInteger(m.templateIndex)).map((m) => (m.group ? `${m.group}:${m.templateIndex}` : `*:${m.templateIndex}`)))];
c.add('storesForms', [], forms);

// constants
c.add('constants', [], {
  MARKET_LISTING_S: L.MARKET_LISTING_S, MARKET_ORDER_S: L.MARKET_ORDER_S, MARKET_LISTINGS_MAX: L.MARKET_LISTINGS_MAX,
  MARKET_ORDERS_MAX: L.MARKET_ORDERS_MAX, MARKET_WORTH_MAX: L.MARKET_WORTH_MAX, MARKET_UNITS_MAX: L.MARKET_UNITS_MAX,
  MARKET_PRICE_MAX: L.MARKET_PRICE_MAX, MARKET_POSTS_MAX: L.MARKET_POSTS_MAX, MARKET_OPS_MAX: L.MARKET_OPS_MAX,
  MARKET_WINDOW_S: L.MARKET_WINDOW_S, MARKET_TAX_PCT: L.MARKET_TAX_PCT, MARKET_TITHE_PCT: L.MARKET_TITHE_PCT,
  MARKET_SHOWN: L.MARKET_SHOWN, MARKET_HISTORY_SHOWN: L.MARKET_HISTORY_SHOWN, MARKET_TRADES_SHOWN: L.MARKET_TRADES_SHOWN,
  MARKET_REPORT_MEDIANS: L.MARKET_REPORT_MEDIANS, MARKET_MEDIAN_DAYS: L.MARKET_MEDIAN_DAYS, MARKET_KEEP_DAYS: L.MARKET_KEEP_DAYS,
  WEAR_WHOLE: L.WEAR_WHOLE, MARKET_PAGES_MAX: L.MARKET_PAGES_MAX, MARKET_QUERY_MAX: L.MARKET_QUERY_MAX,
  GOOD_RECORD_MAX: L.GOOD_RECORD_MAX, MARKET_HELD_MAX: L.MARKET_HELD_MAX, GOOD_ARROW_TEMPLATE: L.GOOD_ARROW_TEMPLATE,
  MARKET_GOLD_HELD_MAX: L.MARKET_GOLD_HELD_MAX, AUCTION_S: L.AUCTION_S, AUCTION_RAISE_PCT: L.AUCTION_RAISE_PCT,
  AUCTION_LATE_S: L.AUCTION_LATE_S, AUCTION_ADD_S: L.AUCTION_ADD_S, AUCTION_BID_MAX: L.AUCTION_BID_MAX,
  AUCTION_GRACE_S: L.AUCTION_GRACE_S, COURIER: L.COURIER, MARKET_VIEWS: L.MARKET_VIEWS, CRAFTED_FAMILIES: L.CRAFTED_FAMILIES,
  MARKET_FAMILIES: L.MARKET_FAMILIES, MARKET_PAGED_VIEWS: L.MARKET_PAGED_VIEWS, MARKET_SORTS: L.MARKET_SORTS,
  MARKET_CURRENCIES: L.MARKET_CURRENCIES, STORE_ORIGINS: L.STORE_ORIGINS, UNYIELDED: L.UNYIELDED,
  GOODS_FAMILIES: L.GOODS_FAMILIES, GOOD_GROUP_FAMILIES: L.GOOD_GROUP_FAMILIES, GOOD_REFUSAL_WORDS: L.GOOD_REFUSAL_WORDS,
});

const nums = [-1e9, -100, -1.5, -1, -0.5, -0, 0, 0.4, 0.5, 1, 1.5, 2, 3, 7, 19, 20, 21, 39, 40, 99, 100, 101, 199, 200, 249,
  499, 500, 999, 1000, 1001, 4999, 5000, 5001, 12345, 999999, 1e6, 1e6 + 1, 1e7, 1e7 + 1, 2 ** 53 - 1, 2 ** 53, NaN, Infinity, -Infinity];
for (const n of nums) {
  add('marketPageOf', [n], L.marketPageOf);
  add('marketQualityOf', [n], L.marketQualityOf);
  add('unitsOk', [n], L.unitsOk);
  add('unitsOk', [n, 30], L.unitsOk);
  add('priceOk', [n], L.priceOk);
  add('wearOk', [n], L.wearOk);
  add('bidOk', [n], L.bidOk);
  add('listingFee', [n], L.listingFee);
  add('saleTax', [n], L.saleTax);
  add('saleTithe', [n], L.saleTithe);
  add('saleTithe', [n, 10], L.saleTithe);
  add('saleTithe', [n, -5], L.saleTithe);
  add('sellerGets', [n], L.sellerGets);
  add('sellerGets', [n, 15], L.sellerGets);
  add('courierSeconds', [n], L.courierSeconds);
  add('wearText', [n], L.wearText);
  add('medianText', [n], L.medianText);
  add('goldText', [n], L.goldText);
  add('wearCondition', [n, 500], L.wearCondition);
  add('wearCondition', [400, n], L.wearCondition);
  add('auctionNext', [n, 50], L.auctionNext);
  add('auctionEnd', [1000, n], L.auctionEnd);
  for (const m of [0, 1, 19, 21, 999, 5000]) {
    add('saleTaxOn', [m, n], L.saleTaxOn);
    add('fillTaxOn', [m, n, false], L.fillTaxOn);
    add('fillTaxOn', [m, n, true], L.fillTaxOn);
    add('saleTitheOn', [m, n, 10], L.saleTitheOn);
    add('goldSaleOf', [m, n], L.goldSaleOf);
    add('courierFee', [m, n], L.courierFee);
    add('courierFee', [n, m], L.courierFee);
  }
}
add('medianText', [null], L.medianText);
add('auctionNext', [null, 50], L.auctionNext);
for (const v of ['materials', 'crafted', 'goods', 'auctions', 'orders', 'mine', 'x'])
  for (const s of ['cheap', 'dear', 'new', 'quality', 'ending', 'bogus', null]) add('marketSortOf', [v, s], L.marketSortOf);
for (const cur of ['marks', 'gold', 'silver', '']) {
  add('currencyOk', [cur], L.currencyOk);
  add('listableOrigins', [cur], (x) => [...L.listableOrigins(x)]);
}
for (const q of ['', '  Iron  Sword ', 'SHORTBOW', 'dai-katana', "Smith's", 'a'.repeat(60), ' x\ty\nz ', 'Ébony ÄXE', ' pine ', 'wakazashi', 'iron staff', null]) {
  add('marketQueryOf', [q], L.marketQueryOf);
  add('searchWords', [q], L.searchWords);
  for (const t of ['Short Bow', 'Dai-katana of Iron', "Smith's Hammer", 'Iron Staff', '']) add('wordsIn', [L.searchWords(q), t], L.wordsIn);
  // an empty search names every recipe: keep that whole list once
  if (q !== null) add('recipesNamed', [q], (x) => L.recipesNamed(x));
  add('recipesNamed', [q, ['weapons', 'staves']], (x, f) => L.recipesNamed(x, f));
  if (q) add('recipesNamed', [q, null, 'shown'], (x) => L.recipesNamed(x, null, (r) => (r.id.length % 2 ? 'Ebony Dagger' : null)));
}
const ids = RECIPES.map((r) => r.id);
add('marketRecipesOf', [[ids[0], ids[1], ids[0], 'nope', 7, null, ids[5]]], L.marketRecipesOf);
add('marketRecipesOf', [[]], L.marketRecipesOf);
add('marketRecipesOf', [null], L.marketRecipesOf);
add('marketRecipesOf', [[...Array(2 * ids.length).fill(ids[0]), ids[1]]], L.marketRecipesOf);
for (const id of [...ids, 'nope']) {
  add('pieceListable', [id], L.pieceListable);
  add('auctionable', [id, 4], L.auctionable);
  if (id === ids[0]) add('auctionable', [id, 3], L.auctionable);
}
for (const s of ['abcdefgh', 'abc', 'a'.repeat(40), 'a'.repeat(41), 'ab_c-D9xy', 'ab c defg', 'abcd', 'ééééé', '']) {
  c.add('marketRidOk', [s], L.MARKET_RID_RE.test(s));
  c.add('marketIdOk', [s], L.MARKET_ID_RE.test(s));
}
for (const p of ['0123456789abcdef', '0123456789ABCDEF', '0123456789abcde', '0123456789abcdefa', 'g123456789abcdef', 5, null])
  add('provenanceOk', [p], L.provenanceOk);
for (const [x, y] of [[0, 0], [999, 499], [-1, 5], [8191, -8191], [8192, 0], [0, -8192], [1.5, 2], [3000, 2500], [-4000, 7000]]) {
  add('hubReport', [x, y], L.hubReport);
  add('hubPixelOk', [x, y], L.hubPixelOk);
}
for (const s of ['10,20', '-0,5', '9999,0', '10000,0', '8191,8191', '8192,1', ' 1,2', '1,2 ', '1.5,2', '-12,-34', ',', '1,', 'a,b', '-,1', null, 5])
  add('parseHubReport', [s], L.parseHubReport);
const w = (account, report, at) => ({ account, report, at });
const witnessSets = [
  [],
  [w('a', '10,20', 1)],
  [w('a', '10,20', 1), w('b', '10,20', 2)],
  [w('a', '10,20', 1), w('b', '10,20', 2), w('c', '10,20', 3)],
  [w('a', '10,20', 1), w('a', '10,20', 2), w('a', '10,20', 3)],
  [w('a', '10,20', 1), w('b', '10,20', 2), w('c', '10,20', 3), w('d', '1,1', 4), w('e', '1,1', 5)],
  [w('a', '1,1', 5), w('b', '2,2', 1), w('c', '2,2', 2), w('d', '1,1', 3)],
  [w('b', '2,2', 1), w('a', '3,3', 1)],
  [w('a', 'junk', 1), w('b', '9000,1', 2)],
  [w('z', '-3000,6000', 1), w('y', '-3000,6000', 1), w('x', '-3000,6000', 1)],
];
for (const rows of witnessSets) {
  add('hubPixel', [rows, null], L.hubPixel);
  add('hubPixel', [rows, { x: 4, y: 5 }], L.hubPixel);
  add('hubPixel', [rows, { x: 9000, y: 5 }], L.hubPixel);
}
for (const [a, b] of [[[0, 0], [3, 4]], [[0, 0], [1, 1]], [[-100, 50], [7000, -3000]], [[0, 0], [0.5, 0]], [[10, 10], [10, 10]]])
  add('roadPixels', [{ x: a[0], y: a[1] }, { x: b[0], y: b[1] }], L.roadPixels);
const conds = [[undefined, undefined], [0, 0], [100, 100], [100, 101], [100, 50], [2001, 2000], [3, 1], [100, 0], [100, -5],
  ['100', '33'], [null, 5], [100, 0.04], [100, 99.96], [-10, 5], [NaN, 3]];
for (const [max, cur] of conds) add('wearOf', [{ maxCondition: max, currentCondition: cur }], L.wearOf);
add('wearOf', [null], L.wearOf);
const rowsets = [
  [], [{ price: 8, units: 1 }], [{ price: 8, units: 1 }, { price: 9, units: 1 }], [{ price: 5, units: 3 }, { price: 2, units: 1 }],
  [{ price: 10, units: 2 }, { price: 1, units: 2 }], [{ price: 0, units: 5 }, { price: 3, units: 0 }, { price: 4, units: 1 }],
  [{ price: 7, units: 1.5 }, { price: 3, units: 1.5 }], [{ price: 1, units: 1 }, { price: 2, units: 2 }, { price: 3, units: 4 }],
];
for (const r of rowsets) add('medianOf', [r], L.medianOf);
const dayRows = [{ day: 10, price: 5, units: 2 }, { day: 10, price: 7, units: 1 }, { day: 12, price: 9, units: 1 }, { day: 4, price: 1, units: 1 }];
for (const t of [10, 12, 16, 3]) {
  add('medianLine', [dayRows, t], L.medianLine);
  add('medianLine', [dayRows, t, 3], L.medianLine);
}
for (const b of [true, false, 1]) for (const p of [true, false]) for (const m of [true, false]) add('marketOpen', [b, p, m], L.marketOpen);
for (const g of ['Weapons', 'Armor', 'MensClothing', 'WomensClothing', 'Jewellery', 'Gems', 'Books', undefined])
  add('goodFamily', [{ group: g }], L.goodFamily);
add('goodFamily', [null], L.goodFamily);

// the pack's pieces the List form judges
const base = { group: 'Weapons', templateIndex: 113, material: 2, currentCondition: 300, maxCondition: 400, value: 150 };
const recs = [
  base, null, [], 'x', { ...base, templateIndex: 1.5 }, { ...base, templateIndex: undefined }, { ...base, equipSlot: 3 },
  { ...base, equipSlot: null }, { ...base, locked: true }, { ...base, locked: 1 }, { ...base, questItem: true },
  { ...base, questItem: 0 }, { ...base, timeForItemToDisappear: 5 }, { ...base, timeForItemToDisappear: '0' },
  { ...base, timeForItemToDisappear: 0 }, { ...base, timeForItemToDisappear: null }, { ...base, bound: true },
  { ...base, bound: 'yes' }, { ...base, templateIndex: 577 }, { group: 'Currency', templateIndex: 276 },
  { group: 'Gems', templateIndex: 276 }, { group: 'MiscItems', templateIndex: 275, value: 9000 },
  { group: 'Transportation', templateIndex: 1320 }, { group: 'Weapons', templateIndex: 131, stackCount: 20 },
  { group: 'UselessItems2', templateIndex: 600 }, { group: 'Books', templateIndex: 600 }, { ...base, name: 'x'.repeat(2100) },
  { ...base, name: 'x'.repeat(1900) }, { ...base, name: 'é'.repeat(1990) },
];
for (const f of forms.slice(0, 40)) {
  const [g, t] = f.split(':');
  recs.push({ group: g === '*' ? 'UselessItems2' : g, templateIndex: Number(t) });
}
for (const r of recs) c.add('goodRefusal', [r], L.goodRefusal(r));

process.stdout.write(`economy/market: ${c.write('market.json')} cases\n`);
