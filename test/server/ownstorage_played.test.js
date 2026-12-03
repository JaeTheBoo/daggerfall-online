// The character's own storage played through with the home's claims held and the stock's law on `takes`: coin put
// in a cupboard of its own house and taken back is moved, not gained, so nothing is claimed and the checkpoint keeps
// it; a page that calls a stranger's pile its storage gains nothing by it, since the checkpoint weighs the purse and
// the storage together against the home's count.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { setGainHome, gainLeft, goldRead } from '../../src/systems/gainGate.js';
import { applyTransfer, planTake } from '../../src/systems/item/itemTransfer.js';
import { goldStack, isGoldPieces } from '../../src/systems/inventory.js';
import { ownStorageWindow, ownStorageList, isOwnStorage } from '../../src/systems/ownStorage.js';
import { standHome } from '../homeHarness.mjs';

const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
/** The character's own house, as its save's scene cache holds it: one cupboard. */
const HOUSE = 'OnlineHome [m1 / 7]';
const sceneOf = (/** @type {any[]} */ items) => ({ permanentScenes: [HOUSE], scenes: [{ sceneName: HOUSE, lootContainers: [{ containerType: 2, key: 'container:0', items }] }] });

/** A character with `purse` coin and `stored` in its house's cupboard, the home's claims on and the law on takes. */
async function housed(purse, stored) {
  const H = await standHome('on', { goldPieces: purse, sceneCache: sceneOf(stored ? [goldStack(stored)] : []) });
  H.env.STOCK_LAW = 'takes';
  let q = 0;
  /** @type {any[]} */
  const claims = [];
  const session = {
    gain: async (/** @type {any[]} */ cs, /** @type {number} */ sp) => {
      claims.push(...cs);
      await H.send({ t: 'gain', q: ++q, cs, ...(sp > 0 ? { sp } : {}) });
      return H.ws.last('gained');
    },
  };
  // the page inside its house: the cupboard stands live, out of the scene cache, as a visit restores it
  const entity = { goldPieces: purse, items: [], sceneCache: { scenes: new Map(), permanent: new Set([HOUSE]) } };
  setGainHome(session, entity, { later: (fn) => fn() });
  goldRead();
  return { H, entity, claims };
}
/** Coin `coin` taken whole out of `list` through the loot window's gold arm. */
const take = (/** @type {any} */ entity, /** @type {any[]} */ list, /** @type {any} */ coin) =>
  applyTransfer(coin, { ...planTake(coin, { bag: entity.items, entity }), amount: coin.stackCount }, list, entity.items, { entity, toPlayer: true });

test('a window that holds the character\'s own storage marks each list it hands out, and no other', () => {
  const cup = [goldStack(5)];
  const loot = { storage: true, items: () => cup };
  ownStorageWindow(loot);
  ownStorageWindow(loot);
  assert.equal(loot.items(), cup);
  assert.ok(isOwnStorage(cup));
  const pile = [goldStack(5)];
  const body = { storage: false, items: () => pile };
  ownStorageWindow(body);
  body.items();
  assert.ok(!isOwnStorage(pile), 'a body is nobody\'s storage');
  assert.ok(!isOwnStorage(null));
});

test('coin taken back out of the character\'s own cupboard is moved: nothing claimed, and the checkpoint keeps it', async () => {
  const { H, entity, claims } = await housed(100, 50);
  try {
    const cup = [goldStack(50)];
    const loot = { storage: true, items: () => cup };
    ownStorageWindow(loot);
    take(entity, loot.items(), cup[0]);
    goldRead();
    await settle();
    assert.equal(entity.goldPieces, 150);
    assert.deepEqual(claims.filter((c) => c.k === 'take'), [], 'no bare take is claimed');
    assert.equal(H.home.held.flags?.['no-proof'] ?? 0, 0, 'and none refused');
    const saved = await H.checkpoint({ ...H.kept(), goldPieces: 150, sceneCache: sceneOf([]) });
    assert.equal(saved.goldPieces, 150, 'the purse holds the coin that left its cupboard');
    assert.equal(H.home.held.flags?.purse ?? 0, 0);
  } finally {
    gainLeft(H.ws);
  }
});

test('coin put in the cupboard and taken back in one visit comes back whole', async () => {
  const { H, entity, claims } = await housed(100, 0);
  try {
    const cup = /** @type {any[]} */ ([]);
    const loot = { storage: true, items: () => cup };
    ownStorageWindow(loot);
    // put down: the purse falls, as the window's gold drop does
    entity.goldPieces -= 40;
    loot.items().push(goldStack(40));
    goldRead();
    await settle();
    take(entity, loot.items(), cup[0]);
    goldRead();
    await settle();
    assert.equal(entity.goldPieces, 100);
    assert.deepEqual(claims.filter((c) => c.k === 'take'), []);
    const saved = await H.checkpoint({ ...H.kept(), goldPieces: 100, sceneCache: sceneOf([]) });
    assert.equal(saved.goldPieces, 100);
    assert.equal(H.home.held.flags?.purse ?? 0, 0);
  } finally {
    gainLeft(H.ws);
  }
});

test('a stranger\'s pile called the character\'s storage gains nothing: the checkpoint cuts the coin', async () => {
  const { H, entity, claims } = await housed(100, 0);
  try {
    // a changed page marks a dungeon's pile as its storage, so its coin is claimed of nobody
    const pile = ownStorageList([goldStack(500)]);
    take(entity, pile, pile[0]);
    goldRead();
    await settle();
    assert.equal(entity.goldPieces, 600, 'the page wrote it');
    assert.deepEqual(claims, [], 'and claimed nothing');
    const saved = await H.checkpoint({ ...H.kept(), goldPieces: 600, sceneCache: sceneOf([]) });
    assert.equal(saved.goldPieces, 100, 'the home\'s count stands');
    assert.equal(H.home.held.flags.purse, 1);
  } finally {
    gainLeft(H.ws);
  }
});

test('coin off a pile that is no storage is still a take the law refuses', async () => {
  const { H, entity, claims } = await housed(100, 0);
  try {
    const pile = [goldStack(30)];
    assert.ok(isGoldPieces(pile[0]));
    take(entity, pile, pile[0]);
    await settle();
    assert.deepEqual(claims.map((c) => [c.k, c.c]), [['take', 30]]);
    assert.deepEqual(H.ws.last('gained').rs.map((r) => [r.c, r.why]), [[0, 'proof']]);
  } finally {
    gainLeft(H.ws);
  }
});
