// A piece's power and its first marks at the arrival doors, where the homes hold the rules (claims on): what arrives
// is laid in the save as the server made it (server/src/homeServedArrivals.js). A shop's plain potions stay plain, a
// grant is laid as the game server granted it (before the page's pack asks, too), a hand-over is laid as the giver's
// home held it, a receipt's roll as it rolled, and a quest's piece as the judge minted it: what is known of a piece
// and its wear at its arrival are the server's. Over the real homes, the real stock and its roll.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { STOCK_PATH } from '../../src/net/realm/stockBook.js';
import { stacks, stackKeyOf } from '../../src/net/realm/pieceBook.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { POTION_RECIPES, potionRecipeKey } from '../../src/systems/potionRecipes.js';
import { TEMPLATES } from '../../src/systems/item/itemKinds.js';
import { spoilTaken, spoilSlotsOf, spoilIdOf, spoilOpen } from '../../src/net/realm/spoilBook.js';
import { spoilBookSet, spoilBookHeld, spoilRecordsKept } from '../../server/src/homeSpoils.js';
import { questBookOf, questTaken, questKeyOf } from '../../src/net/realm/questBook.js';
import { questArrivals, questPrints } from '../../server/src/homeQuests.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const P = 'aabbccddeeff0011';
const ROOM = 'interior:m4326545.66833';
const HEALING = potionRecipeKey(POTION_RECIPES.find((r) => r.name === 'healing').ingredients);
const potions = (/** @type {number} */ n, more = {}) => ({ group: 'UselessItems1', templateIndex: TEMPLATES.Glass_Bottle, stackCount: n, potionRecipeKey: HEALING, value: 50, ...more });
const sword = (/** @type {string} */ uid, more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 4, currentCondition: 100, maxCondition: 100, stackCount: 1, uid, ...more });
/** Of `save`'s stacks of the healing potion, how many of each Potent share. @param {any} save */
const shares = (save) => {
  /** @type {Record<string, number>} */
  const out = {};
  for (const it of save.items ?? []) if (it?.potionRecipeKey === HEALING) out[it.potent ?? 0] = (out[it.potent ?? 0] ?? 0) + (it.stackCount ?? 1);
  return out;
};
const potentFlags = (/** @type {any} */ flags) => Object.keys(flags ?? {}).filter((k) => k.includes('stack-power') || k.includes('arrival'));

/** A home over the real stock. */
async function stocked(items = /** @type {any[]} */ ([])) {
  const A = await standHome('on', { items, goldPieces: 100_000 });
  const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))) });
  A.env.GS_JUDGE_KEY = 'k'.repeat(32);
  A.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      if (!req.url.endsWith(STOCK_PATH)) return new Response('{}', { status: 503 });
      const a = await stock.ask(await req.json());
      return new Response(JSON.stringify(a.body), { status: a.status });
    },
  };
  return A;
}

/** A shelf of building type `bt` that holds a piece `pick` finds, in a seat the home sits in. @param {any} A @param {number} bt @param {(it: any) => boolean} pick */
async function shelfWith(A, bt, pick) {
  for (let n = 1; n <= 120; n++) {
    const seat = `interior:m4747.${n}`;
    await A.home._seat(seat, true);
    await A.send({ t: 'roll', q: 9000 + n, s: [0, 1, 2].map((i) => ({ k: 'shelf', i, bt })) });
    for (const [i, list] of (A.ws.last('rolled').ls ?? []).entries()) {
      const it = (list ?? []).find(pick);
      if (it) return { i, it };
    }
    await A.home._seat(seat, false);
  }
  throw new Error('no shelf holds the piece today');
}

