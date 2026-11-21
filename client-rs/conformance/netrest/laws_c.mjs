// The shop's law, the server's post and the private report's heads, held to the JS: client-rs/crates/dfo-netrest/tests/
// laws_c.rs reads fixtures/netrest/laws_c_1.json and laws_c_2.json. Run: node client-rs/conformance/netrest/laws_c.mjs
import { netCases } from './cases.mjs';
import * as SH from '../../../src/net/shopLaw.js';
import * as PO from '../../../src/net/postLaw.js';
import * as RP from '../../../src/net/reportLaw.js';

const { add, writeSplit } = netCases();
let s0 = 0x5b09;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const ri = (lo, hi) => lo + Math.floor((hi - lo + 1) * rnd());
const pick = (a) => a[ri(0, a.length - 1)];
const plain = (v) => JSON.parse(JSON.stringify(v ?? null));

// ── the shop ──
add('sh.tables', [], plain({ wares: SH.SHOP_WARES, names: Object.entries(SH.SHOP_WARE_NAME), kinds: Object.entries(SH.SHOP_KIND_NAME),
  cats: SH.SHOP_CATEGORIES, tiers: SH.SHOP_TIERS, consts: [SH.SHOP_CURRENCY, SH.SHOP_MIN_CENTS, SH.SHOP_CHECKOUT_MS, SH.SHOP_PRICE_CAP,
    SH.SHOP_AURUM_PER_DOLLAR, SH.SHOP_AURUM_CAP, SH.SHOP_MIN_PRICE, SH.SHOP_BITS_ALL] }));
const ids = SH.SHOP_WARES.map((w) => w.id);
for (const id of [...ids, 'kill:nope', '', null, 7]) {
  add('sh.byId', [id], SH.shopWareById(id)?.id ?? null);
  add('sh.closure', [id], SH.shopClosure(id));
  add('sh.worth', [id], SH.shopWorth(id));
}
for (const id of ['abc:de', 'ab:de', 'abcdefghi:de', 'abc:d', 'abc:' + 'a'.repeat(25), 'ABC:de', 'abc:d-e', 'title:genesis', 'nocolon']) add('sh.heldIdOk', [id], SH.SHOP_HELD_ID_RE.test(id));
for (const b of [0, 1, 2, 3, 511, 512, 2 ** 31 + 1, 2 ** 32 + 4, -1, 1.5, NaN, '7', null]) add('sh.heldOf', [b], SH.shopHeldOf(b));
const heldWords = [...ids, ...ids.map((i) => '-' + i), 'bad', '', 'title:nope'];
const rows = [null, 7, 0, '3', [1], { shop_wares: 3 }, { shop_held: 'bundle:portalmaster' }, { shop_wares: 0, shop_held: 'bundle:daedricchampion -aura:dominion' },
  { shop_held: 'armory:eternalset -armory:eternalhalo' }, { shop_wares: 256, shop_held: 'kill:pyre  aura:dominion' }];
for (let i = 0; i < 60; i++) rows.push({ shop_wares: ri(0, 511) * (rnd() < 0.5 ? 1 : 0), shop_held: Array.from({ length: ri(0, 6) }, () => pick(heldWords)).join(' ') });
for (const row of rows) {
  add('sh.heldDirect', [row], SH.shopHeldDirect(row));
  add('sh.lostOf', [row], [...SH.shopLostOf(row)]);
  add('sh.heldIds', [row], SH.shopHeldIds(row));
  for (const k of ['title', 'glyph', 'aura', 'armory', 'kill', 'portal', 'mount']) add('sh.keysOf', [row, k], SH.shopKeysOf(row, k));
  for (const id of ids) {
    add('sh.owns', [row, id], SH.shopOwns(row, id));
    add('sh.priceFor', [row, id], SH.shopPriceFor(row, id));
    add('sh.creditOf', [row, id], SH.shopCreditOf(row, id));
  }
}
for (const raw of ['', null, 'title:genesis,glyph:origin,aura:eternal', ' kill:pyre , glyph:oblivion,,bundle:portalmaster, nope', ids.join(',')]) add('sh.onSale', [raw], SH.shopOnSaleOf(raw));
const whens = ['2026-11-10', '2026-11-10T18:00Z', '2026-11-10T18:00:30Z', '2026-02-29', '2028-02-29', '2100-02-29', '2000-02-29', '0099-01-01', '0100-01-01',
  '2026-13-01', '2026-00-10', '2026-11-31', '2026-11-10T24:00Z', '2026-11-10T23:60Z', '2026-11-10T23:59:60Z', '2026-11-10T18:00', '2026-11-10 ', '26-11-10',
  '2026-1-10', 'x', '', null, 5, '1969-12-31T23:59:59Z', '9999-12-31', '2026-11-10t18:00Z'];
