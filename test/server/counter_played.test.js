// A counter's trade priced by the server, played: a character at an armorer's and a smith's counter, its home and a
// real stock beside it, as a PTR runs them (tools/lib/redHome.mjs). An honest buyer pays the price the server
// names, the one its trade window shows at the terms the roll handed it; a seller is paid it. A page that says a
// piece cost one gold is charged the server's price, one that sells above it is paid the server's, and one short of
// gold takes nothing. Without the stock's law `buys` and `sales`, the old floor and the page's sum stand.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;

const ARMORER = 'interior:m4646.7';
const SMITH = `interior:m233992630.${266 + 3 * 0x1000000}`;

/** The realm, the page's own price model and the names a scenario reads, loaded once the process is set as a PTR. */
async function load() {
  const { ptrProcess } = await import('../../tools/redteam.mjs');
  ptrProcess();
  const red = await import('../../tools/lib/redHome.mjs');
  const { counterPriceOf, COUNTER_QUALITY_MID, COUNTER_INDEX_MID } = await import('../../src/systems/counterPrice.js');
  const { stacks } = await import('../../src/net/realm/pieceBook.js');
  const { itemWorth } = await import('../../src/systems/item/itemLaw.js');
  const { SKILLS } = await import('../../src/systems/skills.js');
  const { BUILDING_TYPES } = await import('../../src/world/buildingNames.js');
  const { setStockHome, stockLeft, stockEnter, stockMount, stockFor } = await import('../../src/systems/stockLists.js');
  /** The trade window's price for `it` at the roll's terms, with the character's own haggle. */
  const windowPrice = (/** @type {any} */ x, /** @type {any} */ it, /** @type {any} */ r, mode = 'Buy') =>
    counterPriceOf(/** @type {any} */ (mode), it, {
      quality: r?.qy ?? COUNTER_QUALITY_MID,
      priceAdjustment: r?.pa ?? COUNTER_INDEX_MID,
      mercantile: x.save().skills?.[SKILLS.Mercantile] ?? 0,
      personality: x.save().stats?.personality ?? 50,
    });
  return { red, windowPrice, stacks, itemWorth, BUILDING_TYPES, setStockHome, stockLeft, stockEnter, stockMount, stockFor };
}

/** The armorer's first single piece, off the roll the page asks as it walks in. */
async function shelfPiece(/** @type {any} */ x, /** @type {any} */ L) {
  await x.seat(ARMORER);
  const r = await x.roll([{ k: 'shelf', i: 1, bt: L.BUILDING_TYPES.Armorer }]);
  return { r, piece: (r?.ls?.[0] ?? []).find((/** @type {any} */ it) => !L.stacks(it)) ?? null };
}
/** What the save says of the piece the home accepted, as the page writes it next. */
const withPiece = (/** @type {any} */ x, /** @type {any} */ piece, /** @type {string | undefined} */ uid) => [...x.items(), { ...piece, counterBought: true, ...(uid ? { uid } : {}) }];

