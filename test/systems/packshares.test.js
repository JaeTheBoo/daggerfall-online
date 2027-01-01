// @ts-check
// What a foe of a grown pack pays (src/systems/packGrowth.js): its body carries its loot as often as its pack's share
// says, by one roll the page and the game server read alike, and a Tribute pays that share of its gold on both.
import '../modsOff.js';
import test from 'node:test';
import assert from 'node:assert/strict';
import { bodyCarriesLoot, capFoeLoot, rollCorpseKit } from '../../src/systems/foeLootCap.js';
import { packLootRoll } from '../../src/systems/roomLoot.js';
import { packPay, packPayOf, sharedReward, wearPackShare } from '../../src/systems/packGrowth.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { tributeOnKill } from '../../game-server/src/seatTribute.js';
import { stockSheet } from '../../game-server/src/character.js';
import { applyRarity, legendaryById } from '../../src/systems/loot/lootRarity.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { equipItem } from '../../src/systems/equip.js';
import { grantedPay } from '../../src/net/standGrant.js';

const HALF_AGAIN = packPay(4, 6),
  DOUBLED = packPay(4, 8);
const dagger = (extra = {}) => ({
  group: 'Weapons',
  templateIndex: 113,
  name: 'Dagger',
  material: 0,
  value: 10,
  ...extra,
});
const arrows = () => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, name: 'Arrow', stackCount: 6 });
/** A dead foe of a pack of share `packPay`, two pieces, a quest's item and arrows on it. */
const fallen = (packPay, extra = {}) => ({
  level: 5,
  mobileType: 7,
  packPay,
  items: [dagger(), dagger(), dagger({ name: 'Letter', questItem: { id: 1 } }), arrows()],
  ...extra,
});
const names = (entity) => entity.items.map((item) => item.name);

test('a pack’s share: whole for a pack that did not grow, five sixths at half as large again, three quarters at twice', () => {
  assert.deepEqual([packPay(4, 4), HALF_AGAIN, DOUBLED], [1, 5 / 6, 0.75]);
  assert.deepEqual([undefined, null, 0, 1, 2, -1, NaN, '0.5', 0.75].map(packPayOf), [1, 1, 1, 1, 1, 1, 1, 1, 0.75]);
  assert.deepEqual(
    [sharedReward(100, 0.75), sharedReward(1, 0.1), sharedReward(0, 0.75), sharedReward(7, 1)],
    [75, 1, 0, 7],
  );
  const worn = {};
  wearPackShare(worn, { packPay: 0.75 });
  wearPackShare(worn, null);
  assert.deepEqual(worn, { packPay: 0.75 }, 'a record that names none leaves it');
  assert.deepEqual([grantedPay({ gr: { n: 8, b: 4 } }), grantedPay({ gr: { n: 8 } }), grantedPay(null)], [0.75, 1, 1]);
});

test('a plain body of a grown pack carries its loot as often as its share says; an elite, a champion or a named foe always does', () => {
  assert.deepEqual(
    [0, 0.74, 0.75, 0.99].map((roll) => bodyCarriesLoot({ packPay: 0.75 }, roll)),
    [true, true, false, false],
  );
  for (const mark of [
    { eliteFoe: true },
    { champion: 'swift' },
    { revenant: {} },
    { properName: 'Karrod' },
    { packPay: 1 },
  ]) {
    assert.equal(bodyCarriesLoot({ packPay: 0.75, ...mark }, 0.99), true, JSON.stringify(mark));
  }
  let carried = 0;
  for (let i = 0; i < 4000; i++)
    if (bodyCarriesLoot({ packPay: 0.75 }, packLootRoll(`dungeon:5|corpse:${i}#9`))) carried++;
  assert.ok(Math.abs(carried / 4000 - 0.75) < 0.03, `the room’s own rolls: ${carried} of 4000`);
  assert.equal(packLootRoll('dungeon:5|corpse:1#9'), packLootRoll('dungeon:5|corpse:1#9'), 'one roll on every machine');
});

test('an empty body keeps a quest’s item and its arrows, is decided once, and takes nothing its death laid on it later', () => {
  const bare = fallen(0.75);
  rollCorpseKit(bare, { rolls: () => 0.9 });
  assert.deepEqual(names(bare), ['Letter', 'Arrow']);
  rollCorpseKit(bare, { rolls: () => 0.1 });
  assert.equal(bare.packBare, true, 'a second telling of the death rolls nothing');
  bare.items.push(dagger({ name: 'A mod’s find' }));
  assert.deepEqual(
    capFoeLoot(bare).map((item) => item.name),
    ['A mod’s find'],
  );
  assert.deepEqual(names(bare), ['Letter', 'Arrow']);
  const kept = fallen(0.75);
  rollCorpseKit(kept, { rolls: () => 0.1 });
  assert.equal(names(kept).length, 4);
  assert.equal(kept.packBare, false);
});

test('a foe that pays in full rolls no share, and a room’s body is its room’s to share', () => {
  let drawn = 0;
  const count = () => {
    drawn++;
    return 0.9;
  };
  const alone = fallen(undefined),
    marked = fallen(0.75, { eliteFoe: true });
  rollCorpseKit(alone, { rolls: count });
  const forNone = drawn;
  assert.equal(names(alone).length, 4);
  assert.equal(alone.packBare, undefined);
  drawn = 0;
  const shared = fallen(0.75);
  rollCorpseKit(shared, { rolls: count, room: true });
  assert.deepEqual([names(shared).length, shared.packBare, drawn], [4, undefined, forNone]);
  rollCorpseKit(marked, { rolls: () => 0.9 });
  assert.equal(names(marked).length, 4, 'an elite’s body is whole');
});

test('a Tribute on the game server pays a foe’s share of its gold, and a whole foe’s in full', () => {
  const kind = legendaryById('kings-mark');
  const ring = Object.assign(
    applyRarity(
      mintCondition({ group: kind.group, templateIndex: kind.templates?.[0] ?? 135, name: 'Ring', flags: 0 }),
      'legendary',
      () => 0.5,
      [kind],
    ),
    { isIdentified: true },
  );
  const sheet = Object.assign(stockSheet(), { servedPlayer: true, peer: false });
  sheet.items = [...(sheet.items ?? []), ring];
  equipItem(sheet, ring);
  const paid = (/** @type {number | undefined} */ share, level) =>
    tributeOnKill({ sheet }, { t: 7, entity: { packPay: share } }, level);
  assert.deepEqual([paid(undefined, 12), paid(0.75, 12), paid(5 / 6, 12), paid(0.75, 1)], [60, 45, 50, 4]);
});