test('arrival power, stock: plain potions bought are kept plain; the same bought as Potent and dearer are laid as the shelf rolled them', async () => {
  const isPotion = (/** @type {any} */ it) => stacks(it) && it.templateIndex === TEMPLATES.Glass_Bottle && !it.potent && countOf(it) >= 2;
  const countOf = (/** @type {any} */ it) => it.stackCount ?? 1;
  // honest: two of them, as the shelf shows them
  const A = await stocked();
  const { i, it } = await shelfWith(A, BUILDING_TYPES.Alchemist, isPotion);
  await A.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: { ...it, stackCount: 1, counterBought: true }, n: 2, at: `shelf:${i}` }] });
  assert.equal(A.ws.last('packed').rs[0].no, undefined, JSON.stringify(A.ws.last('packed').rs));
  const mine = A.kept().items.filter((/** @type {any} */ x) => stackKeyOf(x) === stackKeyOf(it));
  assert.deepEqual(mine.map((/** @type {any} */ x) => [x.stackCount, x.potent ?? 0, x.value]), [[2, 0, it.value]], 'kept as rolled');
  const after = await A.checkpoint({ ...A.kept() });
  assert.equal(after.items.filter((/** @type {any} */ x) => stackKeyOf(x) === stackKeyOf(it)).reduce((n, /** @type {any} */ x) => n + x.stackCount, 0), 2);
  assert.deepEqual(potentFlags(A.home.held.flags), [], 'no rule spoke');
  // cheat: the same two told as Potent, and worth more
  const B = await stocked();
  const shelf = await shelfWith(B, BUILDING_TYPES.Alchemist, (x) => stackKeyOf(x) === stackKeyOf(it) && isPotion(x));
  const forged = { ...shelf.it, stackCount: 1, potent: 25, value: (shelf.it.value ?? 1) * 9 };
  await B.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: forged, n: 2, at: `shelf:${shelf.i}` }] });
  const laid = B.kept().items.filter((/** @type {any} */ x) => stackKeyOf(x) === stackKeyOf(it));
  assert.deepEqual(laid.map((/** @type {any} */ x) => [x.stackCount, x.potent ?? 0, x.value]), [[2, 0, shelf.it.value]], 'laid as the shelf rolled them');
  // the page's checkpoint that holds them Potent is held to the plain ones
  const page = { ...B.kept(), items: [...B.kept().items.filter((/** @type {any} */ x) => stackKeyOf(x) !== stackKeyOf(it)), { ...forged, stackCount: 2 }] };
  const held = await B.checkpoint(page);
  assert.deepEqual(held.items.filter((/** @type {any} */ x) => stackKeyOf(x) === stackKeyOf(it)).map((/** @type {any} */ x) => [x.stackCount, x.potent ?? 0]), [[2, 0]]);
});

test('arrival power, stock: a piece bought is laid as the shelf rolled it, never known or mended on the page\'s word', async () => {
  const A = await stocked();
  const { i, it } = await shelfWith(A, BUILDING_TYPES.Armorer, (x) => !stacks(x));
  // honest: the page's own marks of the buy are kept, and the home tells nothing back
  await A.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: { ...it, counterBought: true }, at: `shelf:${i}` }] });
  const r = A.ws.last('packed').rs[0];
  assert.match(r.uid, /^[0-9a-f]{16}$/, JSON.stringify(r));
  assert.equal(r.it, undefined, 'nothing to tell');
  assert.equal(A.kept().items.find((/** @type {any} */ x) => x.uid === r.uid).counterBought, true);
  // cheat: a page that says the piece it bought came known
  const B = await stocked();
  const shelf = await shelfWith(B, BUILDING_TYPES.Armorer, (x) => !stacks(x) && x.isIdentified !== true);
  await B.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: { ...shelf.it, isIdentified: true }, at: `shelf:${shelf.i}` }] });
  const b = B.ws.last('packed').rs[0];
  assert.match(b.uid, /^[0-9a-f]{16}$/);
  assert.equal(B.kept().items.find((/** @type {any} */ x) => x.uid === b.uid).isIdentified === true, false, 'the save holds it as rolled');
  assert.deepEqual([b.it?.uid, b.it?.isIdentified], [b.uid, false], 'and the page is told so');
  assert.ok((B.home.held.flags ?? {})['item-arrival'] > 0);
});

