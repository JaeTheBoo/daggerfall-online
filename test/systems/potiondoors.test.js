// Online no loot door finds a potion but a caster's body: Daggerfall Unity's random potion on a foe and a pile, the
// Healing and Restore Power extras, a party's bonus supplies, a searched container's and a wreck's. Each still draws
// its dice, so the draws after it read the dice they did. Offline every door is as it was.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { foundPotion, randomlyAddPotion } from '../../src/systems/loot/loot.js';
import { maybeAddHealingPotion, maybeAddMagickaPotion, lootHealingPotion, lootMagickaPotion } from '../../src/systems/healingSupply.js';
import { rollBonusSupplies } from '../../src/systems/roomLoot.js';
import { rollSearchLoot, searchMinters } from '../../src/systems/searchables.js';
import { isPotion } from '../../src/systems/item/itemKinds.js';

/** Dice that throw `throws` in turn, then the last again, counting each throw in `drawn`. */
const dice = (throws, drawn = { n: 0 }) => () => throws[Math.min(drawn.n++, throws.length - 1)];
/** A seeded stream in [0, 1). @param {number} seed */
const seeded = (seed) => () => (seed = (seed * 1103515245 + 12345) % 2 ** 31) / 2 ** 31;

/** Runs `run` as an online page. @template T @param {() => T} run @returns {T} */
function online(run) {
  const had = Object.getOwnPropertyDescriptor(globalThis, 'location');
  Object.defineProperty(globalThis, 'location', { value: { search: '?online' }, configurable: true, writable: true });
  try {
    return run();
  } finally {
    if (had) Object.defineProperty(globalThis, 'location', had);
    else delete globalThis.location;
  }
}

test("Daggerfall Unity's random potion: offline on a hit, online none, its two dice drawn either way (mutants: the door open online; the potion's die skipped)", () => {
  const offline = [];
  const drawnOff = { n: 0 };
  randomlyAddPotion(100, offline, dice([0, 0.5], drawnOff));
  assert.equal(offline.length, 1);
  const on = [];
  const drawnOn = { n: 0 };
  online(() => randomlyAddPotion(100, on, dice([0, 0.5], drawnOn)));
  assert.deepEqual(on, []);
  assert.deepEqual([drawnOff.n, drawnOn.n], [2, 2]);
  const drawn = { n: 0 };
  assert.equal(online(() => foundPotion(dice([0.5], drawn))), null);
  assert.equal(drawn.n, 1);
  assert.ok(isPotion(/** @type {any} */ (foundPotion(dice([0.5])))));
});

test('the Healing and Restore Power extras: offline on a hit, online none, one die each either way (mutants: the healing door open; the magicka door open)', () => {
  const off = [];
  assert.equal(maybeAddHealingPotion(off, 100, dice([0])), true);
  assert.equal(maybeAddMagickaPotion(off, 100, dice([0])), true);
  assert.equal(off.length, 2);
  const on = [];
  const drawn = { n: 0 };
  online(() => {
    assert.equal(maybeAddHealingPotion(on, 100, dice([0], drawn)), false);
    assert.equal(maybeAddMagickaPotion(on, 100, dice([0], drawn)), false);
    assert.equal(lootHealingPotion(), null);
    assert.equal(lootMagickaPotion(), null);
  });
  assert.deepEqual([on.length, drawn.n], [0, 2]);
});

test("a party's bonus supplies hold no potion online, and draw the dice they did (mutants: a bonus potion minted)", () => {
  const drawnOn = { n: 0 };
  const drawnOff = { n: 0 };
  const on = online(() => rollBonusSupplies([], 'enemy', 0, 8, dice([0], drawnOn)));
  const off = rollBonusSupplies([], 'enemy', 0, 8, dice([0], drawnOff));
  assert.ok(!on.some((item) => isPotion(item)), 'online');
  assert.ok(off.some((item) => isPotion(item)), 'offline');
  assert.equal(drawnOn.n, drawnOff.n);
});

test("a searched shelf's potion is drawn again as another good online, as ammunition is (mutants: the search's potion minted)", () => {
  const minters = searchMinters();
  assert.ok(isPotion(/** @type {any} */ (minters.potion(1, dice([0.5])))));
  assert.equal(online(() => minters.potion(1, dice([0.5]))), null);
  let onlineGoods = 0;
  let offlinePotions = 0;
  for (let seed = 1; seed <= 40; seed++) {
    const found = online(() => rollSearchLoot('shelf', 5, minters, seeded(seed)));
    assert.ok(!found.some((item) => isPotion(item)), `online no potion (${seed})`);
    onlineGoods += found.length - 1;
    offlinePotions += rollSearchLoot('shelf', 5, minters, seeded(seed)).filter((item) => isPotion(item)).length;
  }
  assert.ok(onlineGoods > 40, `the slots still filled: ${onlineGoods} goods on 40 shelves`);
  assert.ok(offlinePotions > 10, `offline ${offlinePotions} potions`);
});

test("a wreck's potion is found through the same door (mutants: the wreck's own potion)", () => {
  const src = readFileSync(new URL('../../src/scenes/world.js', import.meta.url), 'utf8');
  assert.match(src, /kind === 'potion' \? foundPotion\(roll\)/);
  assert.doesNotMatch(src, /createRandomPotion/);
});
