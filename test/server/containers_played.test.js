// A scene's own containers played through, with the home's claims held: a tavern's treasure pile, a camp's pile on
// the road and a rite's chest. The page's own modules ask a real home, the home asks the real stock, and the stock
// rolls each list with the game's own chain. An honest player keeps what the server rolled, its coin too; a page
// that takes a piece or a coin no roll made, takes twice, or takes from afar is refused.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { seedInteriorTreasure } from '../../src/scenes/interiorContext.js';
import { setStockHome, stockLeft, stockOriginOf, stockPile } from '../../src/systems/stockLists.js';
import { setGainHome, gainLeft } from '../../src/systems/gainGate.js';
import { applyTransfer, planTake } from '../../src/systems/item/itemTransfer.js';
import { takeOneInto, isGoldPieces } from '../../src/systems/inventory.js';
import { stacks, countOf, printOf } from '../../src/net/realm/pieceBook.js';
import { STOCK_PATH } from '../../src/net/realm/stockBook.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody, stockNowhere } from '../../game-server/src/stockRolls.js';
import { stockReady } from '../../game-server/src/lootRolls.js';
import { judgePlacesSetup } from '../../game-server/src/judgePlaces.js';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { interiorLevel } from '../../game-server/src/interiors.js';
import { stockPlaceOf } from '../../game-server/src/stockPlaces.js';
import { THIEVES_GUILD_FACTION_ID } from '../../src/systems/crimeGuilds.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { STOCK_LEFT_MS } from '../../server/src/homeLeftRooms.js';
import { gateAt, gateTimes } from '../../src/net/gate/gateLaw.js';
import { standHome } from '../homeHarness.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
/** A tavern of the Bay whose files stand one treasure marker, in a town (location type 0). */
const TAVERN = 'interior:m106241831.132619';
/** A house in the same town that the files give a treasure marker: no tavern and no hall. */
const OTHER = 'interior:m106241831.773';
const OTHER_TYPE = BUILDING_TYPES.House2;
const CELL = 'world:10,20';
const FAR_CELL = 'world:40,20';
/** The Bay's breach on a fixed day, and a moment its rite's circle stands: a rite's chest is asked by its breach. */
const BREACH = gateAt(Date.UTC(2026, 11, 6), 0).day;
const BREACH_AT = gateTimes(BREACH).omenAt + 60_000;
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
if (!skip) {
  await stockReady({ arena2: ARENA2 });
  judgePlacesSetup({ arena2: ARENA2 });
  // the server reads a building's files as a character enters it
  for (const at of [TAVERN, OTHER]) await interiorLevel(loadGameFiles(ARENA2), at, new URL('../../', import.meta.url));
}

