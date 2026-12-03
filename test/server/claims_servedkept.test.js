// What the server made and a save does not hold yet is kept where the books are (server/src/homeServedArrivals.js,
// the piece book's `sr` and `pm`), so a home that starts again between the grant and the pack lays the same: a grant's
// stack, a stack or a piece put down for others, a receipt's roll. Where it holds no record, a stack goes in as nothing
// and a piece as the least, never as the page says. The records' bound lets no record go that a page can use: a grant
// past it is laid in the save at once. Honest and cheating bots, over the real homes.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../src/characters/weapons.js';
import { stackKeyOf, pieceBookOf, printOf } from '../../src/net/realm/pieceBook.js';
import { SERVED_KEPT_MAX } from '../../src/net/realm/pieceBookShape.js';
import { POTION_RECIPES, potionRecipeKey } from '../../src/systems/potionRecipes.js';
import { TEMPLATES } from '../../src/systems/item/itemKinds.js';
import { spoilTaken, spoilSlotsOf, spoilIdOf } from '../../src/net/realm/spoilBook.js';
import { spoilBookSet, spoilRolled } from '../../server/src/homeSpoils.js';
import { servedPut, servedTaken, provedKept, leastPiece, markedCopy, LEAST_WEAR } from '../../server/src/homeServedArrivals.js';
import { arrivalsLaid } from '../../server/src/homeArrivals.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const P = 'aabbccddeeff0011';
const ROOM = 'interior:m4326545.66833';
const recipe = (/** @type {string} */ name) => potionRecipeKey(/** @type {any} */ (POTION_RECIPES.find((r) => r.name === name)).ingredients);
const HEALING = recipe('healing');
const potions = (/** @type {number} */ n, more = {}) => ({ group: 'UselessItems1', templateIndex: TEMPLATES.Glass_Bottle, stackCount: n, potionRecipeKey: HEALING, value: 50, ...more });
const sword = (/** @type {string} */ uid, more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 4, currentCondition: 100, maxCondition: 100, stackCount: 1, uid, ...more });
/** Of `items`' healing potions, how many of each Potent share. @param {any[]} items */
const shares = (items) => {
  /** @type {Record<string, number>} */
  const out = {};
  for (const it of items ?? []) if (it?.potionRecipeKey === HEALING) out[it.potent ?? 0] = (out[it.potent ?? 0] ?? 0) + (it.stackCount ?? 1);
  return out;
};
const loot = (/** @type {any} */ A, /** @type {any[]} */ items, from = 1) => A.home._events(P, items.map((item, i) => ({ s: from + i, ci: A.a.character, k: 'loot', gold: 0, item })));

/** The home of `A` started again over its storage, and the page's frames to it. @param {any} A */
async function restarted(A) {
  const R = await A.restart();
  A.homes.set(A.a.character, R.home);
  let q = 7000;
  return {
    home: R.home,
    kept: () => JSON.parse(R.home.held.save),
    pack: async (/** @type {any} */ f) => {
      await A.send({ t: 'pack', q: ++q, ...f }, R.ws, R.home);
      return R.ws.last('packed');
    },
    checkpoint: (/** @type {any} */ page) => A.checkpoint(page, R.home.held.owned.tn, R.ws, R.home),
  };
}

