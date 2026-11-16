// A kind the home knows only from the item law's leaf rows (a Lockpick, a forage, a fish) is a stack of one to the
// home as it is to the page whose own module registered the row (src/net/realm/pieceBook.js `stacks`,
// src/systems/item/itemLaw.js `leafRowStacks`). Before, the home read a single one as a lone piece and the page as a
// stack, so a page that held one and said so was refused, and a stack that fell to one and rose again was flagged each
// time it was read.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { stacks, stackKeyOf, piecesOf, arrivalVerdict } from '../../src/net/realm/pieceBook.js';
import { leafRowStacks, LAW_ONLY } from '../../src/systems/item/lawLeafRows.js';
import { templateByIndex } from '../../src/systems/item/itemTemplates.js';
import { isStackable, stackOpen } from '../../src/systems/inventory.js';
import { LOCKPICK_TEMPLATE } from '../../src/systems/lockpick/lockpickRow.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const pick = (n = 1, more = {}) => ({ group: 'UselessItems2', templateIndex: LOCKPICK_TEMPLATE, name: 'Lockpick', stackCount: n, value: 12, currentCondition: 100, maxCondition: 100, ...more });
const sword = { group: 'Weapons', templateIndex: 120, material: 0, currentCondition: 100, maxCondition: 100, stackCount: 1 };

test('leaf stack: a single Lockpick is a stack of one to a reader that loaded none of its home, and a lone piece that is no such kind is not', () => {
  assert.equal(LAW_ONLY.get(LOCKPICK_TEMPLATE)?.stackable, true, 'the law\'s leaves hold the row');
  // the piece book learns it from the leaves alone: asking registers no template, here or in any reader
  assert.equal(templateByIndex(LOCKPICK_TEMPLATE) ?? null, null, 'and no registry was taught it');
  assert.equal(leafRowStacks(LOCKPICK_TEMPLATE), true);
  assert.equal(leafRowStacks(sword.templateIndex), false);
  assert.equal(leafRowStacks('584'), false);
  for (const n of [1, 2, 3]) assert.equal(stacks(pick(n)), true, `x${n}`);
  assert.equal(stackKeyOf(pick(1)), stackKeyOf(pick(3)), 'one kind at any count');
  assert.equal(stacks(sword), false);
  // what keeps any record out of a stack keeps this kind out too, and the two rules agree on it
  for (const more of [{ questItem: true }, { enchantments: [{ type: 1, param: 0 }] }, { timeForItemToDisappear: 1, summoned: true }]) {
    assert.equal(stackOpen(pick(1, more)), isStackable({ ...pick(1, more), group: 'Books' }), JSON.stringify(more));
    if (!stackOpen(pick(1, more))) assert.equal(stacks(pick(1, more)), false, JSON.stringify(more));
  }
  // a worn mark is set aside, as it is for every other kind
  assert.equal(stacks(pick(1, { equipSlot: 3 })), true);
  // the home counts it by its kind, with or without an id on the row
  const held = piecesOf({ items: [pick(1, { uid: U(7) }), sword] });
  assert.deepEqual([[...held.by.keys()], [...held.counts.entries()]], [[], [[stackKeyOf(pick(1)), 1]]]);
  assert.equal(held.loose.length, 1, 'the sword is the lone piece');
  const v = arrivalVerdict(null, { i: U(90), k: 'find', it: pick(1), n: 1 }, { held, lawful: () => true, mint: () => U(99) });
  assert.deepEqual([v.most, v.no ?? null], [1, null], 'a count the home holds is no rise');
});

test('leaf stack: a page that holds one Lockpick and says so is not refused, at one or after its stack fell to one', async () => {
  const A = await standHome('on', { items: [pick(1)], goldPieces: 100 });
  await A.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: pick(1), n: 1 }] });
  assert.deepEqual(A.ws.last('packed').rs, [{ i: U(1), most: 1 }]);
  assert.equal(A.home.held.flags ?? null, null, 'and nothing is flagged');
  // three, two spent with no word, then the one left read again: the same answer
  const B = await standHome('on', { items: [pick(3)], goldPieces: 100 }, { beside: A, name: 'Brenna' });
  await B.checkpoint({ ...B.kept(), items: [pick(1)] });
  await B.send({ t: 'pack', q: 1, as: [{ i: U(2), k: 'find', it: pick(1), n: 1 }] });
  assert.deepEqual(B.ws.last('packed').rs, [{ i: U(2), most: 1 }]);
  // a rise nothing proves is still refused: one held, three said
  await B.send({ t: 'pack', q: 2, as: [{ i: U(3), k: 'find', it: pick(1), n: 3 }] });
  const up = B.ws.last('packed').rs[0];
  assert.equal(up.most, 1);
  assert.ok(up.no, 'the two the home never saw come are not taken in');
});
