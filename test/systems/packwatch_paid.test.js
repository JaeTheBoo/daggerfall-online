// @ts-check
// A purchase the home charged past its mark (src/systems/packWatch.js chargeMarked): the answer names what the home
// took for one piece, and the piece is marked with it, so it resells for that and the next pieces of its stack are
// told as paid. The gold leaves the purse by the home's own numbered change, never here. The server's side is
// test/server/counter_floor.test.js.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { setPackHome, packRead } from '../../src/systems/packWatch.js';
import { ARROW_TEMPLATE, addItem } from '../../src/systems/inventory.js';

const CART = 93;
const UID = 'ab'.repeat(8);
const arrows = (/** @type {number} */ n, /** @type {number} */ paid) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, value: 1, stackCount: n, counterBought: true, counterPaid: paid, counterValue: 1 });

/** A page whose home answers each arrival with `answerOf`, and the frames it told. @param {any} entity @param {(arrival: any) => any} answerOf */
function pageWith(entity, answerOf) {
  /** @type {any[]} */
  const frames = [];
  const session = {
    pack: async (/** @type {any} */ frame) => {
      frames.push(structuredClone(frame));
      return { ok: true, rs: (frame.as ?? []).map((/** @type {any} */ arrival) => ({ i: arrival.i, ...answerOf(arrival) })), us: [], ws: [] };
    },
  };
  setPackHome(/** @type {any} */ (session), entity, { later: () => {} });
  return frames;
}

test('a purchase the home charged reads at what it took, and the purse waits for the home\'s own change (mutants: the mark left; the mark lowered)', async () => {
  const entity = { items: /** @type {any[]} */ ([]), wagonItems: [], bagItems: [], goldPieces: 5000 };
  const frames = pageWith(entity, (arrival) => (arrival.it.templateIndex === CART ? { uid: UID, paid: 3375 } : { most: arrival.n, paid: 1 }));
  try {
    const cart = { group: 'Transportation', templateIndex: CART, value: 9000, counterBought: true, counterPaid: 0, counterValue: 9000 };
    entity.items.push(cart, arrows(20, 0));
    await packRead();
    assert.deepEqual([cart.counterPaid, entity.items[1].counterPaid, entity.goldPieces], [3375, 1, 5000]);
    // more of the stack, bought at a gold each, are told as paid
    addItem(entity.items, arrows(5, 1));
    await packRead();
    const told = frames.at(-1).as[0];
    assert.deepEqual([told.n, told.pay], [25, 5]);
  } finally {
    setPackHome(null);
  }
});

test('a mark above what the home took is kept, and a piece no counter sold gets none', async () => {
  const entity = { items: /** @type {any[]} */ ([]), wagonItems: [], bagItems: [], goldPieces: 5000 };
  pageWith(entity, (arrival) => ({ most: arrival.n, paid: 1 }));
  try {
    const found = { group: 'Weapons', templateIndex: ARROW_TEMPLATE, value: 1, stackCount: 4 };
    entity.items.push(found);
    await packRead();
    assert.equal(/** @type {any} */ (found).counterPaid, undefined);
    addItem(entity.items, arrows(5, 3));
    await packRead();
    assert.equal(/** @type {any} */ (found).counterPaid, 3);
  } finally {
    setPackHome(null);
  }
});

test('a stack the purse could not pay for goes back to the count the home holds', async () => {
  const entity = { items: /** @type {any[]} */ ([arrows(30, 1)]), wagonItems: [], bagItems: [], goldPieces: 10 };
  pageWith(entity, () => ({ no: 'gold', most: 30 }));
  try {
    addItem(entity.items, arrows(5000, 0));
    await packRead();
    assert.deepEqual([entity.items[0].stackCount, entity.goldPieces], [30, 10]);
  } finally {
    setPackHome(null);
  }
});