test('served kept, grant: the home starts again between the grant and the pack; the Potent stack the server granted is laid Potent, plain ones a page calls Potent are laid plain', async () => {
  // honest: three Potent granted, the home restarts, the page packs them as they came
  const A = await standHome('on', { items: [], goldPieces: 100 });
  await loot(A, [potions(3, { potent: 25, value: 70 })]);
  const R = await restarted(A);
  const r = (await R.pack({ as: [{ i: U(1), k: 'find', it: potions(1, { potent: 25, value: 70 }), n: 3 }] })).rs[0];
  assert.equal(r.no, undefined, JSON.stringify(r));
  assert.deepEqual(shares(R.kept().items), { 25: 3 }, 'laid as the server granted them');
  assert.deepEqual(shares((await R.checkpoint(R.kept())).items), { 25: 3 }, 'and kept through the checkpoint');
  assert.equal(pieceBookOf(R.home._pieceBook(R.home.held))?.sr, undefined, 'the record went with the room it gave');
  // cheat: three plain granted, the home restarts, the page packs and checkpoints them as Potent
  const B = await standHome('on', { items: [], goldPieces: 100 });
  await loot(B, [potions(3)]);
  const S = await restarted(B);
  await S.pack({ as: [{ i: U(1), k: 'find', it: potions(1, { potent: 25, value: 450 }), n: 3 }] });
  assert.deepEqual(shares(S.kept().items), { 0: 3 }, 'laid as granted');
  assert.deepEqual(shares((await S.checkpoint({ ...S.kept(), items: [potions(3, { potent: 25, value: 450 })] })).items), { 0: 3 });
  // cheat: the page checkpoints them Potent before it packs, the home having started again
  const C = await standHome('on', { items: [], goldPieces: 100 });
  await loot(C, [potions(3)]);
  const T = await restarted(C);
  assert.deepEqual(shares((await T.checkpoint({ ...T.kept(), items: [potions(3, { potent: 25, value: 450 })] })).items), { 0: 3 }, 'held to the record');
  assert.equal(pieceBookOf(T.home._pieceBook(T.home.held))?.sr, undefined, 'the room the checkpoint used took its records');
  // and a later pack of the same three, Potent, finds no room and no record to lay
  await T.pack({ as: [{ i: U(2), k: 'find', it: potions(1, { potent: 25, value: 450 }), n: 6 }] });
  assert.deepEqual(shares(T.kept().items), { 0: 3 });
});

test('served kept, grant: a granted blade, the home started again, is laid at its wear and unknown: never known or mended on the page\'s word', async () => {
  const blade = sword('ab'.repeat(8), { currentCondition: 40 });
  // honest: packed as granted, nothing told back
  const A = await standHome('on', { items: [], goldPieces: 100 });
  await loot(A, [blade]);
  const R = await restarted(A);
  const r = (await R.pack({ as: [{ i: U(1), k: 'find', it: blade }] })).rs[0];
  assert.deepEqual([r.has, r.it], [true, undefined]);
  assert.deepEqual(R.kept().items.filter((/** @type {any} */ x) => x.uid === blade.uid).map((/** @type {any} */ x) => [x.currentCondition, x.isIdentified === true]), [[40, false]]);
  assert.equal(pieceBookOf(R.home._pieceBook(R.home.held))?.pm?.length, 1, 'its grant\'s marks wait for the checkpoint');
  await R.checkpoint(R.kept());
  assert.equal(pieceBookOf(R.home._pieceBook(R.home.held))?.pm, undefined, 'and go once the save holds it');
  // cheat: packed known and whole, then checkpointed so
  const B = await standHome('on', { items: [], goldPieces: 100 });
  await loot(B, [blade]);
  const S = await restarted(B);
  const s = (await S.pack({ as: [{ i: U(1), k: 'find', it: { ...blade, currentCondition: 100, isIdentified: true } }] })).rs[0];
  assert.deepEqual([s.it?.currentCondition, s.it?.isIdentified], [40, false], 'told back as granted');
  const laid = S.kept().items.find((/** @type {any} */ x) => x.uid === blade.uid);
  assert.deepEqual([laid.currentCondition, laid.isIdentified === true], [40, false]);
  // cheat: no pack at all, the page's checkpoint carrying it whole; whether it is known there is the known law's
  const C = await standHome('on', { items: [], goldPieces: 100 });
  await loot(C, [blade]);
  const T = await restarted(C);
  const kept = await T.checkpoint({ ...T.kept(), items: [{ ...blade, currentCondition: 100 }] });
  assert.deepEqual(kept.items.filter((/** @type {any} */ x) => x.uid === blade.uid).map((/** @type {any} */ x) => x.currentCondition), [40]);
});

/** Two homes seated in one room, the giver holding `items`. @param {any[]} items */
async function two(items) {
  const A = await standHome('on', { items, goldPieces: 100 });
  const B = await standHome('on', { items: [], goldPieces: 10 }, { beside: A, name: 'Brenna' });
  await A.home._seat(ROOM, true);
  await B.home._seat(ROOM, true);
  return { A, B };
}