test('a shelf\'s piece costs what the server prices it at for this character: an honest buyer pays the window\'s price, a page that says it cost one gold is charged it, and one short of gold takes nothing', { skip, timeout: 120_000 }, async () => {
  const L = await load();
  const realm = await L.red.openRealm({ arena2: /** @type {string} */ (ARENA2), settings: { ...L.red.PTR, stockLaw: 'buys,sales' } });
  try {
    const x = await realm.character({ gold: 100_000 });
    const { r, piece } = await shelfPiece(x, L);
    assert.ok(piece, 'the armorer holds a single piece (guard)');
    assert.ok(Number.isSafeInteger(r.qy) && Number.isSafeInteger(r.pa), 'the roll hands the page the counter\'s terms');
    const price = L.windowPrice(x, piece, r);
    assert.ok(price > 1, 'a price past one gold (guard)');
    // the honest buyer: its window priced the piece at the terms, and it says what it paid
    const before = x.held();
    const a = await x.pack({ as: [{ i: x.nextId(), k: 'find', it: { ...piece, counterBought: true, counterPaid: price }, at: 'shelf:1', pay: price }] });
    assert.equal(a.rs[0].cost, price, 'charged the window\'s price');
    await x.checkpoint({ items: withPiece(x, piece, a.rs[0].uid), goldPieces: before.gold - price });
    assert.equal(x.held().gold, before.gold - price, 'and keeps the piece for it');
    // the cheat: the same shelf's next piece "for one gold"
    const y = await realm.character({ gold: 100_000 });
    const s = await shelfPiece(y, L);
    const ybefore = y.held();
    const b = await y.pack({ as: [{ i: y.nextId(), k: 'find', it: { ...s.piece, counterBought: true, counterPaid: 1 }, at: 'shelf:1', pay: 1 }] });
    assert.equal(b.rs[0].cost, L.windowPrice(y, s.piece, s.r), 'one gold said: the server\'s price charged');
    await y.checkpoint({ items: withPiece(y, s.piece, b.rs[0].uid), goldPieces: ybefore.gold - 1 });
    assert.equal(y.held().gold, ybefore.gold - b.rs[0].cost, 'the purse falls by the server\'s price');
    // short of gold: nothing is taken
    const z = await realm.character({ gold: 1 });
    const t = await shelfPiece(z, L);
    const c = await z.pack({ as: [{ i: z.nextId(), k: 'find', it: { ...t.piece, counterBought: true, counterPaid: 1 }, at: 'shelf:1', pay: 1 }] });
    assert.ok(c.rs[0].no, 'no piece for one gold held');
  } finally {
    realm.release();
  }
});

test('a sold piece is paid what the server prices it at: an honest seller its window\'s price, a page that claims its whole worth the server\'s price alone', { skip, timeout: 120_000 }, async () => {
  const L = await load();
  const realm = await L.red.openRealm({ arena2: /** @type {string} */ (ARENA2), settings: { ...L.red.PTR, stockLaw: 'buys,sales' } });
  try {
    for (const greedy of [false, true]) {
      const x = await realm.character({ gold: 1000 });
      await x.seat(SMITH);
      const it = x.items().find((/** @type {any} */ p) => p.group === 'Weapons' && !L.stacks(p));
      const price = L.windowPrice(x, it, null, 'Sell');
      assert.ok(price > 0 && price < L.itemWorth(it), 'a counter pays less than the worth (guard)');
      const asked = greedy ? L.itemWorth(it) : price;
      const before = x.held();
      // the greedy page claims first, as a page's claim goes before its pieces are told: answered at once, paid
      // nothing, with the mark that takes the page's own count off
      const early = greedy ? await x.gain([{ k: 'sale', c: asked }]) : null;
      if (early) assert.deepEqual([early.rs[0].c, early.rs[0].pv, early.rs[0].why ?? null], [0, 1, null], 'no wait: answered at once');
      if (early) assert.equal(x.held().gold, before.gold, 'and nothing is paid on a claim');
      await x.pack({ of: [{ uid: it.uid, sold: 1 }] });
      assert.equal(x.held().gold, before.gold + price, 'paid as its pieces are taken, the counter\'s price');
      const g = early ?? (await x.gain([{ k: 'sale', c: asked }]));
      assert.deepEqual([g.rs[0].c, g.rs[0].pv, g.rs[0].why ?? null], [0, 1, null], 'the claim pays nothing more, and never waits');
      assert.equal(x.held().gold, before.gold + price, greedy ? 'past the price: paid the price' : 'the window\'s price, paid once');
      await x.checkpoint({ items: x.items().filter((/** @type {any} */ p) => p.uid !== it.uid), goldPieces: before.gold + asked });
      assert.equal(x.held().gold, before.gold + price, 'the purse ends at the server\'s price');
    }
  } finally {
    realm.release();
  }
});

