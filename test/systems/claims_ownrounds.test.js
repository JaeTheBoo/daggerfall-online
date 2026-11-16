// A round the character loosed is out in the world, counted by the home (pieceBook.js `os`); picked back up, it is its
// own again and is laid from that count, even in a read the home held to its count. The page's watch over a real home:
// a quiver split across pack and wagon, a conjured round that tells nothing, and a round another character picks up.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ARROW_TEMPLATE, spendAmmoFor } from '../../src/systems/inventory.js';
import { stacks, placePieces } from '../../src/net/realm/pieceBook.js';
import { setPackHome, packRead, packTold } from '../../src/systems/packWatch.js';
import { standHome } from '../homeHarness.mjs';
import { WEAPONS } from '../../src/characters/weapons.js';

const sword = { group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1 };
const arrows = (/** @type {number} */ n, more = {}) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, stackCount: n, ...more });
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
/** The arrows a save's lists hold in all. @param {any} s */
const count = (s) => [...(s.items ?? []), ...(s.wagonItems ?? [])].filter((x) => x.templateIndex === ARROW_TEMPLATE).reduce((t, x) => t + x.stackCount, 0);

/** A home under claims on and a page's watch over it. @param {any[]} items @param {any} [o] */
async function stood(items, o) {
  const H = await standHome('on', { items }, o);
  const save = JSON.parse(H.home.held.save);
  const entity = { items: structuredClone(save.items), wagonItems: /** @type {any[]} */ ([]), bagItems: [], goldPieces: save.goldPieces };
  let q = 0;
  const session = {
    pack: async (/** @type {any} */ asks) => {
      const n = ++q;
      await H.send({ t: 'pack', q: n, ...asks });
      const f = H.ws.frames.find((/** @type {any} */ g) => g.t === 'packed' && g.q === n);
      return f?.ok ? { ok: true, rs: f.rs ?? [], us: f.us ?? [], ws: f.ws ?? [] } : { ok: false, why: f?.why ?? 'timeout' };
    },
  };
  setPackHome(session, entity, { later: () => {} });
  const checkpoint = async () => {
    const before = H.ws.frames.length;
    const out = await H.checkpoint({ ...JSON.parse(H.home.held.save), items: entity.items, wagonItems: entity.wagonItems });
    for (const f of H.ws.frames.slice(before)) if (f.t === 'own' && (f.x || f.b) && placePieces(entity, f)) packTold();
    return out;
  };
  return { H, entity, checkpoint };
}

/** Three shots, told, and a save. @param {any} S */
async function loosed(S) {
  for (let n = 0; n < 3; n++) assert.equal(spendAmmoFor(S.entity.items, null), true);
  await packRead();
  return S.checkpoint();
}

test('own rounds: a quiver split across pack and wagon, three shot and picked back up into the wagon over two reads, the last held to the count, keeps all twenty (mutants: a held read lays none of its own)', async (t) => {
  t.after(() => setPackHome(null));
  const S = await stood([sword, arrows(20)]);
  await loosed(S);
  S.entity.items.find(stacks).stackCount = 10;
  S.entity.wagonItems.push(arrows(7));
  assert.equal(count(await S.checkpoint()), 17);
  S.entity.wagonItems[0].stackCount = 9;
  await packRead();
  S.entity.wagonItems[0].stackCount = 11;
  await packRead();
  assert.equal(count(S.entity), 20, 'held to what he loosed');
  const s = await S.checkpoint();
  assert.deepEqual([s.items.filter(stacks).map((/** @type {any} */ x) => x.stackCount), s.wagonItems.map((/** @type {any} */ x) => x.stackCount)], [[10], [10]]);
  assert.deepEqual(S.H.home.held.flags, { 'item-source': 1 });
});

test('own rounds: a conjured round tells nothing as it leaves, so none comes back as the character\'s own', async (t) => {
  t.after(() => setPackHome(null));
  const S = await stood([sword, arrows(20, { timeForItemToDisappear: 900_000 })]);
  await loosed(S);
  assert.equal(S.H.home._pieceBook(S.H.home.held)?.os, undefined);
  S.entity.items.find(stacks).stackCount = 20;
  await packRead();
  assert.equal(count(await S.checkpoint()), 17);
});

test('own rounds: shafts one character loosed are not another\'s, who picks them up; the archer\'s own still come back to him', async (t) => {
  t.after(() => setPackHome(null));
  const A = await stood([sword, arrows(20)]);
  const B = await standHome('on', { items: [arrows(5)] }, { beside: A.H, name: 'Brenna' });
  await loosed(A);
  await B.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: arrows(1), n: 8 }] });
  assert.deepEqual([B.ws.last('packed').rs[0].most, count(B.kept())], [5, 5]);
  assert.equal(count(await B.checkpoint({ ...B.kept(), items: [arrows(8)] })), 5);
  A.entity.items.find(stacks).stackCount = 20;
  await packRead();
  assert.equal(count(await A.checkpoint()), 20);
  assert.equal(A.H.home.held.flags ?? null, null);
});
