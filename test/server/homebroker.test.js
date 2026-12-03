// The Sigil Broker's wares, proved by a character's home (server/src/homeBroker.js): the page's own sale
// (systems/sigil/sigilBroker.js makeBrokerSale) through its pack watch (systems/packWatch.js packBrokerSold) over the
// real home, under claims `on`. The day's ware is the server's by its day and slot, the embers it cost go for
// nowhere, and a piece the day never sold, a ware with no embers paid and a second of one offer are refused. A ware
// dismantled goes for nowhere, and its embers are taken as the home's copy of the ware prices them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { sigilStone } from '../../src/systems/gate/gateSpoils.js';
import { brokerStock, brokerDay, makeBrokerSale, dismantleWare, dismantleStones, _resetBrokerForTests, BROKER_DAY_MS } from '../../src/systems/sigil/sigilBroker.js';
import { setPackHome, packRead, packBrokerSold, packChanged } from '../../src/systems/packWatch.js';
import { proofTold } from '../../src/systems/proofTold.js';
import { REFUSED_WHY } from '../../src/systems/packRefusals.js';
import { registerPresenter, _resetNotifyForTests } from '../../src/systems/notify.js';
import { stackKeyOf, printOf } from '../../src/net/realm/pieceBook.js';
import { brokerProver, brokerPaid, dismantlePaid, brokerOffered, BROKER_LATE_MS } from '../../server/src/homeBroker.js';
import { PROVERS } from '../../server/src/homeProofs.js';
import { standHome } from '../homeHarness.mjs';

const UID = /^[0-9a-f]{16}$/;
const stones = (/** @type {number} */ n) => ({ ...sigilStone(), stackCount: n });
const STONE_KEY = stackKeyOf(sigilStone());
const embersIn = (/** @type {any[]} */ items) => items.filter((it) => stackKeyOf(it) === STONE_KEY).reduce((n, it) => n + (it.stackCount ?? 1), 0);
/** Today's offer in Ruhn's Regalia's slot, as the Broker's window hands it to the sale. */
const regalia = () => brokerStock(brokerDay(Date.now()))[5];

/** A home under claims `on` holding `embers`, a page over it, its HUD lines, and its checkpoint. */
async function stood(embers = 20) {
  _resetBrokerForTests();
  const H = await standHome('on', { items: [stones(embers)] });
  const save = JSON.parse(H.home.held.save);
  const entity = { isPlayer: true, items: structuredClone(save.items), wagonItems: [], bagItems: [], goldPieces: save.goldPieces };
  /** @type {string[]} */
  const lines = [];
  _resetNotifyForTests();
  registerPresenter({ hudText: (text) => (lines.push(text), true) });
  let q = 0;
  const session = {
    pack: async (/** @type {any} */ asks) => {
      const at = ++q;
      await H.send({ t: 'pack', q: at, ...asks });
      const f = H.ws.frames.find((g) => g.t === 'packed' && g.q === at);
      return f?.ok ? { ok: true, rs: f.rs ?? [], us: f.us ?? [], ws: f.ws ?? [] } : { ok: false, why: f?.why ?? 'timeout' };
    },
  };
  setPackHome(session, entity, { later: () => {} });
  const checkpoint = async () => {
    const before = H.ws.frames.length;
    const saved = await H.checkpoint({ ...JSON.parse(H.home.held.save), items: entity.items });
    for (const f of H.ws.frames.slice(before)) if (f.t === 'own' && (f.x || f.b)) packChanged(entity, f);
    return saved;
  };
  const settle = () => new Promise((r) => setTimeout(r, 40));
  return { ...H, entity, lines, checkpoint, settle };
}

test('broker: an honest sale is the server\'s - the ware by its day\'s proof, its embers gone for nowhere - and a save holds both', async () => {
  const { entity, lines, home, checkpoint, settle } = await stood(20);
  const offer = regalia();
  const sale = makeBrokerSale(offer, { items: entity.items, day: offer.day });
  assert.equal(sale.ok, true);
  await settle();
  const ware = entity.items.find((it) => it === sale.item);
  assert.ok(ware && UID.test(ware.uid), 'the ware stands in the pack under the id its home gave it');
  assert.deepEqual([lines, home.held.flags ?? null], [[], null], 'nothing taken back, nothing counted');
  assert.ok(JSON.parse(home.held.save).items.some((/** @type {any} */ it) => it.uid === ware.uid), 'the home laid it in its save at once');
  const saved = await checkpoint();
  assert.deepEqual([saved.items.some((/** @type {any} */ it) => it.uid === ware.uid), embersIn(saved.items)], [true, 20 - offer.price], 'a save holds the ware and the embers left');
  // the embers paid never come back: a page that writes them in again is held to what is left
  entity.items.find((it) => stackKeyOf(it) === STONE_KEY).stackCount = 20;
  assert.equal(await packRead(), 1);
  assert.equal(embersIn(entity.items), 20 - offer.price, 'cut back to what the home holds');
  assert.deepEqual(home.held.flags, { 'item-source': 1 });
});

