// A seller's potions online (src/systems/potionShelves.js): each brewed at the seller's grade. An Alchemist's counter
// holds the staples and a few of its province's own, and the apparatus its grade sells; a general store's Restore
// Health; a hall's Buy Potions the staples. Offline the shelves are Daggerfall Unity's, the Healing shelf with them.
import { modsOff } from '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { shopPotions, staplePotions, provincePotions } from '../../src/systems/potionShelves.js';
import { stapleBottles, provinceOwnEffects, provinceOwnCount, storeHealthBottles, POTION_STAPLES } from '../../src/net/potionShelfLaw.js';
import { gradedPotion } from '../../src/net/potionGrades.js';
import { counterApparatus, APPRENTICE_APPARATUS } from '../../src/systems/alchemistStock.js';
import { stockShopShelf } from '../../src/systems/shopStock.js';
import { onShopShelfStocked } from '../../src/systems/roleplayRealismItems/rriKits.js';
import { _resetModSettings } from '../../src/systems/modSettings.js';
import { isPotion } from '../../src/systems/item/itemKinds.js';
import { MIX_APPARATUS } from '../../src/net/mixTables.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';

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
/** The one effect a potion carries. @param {any} it */
const effectOf = (it) => it.mix?.e?.[0]?.[0];
/** A seller of the Bay. */
const SELLER = Object.freeze({ grade: 2, quality: 14, prosperity: 70, region: 17 });

test("an Alchemist's potions: the staples at Prosperity's counts and its province's own, all at its grade (mutants: a count; the grade unread)", () => {
  const items = shopPotions(BUILDING_TYPES.Alchemist, SELLER, seeded(7));
  for (const it of items) {
    assert.ok(isPotion(it), `${it.name} is a potion`);
    const made = gradedPotion(effectOf(it), SELLER.grade);
    assert.deepEqual(it.mix, made?.record, `${it.name} is brewed at the seller's grade`);
    assert.equal(it.value, made?.value);
  }
  for (const [effect, count] of stapleBottles(SELLER.prosperity))
    assert.equal(items.find((it) => effectOf(it) === effect)?.stackCount, count, `${effect}: ${count} bottles`);
  const own = items.filter((it) => !POTION_STAPLES.includes(effectOf(it)));
  assert.equal(own.length, provinceOwnCount(SELLER.prosperity));
  assert.equal(new Set(own.map(effectOf)).size, own.length, 'each a different one');
  for (const it of own) {
    assert.equal(it.stackCount, 1);
    assert.ok(provinceOwnEffects(SELLER.region).includes(effectOf(it)), `${effectOf(it)} is the province's own`);
  }
});

test("the province's own are the shelf's day's draw, and only those its grade brews (mutants: the draw fixed; a weak effect let in)", () => {
  const drawn = new Set();
  for (let seed = 1; seed <= 40; seed++) for (const it of provincePotions(SELLER, seeded(seed))) drawn.add(effectOf(it));
  assert.ok(drawn.size > 10, `many days draw many: ${drawn.size}`);
  const novice = { ...SELLER, grade: 0 };
  for (let seed = 1; seed <= 200; seed++) {
    const own = provincePotions(novice, seeded(seed));
    assert.equal(own.length, provinceOwnCount(novice.prosperity), `seed ${seed}: as many as Prosperity stocks`);
    for (const it of own) assert.ok(gradedPotion(effectOf(it), 0), `${effectOf(it)} brews at Novice`);
  }
  assert.equal(gradedPotion('reflect', 0), null, 'Reflect is too weak at Novice to count');
});

test("a general store's Restore Health by its quality; a hall's staples; another shop none (mutants: the store's quality unread)", () => {
  const store = shopPotions(BUILDING_TYPES.GeneralStore, SELLER, seeded(3));
  assert.deepEqual(store.map(effectOf), ['restoreHealth']);
  assert.equal(store[0].stackCount, storeHealthBottles(SELLER.quality));
  assert.equal(shopPotions(BUILDING_TYPES.GeneralStore, { ...SELLER, quality: 3 }, seeded(3))[0].stackCount, 1);
  assert.deepEqual(staplePotions(SELLER).map(effectOf), [...POTION_STAPLES]);
  assert.deepEqual(shopPotions(BUILDING_TYPES.Armorer, SELLER, seeded(3)), []);
});

test("an Alchemist's counter apparatus: the Apprentice set, the Journeyman's from Journeyman, the Master's at Expert, never the Grandmaster's (mutants: a grade's set)", () => {
  const tier = (/** @type {string} */ t) => MIX_APPARATUS.filter((tool) => tool.tier === t).map((tool) => tool.template);
  assert.deepEqual(counterApparatus(0), [...APPRENTICE_APPARATUS]);
  assert.deepEqual(counterApparatus(1), [...APPRENTICE_APPARATUS]);
  assert.deepEqual(counterApparatus(2), [...APPRENTICE_APPARATUS, ...tier('journeyman')]);
  assert.deepEqual(counterApparatus(3), [...APPRENTICE_APPARATUS, ...tier('journeyman'), ...tier('master')]);
  for (const template of tier('grandmaster')) assert.ok(!counterApparatus(3).includes(template), 'the Grandmaster set is found, never sold');
});

test("online an Alchemist's counter shelf holds its grade's potions and apparatus, none of the Healing shelf's (mutants: the seller unhanded; the Healing kept)", () => {
  const shelf = online(() => stockShopShelf({ buildingType: BUILDING_TYPES.Alchemist, quality: 10 }, {}, { rolls: seeded(11), shelfIndex: 0, region: SELLER.region, seller: SELLER }));
  const potions = shelf.filter(isPotion);
  assert.ok(potions.length > 0 && potions.every((it) => it.mix), 'every potion is brewed at a grade');
  assert.equal(potions.find((it) => effectOf(it) === 'restoreHealth')?.stackCount, stapleBottles(SELLER.prosperity)[0][1]);
  for (const template of counterApparatus(SELLER.grade)) assert.ok(shelf.some((it) => it.templateIndex === template), `${template} on the counter`);
  const later = online(() => stockShopShelf({ buildingType: BUILDING_TYPES.Alchemist, quality: 10 }, {}, { rolls: seeded(11), shelfIndex: 1, region: SELLER.region, seller: SELLER }));
  assert.equal(later.filter(isPotion).length, 0, 'a shelf behind the counter holds none');
  const offline = stockShopShelf({ buildingType: BUILDING_TYPES.Alchemist, quality: 10 }, {}, { rolls: seeded(11), shelfIndex: 0 });
  assert.ok(offline.some((it) => isPotion(it) && !it.mix), "offline the Healing shelf is Daggerfall Unity's potions");
});

test("Roleplay & Realism's random potions stock an Alchemist offline, none online (mutants: the online gate)", () => {
  _resetModSettings();
  const stocked = (/** @type {boolean} */ on) => {
    const run = () => onShopShelfStocked([], { buildingType: BUILDING_TYPES.Alchemist, quality: 10 }, { rolls: () => 0.55 });
    return (on ? online(run) : run()).length;
  };
  assert.ok(stocked(false) > 0, 'offline');
  assert.equal(stocked(true), 0, 'online');
  modsOff();
});
