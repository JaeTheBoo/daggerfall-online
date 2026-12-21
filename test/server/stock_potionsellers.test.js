// @ts-check
// The game server grades a potion seller by its building and its town (game-server/src/sellerPlaces.js) and rolls its
// potions at that grade (stockRolls.js): over the game's own files every Bay Alchemist grades as the design counts
// them, an Alchemist's counter holds the staples and its province's own, a general store Restore Health, a hall's Buy
// Potions the staples. A seat the files do not name sells as an Apprentice.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { judgePlacesSetup } from '../../game-server/src/judgePlaces.js';
import { rollStock } from '../../game-server/src/stockRolls.js';
import { sellerOf, potionSellerAt, sellerProsperity, sellsPotions, UNREAD_SELLER } from '../../game-server/src/sellerPlaces.js';
import { stockKey } from '../../src/net/realm/stockBook.js';
import { actPlaceOf } from '../../src/systems/actPlace.js';
import { sellerGrade, stapleBottles, storeHealthBottles, provinceOwnEffects, POTION_STAPLES } from '../../src/net/potionShelfLaw.js';
import { gradedPotion } from '../../src/net/potionGrades.js';
import { townProsperity, townKeyOf, townDayOf, TOWN_BASE } from '../../src/net/townEconLaw.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { LAYOUT_TAG_UNIT } from '../../src/world/interior/layoutRoomKey.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** The Bay's Alchemists by grade, Novice first, as the design counts them from MAPS.BSA. */
const BAY_ALCHEMISTS = [211, 305, 395, 154];
/** A stock day, a level and a gender to roll a list at; any would do. */
const DAY = 40;
const SHEET = { lv: 5, g: 'male' };

/** Each Bay building of the types `types` wants, by type, its room's key as the game spells it (no key is 0, so a town's first building is the tag's unit), in map order. @param {any} files @param {number[]} types */
function bayRooms(files, types) {
  /** @type {Map<number, string[]>} */
  const rooms = new Map(types.map((t) => [t, []]));
  const maps = files.maps;
  for (let r = 0; r < maps.regionCount; r++) {
    const region = maps.getRegion(r);
    for (let i = 0; i < (region?.mapTable?.length ?? 0); i++) {
      const location = maps.getLocation(r, i);
      const grid = location?.exterior?.exteriorData;
      if (!grid) continue;
      const id = region.mapTable[i].mapId >>> 0;
      for (let x = 0; x < grid.width; x++)
        for (let y = 0; y < grid.height; y++) {
          const head = files.blocks.getBlockByName(files.blocks.checkName(maps.getRmbBlockName(location, x, y)))?.rmbBlock?.fldHeader;
          for (let record = 0; record < (head?.numBlockDataRecords ?? 0); record++)
            rooms.get(head.buildingDataList[record].buildingType)?.push(`interior:m${id}.${(x << 16) | (y << 8) | record || LAYOUT_TAG_UNIT}`);
        }
    }
  }
  return rooms;
}
/** The list `s` at `seat` on the day. @param {string} seat @param {any} s */
const rolled = (seat, s) => rollStock({ key: stockKey(seat, DAY, s), seat, day: DAY, s, ...SHEET }).items;
/** A potion's one effect. @param {any} it */
const effectOf = (it) => it.mix?.e?.[0]?.[0];

let rooms = /** @type {Map<number, string[]>} */ (new Map());
if (!skip) {
  judgePlacesSetup({ arena2: ARENA2 });
  rooms = bayRooms(loadGameFiles(ARENA2), [BUILDING_TYPES.Alchemist, BUILDING_TYPES.GeneralStore, BUILDING_TYPES.Temple]);
}

test("every Bay Alchemist grades by its building's quality and its town's blocks, as the design counts them (mutants: the quality or the blocks unread)", { skip, timeout: 120_000 }, () => {
  const tally = [0, 0, 0, 0];
  for (const seat of rooms.get(BUILDING_TYPES.Alchemist) ?? []) {
    const read = sellerOf(seat);
    assert.ok(read, `${seat}: the files name the seller`);
    tally[sellerGrade(read.quality, read.blocks)]++;
  }
  assert.deepEqual(tally, BAY_ALCHEMISTS);
});

