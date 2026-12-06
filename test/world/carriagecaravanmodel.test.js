// The caravan a carriage stand shows (world/carriageCaravanModel.js): the game's own Caravan, built whole with its wheels
// on its origin, registered under the caravan's icon id, and worn in the pictures a player's caravan wears.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  buildStandCaravan,
  installCarriageCaravanModel,
  _resetCarriageCaravanModel,
} from '../../src/world/carriageCaravanModel.js';
import { STAND_CARAVAN } from '../../src/world/carriageStops.js';
import { WAGON_KINDS } from '../../src/systems/wagon/wagonKinds.js';
import { WAGON_MODEL_URLS } from '../../src/world/wagonModels.js';
import { MEASURED } from '../../src/world/wagonMeasures.js';
import { wagonArt, WAGON_ARCHIVE, TEX, isGlassRecord, LOOK_RECORD_STRIDE } from '../../src/world/wagonArt.js';
import { dfLook, lookSeed } from '../../src/world/dfLook.js';
import { toColor32 } from '../../src/formats/color32Order.js';
import { hasCustomModel, isClimateFreeModel, _resetCustomModels } from '../../src/world/customModels.js';
import {
  vendorCutout,
  isVendorArchive,
  vendorRecordCount,
  clearVendorTextures,
  preloadTextureRecord,
  setTextureDeriveContext,
} from '../../src/systems/textureReplacement.js';

/** The caravan's bake, read from the repo as the game fetches it. */
const caravanBake = JSON.parse(readFileSync(new URL('../../src/assets/wagons/caravan.json', import.meta.url), 'utf8'));
const fetchFromRepo = async (url) => {
  assert.equal(url, WAGON_MODEL_URLS.caravan, 'the caravan\'s own bake');
  return { ok: true, json: async () => caravanBake };
};

/** The model's extent on one axis (0 x, 1 y, 2 z). */
function extentOf(model, axis) {
  let lowest = Infinity, highest = -Infinity;
  for (let index = axis; index < model.positions.length; index += 3) {
    lowest = Math.min(lowest, model.positions[index]);
    highest = Math.max(highest, model.positions[index]);
  }
  return [lowest, highest];
}

test('CARRIAGE-CARAVAN the stand\'s caravan: the Caravan whole, its wheels on its origin, its front toward +z, every face in the wagons\' pictures', async () => {
  assert.equal(STAND_CARAVAN, WAGON_KINDS.caravan, 'the Caravan, the kind a player can own');
  const model = await buildStandCaravan(fetchFromRepo);
  assert.ok(model.indices.length > 0 && model.doors.length === 0);
  const [lowestY] = extentOf(model, 1);
  assert.ok(Math.abs(lowestY) < 1e-4, `its wheels stand on its origin (${lowestY})`);
  const [rearZ, frontZ] = extentOf(model, 2);
  assert.ok(rearZ < MEASURED.caravan.rearZ + 0.2 && frontZ > MEASURED.caravan.frontZ, 'its body behind, its pole out in front');
  const [leftX, rightX] = extentOf(model, 0);
  assert.ok(Math.abs(leftX + rightX) < 0.05 && rightX >= MEASURED.caravan.sideX, 'square about its middle');
  assert.ok(model.subMeshes.every((subMesh) => subMesh.textureArchive === WAGON_ARCHIVE));
  assert.ok(model.subMeshes.some((subMesh) => isGlassRecord(subMesh.textureRecord)), 'its windows among them');
});

test('CARRIAGE-CARAVAN a bake that will not load: said once, and the stand shows no caravan rather than breaking the block', async () => {
  const warnings = [];
  const realWarn = console.warn;
  console.warn = (...words) => warnings.push(words.join(' '));
  try {
    const missing = await buildStandCaravan(async () => ({ ok: false, status: 404 }));
    const broken = await buildStandCaravan(async () => { throw new Error('offline'); });
    for (const model of [missing, broken]) assert.deepEqual([model.indices.length, model.subMeshes.length, model.doors.length], [0, 0, 0]);
    assert.deepEqual(warnings.map((warning) => /HTTP 404|offline/.test(warning)), [true, true]);
  } finally {
    console.warn = realWarn;
  }
});

test('CARRIAGE-CARAVAN the install: the model under the caravan\'s icon id, worn whatever the climate; the wagons\' pictures as a player\'s caravan wears them, its windows cut out', async () => {
  _resetCustomModels();
  clearVendorTextures();
  _resetCarriageCaravanModel();
  try {
    assert.equal(installCarriageCaravanModel(), true);
    assert.equal(installCarriageCaravanModel(), false, 'once');
    assert.ok(hasCustomModel(STAND_CARAVAN.icon) && isClimateFreeModel(STAND_CARAVAN.icon));
    assert.ok(isVendorArchive(WAGON_ARCHIVE));
    assert.equal(vendorRecordCount(WAGON_ARCHIVE), Math.max(...Object.values(TEX)) + 1);
    for (const record of Object.values(TEX)) assert.equal(vendorCutout(WAGON_ARCHIVE, record), isGlassRecord(record), `record ${record}`);
    // the same grain the cart pool paints a player's caravan with (scenes/horseCartPool.js uploadWagonPicture)
    setTextureDeriveContext({});
    const pictures = new Map(wagonArt());
    for (const record of [TEX.caravanSide, TEX.caravanRoof]) {
      const painted = await preloadTextureRecord(WAGON_ARCHIVE, record);
      const expected = toColor32(dfLook(pictures.get(record), lookSeed(WAGON_ARCHIVE, record % LOOK_RECORD_STRIDE)));
      assert.deepEqual([painted.width, painted.height], [expected.width, expected.height]);
      const bytesOf = (colors) => Buffer.from(colors.buffer, colors.byteOffset, colors.byteLength);
      assert.ok(bytesOf(painted.colors).equals(bytesOf(expected.colors)), `record ${record} painted as the cart pool paints it`);
    }
  } finally {
    setTextureDeriveContext(null);
    _resetCustomModels();
    clearVendorTextures();
    _resetCarriageCaravanModel();
  }
});