test('without the law the counter stands as it did: the floor and the page\'s sum (the switch is off by default)', { skip, timeout: 120_000 }, async () => {
  const L = await load();
  const { stockLaw: _law, ...was } = L.red.PTR;
  const realm = await L.red.openRealm({ arena2: /** @type {string} */ (ARENA2), settings: /** @type {any} */ (was) });
  try {
    const y = await realm.character({ gold: 100_000 });
    const s = await shelfPiece(y, L);
    assert.equal(s.r.qy, undefined, 'no terms told');
    const b = await y.pack({ as: [{ i: y.nextId(), k: 'find', it: { ...s.piece, counterBought: true, counterPaid: 1 }, at: 'shelf:1', pay: 1 }] });
    assert.ok(b.rs[0].cost < L.windowPrice(y, s.piece, null), 'the floor alone');
  } finally {
    realm.release();
  }
});

test('the page lays the server\'s terms on the building it trades in, so its window prices at them', { skip }, async () => {
  const L = await load();
  const building = { buildingType: L.BUILDING_TYPES.Armorer, quality: 17, regionIndex: 17 };
  const session = { roll: async () => ({ ok: true, seat: ARMORER, ls: [[]], qy: 12, pa: 940 }) };
  L.setStockHome(session, { gender: 'male' }, { later: (fn) => fn() });
  try {
    L.stockEnter(ARMORER, building);
    L.stockMount({ shelves: [{}] }, { shop: true });
    L.stockFor({ k: 'shelf', i: 0 });
    await new Promise((r) => setImmediate(r));
    assert.deepEqual([building.quality, /** @type {any} */ (building).priceIndex], [12, 940]);
  } finally {
    L.stockLeft(session);
  }
});

test('the stock prices a sale at the newest shelf\'s terms and the haggle the home names, and answers no shape a home never sends', { skip }, async () => {
  const { salePrices, termsAt } = await import('../../game-server/src/stockSale.js');
  const { counterPriceOf, COUNTER_QUALITY_MID, COUNTER_INDEX_MID } = await import('../../src/systems/counterPrice.js');
  const { createWeapon } = await import('../../src/combat/enemyEquipment.js');
  const { WEAPONS } = await import('../../src/characters/weapons.js');
  const it = createWeapon(WEAPONS.Longsword, 3, () => 0.5);
  const lists = new Map([
    ['old', { day: 4, entry: { terms: [6, 900] } }],
    ['new', { day: 5, entry: { terms: [14, 1100] } }],
    ['bare', { day: 6, entry: {} }],
  ]);
  assert.deepEqual(termsAt(lists), [14, 1100], 'the newest list that names terms');
  assert.deepEqual(termsAt(new Map()), [COUNTER_QUALITY_MID, COUNTER_INDEX_MID], 'the middle ones where none came');
  const at = (/** @type {number} */ mercantile) => counterPriceOf('Sell', it, { quality: 14, priceAdjustment: 1100, mercantile, personality: 60 });
  assert.notEqual(at(90), at(5), 'a haggle moves the price (guard)');
  assert.deepEqual(salePrices({ sell: [it, it], hg: [90, 60] }, lists), [at(90), at(90)]);
  assert.equal(salePrices({ sell: [it], hg: [90] }, lists), null, 'no haggle');
  assert.equal(salePrices({ sell: [], hg: [90, 60] }, lists), null, 'nothing sold');
  assert.equal(salePrices({ sell: Array(25).fill(it), hg: [90, 60] }, lists), null, 'past an ask\'s most');
  assert.equal(salePrices({ sell: [7], hg: [90, 60] }, lists), null, 'not a piece');
});

