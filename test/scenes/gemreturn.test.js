// The watch that gives set ordinary gems back online (src/scenes/gemReturnHost.js): which pieces it asks for, what the
// player is told, and what it leaves alone.
import '../chargenDom.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';

import { weaponOfMaterial } from '../../src/combat/enemyEquipment.js';
import { createGemReturn } from '../../src/scenes/gemReturnHost.js';
import { applyRarity, setGem, SOCKET_EMPTY, socketGems } from '../../src/systems/loot/lootRarity.js';
import { returnSetGems } from '../../src/systems/reforge.js';

const realLocation = globalThis.location;
/** Play the page online or offline, as its address says it. @param {boolean} isOnline */
const playOnline = (isOnline) => {
  globalThis.location = /** @type {any} */ ({ search: isOnline ? '?online=1' : '' });
};
test.beforeEach(() => playOnline(true));
test.after(() => {
  globalThis.location = realLocation;
});

/** A Magic longsword with one gem set in it for each of `gems`. @param {...string} gems */
function setWith(...gems) {
  const sword = weaponOfMaterial(120, 1);
  applyRarity(sword, 'magic', () => 0.5);
  sword.isIdentified = true;
  sword.sockets = gems.map(() => SOCKET_EMPTY);
  for (const gem of gems) setGem(sword, gem);
  return sword;
}
/** The watch over a pack of `items`, with the home's answer faked by `ask`. */
function stand(items, ask = async (player, item) => returnSetGems(item, player)) {
  const player = { items, characterId: 'mine' };
  const said = [];
  const asked = [];
  let changes = 0;
  const watch = createGemReturn({
    player,
    say: (text) => said.push(text),
    changed: () => (changes += 1),
    ask: (entity, item) => {
      asked.push(item);
      return ask(entity, item);
    },
  });
  return { player, said, asked, watch, changes: () => changes };
}

test('each piece of the pack with ordinary gems set is emptied into the pack in turn, its sockets left open, and the player is told once', async () => {
  const [one, two, plain] = [setWith('ruby'), setWith('emerald', 'perfect-ruby'), setWith()];
  const s = stand([one, plain, two]);
  await s.watch.look();
  assert.deepEqual([s.asked.length, s.changes(), s.said.length], [2, 1, 1]);
  assert.match(s.said[0], /^The gems set in 2 of your pieces are back in your pack/);
  assert.deepEqual(
    [one, two].map((it) => [socketGems(it), it.sockets]),
    [
      [[], ['empty']],
      [[], ['empty', 'empty']],
    ],
  );
  assert.equal(s.player.items.filter((it) => it.group === 'Gems').length, 3);
  await s.watch.look();
  assert.deepEqual([s.asked.length, s.said.length], [2, 1], 'nothing is left to ask for');
  const alone = stand([setWith('ruby')]);
  await alone.watch.look();
  assert.match(alone.said[0], /^The gems set in your .*Longsword.* are back in your pack\. Its sockets stay open\.$/);
});

test('one the home does not empty is left alone for a while, and asked for again after it', async () => {
  const s = stand([setWith('ruby')], async () => ({ ok: false }));
  await s.watch.look();
  for (let look = 0; look < 14; look++) await s.watch.look();
  assert.deepEqual([s.asked.length, s.said.length, s.changes()], [1, 0, 0]);
  await s.watch.look();
  assert.equal(s.asked.length, 2);
});

test('nothing is asked for offline, while an ask is out, or for the pack of another character', async () => {
  playOnline(false);
  const offline = stand([setWith('ruby')]);
  await offline.watch.look();
  assert.equal(offline.asked.length, 0, 'offline a set gem stays set');
  playOnline(true);
  let answer = (/** @type {any} */ _done) => {};
  const slow = stand([setWith('ruby'), setWith('emerald')], () => new Promise((resolve) => (answer = resolve)));
  const first = slow.watch.look();
  await slow.watch.look();
  assert.equal(slow.asked.length, 1);
  slow.player.characterId = 'another';
  answer({ ok: true });
  await first;
  assert.deepEqual([slow.asked.length, slow.said.length], [1, 1], 'the second piece is not asked for');
});
