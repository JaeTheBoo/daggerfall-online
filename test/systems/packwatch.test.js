// The page's watch on what a character carries (src/systems/packWatch.js) against the real home: a piece that
// arrives is asked at once, the home's answer gives it its id or takes it back out, a stack is held to the home's
// count, and losing or using a piece needs no word. Over the real vault and account service.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../src/characters/weapons.js';
import { ARROW_TEMPLATE, addGoldPieces } from '../../src/systems/inventory.js';
import { stacks, placePieces } from '../../src/net/realm/pieceBook.js';
import { setPackHome, packRead, packTold, packPut } from '../../src/systems/packWatch.js';
import { standHome } from '../homeHarness.mjs';
import { setGainHome } from '../../src/systems/gainGate.js';
import { landSoldAt } from '../../src/systems/shopStock.js';
import { itemWorth } from '../../src/systems/item/itemLaw.js';
import { heldOf } from '../../src/net/realm/heldClock.js';
import { pileFrom } from '../../src/systems/pileFrom.js';
import { putStamp, putterOf, roomClaimId } from '../../src/systems/roomLoot.js';

const sword = (more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1, ...more });
const arrows = (/** @type {number} */ n) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, stackCount: n });
const UID = /^[0-9a-f]{16}$/;

/** A home and a page over it: the entity holds the save the home handed, and the watch asks through the socket. */
async function stood(claims, items = [sword(), arrows(20)], o = {}) {
  const H = await standHome(claims, { items }, o);
  const save = JSON.parse(H.home.held.save);
  const entity = { items: structuredClone(save.items), wagonItems: [], bagItems: [], goldPieces: save.goldPieces };
  const page = { down: false, sent: 0, q: 0 };
  const session = {
    pack: async (asks) => {
      if (page.down) return { ok: false, why: 'offline' };
      const q = ++page.q;
      page.sent += 1;
      await H.send({ t: 'pack', q, ...asks });
      const f = H.ws.frames.find((g) => g.t === 'packed' && g.q === q);
      return f?.ok ? { ok: true, rs: f.rs ?? [], us: f.us ?? [] } : { ok: false, why: f?.why ?? 'timeout' };
    },
  };
  const taken = [];
  setPackHome(session, entity, { later: () => {}, onTaken: (n) => taken.push(n) });
  /** The page's save sent as a checkpoint, the home's changes placed as realmHomeHost.js places them. */
  const checkpoint = async (more = {}) => {
    const before = H.ws.frames.length;
    const out = await H.checkpoint({ ...JSON.parse(H.home.held.save), items: entity.items, wagonItems: entity.wagonItems, ...more });
    for (const f of H.ws.frames.slice(before)) if (f.t === 'own' && (f.x || f.b) && placePieces(entity, f)) packTold();
    return out;
  };
  return { ...H, entity, page, taken, checkpoint };
}

test('pack watch: nothing is asked while nothing arrives, and losing, using and moving a piece need no word', async () => {
  const { entity, page, home, checkpoint } = await stood('on');
  assert.equal(await packRead(), 0);
  entity.items[0].currentCondition = 7;
  entity.items[0].equipSlot = 3;
  entity.items[1].stackCount = 4;
  entity.wagonItems.push(entity.items.shift());
  for (let n = 0; n < 6; n++) assert.equal(await packRead(), 0);
  assert.equal(page.sent, 0);
  const save = await checkpoint();
  assert.deepEqual([save.items.map((it) => it.stackCount), save.wagonItems.length, home.held.flags ?? null], [[4], 1, null]);
});

test('pack watch: where the rules are held, a piece the home cannot prove comes back out within the answer, and a stack is held to the home\'s count', async () => {
  const { entity, page, taken, home, checkpoint } = await stood('on');
  entity.items.push(sword({ material: 9 }));
  entity.items[1].stackCount = 2000;
  assert.equal(await packRead(), 2);
  assert.equal(page.sent, 1, 'one frame');
  assert.deepEqual(entity.items.map((it) => it.stackCount), [1, 20], 'the forged piece is gone and the stack is twenty again');
  assert.deepEqual(taken, [2]);
  assert.deepEqual(home.held.flags, { 'item-source': 2 });
  assert.equal(await packRead(), 0, 'and it is not asked again');
  assert.equal((await checkpoint()).items.length, 2);
});

test('pack watch: a piece the game server granted keeps its place, and a held piece edited upward is put back', async () => {
  const { entity, home } = await stood('on');
  const granted = sword({ uid: 'a'.repeat(16), material: 4 });
  home._granted(home.held, granted);
  entity.items.push(structuredClone(granted));
  assert.equal(await packRead(), 1);
  assert.equal(entity.items.length, 3, 'it stands');
  entity.items[0].material = 9;
  for (let n = 0; n < 5; n++) await packRead();
  assert.equal(entity.items[0].material, 6, 'put back as the home holds it');
  assert.deepEqual(home.held.flags, { 'item-source': 1 });
});

test('pack watch: where the home only watches, every arrival is given its id and counted, and the save agrees', async () => {
  const { entity, home, checkpoint } = await stood('log');
  entity.items.push(sword({ material: 9 }), arrows(30));
  assert.equal(await packRead(), 2);
  assert.match(entity.items[2].uid, UID, 'the id is the home\'s');
  assert.deepEqual(home.held.flags, { 'log-item-find': 2 });
  const save = await checkpoint();
  assert.deepEqual(save.items.filter((it) => !stacks(it)).map((it) => it.uid), [entity.items[0].uid, entity.items[2].uid]);
  assert.deepEqual(home.held.flags, { 'log-item-find': 2 }, 'nothing more is said at the save');
});

