// The Painter: every picture the forged world wears is DFO Online's own, painted in code from its measure - its size and
// frames kept, the same texels on every client, its glass where a window's is, each archive painted whole and stood in
// on the texture door under the studio and the player's own pick.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PAINT_TABLE } from '../../../src/world/paint/paintTable.js';
import { paintPicture, paintedGlass, paintedGlassMask, styleOf, measureOf, installPainter, PAINTED_ARCHIVES } from '../../../src/world/paint/painter.js';
import { PROP_TABLE } from '../../../src/world/props/propTable.js';
import { BUILDING_TABLE } from '../../../src/world/buildings/buildingTable.js';
import { KIT_TABLE } from '../../../src/world/kit/kitTable.js';
import { getClimateTextureInfo, CLIMATE_SET_NAMES } from '../../../src/world/climateSwaps.js';
import { hasTextureReplacement, isVendorArchive, clearVendorTextures, vendorRecordCount } from '../../../src/systems/textureReplacement.js';

const keys = Object.keys(PAINT_TABLE);

test('the Painter measures every picture the forged world names but the ground\'s, each archive whole', () => {
  const named = new Set();
  const add = (look) => look && named.add(`${look[0]}.${look[1]}`);
  for (const piece of Object.values(PROP_TABLE)) [...piece.looks, piece.doorLook, piece.bedding].forEach(add);
  for (const building of Object.values(BUILDING_TABLE)) [...building.walls, ...building.roofs, building.glass, building.doorLook].forEach(add);
  for (const piece of Object.values(KIT_TABLE)) piece.pictures.forEach(add);
  for (const key of named) {
    const archive = Number(key.split('.')[0]);
    if (CLIMATE_SET_NAMES[getClimateTextureInfo(archive).textureSet] === 'Exterior_Terrain') continue;
    assert.ok(PAINT_TABLE[key], `${key}: measured`);
  }
  for (const archive of PAINTED_ARCHIVES) {
    const records = keys.filter((key) => Number(key.split('.')[0]) === archive).map((key) => Number(key.split('.')[1])).sort((a, b) => a - b);
    assert.deepEqual(records, records.map((_, i) => i), `${archive}: every record from 0, none missing`);
  }
});

test('each picture is painted at its measured size and frames, the same texels every time, solid where it is no lattice', () => {
  for (const key of keys) {
    const [archive, record] = key.split('.').map(Number);
    const measure = measureOf(PAINT_TABLE[key]);
    const picture = paintPicture(archive, record, 0);
    assert.equal(picture.width, measure.width, `${key}: width`);
    assert.equal(picture.height, measure.height, `${key}: height`);
    assert.equal(picture.data.length, measure.width * measure.height * 4);
    if (styleOf(archive, record, measure) !== 'lattice') for (let i = 3; i < picture.data.length; i += 4) assert.equal(picture.data[i], 255, `${key}: solid`);
  }
  const once = paintPicture(116, 1, 0), again = paintPicture(116, 1, 0);
  assert.deepEqual(Array.from(once.data), Array.from(again.data), 'deterministic');
  assert.notDeepEqual(Array.from(paintPicture(116, 1, 0).data), Array.from(paintPicture(316, 1, 0).data), 'each climate its own');
  assert.equal(paintPicture(99999, 0), null);
});

test('a window\'s glass is painted where its mask says, the mask bottom-up as the window light reads it', () => {
  let windows = 0;
  for (const key of keys) {
    const [archive, record] = key.split('.').map(Number);
    const glass = paintedGlass(archive, record);
    if (!glass) continue;
    windows++;
    const mask = paintedGlassMask(archive, record), picture = paintPicture(archive, record, 0);
    let lit = 0;
    for (let y = 0; y < glass.height; y++)
      for (let x = 0; x < glass.width; x++) {
        const top = (y * glass.width + x) * 4, bottom = ((glass.height - 1 - y) * glass.width + x) * 4;
        assert.equal(mask.colors[bottom], glass.data[top], `${key}: the mask is the glass, bottom-up`);
        if (glass.data[top]) lit++;
      }
    assert.ok(lit > (glass.width * glass.height) / 10, `${key}: glass in the window`);
    assert.ok(picture, key);
  }
  assert.ok(windows >= 50, `${windows} windows painted`);
});

test('installed once: each painted archive a stand-in, every record answering, yielding to the player\'s pick', () => {
  clearVendorTextures();
  const n = installPainter();
  assert.ok(n >= keys.length, `${n} entries`);
  assert.equal(installPainter(), 0, 'once');
  for (const archive of PAINTED_ARCHIVES.slice(0, 30)) {
    assert.ok(isVendorArchive(archive), `${archive}: a stand-in archive`);
    assert.equal(vendorRecordCount(archive), keys.filter((key) => Number(key.split('.')[0]) === archive).length, `${archive}: every record`);
  }
  assert.ok(hasTextureReplacement(116, 1, 0));
  clearVendorTextures();
});