test("an Alchemist's counter holds the staples by its town's Prosperity and its province's own, at its grade (mutants: the seller unhanded)", { skip }, () => {
  const seat = /** @type {string} */ ((rooms.get(BUILDING_TYPES.Alchemist) ?? [])[0]);
  const place = actPlaceOf({ at: seat });
  const seller = potionSellerAt(seat, place);
  const read = /** @type {any} */ (sellerOf(seat));
  assert.equal(seller.grade, sellerGrade(read.quality, read.blocks));
  const potions = rolled(seat, { k: 'shelf', i: 0, bt: BUILDING_TYPES.Alchemist }).filter((it) => it.mix);
  for (const it of potions) assert.deepEqual(it.mix, gradedPotion(effectOf(it), seller.grade)?.record, `${it.name} at the seller's grade`);
  for (const [effect, count] of stapleBottles(seller.prosperity)) assert.equal(potions.find((it) => effectOf(it) === effect)?.stackCount, count, effect);
  const own = potions.filter((it) => !POTION_STAPLES.includes(effectOf(it)));
  assert.ok(own.length >= 2 && own.every((it) => provinceOwnEffects(seller.region).includes(effectOf(it))), "its province's own");
  assert.equal(rolled(seat, { k: 'shelf', i: 1, bt: BUILDING_TYPES.Alchemist }).filter((it) => it.mix).length, 0, 'none behind the counter');
});

test("a general store's counter holds Restore Health by its quality, and a hall's Buy Potions the staples (mutants: the hall's old potions)", { skip }, () => {
  const store = /** @type {string} */ ((rooms.get(BUILDING_TYPES.GeneralStore) ?? [])[0]);
  const read = /** @type {any} */ (sellerOf(store));
  const bottles = rolled(store, { k: 'shelf', i: 0, bt: BUILDING_TYPES.GeneralStore }).filter((it) => it.mix);
  assert.deepEqual(bottles.map(effectOf), ['restoreHealth']);
  assert.equal(bottles[0].stackCount, storeHealthBottles(read.quality));
  const temple = /** @type {string} */ ((rooms.get(BUILDING_TYPES.Temple) ?? [])[0]);
  const seller = potionSellerAt(temple, actPlaceOf({ at: temple }));
  const shelf = rolled(temple, { k: 'guild', i: 1, bt: BUILDING_TYPES.Temple });
  assert.deepEqual(shelf.map(effectOf), [...POTION_STAPLES], 'the staples, and nothing else');
  for (const it of shelf) assert.deepEqual(it.mix, gradedPotion(effectOf(it), seller.grade)?.record);
});

test('only a counter shelf and Buy Potions read the seller; a seat the files do not name sells as an Apprentice (mutants: the fallback)', { skip }, () => {
  assert.equal(sellsPotions({ k: 'shelf', i: 0 }, BUILDING_TYPES.Alchemist), true);
  assert.equal(sellsPotions({ k: 'shelf', i: 1 }, BUILDING_TYPES.Alchemist), false);
  assert.equal(sellsPotions({ k: 'shelf', i: 0 }, BUILDING_TYPES.Armorer), false);
  assert.equal(sellsPotions({ k: 'guild', i: 1 }, BUILDING_TYPES.Temple), true);
  assert.equal(sellsPotions({ k: 'guild', i: 2 }, BUILDING_TYPES.Temple), false);
  const nowhere = 'interior:m1.65536';
  assert.equal(sellerOf(nowhere), null);
  const seller = potionSellerAt(nowhere, null);
  assert.deepEqual([seller.grade, seller.quality, seller.prosperity, seller.region], [sellerGrade(UNREAD_SELLER.quality, UNREAD_SELLER.blocks), UNREAD_SELLER.quality, TOWN_BASE, null]);
  assert.equal(seller.grade, 1, 'an Apprentice');
});

test("a town's Prosperity is its size's and its market's on the real day; a place with no economy the middle (mutants: the day unread)", { skip }, () => {
  const seat = /** @type {string} */ ((rooms.get(BUILDING_TYPES.Alchemist) ?? [])[0]);
  const place = /** @type {any} */ (actPlaceOf({ at: seat }));
  const now = Date.UTC(2026, 11, 20);
  const want = townProsperity({ key: townKeyOf(place.mapPixel.x, place.mapPixel.y), type: place.locationType, day: townDayOf(now) });
  assert.equal(sellerProsperity(place, null, now), want);
  const days = new Set(Array.from({ length: 30 }, (_, d) => sellerProsperity(place, null, now + d * 86_400_000)));
  assert.ok(days.size > 1, 'it moves from day to day');
  const still = Array.from({ length: 30 }, (_, d) => sellerProsperity({ ...place, locationType: 7 }, null, now + d * 86_400_000));
  assert.deepEqual(new Set(still), new Set([TOWN_BASE]), 'a place with no economy, every day');
});