test('broker: a ware no embers paid for is refused, and so is a second of one offer, a piece the day never sold and another day\'s', async () => {
  const { entity, lines, home, settle } = await stood(40);
  const offer = regalia();
  // the day's ware with its proof and no payment
  const free = structuredClone(offer.item);
  entity.items.push(free);
  proofTold(free, 'broker', { d: offer.day, s: offer.slot });
  assert.equal(await packRead(), 1);
  assert.equal(entity.items.includes(free), false);
  const said = lines.splice(0);
  assert.equal(said.length, 1);
  assert.match(said[0], /^The server took back .+\. /);
  assert.ok(said[0].endsWith(REFUSED_WHY.embers), said[0]);
  // bought honestly, then the same offer again on the same day, its embers paid
  assert.equal(makeBrokerSale(offer, { items: entity.items, day: offer.day }).ok, true);
  await settle();
  assert.deepEqual(lines.splice(0), []);
  const again = structuredClone(offer.item);
  entity.items.push(again);
  await packBrokerSold({ item: again, day: offer.day, slot: offer.slot, take: [{ item: entity.items.find((it) => stackKeyOf(it) === STONE_KEY), count: offer.price }] });
  assert.equal(entity.items.includes(again), false, 'one of each offer a day');
  assert.ok(lines.splice(0)[0]?.endsWith(REFUSED_WHY.spent));
  // a piece the day never sold: today's ware of another make, whatever make the day gave it
  const real = brokerStock(offer.day)[0].item;
  const forged = { ...structuredClone(real), material: real.material === 0x0209 ? 0x0208 : 0x0209 };
  entity.items.push(forged);
  await packBrokerSold({ item: forged, day: offer.day, slot: 0, take: [{ item: entity.items.find((it) => stackKeyOf(it) === STONE_KEY), count: 6 }] });
  assert.equal(entity.items.includes(forged), false);
  assert.ok(lines.splice(0)[0]?.endsWith(REFUSED_WHY.broker));
  // another day's ware, embers paid
  const old = structuredClone(brokerStock(offer.day - 3)[1].item);
  entity.items.push(old);
  await packBrokerSold({ item: old, day: offer.day - 3, slot: 1, take: [{ item: entity.items.find((it) => stackKeyOf(it) === STONE_KEY), count: 6 }] });
  assert.equal(entity.items.includes(old), false);
  assert.ok(lines.splice(0)[0]?.endsWith(REFUSED_WHY.broker));
  assert.deepEqual(home.held.flags, { 'item-embers': 1, 'item-spent': 1, 'item-broker': 2 });
});

test('broker: the prover\'s law - the day\'s ware to its print, the credit spent by its price, the day before\'s only just past midnight; a payment only of stones marked hers', () => {
  assert.equal(PROVERS.broker, brokerProver);
  const day = brokerDay(Date.now());
  const offer = brokerStock(day)[2];
  const at = (/** @type {number} */ p) => /** @type {any} */ ({ book: { p } });
  const ask = (/** @type {any} */ it, d = day, s = 2) => ({ i: '0000000000000001', k: 'broker', it, pf: { d, s } });
  assert.deepEqual(brokerProver.piece(at(offer.price), ask(offer.item)), { id: offer.id, b: { p: 0 } });
  assert.deepEqual(brokerProver.piece(at(offer.price + 3), ask(offer.item)), { id: offer.id, b: { p: 3 } });
  assert.deepEqual(brokerProver.piece(at(offer.price - 1), ask(offer.item)), { no: 'embers' });
  assert.deepEqual(brokerProver.piece(at(99), ask({ ...offer.item, name: 'Mine' })), { no: 'broker' }, 'the print, its name too');
  assert.deepEqual(brokerProver.piece(at(99), ask(offer.item, day, 3)), { no: 'broker' }, 'another slot');
  assert.deepEqual(brokerProver.piece(at(99), { ...ask(offer.item), pf: { d: day } }), { no: 'broker' });
  // what the proof leaves out of the print: the free fields a page moves with no word
  assert.equal(brokerProver.piece(at(99), ask({ ...offer.item, equipSlot: 20, acquired: true, uid: 'abcdef0123456789' })).id, offer.id);
  // the day before: taken BROKER_LATE_MS past midnight, never after
  const was = Date.now;
  const midnight = (day + 1) * BROKER_DAY_MS;
  try {
    Date.now = () => midnight + BROKER_LATE_MS - 1;
    assert.equal(brokerProver.piece(at(99), ask(offer.item)).id, offer.id);
    Date.now = () => midnight + BROKER_LATE_MS;
    assert.deepEqual(brokerProver.piece(at(99), ask(offer.item)), { no: 'broker' });
  } finally {
    Date.now = was;
  }
  // a payment: stones by their own key, used, marked hers; it goes for nowhere and credits the book
  const book = { os: { [STONE_KEY]: 12 }, on: { [STONE_KEY]: 12 } };
  const pay = { key: STONE_KEY, n: 12, used: 1, br: 1, it: { ...sigilStone(), stackCount: 1 } };
  const paid = brokerPaid(book, { pv: { broker: { b: { p: 5 } } } }, pay);
  assert.deepEqual([paid?.n, paid?.book.os?.[STONE_KEY] ?? 0, paid?.book.on, paid?.held.pv], [12, 0, { [STONE_KEY]: 12 }, { broker: { b: { p: 17 } } }]);
  for (const o of [{ ...pay, br: undefined }, { ...pay, used: undefined }, { ...pay, it: { group: 'Gems', templateIndex: 1, stackCount: 1 } }, { ...pay, key: 'abc' }, { ...pay, n: 13 }])
    assert.equal(brokerPaid(book, {}, o), null, JSON.stringify(o).slice(0, 60));
  assert.equal(printOf(offer.item), printOf(brokerStock(day)[2].item), 'the day mints the same ware every time');
});

