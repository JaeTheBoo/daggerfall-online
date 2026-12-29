// @ts-check
// An Unknown Gem as an item (src/net/unknownGemLaw.js, src/systems/gems.js): four kinds, each lawful, each its record's
// id, never a stack, no price and no shop's to buy. The service's made word names one and the server's mint makes the
// same gem from it, the pack's hand puts it away once, and a save's gems are read apart from its crafted pieces.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { UNKNOWN_GEM_TYPES } from '../../src/net/gemVeins.js';
import {
  UNKNOWN_GEM_ROWS,
  UNKNOWN_GEM_TEMPLATE_BASE,
  isUnknownGem,
  unknownGemTypeOf,
} from '../../src/net/unknownGemLaw.js';
import { mintGem, mintUnknownGem } from '../../src/systems/gems.js';
import { itemFindings } from '../../src/systems/item/itemLaw.js';
import { ledgerKeyOf } from '../../src/systems/item/itemIds.js';
import { itemBaseValue } from '../../src/systems/item/itemTemplates.js';
import { isStackable } from '../../src/systems/inventory.js';
import { validLootItem } from '../../src/systems/loot/loot.js';
import { goodRefusal } from '../../src/net/marketLaw.js';
import { shopBuysItem } from '../../src/systems/shopStock.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { MADE_ROLL_KIND, madeGoodOk } from '../../src/net/realm/madeGrant.js';
import { madeGoodsOf } from '../../server-account/src/madeWords.js';
import { judgeSave } from '../../server-account/src/judge.js';
import { madeMintedBody } from '../../game-server/src/madeMints.js';
import { unknownGemHand } from '../../src/systems/professions/unknownGemHand.js';
import { proofOf } from '../../src/systems/proofTold.js';

const ID = '0123456789abcdef';
/** A gem as a save carries it. @param {string} type @param {string} [id] */
const saved = (type, id = ID) => JSON.parse(JSON.stringify(mintUnknownGem(type, id)));

test('the four Unknown Gems: their names, their templates, no weight, no price and one to a slot', () => {
  assert.deepEqual(
    UNKNOWN_GEM_ROWS.map((row) => [row.index, row.name]),
    [
      [1932, 'Unknown Weapon Gem'],
      [1933, 'Unknown Technique Gem'],
      [1934, 'Unknown Armour Gem'],
      [1935, 'Unknown Accessory Gem'],
    ],
  );
  UNKNOWN_GEM_TYPES.forEach((type, index) => {
    const gem = saved(type);
    assert.equal(gem.templateIndex, UNKNOWN_GEM_TEMPLATE_BASE + index);
    assert.equal(unknownGemTypeOf(gem), type);
    assert.deepEqual(itemFindings(gem), [], `${type}: lawful`);
    assert.ok(validLootItem(gem), `${type}: crosses the wire`);
    assert.equal(ledgerKeyOf(gem), ID, 'its record is its key in the ledger');
    assert.equal(isStackable(gem), false);
    assert.equal(itemBaseValue(gem), 0);
    assert.equal(goodRefusal(gem), null, 'the Market takes it');
  });
  assert.equal(isUnknownGem(mintGem('perfect-ruby')), false);
  assert.equal(isUnknownGem(null), false);
});

test('no gem of no type, and none with no record', () => {
  assert.equal(mintUnknownGem('ring', ID), null);
  for (const id of ['', 'zz', ID.toUpperCase(), `${ID}0`, /** @type {any} */ (null), /** @type {any} */ (12)])
    assert.equal(mintUnknownGem('weapon', id), null);
});

test('no shop buys one: it has no price at a counter', () => {
  const gem = saved('armour');
  for (const [name, building] of Object.entries(BUILDING_TYPES)) assert.equal(shopBuysItem(building, gem), false, name);
  assert.ok(
    Object.values(BUILDING_TYPES).some((building) => shopBuysItem(building, mintGem('ruby'))),
    'an ordinary gem still sells',
  );
});

test('the made word: a harvest names its Unknown Gem, the word takes it, and the mint makes the very gem the page puts away', () => {
  for (const type of UNKNOWN_GEM_TYPES) {
    const answer = {
      ok: true,
      carry: true,
      material: 'gem:ruby',
      qty: 1,
      extra: 'gem:chipped-ruby',
      extraQty: 2,
      unknownGem: { type, id: ID },
    };
    const goods = madeGoodsOf('haul', answer);
    assert.deepEqual(goods?.at(-1), ['ugem', type, ID]);
    assert.ok(goods?.every((good) => madeGoodOk('haul', good)));
    const minted = madeMintedBody({ k: MADE_ROLL_KIND, w: [{ m: 'word', w: 'haul', g: goods }] });
    assert.equal(minted.status, 200);
    const gem = /** @type {any} */ (minted.body).w.word.at(-1).it;
    assert.deepEqual(JSON.parse(JSON.stringify(gem)), saved(type));
  }
  for (const bad of [
    ['ugem', 'ring', ID],
    ['ugem', 'weapon', 'zz'],
    ['ugem', 'weapon'],
    ['ugem', 'weapon', ID, 1],
  ])
    assert.equal(madeGoodOk('haul', bad), false, bad.join(' '));
  assert.equal(madeGoodOk('stores', ['ugem', 'weapon', ID]), false, 'the Stores never give one');
});

test("the pack's hand: the gem put away with the answer's word on it, and nothing for a harvest that found none", () => {
  const player = /** @type {any} */ ({});
  let saves = 0;
  const hand = unknownGemHand(player, () => saves++);
  assert.equal(hand({ ok: true, material: 'gem:ruby', qty: 1, mw: 'word' }), false);
  assert.equal(hand({ ok: true, unknownGem: { type: 'ring', id: ID } }), false);
  assert.equal(saves, 0);
  assert.equal(hand({ ok: true, unknownGem: { type: 'technique', id: ID }, mw: 'word' }), true);
  assert.equal(saves, 1);
  assert.equal(player.items.length, 1);
  assert.equal(unknownGemTypeOf(player.items[0]), 'technique');
  assert.deepEqual(/** @type {any} */ (proofOf(player.items[0]))?.pf, { mg: ['word'] });
});

test("a save's Unknown Gems are read by their record ids, apart from its crafted pieces", () => {
  const judged = judgeSave({ level: 5, items: [saved('weapon'), saved('accessory', 'f'.repeat(16))] });
  assert.deepEqual(judged.gems, [
    { id: ID, t: 1932 },
    { id: 'f'.repeat(16), t: 1935 },
  ]);
  assert.deepEqual(judged.provenances, []);
  const stripped = saved('weapon');
  delete stripped.provenance;
  assert.deepEqual(
    judgeSave({ level: 5, items: [stripped] }).gems,
    [{ id: '', t: 1932 }],
    'one with no id is still read',
  );
});
