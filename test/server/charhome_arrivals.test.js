// What arrives in a pack is the record's at once (server/src/homeArrivals.js, characterHome.js `_pack`). A bow bought
// is the seat's to shoot on its next read, and a blade or a stack the game server granted is in the record under its
// id. The checkpoint that later carries them changes nothing. A piece bought and sold, or put down, before that
// checkpoint leaves cleanly. Through the real home, the real stock and the game server's own record reader.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { STOCK_PATH } from '../../src/net/realm/stockBook.js';
import { stackKeyOf, printOf } from '../../src/net/realm/pieceBook.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { recordStats } from '../../game-server/src/character.js';
import { shotBow } from '../../game-server/src/shots.js';
import { arrivalsLaid } from '../../server/src/homeArrivals.js';
import { POTION_RECIPES, potionRecipeKey } from '../../src/systems/potionRecipes.js';
import { TEMPLATES } from '../../src/systems/item/itemKinds.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const SEAT = { n: '0123456789abcdef', at: Date.now() };
const P = 'aabbccddeeff0011';
const isBow = (/** @type {any} */ it) => it?.group === 'Weapons' && (it.templateIndex === WEAPONS.Short_Bow || it.templateIndex === WEAPONS.Long_Bow);
const sword = (/** @type {string} */ uid, more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 4, currentCondition: 100, maxCondition: 100, stackCount: 1, uid, ...more });
/** A potion of healing, as a page holds a stack of them. */
const HEALING = potionRecipeKey(POTION_RECIPES.find((r) => r.name === 'healing').ingredients);
const potions = (/** @type {number} */ n) => ({ group: 'UselessItems1', templateIndex: TEMPLATES.Glass_Bottle, stackCount: n, potionRecipeKey: HEALING });
const itemFlags = (/** @type {any} */ flags) => Object.keys(flags ?? {}).filter((k) => k.startsWith('item-'));

/** A home over the real stock, its seat reading its record, and the record and the seat's sheet as the game server reads them. */
async function stood() {
  // a save as a page writes it, so the game server's reader takes it
  const entity = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  const A = await standHome('on', { ...snapshotPlayer(entity), items: [], goldPieces: 100_000 });
  const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))) });
  A.env.GS_JUDGE_KEY = 'k'.repeat(32);
  A.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      if (!req.url.endsWith(STOCK_PATH)) return new Response('{}', { status: 503 });
      const a = await stock.ask(await req.json());
      return new Response(JSON.stringify(a.body), { status: a.status });
    },
  };
  const player = A.home.held.player;
  await A.home._record(player, null, SEAT);
  const recordText = async () => /** @type {string} */ ((await A.home._record(player, null)).save);
  const record = async () => JSON.parse(await recordText());
  const sheet = async () => (await recordStats(await recordText())).sheet;
  let q = 0;
  const pack = async (/** @type {any} */ frame) => {
    await A.send({ t: 'pack', q: ++q, ...frame });
    return A.ws.last('packed');
  };
  return { A, player, record, sheet, pack, next: () => ++q };
}

/** A weaponsmith's shelf the home stocks today that holds a bow: the seat it stands in, the shelf and the bow. */
async function bowShelf(/** @type {any} */ A) {
  for (let n = 1; n <= 80; n++) {
    const seat = `interior:m4646.${n}`;
    await A.home._seat(seat, true);
    await A.send({ t: 'roll', q: 9000 + n, s: [0, 1, 2].map((i) => ({ k: 'shelf', i, bt: BUILDING_TYPES.WeaponSmith })) });
    const r = A.ws.last('rolled');
    for (const [i, list] of (r.ls ?? []).entries()) {
      const bow = list.find(isBow);
      if (bow) return { seat, i, bow };
    }
    await A.home._seat(seat, false);
  }
  throw new Error('no weaponsmith shelf holds a bow today');
}

