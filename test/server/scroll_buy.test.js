// A scroll bought for Aurum, on the real Worker over node:sqlite: the price taken and the scroll's letter posted in one
// batch, the same buy asked again never charged twice, every refusal writing nothing, an admin buying as anyone does,
// and the staff's demand counting each buy under its ware. Then the page's side: a buy id kept until the service answers,
// and the service's own sale list selling both scrolls.
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { standService } from '../accountDb.mjs';
import { SHOP_WARES, shopOnSaleOf } from '../../src/net/shopLaw.js';
import { scrollRecord, SCROLL_BUY_ID_RE } from '../../src/net/scrollLaw.js';
import { POST_SENDER } from '../../src/net/postLaw.js';
import { shopDemand } from '../../server-account/src/staffShop.js';
import { scrollLetter } from '../../server-account/src/aurum.js';
import { AccountFlow } from '../../src/ui/accountFlow.js';
import { SESSION_KEY } from '../../src/net/accountClient.js';

const NOW = Date.UTC(2026, 11, 19, 12);
const ON = { SHOP_ON_SALE: SHOP_WARES.filter((w) => w.alone).map((w) => w.id).join(','), AURUM_OPEN: 'on' };
const FIRST = '0123456789abcdef';
const SECOND = 'fedcba9876543210';

async function stand(env = ON) {
  const s = await standService(env);
  const raw = s.env.DB._raw;
  const ask = (who, path, body) =>
    s
      .fetch(
        `https://accounts.invalid${path}`,
        body === undefined
          ? { headers: { authorization: `Bearer ${who.secret}` } }
          : { method: 'POST', headers: { 'content-type': 'application/json', authorization: `Bearer ${who.secret}` }, body: JSON.stringify(body) },
      )
      .then(async (r) => ({ status: r.status, body: await r.json() }));
  const buy = (who, ware, extra = {}) => ask(who, '/v1/aurum/buy', { ware, ...extra });
  const give = (who, amount) =>
    raw.prepare("INSERT INTO aurum_ledger (account, kind, ref, amount, day, at) VALUES (?, 'gift', ?, ?, 0, 0)").run(who.id, `test-${amount}`, amount);
  const lines = (who) => raw.prepare("SELECT ref, amount FROM aurum_ledger WHERE account = ? AND kind = 'scroll' ORDER BY ref").all(who.id).map((l) => ({ ...l }));
  const letters = (who) => raw.prepare('SELECT batch, sender, subject, item FROM server_post WHERE to_id = ? ORDER BY batch').all(who.id).map((l) => ({ ...l }));
  const balance = async (who) => (await ask(who, '/v1/account')).body.aurum.balance;
  return { ...s, raw, ask, buy, give, lines, letters, balance };
}

test('SCROLL BUY: the price taken and one letter posted holding the scroll; the same buy asked again answered with nothing spent; a second buy its own (mutants: no letter; a retry charged twice)', async (t) => {
  t.mock.timers.enable({ apis: ['Date'], now: NOW });
  const s = await stand();
  const me = await s.registered('Reader');
  s.give(me, 2500);
  const first = await s.buy(me, 'scroll:profession', { price: 1000, buy: FIRST });
  assert.equal(first.status, 200, JSON.stringify(first.body));
  assert.deepEqual([first.body.ok, first.body.ware, first.body.spent, first.body.aurum.balance], [true, 'scroll:profession', 1000, 1500]);
  assert.deepEqual(s.lines(me), [{ ref: `scroll:profession:${FIRST}`, amount: -1000 }]);
  const [letter] = s.letters(me);
  assert.deepEqual([letter.batch, letter.sender, letter.subject], [`scroll-profession-${FIRST}`, POST_SENDER, 'Your Profession Scroll']);
  assert.deepEqual(JSON.parse(letter.item), scrollRecord('profession'));

  const again = await s.buy(me, 'scroll:profession', { price: 1000, buy: FIRST });
  assert.deepEqual([again.status, again.body.spent], [200, 0], 'a lost answer asked again');
  assert.equal(await s.balance(me), 1500);
  assert.equal(s.letters(me).length, 1);

  const box = (await s.ask(me, '/v1/post/box')).body;
  assert.equal(box.post[0].item.name, 'Profession Scroll', 'the box lists it, waiting to be claimed');
  assert.equal(box.unclaimed, 1);

  const second = await s.buy(me, 'scroll:profession', { price: 1000, buy: SECOND });
  assert.deepEqual([second.body.spent, second.body.aurum.balance], [1000, 500]);
  assert.equal(s.letters(me).length, 2);
});