/** A character whose home asks a real stock on `clock`, seated at `seat`, and the page's session to that home. */
async function seated(claims, seat, { law = null, gold = 100, clock = Date.now } = {}) {
  const H = await standHome(claims, { items: [], goldPieces: gold });
  const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))), clock });
  H.env.GS_JUDGE_KEY = 'k'.repeat(32);
  if (law) H.env.STOCK_LAW = law;
  H.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      if (!req.url.endsWith(STOCK_PATH)) return new Response('{}', { status: 503 });
      const a = await stock.ask(await req.json());
      return new Response(JSON.stringify(a.body), { status: a.status });
    },
  };
  if (seat) await H.home._seat(seat, true);
  let q = 0;
  /** @type {any[]} */
  const claims_ = [];
  const session = {
    roll: async (/** @type {any[]} */ s, /** @type {string} */ g) => {
      await H.send({ t: 'roll', q: ++q, s, g });
      return H.ws.last('rolled');
    },
    gain: async (/** @type {any[]} */ cs, /** @type {number} */ sp) => {
      claims_.push(...cs);
      await H.send({ t: 'gain', q: ++q, cs, ...(sp > 0 ? { sp } : {}) });
      return H.ws.last('gained');
    },
  };
  const entity = { gender: 'male', level: 5, goldPieces: gold, items: [] };
  const gained = async (/** @type {any[]} */ cs) => {
    await H.send({ t: 'gain', q: ++q, cs });
    return H.ws.last('gained');
  };
  const packed = async (/** @type {any[]} */ as) => {
    await H.send({ t: 'pack', q: ++q, as });
    return H.ws.last('packed');
  };
  return { H, session, entity, claims: claims_, gained, packed, coin: () => H.home.held.owned.pc };
}
/** A dropped-loot pool as a host's, holding what is seeded. */
const pool = () => {
  /** @type {any[]} */
  const piles = [];
  return {
    _piles: piles,
    containerSeeded: (/** @type {string} */ key) => piles.some((p) => p.containerKey === key),
    seedPile: (/** @type {any[]} */ items, /** @type {any} */ pos, /** @type {any} */ _icon, /** @type {string} */ key) => {
      const p = { items, pos, containerKey: key, container: true };
      piles.push(p);
      return p;
    },
  };
};
/** An arrival of `it` as the pack watch tells it, the list it came off named. */
const arrival = (/** @type {number} */ i, /** @type {any} */ it, at = stockOriginOf(it)) => ({
  i: U(i),
  k: 'find',
  it: { ...it },
  ...(at ? { at } : {}),
  ...(stacks(it) ? { n: countOf(it) } : {}),
});
const proved = (/** @type {any} */ r) => !r.no && (/^[0-9a-f]{16}$/.test(r.uid ?? '') || Number.isSafeInteger(r.most));
/** A piece `list` holds one of: a stack, or a twin, is still there to give after one is taken. @param {any[]} list */
const lonePiece = (list) => list.find((it) => !isGoldPieces(it) && !stacks(it) && list.filter((o) => printOf(o) === printOf(it)).length === 1);
/** A character at the tavern whose own pile, rolled as asked `q`, passes `fit`: each character's pile is its own roll. */
async function rolledAtTavern(/** @type {(list: any[]) => boolean} */ fit, /** @type {number} */ q) {
  let A = null;
  let list = [];
  for (let tries = 0; tries < 12 && !(A && fit(list)); tries++) {
    A = await seated('on', TAVERN);
    await A.H.send({ t: 'roll', q, s: [{ k: 'treasure', i: 0, bt: BUILDING_TYPES.Tavern }] });
    list = A.H.ws.last('rolled').ls[0] ?? [];
  }
  return { A: /** @type {any} */ (A), list };
}

test('a tavern\'s treasure pile: the files stand its marker, and the page shows the server\'s own roll for this character', { skip }, async () => {
  assert.deepEqual(stockPlaceOf(TAVERN), { shelves: 0, cupboards: 1, treasures: 1 }, 'the files hold one treasure marker (guard)');
  const { H, session, entity } = await seated('on', TAVERN);
  setStockHome(session, entity, { later: (fn) => fn() });
  try {
    const P = pool();
    const [pile] = seedInteriorTreasure({ markers: [[0, 0, 0]], building: { buildingType: BUILDING_TYPES.Tavern }, locationType: 0, pool: P, level: 5, gender: 'male' });
    assert.deepEqual(pile.items, [], 'handed empty until the server says');
    await settle();
    const told = H.ws.last('rolled');
    assert.deepEqual(told.ls[0].map((it) => JSON.stringify(it)), pile.items.map((it) => JSON.stringify(it)), 'the pile is the server\'s list');
    assert.ok(pile.items.length > 0 && pile.items.every((it) => stockOriginOf(it) === 'treasure:0'), 'each piece names its list');
    // the same marker seeded again from the scene cache: brought to the server's list, not the cache's
    pile.items.splice(0, pile.items.length, { group: 'Weapons', templateIndex: 0, name: 'cached' });
    seedInteriorTreasure({ markers: [[0, 0, 0]], building: { buildingType: BUILDING_TYPES.Tavern }, locationType: 0, pool: P, level: 5, gender: 'male' });
    await settle();
    assert.deepEqual(pile.items.map((it) => JSON.stringify(it)), told.ls[0].map((it) => JSON.stringify(it)), 'the cache\'s word is replaced');
    // another character's pile at the same marker is another roll
    const B = await seated('on', TAVERN);
    await B.H.send({ t: 'roll', q: 1, s: [{ k: 'treasure', i: 0, bt: BUILDING_TYPES.Tavern }] });
    assert.notDeepEqual(B.H.ws.last('rolled').ls[0], told.ls[0]);
  } finally {
    stockLeft(session);
  }
});