test('arrivals: a bow bought is in the record at once under its id, the seat is asked to read it and shoots it, and the checkpoint that carries it changes nothing', async () => {
  const { A, record, sheet, pack } = await stood();
  const { i, bow } = await bowShelf(A);
  const named = /** @type {[number, number]} */ ([bow.templateIndex, bow.material ?? 0]);
  assert.equal(shotBow({ sheetFrom: 'record', sheet: await sheet() }, named), null, 'no bow before');
  const r = (await pack({ as: [{ i: U(1), k: 'find', it: { ...bow, counterBought: true, counterPaid: 50 }, at: `shelf:${i}`, pay: 50 }] })).rs[0];
  assert.match(r.uid, /^[0-9a-f]{16}$/, JSON.stringify(r));
  assert.ok(r.cost > 0, 'paid for');
  const held = (await record()).items.filter(isBow);
  assert.deepEqual(held.map((it) => it.uid), [r.uid], 'the record holds it, once, under the id the home gave it');
  assert.equal(held[0].equipSlot, undefined, 'worn by nothing');
  assert.equal(shotBow({ sheetFrom: 'record', sheet: await sheet() }, named)?.uid, r.uid, 'the seat shoots it on its next read');
  assert.equal((await A.home._events(P, [])).rr, SEAT.n, "the game server's next word is answered with the ask to read again");
  // the page's checkpoint, which holds the bow as the page wears it
  const page = { ...A.kept(), items: [...A.kept().items.filter((it) => !isBow(it)), { ...bow, counterBought: true, counterPaid: 50, uid: r.uid, equipSlot: 9 }] };
  const after = await A.checkpoint(page);
  assert.deepEqual(after.items.filter(isBow).map((it) => it.uid), [r.uid]);
  assert.deepEqual(itemFlags(A.home.held.flags), [], 'no rule spoke');
});

test('arrivals: a blade and a stack the game server granted are in the record at once, as the server granted them, and a checkpoint counts them once', async () => {
  const { A, record, pack } = await stood();
  const ci = A.a.character;
  const blade = sword('ab'.repeat(8));
  await A.home._events(P, [{ s: 1, ci, k: 'loot', gold: 0, item: blade }, { s: 2, ci, k: 'loot', gold: 0, item: potions(3) }]);
  // the page takes them in: the blade it says is of a better metal, and the stack it holds now
  const rs = (await pack({ as: [{ i: U(1), k: 'find', it: { ...blade, material: 9 } }, { i: U(2), k: 'find', it: potions(1), n: 3 }] })).rs;
  assert.deepEqual(rs.map((x) => x.no), [undefined, undefined], JSON.stringify(rs));
  const items = (await record()).items;
  assert.deepEqual(items.filter((it) => it.uid === blade.uid).map((it) => it.material), [4], "the server's blade, never the page's word on it");
  assert.equal(items.filter((it) => it.potionRecipeKey === HEALING).reduce((n, it) => n + it.stackCount, 0), 3);
  assert.equal(A.home.held.heldClock.pb?.sk?.[stackKeyOf(potions(1))], undefined, 'the room the stack took is given back');
  const after = await A.checkpoint({ ...A.kept(), items: [blade, potions(3)] });
  assert.deepEqual(after.items.map((it) => [it.uid ?? null, it.stackCount]), [[blade.uid, 1], [null, 3]]);
  assert.deepEqual(itemFlags(A.home.held.flags), [], 'no rule spoke');
  // and nothing more of the kind may rise past it
  await A.checkpoint({ ...A.kept(), items: [blade, potions(9)] });
  assert.equal(A.kept().items.find((it) => it.potionRecipeKey === HEALING).stackCount, 3);
});

