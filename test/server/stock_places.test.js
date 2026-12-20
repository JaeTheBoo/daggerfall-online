// A place's stock stands on what the game's files say the place holds (game-server/src/stockPlaces.js, stockRolls.js
// stockNowhere): a building's shelves and cupboards are counted as its interior build sorts them, a dungeon's
// searchable things as its build lists them, and a page that names one past them, a kind the place does not hold or a
// type the files contradict is handed an empty list. Over the game's own files and the interior build the page runs.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { interiorLevel } from '../../game-server/src/interiors.js';
import { judgePlacesSetup } from '../../game-server/src/judgePlaces.js';
import { stockPlaceOf } from '../../game-server/src/stockPlaces.js';
import { rollStock } from '../../game-server/src/stockRolls.js';
import { stockKey } from '../../src/net/realm/stockBook.js';
import { actPlaceOf } from '../../src/systems/actPlace.js';
import { buildInteriorContext } from '../../src/scenes/interiorContext.js';
import { setLayoutPinOracle } from '../../src/formats/worldData/worldDataReplacement.js';
import { LAYOUT_ROOM_MODS } from '../../src/world/interior/interiorShared.js';
import { hasInteriorModels } from '../../src/world/interior/interiorLayout.js';
import { isResidence, isTavern, BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { isShop } from '../../src/systems/shopStock.js';
import { searchableKind } from '../../src/systems/searchables.js';
import { PACK_BLOCKS } from '../../game-server/src/packBlocks.js';
import { makeBuildingKey } from '../../src/systems/talk/talkTopics.js';
import { gunzipSync } from 'node:zlib';
import { readFileSync } from 'node:fs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const ROOT = new URL('../../', import.meta.url);
/** A jeweller's in Daggerfall's own layout. */
const TIGONUS = 'interior:m56939654.65792';
const HOLD = 'dungeon:m187853213';

/** Buildings of the Bay's classic layouts that have an interior, a town at a time: each room's key, type and block. */
function* bayBuildings(/** @type {any} */ files) {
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
          const name = files.blocks.checkName(maps.getRmbBlockName(location, x, y));
          const rmb = files.blocks.getBlockByName(name)?.rmbBlock;
          const list = rmb?.fldHeader?.buildingDataList ?? [];
          for (let record = 0; record < list.length; record++)
            if (rmb.subRecords[record] && hasInteriorModels(rmb.subRecords[record])) yield { key: `interior:m${id}.${makeBuildingKey(x, y, record)}`, type: list[record].buildingType, name, record };
        }
    }
  }
}

