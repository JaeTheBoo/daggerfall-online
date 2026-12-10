// @ts-check
// A judge's thread types a building of a town past the Bay the same whatever it read before. Reading a pack-laid Bay
// building takes the world-data door down after it, and a made town's shop typed on what was left read off the wrong
// blocks: as no shop, so every shelf it stocked was empty. Its own file, so no other test has installed the continent
// in this process first.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup } from '../../game-server/src/actVerdict.js';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { madeTown, madeBuildingType } from '../../game-server/src/madeBuildings.js';
import { openTownPacks } from '../../game-server/src/interiors.js';
import { rollStock } from '../../game-server/src/stockRolls.js';
import { stockKey } from '../../src/net/realm/stockBook.js';
import { actPlaceOf } from '../../src/systems/actPlace.js';
import { isShop } from '../../src/systems/shopStock.js';
import { configureLayoutPins, layoutStampOfVisit, LAYOUT_MOD_VERSIONS } from '../../src/systems/layoutPins.js';
import { interiorLocationKey } from '../../src/world/interior/interiorShared.js';
import { capitalPlaceId } from '../../src/world/tamrielCapitals.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const ALINOR = capitalPlaceId(3);
/** Torval: three of its shops, the General Store at block (2,4) record 9 among them, stand only under Beautiful Cities. */
const TORVAL = capitalPlaceId(5);
const CITIES = 'beautiful-cities';
/** Block (2,6), record 9: Alinor's Mages Guild under Beautiful Cities, a house on Daggerfall's own blocks. */
const ALINOR_GUILD = (2 << 16) | (6 << 8) | 9;
/** Cromham's General Store, block (0,0) record 11, in a Bay town both town packs lay out. */
const CROMHAM_MAP_ID = 132198935;
const CROMHAM_GENERAL_STORE = interiorLocationKey(CROMHAM_MAP_ID, 11, 'beautiful-villages+beautiful-cities');
/** The most records a block lists; a block's records run from 0 with no gaps. */
const BLOCK_RECORDS_MAX = 64;
/** The made-town shops the test reads: enough for a pair, few enough to stay quick. */
const SHOPS_WANTED = 2;
/** A stock day, a level and a gender to roll a shelf at; any would do. */
const STOCK_DAY = 2228;
const CHARACTER_LEVEL = 6;

/**
 * The first `wanted` shops of a made town that stand only under its pack: Daggerfall's own blocks hold another
 * building there, so a read without the pack types them wrong. Typed by the made town's own reader on `files`, which
 * is not the judge's: the judge's thread has read none of them yet, so it keeps no type for any.
 * @param {any} files @param {number} townId the made town's map id @param {any} town @param {string} stamp
 * @param {number} wanted
 * @returns {{ room: string, type: number }[]}
 */
function packOnlyShops(files, townId, town, stamp, wanted) {
  const grid = town.exterior.exteriorData;
  const shops = [];
  for (let x = 0; x < grid.width; x++)
    for (let y = 0; y < grid.height; y++)
      for (let record = 0; record < BLOCK_RECORDS_MAX; record++) {
        const buildingKey = (x << 16) | (y << 8) | record;
        const room = /** @type {string} */ (interiorLocationKey(townId, buildingKey, stamp));
        const type = madeBuildingType(files, room);
        if (type == null) break;
        const ownBlocksType = madeBuildingType(files, /** @type {string} */ (interiorLocationKey(townId, buildingKey, null)));
        if (isShop(type) && ownBlocksType !== type) shops.push({ room, type });
        if (shops.length >= wanted) return shops;
      }
  return shops;
}

test('made town shelves: a judge that read a pack-laid Bay building types a made town\'s shop as a shop and stocks its shelf', { skip, timeout: 600_000 }, async () => {
  await judgeSetup({ arena2: ARENA2 });
  const files = loadGameFiles(ARENA2);
  openTownPacks(files);
  configureLayoutPins({ vendorOn: (vendor) => vendor === CITIES, vendorVersion: (vendor) => LAYOUT_MOD_VERSIONS[vendor] });
  const torval = madeTown(files, TORVAL, 2);
  assert.ok(torval?.exterior?.exteriorData, 'Torval stands under Beautiful Cities');
  const torvalStamp = /** @type {string} */ (layoutStampOfVisit(TORVAL, torval));
  const shops = packOnlyShops(files, TORVAL, torval, torvalStamp, SHOPS_WANTED);
  assert.equal(shops.length, SHOPS_WANTED, 'Torval holds shops that stand only under Beautiful Cities');
  const alinor = madeTown(files, ALINOR, 2);
  const alinorStamp = /** @type {string} */ (layoutStampOfVisit(ALINOR, alinor));

  // the read that takes the door down: a Bay building whose key names both town packs
  assert.equal(actPlaceOf({ at: CROMHAM_GENERAL_STORE })?.building?.type, BUILDING_TYPES.GeneralStore, 'the judge reads the Bay store under its packs');

  for (const shop of shops) {
    assert.equal(actPlaceOf({ at: shop.room })?.building?.type, shop.type, `${shop.room}: the judge reads the shop the page stands in`);
    const source = { k: 'shelf', i: 0, bt: shop.type };
    const shelf = rollStock({ key: stockKey(shop.room, STOCK_DAY, source, ''), seat: shop.room, day: STOCK_DAY, s: source, lv: CHARACTER_LEVEL, g: 'male' });
    assert.ok(shelf.items.length > 0, `${shop.room}: its shelf is stocked`);
  }
  // a key with no layout names Daggerfall's own blocks there, after the Bay read as before it
  const bareGuild = interiorLocationKey(ALINOR, ALINOR_GUILD, null);
  assert.equal(actPlaceOf({ at: bareGuild })?.building?.type, BUILDING_TYPES.House4, 'a key with no layout reads the house');
  const guild = interiorLocationKey(ALINOR, ALINOR_GUILD, alinorStamp);
  assert.equal(actPlaceOf({ at: guild })?.building?.type, BUILDING_TYPES.GuildHall, 'and the Mages Guild under its pack');
});