test('arrival power, grant: a stack the game server granted is laid as granted, whether the page packs it or checkpoints it first', async () => {
  // the page checkpoints the granted potions as Potent before its pack asks for them
  const A = await standHome('on', { items: [], goldPieces: 100 });
  const ci = A.a.character;
  await A.home._events(P, [{ s: 1, ci, k: 'loot', gold: 0, item: potions(3) }]);
  const held = await A.checkpoint({ ...A.kept(), items: [potions(3, { potent: 25, value: 999 })] });
  assert.deepEqual(shares(held), { 0: 3 }, 'held to the plain ones the server granted');
  assert.equal(held.items.find((/** @type {any} */ x) => x.potionRecipeKey === HEALING).value, 50);
  // the page packs them as Potent: laid as granted
  const B = await standHome('on', { items: [], goldPieces: 100 });
  await B.home._events(P, [{ s: 1, ci: B.a.character, k: 'loot', gold: 0, item: potions(3) }]);
  await B.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: potions(1, { potent: 25 }), n: 3 }] });
  assert.equal(B.ws.last('packed').rs[0].no, undefined);
  assert.deepEqual(shares(B.kept()), { 0: 3 });
  // honest: Potent ones the server granted stay Potent
  const C = await standHome('on', { items: [], goldPieces: 100 });
  await C.home._events(P, [{ s: 1, ci: C.a.character, k: 'loot', gold: 0, item: potions(2, { potent: 25 }) }]);
  await C.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: potions(1, { potent: 25 }), n: 2 }] });
  assert.deepEqual(shares(C.kept()), { 25: 2 });
  assert.deepEqual(shares(await C.checkpoint({ ...C.kept() })), { 25: 2 });
});

test('arrival power, grant: a worn blade granted arrives at its wear and unknown, and the page is told so', async () => {
  const A = await standHome('on', { items: [], goldPieces: 100 });
  const blade = sword('ab'.repeat(8), { currentCondition: 40 });
  await A.home._events(P, [{ s: 1, ci: A.a.character, k: 'loot', gold: 0, item: blade }]);
  await A.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: { ...blade, currentCondition: 100, isIdentified: true } }] });
  const r = A.ws.last('packed').rs[0];
  assert.equal(r.has, true);
  assert.deepEqual([r.it?.currentCondition, r.it?.isIdentified], [40, false], 'told back as granted');
  assert.deepEqual(A.kept().items.filter((/** @type {any} */ x) => x.uid === blade.uid).map((/** @type {any} */ x) => x.currentCondition), [40]);
  // honest: the blade as granted tells nothing back
  const B = await standHome('on', { items: [], goldPieces: 100 });
  await B.home._events(P, [{ s: 1, ci: B.a.character, k: 'loot', gold: 0, item: blade }]);
  await B.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: blade }] });
  assert.equal(B.ws.last('packed').rs[0].it, undefined);
});

/** Two homes seated in one room, the giver holding `items`. @param {any[]} items */
async function two(items) {
  const A = await standHome('on', { items, goldPieces: 100 });
  const B = await standHome('on', { items: [], goldPieces: 10 }, { beside: A, name: 'Brenna' });
  await A.home._seat(ROOM, true);
  await B.home._seat(ROOM, true);
  return { A, B };
}

test('arrival power, hand-over: a Potent stack handed over is kept Potent; plain ones the taker\'s page calls Potent are laid plain', async () => {
  // honest
  const { A, B } = await two([potions(4, { potent: 25, value: 63 })]);
  const potent = A.kept().items.find((/** @type {any} */ x) => x.potionRecipeKey === HEALING);
  await A.send({ t: 'pack', q: 1, of: [{ key: stackKeyOf(potent), n: 4, it: potent }] });
  assert.equal(A.ws.last('packed').ok, true);
  await B.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'pile', from: A.a.character, it: { ...potent, stackCount: 1 }, n: 4 }] });
  assert.equal(B.ws.last('packed').rs[0].no, undefined, JSON.stringify(B.ws.last('packed').rs));
  assert.deepEqual(shares(B.kept()), { 25: 4 }, 'Potent as he held them');
  assert.deepEqual(shares(await B.checkpoint({ ...B.kept() })), { 25: 4 });
  // cheat: he puts down plain ones, and her page says they came Potent
  const two2 = await two([potions(4)]);
  const plain = two2.A.kept().items.find((/** @type {any} */ x) => x.potionRecipeKey === HEALING);
  await two2.A.send({ t: 'pack', q: 1, of: [{ key: stackKeyOf(plain), n: 4, it: plain }] });
  await two2.B.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'pile', from: two2.A.a.character, it: { ...plain, stackCount: 1, potent: 25, value: 63 }, n: 4 }] });
  assert.deepEqual(shares(two2.B.kept()), { 0: 4 }, 'laid as he held them');
  const page = { ...two2.B.kept(), items: [potions(4, { potent: 25, value: 63 })] };
  assert.deepEqual(shares(await two2.B.checkpoint(page)), { 0: 4 }, 'and held so');
});