test('a tavern\'s treasure pile: the honest take of a piece and of its coin is kept, and the cheats are refused', { skip }, async () => {
  // each character's pile is its own roll: a few characters, for one whose pile holds a lone piece and a coin
  let A = null, pile = null, piece = null, gold = null;
  for (let tries = 0; tries < 12 && !(piece && gold); tries++) {
    if (A) stockLeft(A.session);
    A = await seated('on', TAVERN, { law: 'takes' });
    setStockHome(A.session, A.entity, { later: (fn) => fn() });
    [pile] = seedInteriorTreasure({ markers: [[0, 0, 0]], building: { buildingType: BUILDING_TYPES.Tavern }, locationType: 0, pool: pool(), level: 5, gender: 'male' });
    await settle();
    piece = lonePiece(pile.items);
    gold = pile.items.find(isGoldPieces);
  }
  A = /** @type {any} */ (A);
  setGainHome(A.session, A.entity, { later: (fn) => fn() });
  try {
    assert.ok(piece && gold, 'a lone piece and a coin in the pile (guard)');
    // the piece taken into the pack: the stock gives it up, once
    const got = (await A.packed([arrival(1, piece)])).rs[0];
    assert.ok(proved(got), JSON.stringify(got));
    const twice = (await A.packed([arrival(2, piece)])).rs[0];
    assert.equal(twice.no, 'source', 'the same piece again: no roll left to give it');
    // the coin taken through the loot window's own gold arm: claimed by its list, paid what the stock gives
    const before = A.coin();
    const n = countOf(gold);
    // the whole handful: a page whose pack has the room for it
    applyTransfer(gold, { ...planTake(gold, { bag: A.entity.items, entity: A.entity }), amount: n }, pile.items, A.entity.items, { entity: A.entity, toPlayer: true });
    await settle();
    assert.deepEqual(A.claims.map((c) => [c.k, c.key, c.c]), [['stock', 'treasure:0', n]], 'claimed by the list it came off');
    assert.deepEqual(A.H.ws.last('gained').rs.map((r) => r.c), [n]);
    assert.equal(A.coin(), before + n, 'the home paid the coin the server rolled');
    // a changed page: the same coin claimed again, a coin off a marker the files do not hold, a bare take
    const again = await A.gained([{ i: U(10), k: 'stock', key: 'treasure:0', c: n }]);
    assert.deepEqual([again.rs[0].c, again.rs[0].why], [0, 'stock'], 'taken twice');
    const past = await A.gained([{ i: U(11), k: 'stock', key: 'treasure:5', c: 500 }]);
    assert.deepEqual([past.rs[0].c, past.rs[0].why], [0, 'stock'], 'a pile the tavern has not');
    const nameless = await A.gained([{ i: U(13), k: 'stock', key: 'treasure:99', c: 500 }]);
    assert.deepEqual([nameless.rs[0].c, nameless.rs[0].why], [0, 'stock'], 'a list no stock could name: nobody to prove it');
    const lines = [];
    const logWas = console.log;
    console.log = (l) => lines.push(String(l));
    let bare;
    try {
      bare = await A.gained([{ i: U(12), k: 'take', c: 500 }]);
    } finally {
      console.log = logWas;
    }
    assert.deepEqual([bare.rs[0].c, bare.rs[0].why], [0, 'proof'], 'coin off no list under the law');
    assert.ok(lines.some((l) => l.endsWith('paid 0: proof (take 500)')), 'and the log says the kind and the coin refused');
    assert.equal(A.coin(), before + n, 'nothing more paid');
    // a lawful piece no roll made, named as the pile's: the stock's refusal, not the item law's
    const forged = createWeapon(WEAPONS.Dagger, 0, () => 0.5);
    assert.ok(!pile.items.some((o) => printOf(o) === printOf(forged)), 'a piece the pile does not hold (guard)');
    assert.equal((await A.packed([arrival(3, forged, 'treasure:0')])).rs[0].no, 'source', 'a piece no roll made');
    // the same claim id asked again says what it paid, and pays no more
    const replay = await A.gained([{ ...A.claims[0] }]);
    assert.deepEqual([replay.rs[0].c, replay.rs[0].again, replay.rs[0].was], [0, true, n]);
    assert.equal(A.coin(), before + n);
  } finally {
    stockLeft(A.session);
    gainLeft(A.session);
  }
});

