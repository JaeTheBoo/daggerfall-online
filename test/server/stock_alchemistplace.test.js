// The game server stocks an Alchemist's shelf in its building's region (game-server/src/stockRolls.js): over the
// game's own files, a Bay Alchemist's counter holds the Apprentice apparatus, and a piece away from its homes there
// costs FAR_PRICE_MULT times its value.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { judgePlacesSetup } from '../../game-server/src/judgePlaces.js';
import { rollStock } from '../../game-server/src/stockRolls.js';
import { stockKey } from '../../src/net/realm/stockBook.js';
import { actPlaceOf } from '../../src/systems/actPlace.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { APPRENTICE_APPARATUS, FAR_PRICE_MULT } from '../../src/systems/alchemistStock.js';
import { atHome } from '../../src/net/ingredientHomes.js';
import { templateByIndex } from '../../src/systems/item/itemTemplates.js';
import { hasInteriorModels } from '../../src/world/interior/interiorLayout.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** Days to roll the counter on: enough that a piece away from home stands on one. */
const DAYS = 30;

/** The first Bay Alchemist with an interior: its room's key. @param {any} files */
function firstAlchemist(files) {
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
          const rmb = files.blocks.getBlockByName(files.blocks.checkName(maps.getRmbBlockName(location, x, y)))?.rmbBlock;
          const list = rmb?.fldHeader?.buildingDataList ?? [];
          for (let record = 0; record < list.length; record++)
            if (list[record].buildingType === BUILDING_TYPES.Alchemist && rmb.subRecords[record] && hasInteriorModels(rmb.subRecords[record]))
              return `interior:m${id}.${(x << 16) | (y << 8) | record}`;
        }
    }
  }
  return null;
}

test("the game server stocks a Bay Alchemist's counter by its region: the Apprentice apparatus, and a piece away from home dearer (mutants: the region unhanded)", { skip }, () => {
  judgePlacesSetup({ arena2: ARENA2 });
  const files = loadGameFiles(ARENA2);
  const seat = firstAlchemist(files);
  assert.ok(seat, 'the Bay holds an Alchemist');
  const region = /** @type {any} */ (actPlaceOf({ at: /** @type {string} */ (seat) })).regionIndex;
  assert.ok(Number.isInteger(region));
  const s = { k: 'shelf', i: 0, bt: BUILDING_TYPES.Alchemist };
  let away = 0;
  for (let day = 1; day <= DAYS; day++) {
    const { items } = rollStock({ key: stockKey(/** @type {string} */ (seat), day, s), seat, day, s, lv: 5, g: 'male' });
    for (const template of APPRENTICE_APPARATUS) assert.ok(items.some((it) => it.templateIndex === template), `day ${day}: ${template} on the counter`);
    for (const it of items.filter((piece) => piece.templateIndex < 78 && !atHome(piece.templateIndex, region))) {
      assert.equal(it.value, /** @type {any} */ (templateByIndex(it.templateIndex)).basePrice * FAR_PRICE_MULT, `${it.name} away from home`);
      away++;
    }
  }
  assert.ok(away > 0, 'a piece away from home stood on the counter');
});