test("broker: a ware dismantled goes for nowhere and its embers are kept; a share the page raised is held to the home's copy", async () => {
  const { entity, lines, home, checkpoint, settle } = await stood(20);
  const offer = regalia();
  const sale = makeBrokerSale(offer, { items: entity.items, day: offer.day });
  assert.equal(sale.ok, true);
  await settle();
  const ware = sale.item;
  const back = dismantleStones(ware);
  assert.ok(back > 0);
  assert.deepEqual(dismantleWare(ware, { items: entity.items }), { ok: true, stones: back });
  await settle();
  assert.deepEqual([lines, home.held.flags ?? null], [[], null], 'nothing taken back, nothing counted');
  assert.equal(embersIn(entity.items), 20 - offer.price + back);
  const saved = await checkpoint();
  assert.deepEqual([saved.items.some((/** @type {any} */ it) => it.uid === ware.uid), embersIn(saved.items)], [false, 20 - offer.price + back], 'a save holds the embers and not the ware');
  // another of her wares, its price raised on the page before it is dismantled: the home pays the share it holds
  const armour = brokerStock(offer.day)[0];
  const bought = makeBrokerSale(armour, { items: entity.items, day: offer.day });
  assert.equal(bought.ok, true);
  await settle();
  const share = dismantleStones(bought.item);
  bought.item.stonesPaid = 200;
  const have = embersIn(entity.items);
  assert.equal(dismantleWare(bought.item, { items: entity.items }).ok, true);
  await settle();
  assert.equal(embersIn(entity.items), have + share, "held to the home's share");
  assert.match(lines.splice(0)[0] ?? '', /^The server took back .+ \(\d+\)\. /);
});

test("broker: a dismantle's law - a ware the home holds, offered, used and marked, its share from the home's copy; any other offer is none of hers", () => {
  const ware = { ...structuredClone(regalia().item), uid: '0000000000000abc' };
  const hands = { by: new Map([[ware.uid, ware]]) };
  const book = { of: [[ware.uid, printOf(ware)]] };
  const o = { uid: ware.uid, it: ware, used: 1, dm: 1 };
  const n = dismantleStones(ware);
  const got = dismantlePaid(book, hands, o);
  assert.deepEqual([got?.n, got?.book.sk?.[STONE_KEY], got?.book.of ?? [], got?.book.gv], [n, n, [], [ware.uid]]);
  assert.equal(brokerOffered(book, {}, hands, o)?.note, `dismantled for ${n} embers`);
  const plain = { ...ware, stonesPaid: undefined };
  for (const [b, h, x] of /** @type {any[]} */ ([
    [book, hands, { ...o, dm: undefined }],
    [book, hands, { ...o, used: undefined }],
    [{}, hands, o],
    [book, { by: new Map() }, o],
    [book, { by: new Map([[ware.uid, plain]]) }, o],
  ]))
    assert.equal(dismantlePaid(b, h, x), null);
  assert.equal(brokerOffered(book, {}, hands, { ...o, dm: undefined }), null);
});