for (const w of whens) for (const end of [false, true]) add('sh.when', [w, end], SH.shopWhenOf(w, end));
const sched = [
  '', null, 'kill:pyre 2026-11-01 2026-11-10', 'kill:pyre 2026-11-01 2026-11-10 limited', 'kill:pyre 2026-11-10 2026-11-01 limited',
  'kill:pyre 2026-11-01 2026-11-10 limted', 'glyph:oblivion 2026-11-01 2026-11-10', 'kill:pyre 2026-11-01 2026-11-10 limited extra',
  'nope 2026-11-01 2026-11-10\nkill:ashen 2026-11-05T12:00Z 2026-11-06T12:00Z limited;kill:ashen 2026-11-01 2026-12-01',
  'kill:pyre 2026-11-01 2026-11-03 limited\n kill:pyre 2026-11-08 2026-11-09 limited ; aura:eternal 2026-11-01 2026-11-02',
  'portal:runic 2026-11-01', 'portal:runic 2026-11-01 2026-11-01', 'portal:runic 2026-11-01T00:00Z 2026-11-01',
];
const nows = [Date.UTC(2026, 9, 30), Date.UTC(2026, 10, 1), Date.UTC(2026, 10, 2, 5), Date.UTC(2026, 10, 5, 12), Date.UTC(2026, 10, 8, 1), Date.UTC(2026, 10, 10, 23), Date.UTC(2026, 10, 11), Date.UTC(2027, 0, 1)];
const onSales = [[], ids, ['kill:pyre', 'kill:ashen', 'aura:eternal'], ['portal:runic', 'glyph:oblivion']];
for (const raw of sched) {
  const f = SH.shopFeaturedOf(raw);
  add('sh.featured', [raw], plain(f.map((e) => ({ ...e, fromMs: Number.isNaN(e.fromMs) ? 'NaN' : e.fromMs, toMs: Number.isNaN(e.toMs) ? 'NaN' : e.toMs }))));
  for (const now of nows) {
    add('sh.featuredNow', [raw, now], SH.shopFeaturedNow(f, now).map((e) => e.id));
    for (const id of ['kill:pyre', 'kill:ashen', 'aura:eternal', 'portal:runic', 'glyph:oblivion', 'nope']) {
      const w = SH.shopWareById(id);
      for (let k = 0; k < onSales.length; k++) add('sh.sellable', [id, k, raw, now], SH.shopSellable(w, onSales[k], f, now));
      add('sh.dropped', [id, raw, now], SH.shopDropped(w, f, now));
    }
  }
}
add('sh.onSales', [], onSales);
for (const c of [0, 5, 99, 100, 499, 2999, 123456789, -5, 1.5, NaN, 9007199254740991]) add('sh.priceText', [c], SH.shopPriceText(c));
for (const id of ['0123456789abcdef01234567', '0123456789abcdef0123456', '0123456789ABCDEF01234567', '']) {
  add('sh.orderId', [id], SH.SHOP_ORDER_ID_RE.test(id));
  add('sh.batch', [id], SH.shopReceiptBatch(id));
}
const cards = [null, {}, { on: 'yes' }, { on: true }, { on: false, wares: 'x' },
  { on: true, wares: [{ id: 'aurum:500', sale: true, buy: 'https://pay.example/x', cents: 450 }, { id: 'aurum:500' }, { id: 'kill:pyre', sale: true, price: 1200, deal: true, until: 5, limited: true }, null, 7, { id: 'nope' }], featured: ['kill:pyre', 'kill:pyre', 'aurum:500', 'nope', 3] },
  { on: false, wares: [{ id: 'aurum:1100', sale: true, buy: 'https://pay.example/x', cents: 20 }, { id: 'aurum:2400', sale: true, held: true, buy: 'http://x' }, { id: 'kill:ashen', price: 0, until: 0, limited: true }] },
  { on: true, wares: [{ id: 'aurum:3900', sale: true, buy: 'https://' + 'a'.repeat(2041), cents: 2999 }, { id: 'aurum:1100', sale: true, buy: 'https://' + 'a'.repeat(2040), cents: 999.5 }, { id: 'title:genesis', price: 600, deal: 1, until: 1.5 }, { id: 'bundle:portalmaster', price: 300, sale: true, held: false }] }];
for (const c of cards) add('sh.card', [c], SH.shopCardOf(c));

// ── the post ──
add('po.consts', [], [PO.POST_SENDER, PO.POST_BOX_MAX, PO.POST_SUBJECT_MAX, PO.POST_BODY_MAX, PO.POST_POLL_MS]);
for (const id of ['abcdefghijklmnop', 'abcdefghijklmno', 'a'.repeat(40), 'a'.repeat(41), 'abcd_efgh-ijklmnop', 'abcdefghijklmno!', '']) add('po.idOk', [id], PO.POST_ID_RE.test(id));
for (const b of ['hours-first', 'ab', 'abc', '-abc', 'a'.repeat(48), 'a'.repeat(49), 'Abc', 'a_b']) add('po.batchOk', [b], PO.POST_BATCH_RE.test(b));
const items = [null, 7, [], {}, { name: '' }, { name: 'Sword' }, { name: 'Sword', rarity: 'rare' }, { name: 'Sword', rarity: 'Rare' }, { name: 'x'.repeat(80), rarity: 'a'.repeat(16) },
  { name: 'x'.repeat(81) }, { name: 'Sword', rarity: 'a'.repeat(17) }, { name: 'é'.repeat(80) }, { name: '😀'.repeat(40) }, { name: '😀'.repeat(41) }];