test('served kept, hand-over: the giver\'s home starts again after the put-down; the taker gets the stack and the piece as the giver held them', async () => {
  const blade = sword('cd'.repeat(8), { currentCondition: 55 });
  const K = stackKeyOf(potions(1));
  // honest: four Potent and a worn blade put down, the giver's home restarts, the taker's page takes them as they lay
  const { A, B } = await two([potions(4, { potent: 25, value: 63 }), blade]);
  await A.send({ t: 'pack', q: 1, of: [{ key: K, n: 4 }, { uid: blade.uid }] });
  await restarted(A);
  await B.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'pile', from: A.a.character, it: potions(1, { potent: 25, value: 63 }), n: 4 }, { i: U(2), k: 'pile', from: A.a.character, it: blade }] });
  assert.deepEqual(B.ws.last('packed').rs.map((/** @type {any} */ r) => r.no), [undefined, undefined], JSON.stringify(B.ws.last('packed').rs));
  assert.deepEqual(shares(B.kept().items), { 25: 4 });
  assert.deepEqual(B.kept().items.filter((/** @type {any} */ x) => x.uid === blade.uid).map((/** @type {any} */ x) => [x.currentCondition, x.isIdentified === true]), [[55, false]]);
  // cheat: four plain and the worn blade, the taker's page calling them Potent, and known and whole
  const c = await two([potions(4), blade]);
  await c.A.send({ t: 'pack', q: 1, of: [{ key: K, n: 4 }, { uid: blade.uid }] });
  await restarted(c.A);
  await c.B.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'pile', from: c.A.a.character, it: potions(1, { potent: 25, value: 63 }), n: 4 }, { i: U(2), k: 'pile', from: c.A.a.character, it: { ...blade, currentCondition: 100, isIdentified: true } }] });
  assert.deepEqual(shares(c.B.kept().items), { 0: 4 }, 'plain, as the giver held them');
  const laid = c.B.kept().items.find((/** @type {any} */ x) => x.uid === blade.uid);
  assert.deepEqual([laid.currentCondition, laid.isIdentified === true], [55, false]);
  assert.deepEqual(shares((await c.B.checkpoint({ ...c.B.kept(), items: [...c.B.kept().items.filter((/** @type {any} */ x) => x.potionRecipeKey !== HEALING), potions(4, { potent: 25 })] })).items), { 0: 4 });
  // the giver's book holding no marks of the blade (past their bound): the taker gets the least, never the page's word
  const d = await two([blade]);
  await d.A.send({ t: 'pack', q: 1, of: [{ uid: blade.uid }] });
  const G = await restarted(d.A);
  G.home._pieceBookSet(G.home.held, pieceBookOf({ ...G.home._pieceBook(G.home.held), pm: [] }));
  await d.B.send({ t: 'pack', q: 1, as: [{ i: U(2), k: 'pile', from: d.A.a.character, it: { ...blade, currentCondition: 100, isIdentified: true } }] });
  const least = d.B.kept().items.filter((/** @type {any} */ x) => x.uid === blade.uid).map((/** @type {any} */ x) => [x.currentCondition, x.isIdentified === true]);
  assert.ok(least.length <= 1 && least.every(([w, k]) => w <= LEAST_WEAR && !k), JSON.stringify(least));
});

test('served kept, spoils: the home starts again after a receipt is rolled; its piece and its stack arrive as rolled', async () => {
  const blade = sword('ef'.repeat(8), { currentCondition: 30 });
  const list = [{ kind: 'item', item: potions(2) }, { kind: 'item', item: blade }];
  /** A home holding receipt `id` rolled as `list`, kept as the roll handler keeps it. */
  const rolled = async () => {
    const A = await standHome('on', { items: [], goldPieces: 100 });
    const id = spoilIdOf('gate', 'x.y.z');
    const nowS = Math.floor(Date.now() / 1000);
    spoilBookSet(A.home.held, spoilTaken(null, { id, until: nowS + 3600, level: 1, slots: spoilSlotsOf(list) }, nowS));
    await spoilRolled(A.home, A.home.held, id, list);
    return { A, R: await restarted(A) };
  };
  // honest: both as rolled
  const h = await rolled();
  const rs = (await h.R.pack({ as: [{ i: U(1), k: 'find', it: potions(1), n: 2 }, { i: U(2), k: 'find', it: { ...blade, uid: undefined } }] })).rs;
  assert.deepEqual(rs.map((/** @type {any} */ r) => r.no), [undefined, undefined], JSON.stringify(rs));
  assert.deepEqual(shares(h.R.kept().items), { 0: 2 });
  const piece = h.R.kept().items.find((/** @type {any} */ x) => x.uid === rs[1].uid);
  assert.deepEqual([piece.currentCondition, piece.isIdentified === true], [30, false]);
  assert.equal(pieceBookOf(h.R.home._pieceBook(h.R.home.held))?.pm, undefined, 'the slots spent, their records let go');
  // cheat: the stack as Potent, the piece known and whole
  const c = await rolled();
  const cs = (await c.R.pack({ as: [{ i: U(1), k: 'find', it: potions(1, { potent: 40, value: 70 }), n: 2 }, { i: U(2), k: 'find', it: { ...blade, uid: undefined, currentCondition: 100, isIdentified: true } }] })).rs;
  assert.deepEqual(shares(c.R.kept().items), { 0: 2 }, 'as rolled');
  const laid = c.R.kept().items.find((/** @type {any} */ x) => x.uid === cs[1].uid);
  assert.deepEqual([laid.currentCondition, laid.isIdentified === true], [30, false]);
});

