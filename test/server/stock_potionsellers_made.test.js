// @ts-check
// A potion seller past the Bay grades as a Bay one does (game-server/src/sellerPlaces.js): Torval's Alchemist, in a
// capital the port made in Elsweyr, is read under Beautiful Cities as its page stands it, and its counter holds
// Elsweyr's own potions. A Bay seller whose key names the town packs is read under them. Its own file, so the continent
// is installed in this process for it alone.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup } from '../../game-server/src/actVerdict.js';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { madeTown, madeBuildingType } from '../../game-server/src/madeBuildings.js';
import { openTownPacks } from '../../game-server/src/interiors.js';
import { rollStock } from '../../game-server/src/stockRolls.js';
import { sellerOf, potionSellerAt } from '../../game-server/src/sellerPlaces.js';
import { stockKey } from '../../src/net/realm/stockBook.js';
import { actPlaceOf } from '../../src/systems/actPlace.js';
import { sellerGrade, provinceOwnEffects, POTION_STAPLES } from '../../src/net/potionShelfLaw.js';
import { gradedPotion } from '../../src/net/potionGrades.js';
import { configureLayoutPins, layoutStampOfVisit, LAYOUT_MOD_VERSIONS } from '../../src/systems/layoutPins.js';
import { interiorLocationKey } from '../../src/world/interior/interiorShared.js';
import { capitalPlaceId } from '../../src/world/tamrielCapitals.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** Torval, Elsweyr's capital, laid out by Beautiful Cities. */
const TORVAL = capitalPlaceId(5);
const ELSWEYR = 68;
const CITIES = 'beautiful-cities';
/** Cromham's General Store, block (0,0) record 11, in a Bay village both town packs lay out: their draw hands it
 *  quality 8, where Daggerfall's own blocks hand that record 4. */
const CROMHAM_STORE = interiorLocationKey(132198935, 11, 'beautiful-villages+beautiful-cities');
const CROMHAM_BARE = interiorLocationKey(132198935, 11, null);
const CROMHAM_QUALITY = Object.freeze({ packs: 8, bare: 4 });
/** The most records a block lists. */
const BLOCK_RECORDS_MAX = 64;
const DAY = 40;

/** The first building of `type` in a made town, under its stamp. @param {any} files @param {any} town @param {string} stamp @param {number} type */
function firstOfType(files, town, stamp, type) {
  const grid = town.exterior.exteriorData;
  for (let x = 0; x < grid.width; x++)
    for (let y = 0; y < grid.height; y++)
      for (let record = 0; record < BLOCK_RECORDS_MAX; record++) {
        const room = /** @type {string} */ (interiorLocationKey(TORVAL, (x << 16) | (y << 8) | record, stamp));
        const at = madeBuildingType(files, room);
        if (at == null) break;
        if (at === type) return room;
      }
  return null;
}

test("Torval's Alchemist grades by its building and its capital's blocks, and sells Elsweyr's own (mutants: a made town unread)", { skip, timeout: 600_000 }, async () => {
  await judgeSetup({ arena2: ARENA2 });
  const files = loadGameFiles(ARENA2);
  openTownPacks(files);
  configureLayoutPins({ vendorOn: (vendor) => vendor === CITIES, vendorVersion: (vendor) => LAYOUT_MOD_VERSIONS[vendor] });
  const torval = madeTown(files, TORVAL, 2);
  assert.ok(torval?.exterior?.exteriorData, 'Torval stands under Beautiful Cities');
  const stamp = /** @type {string} */ (layoutStampOfVisit(TORVAL, torval));
  const room = firstOfType(files, torval, stamp, BUILDING_TYPES.Alchemist);
  assert.ok(room, 'Torval holds an Alchemist');
  const read = sellerOf(room);
  assert.ok(read && read.quality >= 1 && read.quality <= 20, `its quality is the files': ${read?.quality}`);
  const grid = torval.exterior.exteriorData;
  assert.equal(read.blocks, grid.width * grid.height, "its capital's blocks");
  const place = actPlaceOf({ at: room });
  assert.equal(place?.regionIndex, ELSWEYR);
  const seller = potionSellerAt(room, place);
  assert.equal(seller.grade, sellerGrade(read.quality, read.blocks));
  const s = { k: 'shelf', i: 0, bt: BUILDING_TYPES.Alchemist };
  const potions = rollStock({ key: stockKey(room, DAY, s), seat: room, day: DAY, s, lv: 5, g: 'male' }).items.filter((it) => it.mix);
  assert.ok(potions.length > POTION_STAPLES.length, 'the staples and its own');
  for (const it of potions) assert.deepEqual(it.mix, gradedPotion(it.mix.e[0][0], seller.grade)?.record);
  const own = potions.filter((it) => !POTION_STAPLES.includes(it.mix.e[0][0]));
  assert.ok(own.every((it) => provinceOwnEffects(ELSWEYR).includes(it.mix.e[0][0])), "Elsweyr's own");

  // a Bay seller whose key names both town packs is read under them, as its page stands the village
  const bay = sellerOf(/** @type {string} */ (CROMHAM_STORE));
  assert.deepEqual([bay?.quality, sellerOf(/** @type {string} */ (CROMHAM_BARE))?.quality], [CROMHAM_QUALITY.packs, CROMHAM_QUALITY.bare], 'the packs draw the store');
  assert.equal(actPlaceOf({ at: /** @type {string} */ (CROMHAM_STORE) })?.building?.type, BUILDING_TYPES.GeneralStore, 'and the judge reads it as before');
});