test('arrival power, hand-over: a piece handed over is laid as the giver held it, never known on the taker\'s word', async () => {
  const blade = sword('cd'.repeat(8), { currentCondition: 55 });
  const { A, B } = await two([blade]);
  await A.send({ t: 'pack', q: 1, of: [{ uid: blade.uid }] });
  await B.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'pile', from: A.a.character, it: { ...blade, isIdentified: true, currentCondition: 100 } }] });
  const r = B.ws.last('packed').rs[0];
  assert.equal(r.uid, blade.uid, JSON.stringify(r));
  assert.deepEqual([r.it?.isIdentified, r.it?.currentCondition], [false, 55]);
  const laid = B.kept().items.find((/** @type {any} */ x) => x.uid === blade.uid);
  assert.deepEqual([laid.isIdentified === true, laid.currentCondition], [false, 55]);
});

test('arrival power, spoils: a receipt\'s potions arrive as rolled, and a piece of it at its rolled wear', async () => {
  const A = await standHome('on', { items: [], goldPieces: 100 });
  const blade = sword('ef'.repeat(8), { currentCondition: 30 });
  const list = [{ kind: 'item', item: potions(2) }, { kind: 'item', item: blade }];
  const id = spoilIdOf('gate', 'x.y.z');
  const nowS = Math.floor(Date.now() / 1000);
  spoilBookSet(A.home.held, spoilTaken(null, { id, until: nowS + 3600, level: 1, slots: spoilSlotsOf(list) }, nowS));
  const sb = spoilBookHeld(A.home.held);
  A.home._pieceBookSet(A.home.held, spoilRecordsKept(A.home._pieceBook(A.home.held), id, list, new Set([id]), spoilOpen(sb, id)[3]).book);
  await A.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: potions(1, { potent: 40, value: 70 }), n: 2 }, { i: U(2), k: 'find', it: { ...blade, uid: undefined, currentCondition: 100, isIdentified: true } }] });
  const rs = A.ws.last('packed').rs;
  assert.deepEqual(rs.map((/** @type {any} */ r) => r.no), [undefined, undefined], JSON.stringify(rs));
  assert.deepEqual(shares(A.kept()), { 0: 2 }, 'as the receipt rolled them');
  const piece = A.kept().items.find((/** @type {any} */ x) => x.uid === rs[1].uid);
  assert.deepEqual([piece.currentCondition, piece.isIdentified === true], [30, false]);
});

test('arrival power, quest: a piece arrives as the judge minted it: known as minted, at its wear', () => {
  const minted = sword('', { currentCondition: 80 });
  delete (/** @type {any} */ (minted)).uid;
  const book = questTaken(questBookOf({ sd: '0'.repeat(16), n: 0 }), { s: 'S0000001', n: 0, at: 0, prints: questPrints({ _blade_: minted }) });
  const page = { ...minted, isIdentified: true, currentCondition: 100, questKey: questKeyOf('S0000001', 0, '_blade_') };
  const q = questArrivals(book, [{ i: U(1), k: 'quest', it: page }], { log: false });
  assert.equal(q.proved.has(U(1)), true);
  assert.deepEqual([q.copies.get(U(1))?.isIdentified, q.copies.get(U(1))?.currentCondition], [false, 80]);
  // a mint that is known arrives known
  const known = questTaken(questBookOf({ sd: '0'.repeat(16), n: 0 }), { s: 'S0000001', n: 0, at: 0, prints: questPrints({ _blade_: { ...minted, isIdentified: true } }) });
  assert.equal(questArrivals(known, [{ i: U(1), k: 'quest', it: page }], { log: false }).copies.get(U(1))?.isIdentified, true);
});