test('stock places: a building\'s shelves and cupboards are the ones its interior build sorts, shop by shop and house by house', { skip }, async () => {
  judgePlacesSetup({ arena2: ARENA2 });
  const files = loadGameFiles(ARENA2);
  // the room's own build opens the door the page's interiors are read through
  assert.ok(await interiorLevel(files, TIGONUS, ROOT));
  /** @type {any[]} */
  const picked = [];
  let shelves = 0;
  let cupboards = 0;
  for (const b of bayBuildings(loadGameFiles(ARENA2))) {
    if (picked.length >= 16) break;
    // a block a town pack replaces is not read: the page and the room stand the pack's
    if (PACK_BLOCKS.has(b.name.toUpperCase())) {
      assert.equal(stockPlaceOf(b.key), null, b.key);
      continue;
    }
    const want = isShop(b.type) ? picked.filter((p) => isShop(p.type)).length < 10 : isResidence(b.type) && picked.filter((p) => isResidence(p.type)).length < 6;
    if (!want) continue;
    setLayoutPinOracle(() => ({ in: new Set(), out: new Set(LAYOUT_ROOM_MODS) }));
    const block = files.blocks.getBlockByName(b.name);
    const quiet = [console.warn, console.log];
    console.warn = console.log = () => {};
    let ctx = null;
    try {
      // a block the classic layout does not stand (a town pack's alone) is no room the server builds either
      if (block) ctx = await buildInteriorContext(files.models, block, block.index, b.record, 0, 0, null, { placeCardTable: isTavern(b.type), baseEditable: isResidence(b.type) });
    } finally {
      [console.warn, console.log] = quiet;
      setLayoutPinOracle(null);
    }
    if (!ctx) continue;
    picked.push(b);
    const holds = stockPlaceOf(b.key);
    assert.deepEqual(holds, { shelves: ctx.shelves.length, cupboards: ctx.containers.length, treasures: ctx.treasureMarkers.length }, b.key);
    assert.equal(actPlaceOf({ at: b.key })?.building?.type, b.type, "the files' type, as the judge reads it");
    shelves += /** @type {any} */ (holds).shelves;
    cupboards += /** @type {any} */ (holds).cupboards;
  }
  assert.equal(picked.length, 16, 'ten shops and six houses');
  assert.ok(shelves > 10 && cupboards > 10, `${shelves} shelves, ${cupboards} cupboards`);
  // a page names a shelf past the shop's own, a cupboard past the house's, or another type: an empty list
  const shop = picked.find((b) => isShop(b.type) && /** @type {any} */ (stockPlaceOf(b.key)).shelves > 0);
  const house = picked.find((b) => isResidence(b.type) && /** @type {any} */ (stockPlaceOf(b.key)).cupboards > 0);
  assert.ok(shop && house);
  const roll = (/** @type {string} */ seat, /** @type {any} */ s) => rollStock({ key: stockKey(seat, 9, s), seat, day: 9, s, lv: 5, g: 'male' });
  const own = /** @type {any} */ (stockPlaceOf(shop.key));
  assert.ok(roll(shop.key, { k: 'shelf', i: own.shelves - 1, bt: shop.type }).items.length > 0, 'its own last shelf is stocked');
  // the files' own type rides beside why, for the stock's log line
  assert.deepEqual(roll(shop.key, { k: 'shelf', i: own.shelves, bt: shop.type }), { items: [], endless: [], floors: [], no: 'index', ft: shop.type });
  assert.equal(roll(shop.key, { k: 'shelf', i: 0, bt: shop.type === BUILDING_TYPES.Armorer ? BUILDING_TYPES.Alchemist : BUILDING_TYPES.Armorer }).no, 'type');
  assert.equal(roll(house.key, { k: 'shelf', i: 0, bt: house.type }).no, 'shop', 'a house sells nothing');
  const cups = /** @type {any} */ (stockPlaceOf(house.key)).cupboards;
  assert.equal(roll(house.key, { k: 'house', i: cups - 1, bt: house.type }).no, undefined);
  assert.equal(roll(house.key, { k: 'house', i: cups, bt: house.type }).no, 'index');
});

test('stock places: a dungeon\'s searchable things are its build\'s, kind by kind; a search names one of them, or a graveyard\'s stone', { skip }, () => {
  judgePlacesSetup({ arena2: ARENA2 });
  const files = loadGameFiles(ARENA2);
  const level = /** @type {any} */ (dungeonLevel(files, HOLD));
  // the page's list: every placement with no action whose model is a searchable thing, block by block
  const page = [];
  for (const b of level.dungeon.blocks) for (const p of b.layout.placements) if (!p.action && searchableKind(p.modelIdNum)) page.push(searchableKind(p.modelIdNum));
  const holds = /** @type {any} */ (stockPlaceOf(HOLD));
  assert.deepEqual(holds.finds, page);
  assert.ok(page.length > 3);
  const roll = (/** @type {string} */ seat, /** @type {any} */ s) => rollStock({ key: stockKey(seat, 9, s), seat, day: 9, s, lv: 5, g: 'male' });
  const last = page.length - 1;
  assert.equal(roll(HOLD, { k: 'search', i: last, sk: page[last] }).no, undefined);
  const other = page[last] === 'chest' ? 'coffin' : 'chest';
  assert.equal(roll(HOLD, { k: 'search', i: last, sk: other }).no, 'index', 'a thing of another kind');
  assert.equal(roll(HOLD, { k: 'search', i: page.length, sk: 'chest' }).no, 'index', 'a thing past the dungeon\'s own');
  // above ground the game searches a graveyard's stones alone
  assert.equal(roll('town:m4242', { k: 'search', i: 3, sk: 'chest' }).no, 'seat');
  assert.equal(roll('world:12,27', { k: 'search', i: 3, sk: 'tombstone', gy: 1 }).no, undefined);
  assert.equal(roll('world:12,27', { k: 'search', i: 3, sk: 'chest', gy: 1 }).no, 'kind');
});

test("stock places: the blocks a town pack replaces are the packs' own list", () => {
  const names = new Set();
  for (const vendor of LAYOUT_ROOM_MODS) {
    const pack = JSON.parse(gunzipSync(readFileSync(new URL(`vendor/${vendor}/WorldDataPack/${vendor}.pack.json.gz`, ROOT))).toString('utf8'));
    for (const file of Object.keys(pack.files)) {
      const m = /^([A-Z0-9_]+\.RMB)/i.exec(file);
      if (m) names.add(m[1].toUpperCase());
    }
  }
  assert.deepEqual([...PACK_BLOCKS].sort(), [...names].sort());
});
