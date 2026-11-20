// The Market tab's rules (src/ui/marketTab.js) for crates/dfo-economy/src/market_screen.rs. The exported words and rules
// run as the tab has them; the tab's closures (a row's pick, courier, landed price, a fill's pay, the road's words, the
// pager, the orders' names, the query's sift) are module-private, so their bodies are copied here verbatim over the
// real law they call (marketLaw.js), each marked `copied`.
import * as T from '../../../src/ui/marketTab.js';
import * as L from '../../../src/net/marketLaw.js';
import { MARK_WORTH_GOLD } from '../../../src/net/marksLaw.js';
import { economyCases } from './cases.mjs';

const c = economyCases();
const add = (name, args, fn) => c.add(name, args, fn(...args));

c.add('constants', [], {
  LIST_KINDS: T.LIST_KINDS, SPOILED_DISH_WHY: T.SPOILED_DISH_WHY, CHANGED_PIECE_WHY: T.CHANGED_PIECE_WHY,
  MARKET_VIEW_ICONS: T.MARKET_VIEW_ICONS, MARKET_VIEW_GROUPS: T.MARKET_VIEW_GROUPS, MARKET_WORDS: T.MARKET_WORDS,
  MARK_WORTH_GOLD,
});
add('changedPieceWhy', [], T.changedPieceWhy);
for (const n of [0, 1, 12, 1234.5, -3]) for (const cur of ['gold', 'marks', 'x']) add('priceText', [n, cur], T.priceText);
for (const s of [null, { own: 3, bought: 4, gold: 5 }, { own: 3, bought: 4, gold: 5.7 }, { own: 1, bought: 0 }, { own: 2, bought: 1, gold: '9' }])
  for (const cur of ['gold', 'marks']) add('listableUnits', [s, cur], T.listableUnits);
for (const [at, now] of [[100, 100], [99, 100], [160, 100], [100 + 60 * 89, 100], [100 + 60 * 89 + 1, 100], [100 + 60 * 90, 100], [100 + 3600 * 30, 100], [NaN, -500], [1e9, 0]])
  add('arrivalText', [at, now], T.arrivalText);

// copied: the tab's closures, verbatim
const plural = (n, one) => `${n.toLocaleString('en-US')} ${one}${n === 1 ? '' : 's'}`;
const agoText = (atS, nowS) => { const s = Math.max(0, nowS - (Number(atS) || 0)); if (s >= 86400) return `${plural(Math.floor(s / 86400), 'day')} ago`; if (s >= 3600) return `${plural(Math.floor(s / 3600), 'hour')} ago`; return 'just now'; };
for (const s of [0, 3599, 3600, 7200, 86399, 86400, 86400 * 3, -50]) c.add('agoText', [0, s], agoText(0, s));
const sortWord = (k) => (k === 'dear' ? 'Dearest first' : k === 'new' ? 'Newest first' : k === 'quality' ? 'Best quality first' : k === 'ending' ? 'Ending soonest' : 'Cheapest first');
for (const k of ['cheap', 'dear', 'new', 'quality', 'ending', 'x']) c.add('sortWord', [k], sortWord(k));
const listKindWord = (k) => (k === 'item' ? 'From your pack' : k === 'material' ? 'From the Stores' : k === 'piece' ? 'A crafted piece' : 'An auction (Masterworks)');
for (const k of ['item', 'material', 'piece', 'auction']) c.add('listKindWord', [k], listKindWord(k));
const PICK_UNITS = 20;
const tab = (region) => {
  const pickOf = (row) => (row.kind === 'piece' || row.kind === 'auction' || row.kind === 'item' ? 1 : Math.max(1, Math.min(row.units, PICK_UNITS)));
  const courierOf = (row, units) => (row.region === region ? 0 : row.road ? L.courierFee(units, row.road.road) * (row.currency === 'gold' ? MARK_WORTH_GOLD : 1) : null);
  const landed = (row) => { const n = pickOf(row), c = courierOf(row, n); return c == null ? Infinity : row.price + c / n; };
  const fillPay = (o, n) => { const c = courierOf(o, n); return c == null ? null : n * o.price - L.fillTaxOn((o.units - o.left) * o.price, n * o.price, c === 0 && n === o.left) - c; };
  const roadText = (row) => { if (row.region === region) return ''; if (!row.road) return ' no courier knows the road'; const n = pickOf(row); const c = courierOf(row, n); return ` +${row.currency === 'gold' ? L.goldText(c) : c} courier${row.kind === 'piece' || row.kind === 'item' ? '' : ` for ${n}`}, ${T.arrivalText(row.road.seconds, 0)}`; };
  return { pickOf, courierOf, landed, fillPay, roadText };
};
const rows = [];
for (const kind of ['material', 'piece', 'item', 'auction', 'order'])
  for (const region of [17, 65])
    for (const road of [null, { road: 0, seconds: 900 }, { road: 137, seconds: 3000 }, { road: 2400, seconds: 9e4 }])
      for (const currency of ['marks', 'gold'])
        for (const [units, left, price] of [[7, 3, 1], [300, 20, 999]])
          rows.push({ kind, region, road, currency, units, left, price });