test('pack watch: an ask that did not go is asked again; with the door off the watch stops', async () => {
  const { entity, page } = await stood('log');
  page.down = true;
  entity.items.push(sword());
  assert.equal(await packRead(), 0);
  assert.equal(entity.items[2].uid, undefined);
  page.down = false;
  assert.equal(await packRead(), 1);
  assert.match(entity.items[2].uid, UID);
  const off = await stood(null);
  off.entity.items.push(sword());
  assert.equal(await packRead(), 0);
  assert.equal(await packRead(), 0);
  assert.equal(off.page.sent, 1, 'asked once, told the door is off, and no more');
  assert.equal(off.entity.items.length, 3, 'the piece stands, as before');
});

test('pack watch: what one player puts down the other takes at once: the put is told as it is made, and the piece is the giver\'s no more', async () => {
  const A = await stood('on', [sword(), arrows(40)]);
  const his = A.entity.items[0];
  // the stored id names its giver, and only a realm character
  const id = roomClaimId('peer9', putStamp('st4', A.a.character), 3);
  assert.deepEqual([putterOf(id), putterOf(roomClaimId('peer9', putStamp('st4', 'guest'), 3)), putterOf('peer9:st4:3')], [A.a.character, null, null]);
  // he lays the sword in a shared container: out of his pack, and told to his home as he does it
  A.entity.items.shift();
  packPut(his, 1);
  await new Promise((r) => setTimeout(r, 40));
  assert.deepEqual(A.home._pieceBook(A.home.held).of.map((e) => e[0]), [his.uid]);
  // the other player's page (the watch is theirs now) is handed the piece by the room: accepted at once, no save between
  const B = await stood('on', [], { beside: A, name: 'Brenna' });
  const got = structuredClone(his);
  pileFrom(got, putterOf(id));
  B.entity.items.push(got);
  assert.equal(await packRead(), 1);
  assert.equal(B.entity.items.length, 1);
  assert.equal((await B.checkpoint()).items[0].uid, his.uid, 'his now, by the home\'s word');
  assert.equal(B.home.held.flags ?? null, null);
  // the giver, whose page shows it again, is held to what he has left
  A.entity.items.unshift(structuredClone(his));
  assert.deepEqual((await A.checkpoint()).items.map((it) => it.uid ?? it.stackCount), [40]);
  assert.equal(A.entity.items.length, 1, 'and his page is told to give it up');
});

test('pack watch: a forged piece the watch never saw is still kept out of the save, and the page is told to give it up', async () => {
  const { entity, home, checkpoint } = await stood('on');
  setPackHome(null);
  entity.items.push(sword({ uid: 'b'.repeat(16), material: 9 }));
  const save = await checkpoint();
  assert.equal(save.items.length, 2, 'not in the home\'s save');
  assert.equal(entity.items.length, 2, 'and taken out of the pack by the change the home told');
  assert.deepEqual(home.held.flags, { 'item-piece': 1 });
});

test('pack watch: a sale at a counter is told as it is made - the home lets the piece go at once, and the sale\'s gold is paid out of its worth and no more', async () => {
  const H = await stood('on');
  const { entity, home } = H;
  let q = 100;
  /** @type {(() => void)[]} */
  const timers = [];
  const gain = async (/** @type {any[]} */ cs, sp = 0) => {
    const n = ++q;
    await H.send({ t: 'gain', q: n, cs, ...(sp > 0 ? { sp } : {}) });
    const f = H.ws.frames.find((g) => g.t === 'gained' && g.q === n);
    return f?.ok ? { ok: true, rs: f.rs } : { ok: false, why: f?.why ?? 'timeout' };
  };
  setGainHome({ gain }, entity, { later: (fn) => timers.push(fn) });
  const settle = async () => {
    for (let n = 0; n < 12; n++) await new Promise((r) => setImmediate(r));
  };
  // the counter's own order (scenes/worldModes.js doSell): the gold, the piece out of the pack, the sold piece's last stop
  const his = entity.items[0];
  const price = Math.floor(itemWorth(his) / 4);
  addGoldPieces(entity, price, 'sale');
  entity.items.splice(0, 1);
  assert.equal(landSoldAt([], his, null), false, 'a sold piece goes nowhere');
  await settle();
  const book = heldOf(home.held.heldClock).cb;
  assert.deepEqual([home._pieceBook(home.held).gv, book.rf, book.sr[0]], [[his.uid], price, itemWorth(his) - price]);
  const kept = await H.checkpoint({ goldPieces: entity.goldPieces });
  assert.deepEqual([kept.items.length, kept.goldPieces, home.held.flags ?? null], [1, 100 + price, null], 'the sale stands at his save');
  // gold for a sale of nothing waits for a piece that never comes, and the save is held to the home's count
  addGoldPieces(entity, 5000, 'sale');
  await settle();
  assert.equal(heldOf(home.held.heldClock).cb?.rf ?? 0, 0);
  const cut = await H.checkpoint({ goldPieces: entity.goldPieces });
  assert.deepEqual([cut.goldPieces, Object.keys(home.held.flags ?? {})], [100 + price, ['purse']]);
});
