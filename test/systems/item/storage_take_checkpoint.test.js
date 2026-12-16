// A piece taken out of the character's own storage or its wagon moves on the page alone, while the game server judges
// what is worn against the pack of the realm's save (game-server/src/seatWear.js). So such a take asks a checkpoint,
// and the save holds the piece in the pack before a set that names it is judged. A take that is not such a move asks
// none, so looting stays as cheap as it was.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { applyTransfer } from '../../../src/systems/item/itemTransfer.js';
import { goldStack } from '../../../src/systems/inventory.js';
import { ownStorageWindow } from '../../../src/systems/ownStorage.js';
import { createOnlineCheckpointClock } from '../../../src/systems/online/onlineCheckpointClock.js';

/** A single piece of armour with an id, as the realm's save names one. @param {string} uid */
const cuirass = (uid) => ({ group: 'Armor', templateIndex: 102, name: 'Cuirass', uid });

/**
 * The checkpoint clock a realm character's world runs, over a session that stands. Each frame runs only a checkpoint
 * that was asked: the periodic one is never due on this clock.
 */
function realmClock() {
  const session = { lost: null, savedAt: 0, missedSince: null, busy: false, onCheckpointAnswered: null };
  let checkpointsRun = 0;
  let lastCheckpointAt = 0;
  const clock = createOnlineCheckpointClock({
    session,
    checkpoint: () => {
      checkpointsRun += 1;
      lastCheckpointAt += 1;
    },
    lastAt: () => lastCheckpointAt,
    say: () => {},
    now: () => 0,
  });
  /** Runs one frame and answers how many checkpoints it ran. */
  const frame = () => {
    const before = checkpointsRun;
    clock.frame(lastCheckpointAt);
    return checkpointsRun - before;
  };
  return { frame };
}

/** A take into the pack, as both inventory windows make it. */
const takeInto = (/** @type {any} */ entity, /** @type {any[]} */ from, /** @type {any} */ item) =>
  applyTransfer(item, { amount: 1 }, from, entity.items, { entity, toPlayer: true });

test('a piece taken out of the character\'s own chest asks one checkpoint, on the next frame (mutant: no ask)', () => {
  const { frame } = realmClock();
  frame();
  const chest = [cuirass('aaaaaaaaaaaaaaaa'), cuirass('bbbbbbbbbbbbbbbb')];
  const loot = { storage: true, items: () => chest };
  ownStorageWindow(loot);
  const entity = { items: [] };
  const list = loot.items();
  assert.ok(takeInto(entity, list, list[0]), 'the piece landed');
  assert.ok(takeInto(entity, list, list[0]), 'and the next');
  assert.equal(entity.items.length, 2);
  assert.equal(frame(), 1, 'one checkpoint for the takes of one frame');
  assert.equal(frame(), 0, 'and no more');
});

test('a piece taken out of the wagon asks a checkpoint too: the save holds it in the wagon until one goes', () => {
  const { frame } = realmClock();
  frame();
  const entity = { items: [], wagonItems: [cuirass('cccccccccccccccc')] };
  assert.ok(takeInto(entity, entity.wagonItems, entity.wagonItems[0]));
  assert.equal(frame(), 1);
});

test('a take that is no such move asks none: a body\'s piece, a stranger\'s cupboard, coin, a piece put away', () => {
  const { frame } = realmClock();
  frame();
  const entity = { items: [], wagonItems: [] };
  const body = [cuirass('dddddddddddddddd')];
  assert.ok(takeInto(entity, body, body[0]), 'a body\'s piece is the server\'s grant, in the save already');
  const cupboard = [cuirass('eeeeeeeeeeeeeeee')];
  const stranger = { storage: false, items: () => cupboard };
  ownStorageWindow(stranger);
  assert.ok(takeInto(entity, stranger.items(), cupboard[0]), 'a stranger\'s cupboard is nobody\'s storage');
  const chest = [goldStack(25)];
  const own = { storage: true, items: () => chest };
  ownStorageWindow(own);
  const ownList = own.items();
  assert.equal(takeInto(entity, ownList, ownList[0]), null, 'coin goes to the purse, which the home counts as told');
  const put = applyTransfer(entity.items[0], { amount: 1 }, entity.items, entity.wagonItems, { entity, fromLocal: true });
  assert.ok(put, 'a piece put into the wagon');
  assert.equal(frame(), 0, 'nothing asked');
});