test('arrivals: a piece bought then sold, or put down, before the checkpoint leaves the record cleanly, and one taken back is its own again', async () => {
  const { A, record, pack } = await stood();
  const { i, bow } = await bowShelf(A);
  const bought = (await pack({ as: [{ i: U(1), k: 'find', it: { ...bow, counterBought: true, counterPaid: 50 }, at: `shelf:${i}`, pay: 50 }] })).rs[0];
  assert.ok(bought.uid);
  await pack({ of: [{ uid: bought.uid, sold: 1 }] });
  assert.deepEqual((await record()).items.filter(isBow), [], 'sold: the record holds it no more');
  await A.checkpoint({ ...A.kept(), items: [] });
  assert.deepEqual(itemFlags(A.home.held.flags), []);
  assert.equal((A.home.held.heldClock.pb?.aw ?? []).length, 0, 'nothing left with no word');
  // a blade the server granted, put down for others, then taken back up
  const blade = sword('cd'.repeat(8));
  await A.home._events(P, [{ s: 1, ci: A.a.character, k: 'loot', gold: 0, item: blade }]);
  await pack({ as: [{ i: U(2), k: 'find', it: blade }] });
  assert.equal((await record()).items.filter((it) => it.uid === blade.uid).length, 1);
  await pack({ of: [{ uid: blade.uid }] });
  assert.equal((await record()).items.filter((it) => it.uid === blade.uid).length, 0, 'put down: out of the record');
  assert.equal((await pack({ as: [{ i: U(3), k: 'find', it: blade }] })).rs[0].has, true);
  assert.equal((await record()).items.filter((it) => it.uid === blade.uid).length, 1, 'taken back: in it again');
  await A.checkpoint({ ...A.kept(), items: [blade] });
  assert.deepEqual(A.kept().items.map((it) => it.uid), [blade.uid]);
  assert.deepEqual(itemFlags(A.home.held.flags), []);
});

test('arrivals: what goes in is only what the book recorded, a piece held or given away stays out, and a stack goes in within its room', () => {
  const save = JSON.stringify({ items: [sword('11'.repeat(8)), potions(2)] });
  const own = sword('22'.repeat(8));
  const kept = sword('11'.repeat(8));
  const away = sword('33'.repeat(8));
  const book = { ar: [[own.uid, printOf(own)], [kept.uid, printOf(kept)], [away.uid, printOf(away)]], gv: [away.uid], sk: { [stackKeyOf(potions(1))]: 5 } };
  assert.equal(arrivalsLaid(save, { ...book, ar: [] }, [{ a: { it: own }, uid: own.uid }], new Map()), null, 'nothing the book recorded');
  assert.equal(arrivalsLaid(save, book, [{ a: { it: { ...own, material: 9 } }, uid: own.uid }], new Map()), null, "the page's word on its power");
  const home = /** @type {any} */ (arrivalsLaid(save, book, [{ a: { it: { ...own, material: 9 } }, uid: own.uid }], new Map([[own.uid, { ...own, equipSlot: 3 }]])));
  assert.deepEqual(JSON.parse(home.save).items.at(-1), own, "the home's copy, worn by nothing");
  assert.equal(arrivalsLaid(save, book, [{ a: { it: kept }, uid: kept.uid }], new Map()), null, 'held already');
  assert.equal(arrivalsLaid(save, book, [{ a: { it: away }, uid: away.uid }], new Map()), null, 'given away');
  // a stack goes in only as the server's records: with none, nothing does, and its room stands
  assert.equal(arrivalsLaid(save, book, [{ a: { it: potions(1), n: 4 }, uid: null }], new Map()), null, 'no record of the stack');
  const rec = (/** @type {any} */ _a, /** @type {string} */ _k, /** @type {number} */ n) => [{ it: potions(1), n }];
  // the page holds four of the kind and the save two: two go in, of the five the room allows
  const laid = /** @type {any} */ (arrivalsLaid(save, book, [{ a: { it: potions(1), n: 4 }, uid: null }], new Map(), rec));
  assert.equal(JSON.parse(laid.save).items.filter((/** @type {any} */ it) => it.potionRecipeKey === HEALING).reduce((/** @type {number} */ n, /** @type {any} */ it) => n + it.stackCount, 0), 4);
  assert.equal(laid.book?.sk?.[stackKeyOf(potions(1))], 3, 'the room they took is given back');
  // and never past the room
  const most = /** @type {any} */ (arrivalsLaid(save, book, [{ a: { it: potions(1), n: 20 }, uid: null }], new Map(), rec));
  assert.equal(JSON.parse(most.save).items.filter((/** @type {any} */ it) => it.potionRecipeKey === HEALING).reduce((/** @type {number} */ n, /** @type {any} */ it) => n + it.stackCount, 0), 7);
  assert.equal(most.book?.sk, undefined);
});
