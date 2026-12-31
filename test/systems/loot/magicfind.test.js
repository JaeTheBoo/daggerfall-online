// @ts-check
// Magic Find (src/systems/loot/magicFind.js): as an enemy dies, each roll its pieces took is read again with the
// player's Magic Find added to their Luck. A piece can come out rarer, once, and never less rare, and a body never
// holds more pieces or fewer for it.
import '../../modsOff.js';
import { afterEach, beforeEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { createWeapon } from '../../../src/combat/enemyEquipment.js';
import { deathLuck, rollCorpseKit } from '../../../src/systems/foeLootCap.js';
import { computeEntityMods } from '../../../src/systems/entityMods.js';
import { itemFindings } from '../../../src/systems/item/itemLaw.js';
import { mintCondition } from '../../../src/systems/item/itemTemplates.js';
import { findRarer, rememberRoll } from '../../../src/systems/loot/magicFind.js';
import * as LR from '../../../src/systems/loot/lootRarity.js';
import { SUPPORT_MOST } from '../../../src/systems/loot/supportAffixes.js';
import '../../../src/systems/loot/supportPowers.js';
import { _resetForTests, setPref } from '../../../src/systems/uiPrefs.js';
import { seededRng } from '../../../src/systems/wind/wind.js';
import { affix, wearSupport } from '../../supportPieces.mjs';
import { plainPlayer } from '../../tradeoffPieces.mjs';

const LEVEL = 30;
const LUCK = 50;
const MOST = SUPPORT_MOST.magicFind;
const ring = () => mintCondition({ group: 'Jewellery', templateIndex: 135, name: 'Ring', flags: 0 });
const robe = () => mintCondition({ group: 'MensClothing', templateIndex: 160, name: 'Robe', flags: 0 });
const sword = () => createWeapon(120, 1, () => 0.5);
/** A body's list as its spawn rolled it, each roll remembered. @param {number} seed */
function body(seed, luck = LUCK) {
  const items = [ring(), sword(), robe(), ring(), sword(), robe()];
  return LR.rollLootRarity(items, LR.corpseSource(null, 12), {
    rolls: seededRng(seed),
    luck,
    find: 1,
    level: LEVEL,
    onRoll: rememberRoll,
  });
}
const ranks = (/** @type {any[]} */ items) => items.map(LR.rarityRank);

beforeEach(() => {
  _resetForTests();
  setPref('lootRarity', true);
});
afterEach(() => _resetForTests());

test('the same rolls read again with Magic Find give rarer pieces and never less rare ones, each of them lawful', () => {
  let raised = 0;
  for (let seed = 1; seed <= 600; seed++) {
    const items = body(seed);
    const before = ranks(items);
    const names = items.map((piece) => piece.templateIndex);
    const found = findRarer(items, MOST, seededRng(seed + 5000));
    const after = ranks(items);
    assert.equal(after.length, before.length, 'as many pieces as before');
    assert.deepEqual(
      items.map((piece) => piece.templateIndex),
      names,
      'and the same ones',
    );
    const rarer = items.filter((_, index) => after[index] !== before[index]);
    assert.deepEqual(rarer, found);
    after.forEach((rank, index) => assert.ok(rank >= before[index]));
    for (const piece of found) assert.deepEqual(itemFindings(piece), [], JSON.stringify(piece));
    raised += found.length;
  }
  assert.ok(raised > 20, `${raised} came out rarer`);
});

test('a roll read again gives what it would have given with that much more Luck in the first place', () => {
  for (let seed = 1; seed <= 200; seed++) {
    const rolled = [];
    LR.rollLootRarity([ring(), ring(), ring()], LR.corpseSource(null, 12), {
      rolls: seededRng(seed),
      luck: LUCK,
      find: 1,
      level: LEVEL,
      onRoll: (piece, roll, source) => {
        rememberRoll(piece, roll, source);
        rolled.push({ piece, roll, source });
      },
    });
    const items = rolled.map(({ piece }) => piece);
    findRarer(items, MOST, seededRng(seed));
    rolled.forEach(({ roll, source }, index) =>
      assert.equal(LR.rarityOf(items[index]), LR.rarityTierAt({ ...source, luck: LUCK + MOST }, roll)),
    );
  }
});

test('a body gives once: asked again, or with no Magic Find, it answers nothing', () => {
  const seed = Array.from({ length: 400 }, (_, index) => index + 1).find(
    (at) => findRarer(body(at), MOST, seededRng(1)).length,
  );
  assert.ok(seed);
  const items = body(seed);
  assert.ok(findRarer(items, MOST, seededRng(1)).length);
  assert.deepEqual(findRarer(items, MOST, seededRng(1)), []);
  for (let at = 1; at <= 40; at++)
    assert.deepEqual(
      findRarer(body(at), 0, () => assert.fail('no roll is made for nothing')),
      [],
    );
  const asked = body(seed);
  findRarer(asked, 0, seededRng(1));
  assert.deepEqual(findRarer(asked, MOST, seededRng(1)), [], 'and nothing the second time, for whoever asks');
  assert.deepEqual(findRarer(null, MOST, seededRng(1)), []);
  assert.deepEqual(
    findRarer([null, { group: 'Gold', stackCount: 3 }], MOST, seededRng(1)),
    [],
    'and nothing for what never rolled',
  );
});

test('a Rare piece of a sort that has no Legendary stays the piece it was', () => {
  const noRecord = () => mintCondition({ group: 'MensClothing', templateIndex: 141, name: 'Straps', flags: 0 });
  assert.deepEqual(LR.legendariesFor(noRecord()), []);
  const source = { ...LR.corpseSource(null, 12), luck: LUCK, find: 1 };
  const roll = Array.from({ length: 1000 }, (_, at) => at).find(
    (at) =>
      LR.rarityTierAt(source, at) === 'rare' && LR.rarityTierAt({ ...source, luck: LUCK + MOST }, at) === 'legendary',
  );
  assert.ok(roll !== undefined);
  const piece = noRecord();
  rememberRoll(piece, roll, source);
  LR.applyRarity(piece, 'rare', seededRng(1));
  const items = [piece];
  assert.deepEqual(findRarer(items, MOST, seededRng(2)), []);
  assert.equal(items[0], piece);
});

test('a player’s Magic Find, held to its most, counts beside their Luck as an enemy dies', () => {
  const player = plainPlayer();
  wearSupport(player, ...Array.from({ length: 4 }, () => [affix('magicFind', 18)]));
  computeEntityMods(player);
  const { luck, magicFind } = deathLuck(player);
  assert.equal(magicFind, MOST);
  assert.equal(luck, deathLuck(plainPlayer()).luck, 'and the Luck itself is not raised');
  let raised = 0;
  for (let seed = 1; seed <= 300; seed++) {
    const items = body(seed);
    const before = ranks(items);
    rollCorpseKit(
      { mobileType: 20, level: 12, items },
      { rolls: seededRng(seed), luck, magicFind, quarters: 4, find: 1 },
    );
    raised += ranks(items).filter((rank, index) => rank > before[index]).length;
  }
  assert.ok(raised > 10, `${raised}`);
});
