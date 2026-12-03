// A character's storage, as its home holds it (server/src/characterHome.js `_packed`, systems/item/possessedItems.js):
// the wagon, the caravan's chests, an online home's chests, a ship's cabin and a chest the player placed are all the
// character's own lists. What is stored in them stays, comes back with no word, and nothing can be spawned into them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../src/characters/weapons.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { stacks } from '../../src/net/realm/pieceBook.js';
import { standHome } from '../homeHarness.mjs';

const sword = (more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1, ...more });
const arrows = (/** @type {number} */ n) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, stackCount: n });
const CARAVAN = 'Caravan [WAGONS1]';
const HOME = 'OnlineHome [MapID=77, BuildingKey=5]';
const CABIN = 'SailingCabin [UID=boat-1]';
/** Every piece a save holds in the stores, as ids and counts, by where it lies. @param {any} save */
const stored = (save) => {
  const ids = (/** @type {any[]} */ list) => (list ?? []).map((it) => it.uid ?? it.stackCount);
  const scene = (/** @type {string} */ name) => (save.sceneCache?.scenes ?? []).find((/** @type {any} */ s) => s.sceneName === name);
  return {
    pack: ids(save.items),
    wagon: ids(save.wagonItems),
    caravan: ids(scene(CARAVAN)?.lootContainers?.[0]?.items),
    home: ids(scene(HOME)?.lootContainers?.[0]?.items),
    placed: ids(scene(HOME)?.decorItems?.chest1),
    cabin: ids(scene(CABIN)?.lootContainers?.[0]?.items),
  };
};
const scenes = (/** @type {{ caravan?: any[], home?: any[], placed?: any[], cabin?: any[] }} */ o) => ({
  scenes: [
    { sceneName: CARAVAN, lootContainers: [{ key: 'container:0', items: o.caravan ?? [] }] },
    { sceneName: HOME, lootContainers: [{ key: 'container:0', items: o.home ?? [] }], decorItems: { chest1: o.placed ?? [] } },
    { sceneName: CABIN, lootContainers: [{ key: 'container:0', items: o.cabin ?? [] }] },
  ],
});

test('home storage: what is stored in the wagon, the caravan, the home, a placed chest and a cabin stays the character\'s, and comes back with no word', async () => {
  const A = await standHome('on', { items: [sword(), sword({ material: 7 }), arrows(40)] });
  const [one, two] = A.kept().items.filter((/** @type {any} */ it) => !stacks(it));
  // he puts everything away: a sword in the caravan's chest, a sword in the cabin, arrows in four places
  const away = await A.checkpoint({
    ...A.kept(),
    items: [arrows(5)],
    wagonItems: [arrows(5)],
    sceneCache: scenes({ caravan: [one, arrows(10)], home: [arrows(10)], placed: [arrows(10)], cabin: [two] }),
  });
  assert.deepEqual(stored(away), { pack: [5], wagon: [5], caravan: [one.uid, 10], home: [10], placed: [10], cabin: [two.uid] });
  assert.equal(A.home.held.flags ?? null, null);
  // a save later, with nothing touched, it all still stands
  assert.deepEqual(stored(await A.checkpoint(A.kept())), stored(away));
  // and he takes it all back into the pack
  const back = await A.checkpoint({ ...A.kept(), items: [one, two, arrows(40)], wagonItems: [], sceneCache: scenes({}) });
  assert.deepEqual([stored(back).pack, A.home.held.flags ?? null], [[one.uid, two.uid, 40], null]);
});

test('home storage: nothing can be spawned into a store - a piece the home never accepted is dropped from it, and a stack is held to the home\'s count', async () => {
  const A = await standHome('on', { items: [sword(), arrows(40)] });
  const mine = A.kept().items.find((/** @type {any} */ it) => !stacks(it));
  const forged = await A.checkpoint({
    ...A.kept(),
    items: [mine, arrows(40)],
    wagonItems: [sword({ material: 8 })],
    sceneCache: scenes({ caravan: [sword({ material: 9 }), arrows(500)], home: [{ ...mine }], placed: [sword({ material: 7 })], cabin: [arrows(60)] }),
  });
  assert.deepEqual(stored(forged), { pack: [mine.uid, 40], wagon: [], caravan: [], home: [], placed: [], cabin: [] }, 'the spawned pieces, the copy and the extra arrows are gone');
  assert.deepEqual(Object.keys(A.home.held.flags ?? {}).sort(), ['item-copy', 'item-piece', 'item-stack']);
});
