// A piece the game server granted keeps the uid the grant gave it (src/systems/item/itemIds.js): the take's clamp keeps
// it, the checkpoint's stamp leaves it, and the save carries it out and back, so the account service finds the grant.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { stampItemIds, valuablePiece } from '../../../src/systems/item/itemIds.js';
import { validLootItem } from '../../../src/systems/loot/loot.js';
import { snapshotPlayer, restorePlayer } from '../../../src/systems/save/save.js';
import { createWeapon } from '../../../src/combat/enemyEquipment.js';
import { applyRarity } from '../../../src/systems/loot/lootRarity.js';
import { seeded } from '../../honestItems.mjs';

const rare = (seed = 11, template = 113) => applyRarity(createWeapon(template, 1, seeded(7)), 'rare', seeded(seed));
const mkEntity = (over = {}) => ({
  name: 'T',
  level: 3,
  health: 20,
  maxHealth: 30,
  fatigue: 100,
  magicka: 10,
  maxMagicka: 40,
  stats: { strength: 50 },
  skills: new Array(35).fill(20),
  items: [],
  spells: [],
  ...over,
});
const never = () => assert.fail('no id is minted for a piece that has one');

test('gs grant uid: a granted piece keeps the grant\'s uid through the take\'s clamp, the checkpoint\'s stamp and a save out and back', () => {
  const uid = 'a1b2c3d4e5f60718';
  const granted = validLootItem({ ...rare(), uid });
  assert.ok(granted && valuablePiece(granted));
  assert.equal(granted.uid, uid, 'the clamp keeps it');
  const plain = validLootItem({ ...createWeapon(113, 1, seeded(7)), uid: '0f0e0d0c0b0a0908' });
  const entity = mkEntity({ items: [granted, plain, rare(12)] });
  assert.equal(stampItemIds(entity, (bytes) => bytes.fill(1)), 1, 'only the piece with none');
  assert.equal(entity.items[0].uid, uid, 'the stamp leaves it');
  assert.equal(entity.items[2].uid, '0101010101010101');
  const snap = JSON.parse(JSON.stringify(snapshotPlayer(entity)));
  const back = mkEntity();
  restorePlayer(back, snap, null);
  assert.deepEqual(
    back.items.map((it) => it.uid),
    [uid, '0f0e0d0c0b0a0908', '0101010101010101'],
    'the save carries every piece\'s uid, a plain piece\'s too',
  );
  assert.equal(stampItemIds(back, never), 0, 'loaded back, nothing is stamped again');
});