test('served kept, a bounty\'s roll: the home starts again after the board\'s contract is rolled; its piece arrives as rolled, never known or whole on the page\'s word', async () => {
  const blade = sword('9a'.repeat(8), { currentCondition: 25 });
  delete (/** @type {any} */ (blade)).uid;
  /** A home whose judge rolls the contract as gold and the blade, and the page's ask of it. */
  const rolled = async () => {
    const A = await standHome('on', { items: [], goldPieces: 100 });
    const nowS = Math.floor(Date.now() / 1000);
    const answer = { ok: true, s: 'b.test', e: nowS + 3600, sp: [[0, 1]], ls: [{ kind: 'gold', gold: 40 }, { kind: 'item', item: blade }] };
    Object.assign(A.home.env, { GS_JUDGE_KEY: 'k', JUDGE: { fetch: async () => new Response(JSON.stringify(answer)) } });
    await A.send({ t: 'spoil', q: 1, p: 'bounty', r: 'contract', w: { g: 40, n: 1, b: 1, u: 0 } });
    assert.equal(A.ws.last('spoiled')?.ok, true, JSON.stringify(A.ws.last('spoiled')));
    return restarted(A);
  };
  const h = await rolled();
  const r = (await h.pack({ as: [{ i: U(1), k: 'find', it: blade }] })).rs[0];
  assert.equal(r.no, undefined, JSON.stringify(r));
  assert.deepEqual(h.kept().items.filter((/** @type {any} */ x) => x.uid === r.uid).map((/** @type {any} */ x) => [x.currentCondition, x.isIdentified === true]), [[25, false]]);
  const c = await rolled();
  const s = (await c.pack({ as: [{ i: U(1), k: 'find', it: { ...blade, currentCondition: 100, isIdentified: true } }] })).rs[0];
  assert.deepEqual(c.kept().items.filter((/** @type {any} */ x) => x.uid === s.uid).map((/** @type {any} */ x) => [x.currentCondition, x.isIdentified === true]), [[25, false]]);
});

test('served kept, bounds: grants held back from the pack lose nothing to a page; one kind\'s grants are one record, and a grant past the records kept is laid at once', async () => {
  // seventeen grants of two plain: one record of thirty-four; all packed as Potent, all laid plain
  const A = await standHome('on', { items: [], goldPieces: 100 });
  for (let k = 0; k < 17; k++) await loot(A, [potions(2)], 1 + k);
  assert.equal(pieceBookOf(A.home._pieceBook(A.home.held))?.sr?.length, 1);
  await A.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: potions(1, { potent: 25, value: 450 }), n: 34 }] });
  assert.deepEqual(shares(A.kept().items), { 0: 34 });
  // honest: the same thirty-four packed as they came
  const H = await standHome('on', { items: [], goldPieces: 100 });
  for (let k = 0; k < 17; k++) await loot(H, [potions(2)], 1 + k);
  await H.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: potions(1), n: 34 }] });
  assert.deepEqual(shares(H.kept().items), { 0: 34 });
  // three plain, then more records of another kind than the book keeps: the plain ones go in the save at once
  const B = await standHome('on', { items: [], goldPieces: 100 });
  await loot(B, [potions(3)]);
  const other = recipe(POTION_RECIPES.find((r) => r.name !== 'healing')?.name ?? 'healing');
  const fill = Array.from({ length: SERVED_KEPT_MAX }, (_, j) => potions(1, { potionRecipeKey: other, value: 51 + j }));
  for (let k = 0; k < fill.length; k += 32) await loot(B, fill.slice(k, k + 32), 2 + k);
  assert.deepEqual(shares(B.kept().items), { 0: 3 }, 'laid before any pack');
  assert.equal(pieceBookOf(B.home._pieceBook(B.home.held))?.sr?.length, SERVED_KEPT_MAX);
  // the page then packs and checkpoints them as Potent: plain they stay, and an honest pack is answered as held
  await B.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: potions(1, { potent: 25, value: 450 }), n: 3 }] });
  assert.equal(B.ws.last('packed').rs[0].no, undefined);
  const page = B.kept();
  for (const it of page.items) if (it.potionRecipeKey === HEALING) Object.assign(it, { potent: 25, value: 450 });
  assert.deepEqual(shares((await B.checkpoint(page)).items), { 0: 3 });
});