test('a tavern\'s treasure pile: a take from afar, a hall that stands none, and another\'s pile are refused', { skip }, async () => {
  const { A, list } = await rolledAtTavern((l) => !!lonePiece(l) && l.some(isGoldPieces), 50);
  const piece = lonePiece(list);
  assert.ok(piece, 'a lone piece and a coin in the pile (guard)');
  // he walks out to another building: a take made just before the door is still his, as a shelf's purchase is
  await A.H.home._seat(TAVERN, false);
  await A.H.home._seat(OTHER, true);
  assert.equal((await A.gained([{ i: U(19), k: 'stock', key: 'treasure:0', c: 1 }])).rs[0].c, 1, 'a coin taken at the door');
  // and past that moment, the pile's coin and piece are not his to take from there
  for (const k of A.H.home.leftRooms.keys()) A.H.home.leftRooms.set(k, Date.now() - STOCK_LEFT_MS - 1000);
  assert.equal((await A.gained([{ i: U(20), k: 'stock', key: 'treasure:0', c: 1 }])).rs[0].c, 0, 'coin from afar');
  assert.equal((await A.packed([arrival(21, piece, 'treasure:0')])).rs[0].no, 'source', 'a piece from afar');
  // a house that is no tavern and names no guild: no pile stands at its marker
  await A.H.send({ t: 'roll', q: 51, s: [{ k: 'treasure', i: 0, bt: BUILDING_TYPES.Tavern }, { k: 'treasure', i: 0, bt: OTHER_TYPE }] });
  assert.deepEqual(A.H.ws.last('rolled').ls, [[], []], 'the files say this is a house');
  // the rule itself: a house's marker stands no pile, a tavern's and a guild hall's do
  assert.equal(stockNowhere(OTHER, { k: 'treasure', i: 0, bt: OTHER_TYPE }, null), 'hall', 'a house');
  assert.equal(stockNowhere(TAVERN, { k: 'treasure', i: 0, bt: BUILDING_TYPES.Tavern }, null), null, 'a tavern');
  assert.equal(stockNowhere(OTHER, { k: 'treasure', i: 0, bt: OTHER_TYPE, f: THIEVES_GUILD_FACTION_ID }, null), null, 'a hall of the Thieves Guild');
  // a second character in the tavern cannot take the first one's pile
  const { A: B } = await rolledAtTavern((l) => l.some(isGoldPieces) && !l.some((o) => printOf(o) === printOf(piece)), 52);
  assert.equal((await B.gained([{ i: U(22), k: 'stock', key: 'treasure:0', c: 1 }])).rs[0].c, 1, 'her own pile has its own coin');
  assert.equal((await B.packed([arrival(23, piece, 'treasure:0')])).rs[0].no, 'source', 'his piece is not in her pile');
});

test('coin off a server list where the home only watches: paid as before, and a refusal counted', { skip }, async () => {
  const A = await seated('log', TAVERN, { law: 'takes' });
  const forged = await A.gained([{ i: U(30), k: 'stock', key: 'treasure:0', c: 1_000_000 }]);
  assert.equal(forged.rs[0].c, 1_000_000, 'log pays');
  assert.equal(A.H.home.held.flags['log-stock-coin'], 1, 'and counts the stock\'s word');
  const bare = await A.gained([{ i: U(31), k: 'take', c: 50 }]);
  assert.equal(bare.rs[0].c, 50);
  assert.equal(A.H.home.held.flags['log-no-proof'], 1, 'a bare take is counted under the law');
  // without the law, a bare take is the soft claim it was
  const C = await seated('on', TAVERN);
  const soft = await C.gained([{ i: U(32), k: 'take', c: 50 }]);
  assert.equal(soft.rs[0].c, 50, 'no law: the bare take stands as before');
});

test('a sea sale and a wager no server holds pay nothing under the law, and give the purse no room; the page\'s own stake comes back as its room', { skip }, async () => {
  const A = await seated('on', CELL, { law: 'sea,wagers', gold: 1000 });
  const r = await A.gained([{ i: U(35), k: 'sea', c: 50_000 }, { i: U(36), k: 'wager', c: 5_000 }]);
  assert.deepEqual(r.rs.map((x) => [x.c, x.why]), [[0, 'proof'], [0, 'proof']]);
  assert.equal(A.H.home.held.heldClock?.cb?.rf ?? 0, 0, 'no room for a checkpoint to settle');
  // the stake a table took out of the purse is room for it to come back
  await A.H.send({ t: 'gain', q: 90, cs: [], sp: 200 });
  assert.equal(A.H.home.held.heldClock.cb.rf, 200, 'the stake paid out is the purse\'s own room');
  // without the words a wager is the soft claim it was
  const B = await seated('on', CELL, { law: 'takes' });
  assert.equal((await B.gained([{ i: U(37), k: 'wager', c: 500 }])).rs[0].c, 500);
});

