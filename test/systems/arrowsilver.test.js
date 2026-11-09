// ARROW-SILVER (2026-11-09, a player: "you can shoot arrows into the ground, pick them back up and you get silver"):
// a stuck shaft is a pile the host's pile door opens, and seedPile marks every pile `container: true` - so each shot
// was a new treasure pile and each pick-up rolled SILVER-FINDS again. A player's own shaft holds no find.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { stickArrow } from '../../src/combat/arrowFlight.js';
import { createDroppedLoot } from '../../src/scenes/droppedLoot.js';
import { setSilverFinder, silverFindAt, _resetSilverFindsForTests } from '../../src/systems/silverFinds.js';

const pool = () => createDroppedLoot({
  renderer: { createBillboardBatch: () => ({}), destroyBillboardBatch: () => {} },
  getTexture: async () => ({ getSize: () => ({ width: 16, height: 10 }), getScale: () => ({ width: 0, height: 0 }) }),
  uploadRecordFrame: () => null,
});

test('ARROW-SILVER: a stuck shaft\'s pile rolls no silver find, however many are shot', () => {
  _resetSilverFindsForTests();
  const finds = [];
  setSilverFinder((kind) => finds.push(kind));
  try {
    const loot = pool();
    for (let i = 0; i < 10; i++) {
      const pile = stickArrow(loot, [i, 1, 0], [0, 0, 1]);
      assert.equal(pile.container, true, 'the pile doors read it as a container - which is why it needs noFind');
      assert.equal(pile.noFind, true);
      assert.equal(silverFindAt('pile', pile, () => 0), false, 'a sure roll finds nothing in an arrow');
    }
    assert.deepEqual(finds, []);
    // the law still holds for a real treasure pile in the same pool
    const chest = loot.seedPile([{ name: 'Gem' }], [0, 0, 0], { archive: 216, record: 0 }, null, null, { unsaved: true });
    assert.equal(silverFindAt('pile', chest, () => 0), true);
    assert.deepEqual(finds, ['pile']);
  } finally {
    _resetSilverFindsForTests();
  }
});