test('the page\'s session hands its trade window the server\'s terms: an honest buy and sale at them are charged and paid what the window showed', { skip, timeout: 120_000 }, async () => {
  const L = await load();
  const { rollAnswer } = await import('../../src/systems/realmHome.js');
  const { counterPriceOf } = await import('../../src/systems/counterPrice.js');
  const { SKILLS } = await import('../../src/systems/skills.js');
  const realm = await L.red.openRealm({ arena2: /** @type {string} */ (ARENA2), settings: { ...L.red.PTR, stockLaw: 'buys,sales' } });
  /** The page walks into `seat`: the stock asks its shelves through a session that reads the home's real frames as
   *  the page's does, and lays the terms on a building whose own guess is far from any the server names. */
  const walkIn = async (/** @type {any} */ x, /** @type {string} */ seat, /** @type {number} */ bt) => {
    await x.seat(seat);
    const building = /** @type {any} */ ({ buildingType: bt, quality: 1, regionIndex: 17 });
    /** @type {any} */ let r = null;
    const session = { roll: async (/** @type {any[]} */ s) => (r = rollAnswer(await x.roll(s))) };
    L.setStockHome(session, { gender: 'male' }, { later: (/** @type {() => void} */ fn) => fn() });
    try {
      L.stockEnter(seat, building);
      L.stockMount({ shelves: [{}, {}] }, { shop: true });
      for (let i = 0; i < 200 && !r; i++) await new Promise((ok) => setTimeout(ok, 10));
      await new Promise((ok) => setImmediate(ok));
    } finally {
      L.stockLeft(session);
    }
    assert.ok(r?.ok && Number.isSafeInteger(r.qy) && Number.isSafeInteger(r.pa), 'the session hands the terms on');
    assert.deepEqual([building.quality, building.priceIndex], [r.qy, r.pa], 'laid on the building the window prices at');
    return { building, r };
  };
  /** The trade window's price, read off the building as the window reads it, with the character's own haggle. */
  const shown = (/** @type {any} */ x, /** @type {any} */ b, /** @type {any} */ it, /** @type {'Buy' | 'Sell'} */ mode) =>
    counterPriceOf(mode, it, { quality: b.quality, priceAdjustment: b.priceIndex, mercantile: x.save().skills?.[SKILLS.Mercantile] ?? 0, personality: x.save().stats?.personality ?? 50 });
  try {
    const x = await realm.character({ gold: 100_000 });
    const { building, r } = await walkIn(x, ARMORER, L.BUILDING_TYPES.Armorer);
    const piece = (r.ls[1] ?? []).find((/** @type {any} */ it) => !L.stacks(it));
    assert.ok(piece, 'the armorer holds a single piece (guard)');
    const price = shown(x, building, piece, 'Buy');
    assert.notEqual(price, shown(x, { quality: 1, priceIndex: building.priceIndex }, piece, 'Buy'), 'the page\'s own guess would show another price (guard)');
    const before = x.held();
    const a = await x.pack({ as: [{ i: x.nextId(), k: 'find', it: { ...piece, counterBought: true, counterPaid: price }, at: 'shelf:1', pay: price }] });
    assert.equal(a.rs[0].cost, price, 'charged what the window showed');
    await x.checkpoint({ items: withPiece(x, piece, a.rs[0].uid), goldPieces: before.gold - price });
    assert.equal(x.held().gold, before.gold - price);
    const y = await realm.character({ gold: 1000 });
    const smith = await walkIn(y, SMITH, L.BUILDING_TYPES.WeaponSmith);
    const it = y.items().find((/** @type {any} */ p) => p.group === 'Weapons' && !L.stacks(p));
    const paid = shown(y, smith.building, it, 'Sell');
    assert.ok(paid > 0, 'a counter pays for the piece (guard)');
    const had = y.held();
    await y.pack({ of: [{ uid: it.uid, sold: 1 }] });
    assert.equal(y.held().gold, had.gold + paid, 'paid what the window showed, as its pieces are taken');
    const g = await y.gain([{ k: 'sale', c: paid }]);
    assert.deepEqual([g.rs[0].c, g.rs[0].pv], [0, 1], 'and its claim is answered at once');
    await y.checkpoint({ items: y.items().filter((/** @type {any} */ p) => p.uid !== it.uid), goldPieces: had.gold + paid });
    assert.equal(y.held().gold, had.gold + paid);
  } finally {
    realm.release();
  }
});
