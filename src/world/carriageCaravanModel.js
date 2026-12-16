// @ts-check
// THE CARAVAN A CARRIAGE STAND SHOWS (world/carriageStops.js): the game's own Caravan - the model a player's caravan is
// built from (world/wagonModels.js) - as a world model a block's record places, registered under the id its picture is
// drawn by (systems/wagon/wagonKinds.js `icon`), whole, at rest and standing on its origin. Its pictures go on the
// texture door prepared as the cart pool prepares a player's caravan (scenes/horseCartPool.js uploadWagonPicture), so
// the two look alike, a studio artist's picture over either.

import { registerCustomModel, emptyModel } from './customModels.js';
import { addVendorTextures } from '../systems/textureReplacement.js';
import { WAGON_MODEL_URLS, wagonGeometry, wagonIconModel, LIFT } from './wagonModels.js';
import { wagonArt, WAGON_ARCHIVE, TEX, isGlassRecord, LOOK_RECORD_STRIDE } from './wagonArt.js';
import { dfLook, lookSeed } from './dfLook.js';
import { STAND_CARAVAN } from './carriageStops.js';

/**
 * The stand's caravan as a model in the custom-model door's shape: the wagon whole (its body, its pole and its wheels at
 * rest), raised back up the lift every wagon model is drawn down by, so its wheels stand on its origin. A model that
 * does not load is said once and stands as nothing, as a missing ARCH3D record does.
 * @param {(url: string) => Promise<any>} [fetchModel]
 */
export async function buildStandCaravan(fetchModel = (url) => globalThis.fetch(url)) {
  try {
    const response = await fetchModel(WAGON_MODEL_URLS.caravan);
    if (!response?.ok) throw new Error(`HTTP ${response?.status}`);
    const model = wagonIconModel(wagonGeometry(await response.json()));
    for (let index = 1; index < model.positions.length; index += 3) model.positions[index] += LIFT;
    return model;
  } catch (error) {
    console.warn(`[carriages] the stand's caravan did not load: ${/** @type {any} */ (error)?.message ?? error}`);
    return emptyModel();
  }
}

/** The wagons' pictures by record, painted the first time one is asked for. */
let paintedPictures = null;
/** A wagon picture as the cart pool wears it: grained and snapped to Daggerfall's palette, by its record's seed.
 *  @param {number} record */
function wagonPictureOf(record) {
  paintedPictures ??= new Map(wagonArt());
  const picture = paintedPictures.get(record);
  return picture ? dfLook(picture, lookSeed(WAGON_ARCHIVE, record % LOOK_RECORD_STRIDE)) : null;
}

let installed = false;
/** The caravan model and its pictures, once, before any block that places it is built (scenes/modWorldData.js). */
export function installCarriageCaravanModel() {
  if (installed) return false;
  installed = true;
  registerCustomModel(
    STAND_CARAVAN.icon,
    () => buildStandCaravan(),
    () => true,
    { climateFree: true },
  );
  addVendorTextures(
    Object.values(TEX).map((record) => ({
      archive: WAGON_ARCHIVE,
      record,
      frame: 0,
      standIn: true,
      fileName: `wagon-${WAGON_ARCHIVE}_${record}`,
      build: async () => wagonPictureOf(record),
      cutout: isGlassRecord(record), // the caravan's windows
    })),
  );
  return true;
}

/** Tests: forget the install and the painted pictures. */
export function _resetCarriageCaravanModel() {
  installed = false;
  paintedPictures = null;
}