for (const it of items) add('po.itemHead', [it], PO.postItemHead(it));
const good = { id: 'abcdefghijklmnop', from: 'The Developers', subject: 'Hi', sentAt: 1700000000000, read: true, body: 'Words' };
const posts = [null, 'x', [], good, { ...good, read: 1 }, { ...good, id: 'short' }, { ...good, from: '' }, { ...good, from: 'x'.repeat(41) }, { ...good, subject: 's'.repeat(81) },
  { ...good, sentAt: 1.5 }, { ...good, sentAt: '5' }, { ...good, item: { name: 'Ring' }, claimed: true }, { ...good, item: { name: 'Ring' }, claimed: 'yes' },
  { ...good, item: { name: '' } }, { ...good, item: null, claimed: true }, { ...good, ware: 'kill:pyre', gift: 'thanks' }, { ...good, ware: 'kill:nope', gift: 'toString' },
  { ...good, body: '' }, { ...good, body: 'b'.repeat(1200) }, { ...good, body: 'b'.repeat(1201) }, { ...good, body: 5 }];
for (const p of posts) { add('po.head', [p], PO.postHead(p)); add('po.whole', [p], PO.postWhole(p)); }
add('po.unclaimed', [[{ item: { name: 'a' }, claimed: false }, { item: null, claimed: false }, { item: { name: 'b' }, claimed: true }, { item: { name: 'c' } }]],
  PO.unclaimedOf([{ item: { name: 'a' }, claimed: false }, { item: null, claimed: false }, { item: { name: 'b' }, claimed: true }, { item: { name: 'c' } }]));

// ── the private report ──
add('rp.consts', [], [RP.REPORT_KINDS, RP.REPORT_STATES, RP.REPORT_SUBJECT_MIN, RP.REPORT_SUBJECT_MAX, RP.REPORT_WORDS_MIN, RP.REPORT_WORDS_MAX, RP.REPORT_BODY_BYTES,
  RP.REPORT_SEND_MAX, RP.REPORT_WINDOW_S, RP.REPORT_OPEN_MAX, RP.REPORT_MINE_MAX, RP.REPORT_INBOX_MAX, RP.REPORT_INBOX_PAGES]);
for (const id of ['abcdefgh', 'abcdefg', 'abcdefghijklmnop', 'a'.repeat(41), 'abc$efghijklmnop']) { add('rp.idOk', [id], RP.REPORT_ID_RE.test(id)); add('rp.ridOk', [id], RP.REPORT_RID_RE.test(id)); }
for (const s of ['', 'abc', '😀😀', 'é', 'á']) add('rp.charsOf', [s], RP.charsOf(s));
const ctxs = [null, 'x', [], {}, { update: '1.2.3+b', build: 'abcdef0', app: 'desktop' }, { update: '', build: 'ABCDEF0', app: 'tv' }, { update: 'x'.repeat(25), build: 'a'.repeat(41) },
  { update: 'x y', build: 'abcdef', app: 'browser' }, { update: 5, build: '0123456789abcdef0123456789abcdef01234567' }];
for (const c of ctxs) add('rp.context', [c], RP.reportContextOf(c));
const rg = { id: 'abcdefghijklmnop', kind: 'bug', state: 'open', subject: 'A thing', sentAt: 1700000000000, read: true, from: 'Mac', body: 'The words of it.', context: { app: 'browser' } };
const reps = [null, [], rg, { ...rg, kind: 'nope' }, { ...rg, state: 'closed' }, { ...rg, subject: '' }, { ...rg, subject: '😀'.repeat(80) }, { ...rg, subject: '😀'.repeat(81) },
  { ...rg, sentAt: -1 }, { ...rg, sentAt: 1e300 }, { ...rg, read: 'true' }, { ...rg, from: '' }, { ...rg, from: 'f'.repeat(50) }, { ...rg, from: 'x'.repeat(38) + '😀' },
  { ...rg, from: 7 }, { ...rg, body: '' }, { ...rg, body: 'b'.repeat(3000) }, { ...rg, body: 'b'.repeat(3001) }, { ...rg, context: 'x' }, { ...rg, context: undefined }];
for (const r of reps) {
  add('rp.head', [r], RP.reportHead(r));
  add('rp.inbox', [r], RP.reportInboxHead(r));
  add('rp.whole', [r], RP.reportWhole(r));
}

console.log('laws_c:', writeSplit('laws_c', 2));