test('coin off a body\'s bulk take and a search\'s find is claimed by its list', { skip }, async () => {
  const A = await seated('on', CELL, { clock: () => BREACH_AT });
  setStockHome(A.session, A.entity, { later: (fn) => fn() });
  setGainHome(A.session, A.entity, { later: (fn) => fn() });
  try {
    const items = stockPile({ k: 'rite', i: 0, n: BREACH });
    await settle();
    const gold = items.find(isGoldPieces);
    assert.ok(gold, 'a rite chest holds its gold first (guard)');
    takeOneInto(A.entity, items, gold);
    await settle();
    assert.deepEqual(A.claims.map((c) => [c.k, c.key]), [['stock', 'rite:0']]);
    assert.equal(A.H.ws.last('gained').rs[0].c, countOf(gold));
  } finally {
    stockLeft(A.session);
    gainLeft(A.session);
  }
});

test('a rite\'s chest is one a breach for each character, wherever its circle stands, and none for a breach whose circle does not stand; a camp\'s pile is its marker\'s own', { skip }, async () => {
  const A = await seated('on', CELL, { clock: () => BREACH_AT });
  const chestOf = (/** @type {number} */ breach) => [{ k: 'rite', i: 0, n: breach }];
  await A.H.send({ t: 'roll', q: 60, s: chestOf(BREACH) });
  const chest = A.H.ws.last('rolled').ls[0];
  assert.ok(chest.length >= 3, 'gold and the reagents');
  const gold = chest.find(isGoldPieces);
  assert.ok((await A.gained([{ i: U(40), k: 'stock', key: 'rite:0', c: countOf(gold) }])).rs[0].c > 0);
  // the same breach asked from the next cell: the same chest, its gold already taken
  await A.H.home._seat(FAR_CELL, true);
  await A.H.send({ t: 'roll', q: 61, s: chestOf(BREACH) });
  assert.equal(A.H.ws.last('rolled').ls[0].some(isGoldPieces), false, 'one chest a breach, wherever it is opened');
  assert.equal((await A.gained([{ i: U(41), k: 'stock', key: 'rite:0', c: countOf(gold) }])).rs[0].c, 0, 'its gold taken once');
  // a page names the breach: one still to come stands no circle, and gets no chest
  await A.H.send({ t: 'roll', q: 63, s: chestOf(BREACH + 1) });
  assert.deepEqual(A.H.ws.last('rolled').ls, [null], 'no chest for a breach to come');
  // a rite stands on the road: no chest is asked in a building
  const B = await seated('on', TAVERN, { clock: () => BREACH_AT });
  await B.H.send({ t: 'roll', q: 1, s: chestOf(BREACH) });
  assert.deepEqual(B.H.ws.last('rolled').ls, [[]], 'asked anywhere: the newest seat is the tavern, and stands none');
  // a camp: each marker its own list, the same each time it is asked; a Bounty's doubles the matrix
  const marks = [3, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13];
  await A.H.send({ t: 'roll', q: 62, s: marks.map((i) => ({ k: 'camp', i })) });
  const camps = A.H.ws.last('rolled').ls;
  assert.deepEqual(camps[0], camps[1], 'the same marker, the same list');
  assert.ok(camps.slice(2).some((l) => JSON.stringify(l) !== JSON.stringify(camps[0])), 'another marker, another list');
  // a piece one camp holds alone, and a camp that holds none like it
  const k = camps.findIndex((l) => !!lonePiece(l));
  assert.ok(k >= 0, 'a piece in a camp (guard)');
  const piece = lonePiece(camps[k]);
  const other = camps.findIndex((l, n) => marks[n] !== marks[k] && !l.some((o) => printOf(o) === printOf(piece)));
  assert.ok(other >= 0, 'a camp without it (guard)');
  assert.equal((await A.packed([arrival(44, piece, `camp:${marks[other]}`)])).rs[0].no, 'source', 'never off another camp\'s list');
  assert.ok(proved((await A.packed([arrival(42, piece, `camp:${marks[k]}`)])).rs[0]), 'taken where the camp stands');
  assert.equal((await A.packed([arrival(43, piece, `camp:${marks[k]}`)])).rs[0].no, 'source', 'and once');
});
