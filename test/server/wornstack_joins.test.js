// @ts-check
// A gem worn in a slot is one piece. When the realm lays a gain of the same kind (a craft's answer, an arrival the
// home takes in, a quest's kept stack), the gain must stand beside the worn piece, never join it: a worn record
// counted past one is a stack the item law refuses, and each refusal is a strike against an honest character.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mintCondition, setItemFields } from '../../src/systems/item/itemTemplates.js';
import { itemFindings } from '../../src/systems/item/itemLaw.js';
import { stacks, isJoinableStack, stackKeyOf, countOf } from '../../src/net/realm/pieceBook.js';
import { craftLaid } from '../../src/net/realm/craftBook.js';
import { servedLaid } from '../../server/src/homeArrivals.js';
import { piecesLaidIn } from '../../src/net/realm/questKeptPieces.js';

const DIAMOND_TEMPLATE = 3;
/** An equip slot a gem is worn in, as a save writes it. */
const WORN_SLOT = 10;

const diamond = () => mintCondition(setItemFields({ group: 'Gems', templateIndex: DIAMOND_TEMPLATE }));
const wornDiamond = () => ({ ...diamond(), equipSlot: WORN_SLOT });
const diamondKey = stackKeyOf(diamond());

/** Asserts that the worn record stayed one worn piece and that every record in `items` passes the item law. */
function assertWornKeptSingle(/** @type {any[]} */ items, /** @type {any} */ worn) {
  assert.equal(worn.equipSlot, WORN_SLOT, 'still worn');
  assert.equal(countOf(worn), 1, 'the worn piece is never counted past one');
  for (const piece of items) assert.deepEqual(itemFindings(piece), [], 'every record passes the item law');
}

test('a worn gem counts in its kind but takes no gain', () => {
  assert.equal(stacks(wornDiamond()), true, 'still counted by its kind');
  assert.equal(isJoinableStack(wornDiamond()), false);
  assert.equal(isJoinableStack(diamond()), true);
});

test("a craft's rise beside a worn gem stands as its own row, on the page and in the home", () => {
  for (const strict of [false, true]) {
    const worn = wornDiamond();
    const save = { items: [worn] };
    const laid = craftLaid(save, { s: [[diamondKey, 1, 'i', diamond()]] }, { strict });
    assert.ok(laid, 'the answer is laid');
    assert.equal(save.items.length, 2, 'the gain stands as a row of its own');
    assertWornKeptSingle(save.items, worn);
    const gained = save.items.find((piece) => piece !== worn);
    assert.equal(gained.equipSlot, undefined, 'the gain is worn by nothing');
    assert.equal(countOf(gained), 1);
  }
});

test("a craft's rise still joins an unworn stack of its kind", () => {
  const worn = wornDiamond();
  const loose = diamond();
  const save = { items: [worn, loose] };
  assert.ok(craftLaid(save, { s: [[diamondKey, 2, 'i', diamond()]] }));
  assert.equal(save.items.length, 2, 'no new row');
  assert.equal(countOf(loose), 3, 'the unworn stack takes the gain');
  assertWornKeptSingle(save.items, worn);
});

test('an arrival the home lays beside a worn gem stands as its own row', () => {
  const room = { sk: { [diamondKey]: 1 } };
  const laid = servedLaid(JSON.stringify({ items: [wornDiamond()] }), room, [{ it: diamond(), n: 1 }]);
  assert.ok(laid, 'the arrival goes in');
  const items = JSON.parse(laid.save).items;
  assert.equal(items.length, 2, 'the arrival stands as a row of its own');
  assertWornKeptSingle(items, items[0]);
  assert.equal(countOf(items[1]), 1);
});

test("a quest's kept stack laid beside a worn gem stands as its own row", () => {
  const worn = wornDiamond();
  const page = { items: [worn] };
  piecesLaidIn(page, { a: [{ ...diamond(), stackCount: 2 }] });
  assert.equal(page.items.length, 2, 'the kept stack stands as a row of its own');
  assertWornKeptSingle(page.items, worn);
  assert.equal(countOf(page.items[1]), 2);
});