test('SCROLL BUY refusals write nothing: short of the price, a moved price, no buy id, off sale (and not on the card), a guest; an admin buys one as anyone does (mutants: a scroll listed off sale; an admin refused as holding it; a refusal charged)', async (t) => {
  t.mock.timers.enable({ apis: ['Date'], now: NOW });
  const s = await stand({ ...ON, DEVELOPER_HANDLES: 'Maker' });
  const me = await s.registered('Shortish');
  s.give(me, 1200);
  const short = await s.buy(me, 'scroll:mastery', { buy: FIRST });
  assert.deepEqual([short.status, short.body.error, short.body.balance], [409, 'aurum-short', 1200]);
  const moved = await s.buy(me, 'scroll:profession', { price: 900, buy: FIRST });
  assert.deepEqual([moved.body.error, moved.body.price], ['aurum-price', 1000]);
  assert.equal((await s.buy(me, 'scroll:profession', { price: 1000 })).body.error, 'aurum-ware', 'a buy with no id');
  assert.equal((await s.buy(me, 'scroll:profession', { price: 1000, buy: 'NOT-HEX' })).body.error, 'aurum-ware');
  assert.deepEqual([s.lines(me), s.letters(me)], [[], []]);
  assert.equal(await s.balance(me), 1200);

  const guest = await s.guest();
  assert.equal((await s.buy(guest, 'scroll:profession', { buy: FIRST })).body.error, 'aurum-guest');

  const admin = await s.registered('Maker');
  s.give(admin, 1000);
  const shown = (await s.ask(admin, '/v1/account')).body.shop.wares.find((row) => row.id === 'scroll:profession');
  assert.deepEqual([shown.held, shown.price], [false, 1000], "an admin's card offers it, never as owned");
  const bought = await s.buy(admin, 'scroll:profession', { price: 1000, buy: FIRST });
  assert.deepEqual([bought.status, bought.body.spent], [200, 1000], 'an admin holds every cosmetic, never a scroll');

  const off = await stand({ ...ON, SHOP_ON_SALE: 'title:genesis' });
  const late = await off.registered('Late');
  off.give(late, 5000);
  assert.equal((await off.buy(late, 'scroll:profession', { buy: FIRST })).body.error, 'aurum-sale', 'a scroll off the sale list cannot be bought');
  const offCard = (await off.ask(late, '/v1/account')).body.shop.wares.map((row) => row.id);
  assert.ok(offCard.includes('title:genesis') && !offCard.some((id) => id.startsWith('scroll:')), 'off sale, a scroll is not on the card at all');
});

test('SCROLL BUY the sale list every realm is made from sells both scrolls (mutant: a scroll taken off the sale)', () => {
  const toml = readFileSync(new URL('../../server-account/wrangler.toml', import.meta.url), 'utf8');
  const onSale = shopOnSaleOf(/^SHOP_ON_SALE = "([^"]*)"$/m.exec(toml)?.[1]);
  assert.deepEqual(['scroll:profession', 'scroll:mastery'].filter((id) => !onSale.includes(id)), [], 'every scroll is on sale');
});

test('SCROLL BUY the staff demand: each buy counted under its ware, with the Aurum it took', async (t) => {
  t.mock.timers.enable({ apis: ['Date'], now: NOW });
  const s = await stand();
  const me = await s.registered('Counted');
  s.give(me, 5000);
  await s.buy(me, 'scroll:profession', { buy: FIRST });
  await s.buy(me, 'scroll:profession', { buy: SECOND });
  await s.buy(me, 'scroll:mastery', { buy: FIRST });
  const demand = await shopDemand(s.env.DB, ON, NOW / 1000, 1);
  assert.deepEqual([demand.totals['scroll:profession']?.bought, demand.totals['scroll:profession']?.aurum], [2, 2000]);
  assert.deepEqual([demand.totals['scroll:mastery']?.bought, demand.totals['scroll:mastery']?.aurum], [1, 1500]);
});

test('SCROLL BUY the page: a scroll\'s buy carries an id, the same one again after no answer, a new one after the service answers; any other ware carries none (mutants: a new id on a retry; an id kept after a buy)', async () => {
  const asked = [];
  let answer = () => Response.json({ ok: true, titles: [], glyphs: [], auras: [], icons: [], aurum: null });
  const fetch = async (url, init) => {
    const path = new URL(url).pathname;
    if (path === '/v1/account') return Response.json({ account: { id: 'a1', name: 'Reader', kind: 'linked', handle: 'Reader' }, wardrobe: { titles: [], glyphs: [], auras: [], icons: [] }, devices: [] });
    if (path === '/v1/aurum/buy') {
      asked.push(JSON.parse(init.body));
      return answer();
    }
    return Response.json({ ok: true });
  };
  const store = new Map([[SESSION_KEY, JSON.stringify({ id: 'a1', name: 'Reader', kind: 'linked', sessionId: 's1', secret: 'sec' })]]);
  const storage = { getItem: (k) => (store.has(k) ? store.get(k) : null), setItem: (k, v) => store.set(k, String(v)), removeItem: (k) => store.delete(k) };
  let byte = 0;
  const random = (bytes) => bytes.map(() => byte++);
  const flow = AccountFlow({ io: { fetch, base: 'https://accounts.invalid' }, storage, random });
  await flow.start();

  answer = () => {
    throw new TypeError('offline');
  };
  assert.equal(await flow.buyWare('scroll:mastery', 1500), false);
  answer = () => Response.json({ ok: true, ware: 'scroll:mastery', spent: 0, titles: [], glyphs: [], auras: [], icons: [], aurum: null });
  assert.equal(await flow.buyWare('scroll:mastery', 1500), true);
  assert.match(flow.note, /The Mastery Scroll is in your mailbox\./);
  assert.equal(await flow.buyWare('scroll:mastery', 1500), true);
  assert.equal(await flow.buyWare('title:genesis', 500), true);
  const ids = asked.map((body) => body.buy);
  assert.ok(SCROLL_BUY_ID_RE.test(ids[0]), ids[0]);
  assert.equal(ids[1], ids[0], 'no answer: the same buy');
  assert.notEqual(ids[2], ids[1], 'answered: the next is a new buy');
  assert.equal(ids[3], undefined, 'a cosmetic carries none');
});

test('SCROLLS the letter: it names the scroll and its price, and every sentence is short', () => {
  const { subject, body } = scrollLetter('mastery', 1500);
  assert.equal(subject, 'Your Mastery Scroll');
  assert.match(body, /Mastery Scroll you bought for 1,500 Aurum\./);
  for (const sentence of body.split(/(?<=\.)\s+/)) assert.ok(sentence.split(/\s+/).length <= 25, sentence);
});