test('served kept, the records: one of a kind and print is counted together, taken oldest first, and a page\'s counter marks never ride a proved mint', () => {
  let b = servedPut(null, 'g', [{ it: potions(2), n: 2 }, { it: potions(3), n: 3 }, { it: potions(1, { potent: 25 }), n: 1 }]).book;
  assert.deepEqual(b.sr.map((/** @type {any} */ e) => [e[0], e[1].potent ?? 0, e[2]]), [['g', 0, 5], ['g', 25, 1]]);
  const t = servedTaken(b, 'g', stackKeyOf(potions(1)), 6);
  assert.deepEqual(t.recs.map((r) => [r.it.potent ?? 0, r.n]), [[0, 5], [25, 1]]);
  assert.equal(t.book, null);
  // another's tag is not a grant's
  b = servedPut(null, 'h', [{ it: potions(2), n: 2 }]).book;
  assert.deepEqual(servedTaken(b, 'g', stackKeyOf(potions(1)), 2).recs, []);
  // a take's proved row is kept as its mint: none of the page's counter marks
  const a = { i: U(1), k: 'quest', it: potions(1, { counterBought: true, counterPaid: 99_999, counterValue: 99_999 }), n: 3 };
  const p = provedKept({ sk: { [stackKeyOf(potions(1))]: 3 } }, {}, [a], new Set([U(1)]));
  assert.deepEqual([p.book.sr[0][2], p.book.sr[0][1].counterPaid, p.book.sr[0][1].counterValue, p.book.sr[0][1].counterBought], [3, undefined, undefined, undefined]);
  assert.equal(printOf(p.book.sr[0][1]), printOf(a.it), 'its print the proof\'s');
  // a piece the book recorded with no marks goes in at the least; with a grant's marks, at theirs
  const told = sword(U(9), { currentCondition: 90, isIdentified: true });
  const laidAs = (/** @type {any} */ book) => JSON.parse(/** @type {any} */ (arrivalsLaid(JSON.stringify({ items: [] }), book, [{ a: { it: told }, uid: told.uid }], new Map()))?.save ?? '{}').items?.map((/** @type {any} */ x) => [x.currentCondition, x.isIdentified]);
  assert.deepEqual(laidAs({ ar: [[told.uid, printOf(told)]] }), [[LEAST_WEAR, false]]);
  assert.deepEqual(laidAs({ ar: [[told.uid, printOf(told)]], pm: [['g', told.uid, printOf(told), 0, 35]] }), [[35, false]]);
  // the least a piece is laid at, and a mark of another print says nothing
  const blade = sword('12'.repeat(8), { currentCondition: 80, isIdentified: true });
  assert.deepEqual([leastPiece(blade, blade.uid).isIdentified, leastPiece(blade, blade.uid).currentCondition], [false, LEAST_WEAR]);
  assert.equal(markedCopy(blade, ['x', 1, 5]), null);
  assert.deepEqual([markedCopy(blade, [printOf(blade), 0, 30])?.isIdentified, markedCopy(blade, [printOf(blade), 0, 30])?.currentCondition], [false, 30]);
  // the shape keeps what it can read and drops the rest
  assert.deepEqual(pieceBookOf({ sr: [['g', potions(1), 2], ['zz', potions(1), 2], ['g', potions(1), 0]], pm: [['g', U(5), 'p', 1, 40], ['g', 'nope', 'p', 1, 40]] }), { sr: [['g', potions(1), 2]], pm: [['g', U(5), 'p', 1, 40]] });
});