for (const row of rows) {
  const t = tab(17);
  c.add('pickOf', [row], t.pickOf(row));
  c.add('courierOf', [row, 7, 17], t.courierOf(row, 7));
  c.add('landed', [row, 17], t.landed(row));
  c.add('roadText', [row, 17], t.roadText(row));
  for (const n of [1, row.left, 3]) c.add('fillPay', [row, n, 17], t.fillPay(row, n));
}
const pagerPages = (view, data) => { const total = Number(data?.total); if (!L.MARKET_PAGED_VIEWS.includes(view) || !Number.isSafeInteger(total)) return null; const page = Number.isSafeInteger(data?.page) ? data.page : 0; const pages = Math.max(page + 1, Math.min(L.MARKET_PAGES_MAX, Math.ceil(total / L.MARKET_SHOWN))); return pages <= 1 ? null : pages; };
for (const view of ['crafted', 'materials', 'orders'])
  for (const data of [{ total: 0 }, { total: 100 }, { total: 101, page: 0 }, { total: 643, page: 2 }, { total: 10, page: 4 }, { total: 1e7 }, { total: 1.5 }, {}, { total: 250, page: 1.5 }])
    c.add('pagerPages', [view, data], pagerPages(view, data));
for (const [p, ps, t] of [[0, 7, 643], [2, 7, 643], [499, 500, 50000]]) c.add('pagerText', [p, ps, t], `Page ${(p + 1).toLocaleString('en-US')} of ${ps.toLocaleString('en-US')} · ${t.toLocaleString('en-US')} in all`);
const pageAfter = (view, r, page) => { const total = Number(r.data?.total), rows = (view === 'orders' ? r.data?.orders : r.data?.rows) ?? []; const last = Math.max(0, Math.ceil(total / L.MARKET_SHOWN) - 1); return r.ok && L.MARKET_PAGED_VIEWS.includes(view) && Number.isSafeInteger(total) && !rows.length && page > last ? last : null; };
for (const view of ['crafted', 'orders', 'materials'])
  for (const [ok, total, n, page] of [[true, 200, 0, 3], [true, 200, 1, 3], [true, 200, 0, 1], [false, 200, 0, 3], [true, 0, 0, 2], [true, null, 0, 2]])
    c.add('pageAfterLoad', [view, ok, total, n, page], pageAfter(view, { ok, data: { total: total ?? undefined, [view === 'orders' ? 'orders' : 'rows']: Array(n).fill(1) } }, page));
const SEARCHED_VIEWS = ['crafted', 'auctions'];
const sifted = (st) => {
  const find = SEARCHED_VIEWS.includes(st.view) ? L.marketQueryOf(st.find) : '';
  const sorts = L.MARKET_SORTS[st.view] ?? null;
  const families = st.family ? [st.family] : st.view === 'crafted' ? L.CRAFTED_FAMILIES.map(([f]) => f) : null;
  return {
    ...(L.MARKET_PAGED_VIEWS.includes(st.view) && st.page > 0 ? { page: st.page } : {}),
    ...(sorts && st.sort && st.sort !== sorts[0] ? { sort: st.sort } : {}),
    ...(find ? { recipes: L.recipesNamed(find, families, null) } : {}),
    ...(st.view === 'crafted' && st.quality > 0 ? { quality: st.quality } : {}),
  };
};
for (const view of ['crafted', 'auctions', 'goods', 'materials', 'orders'])
  for (const st of [{ page: 0, sort: null, find: '', quality: 0, family: null }, { page: 2, sort: 'dear', find: 'iron', quality: 3, family: null },
    { page: 1, sort: 'cheap', find: ' Steel  ', quality: 0, family: 'weapons' }, { page: 0, sort: 'ending', find: 'bow', quality: 4, family: '' }])
    c.add('sifted', [{ view, ...st }], sifted({ view, ...st }));

process.stdout.write(`economy/market_screen: ${c.write('market_screen.json')} cases\n`);
