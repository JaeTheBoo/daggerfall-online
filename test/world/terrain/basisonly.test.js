// The boot's isle rects ask a template's outline basis alone: the isles' bake draws each isle's own outline off the
// basis, so the template's own outline (a town-shape field a template, seconds of the boot) is never read. These hold
// that the cheaper read answers the same bases and the same rect for every isle, and that the block-name lookup by
// index answers as the scan it replaced did.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { setLocationTiles, locationRectReader, locationBasisOf, WORLD_MAP_TILE_DIM } from '../../../src/world/terrain/terrainTiles.js';
import { etherPlaceRects, etherRectAt } from '../../../src/world/etherWatersBake.js';
import { veilhaven, islesNear } from '../../../src/world/ethericSea.js';
import { registerPortBlock, registerPortBlockOf, getNewDFBlockName, _resetWorldDataReplacement } from '../../../src/formats/worldData/worldDataReplacement.js';

const block = (name, house) => {
  const auto = new Uint8Array(64 * 64);
  for (let r = 0; r < 64; r++) for (let c = 0; c < 64; c++) if (house(r, c)) auto[r * 64 + c] = 5;
  const groundTiles = Array.from({ length: 16 }, () => Array.from({ length: 16 }, () => ({ textureRecord: 2, tileBitfield: 2 })));
  return { name, rmbBlock: { fldHeader: { groundData: { groundTiles }, autoMapData: auto }, misc3dObjectRecords: [], miscFlatObjectRecords: [] } };
};
const BLOCKS = [block('A.RMB', (r, c) => r > 18 && r < 46 && c > 10 && c < 30), block('B.RMB', (r, c) => (r - 32) * (r - 32) + (c - 40) * (c - 40) < 160)];
const blocksFile = { checkName: (n) => n, getBlockIndex: (n) => BLOCKS.findIndex((b) => b.name === n), getBlock: (i) => BLOCKS[i] ?? null };
const mapsFile = { getRmbBlockName: (loc, bx, by) => loc.exterior.exteriorData.blockNames[by * loc.exterior.exteriorData.width + bx] };
const template = (mapId, names, w, h) => ({
  name: `t${mapId}`, climate: 231, politic: 0,
  mapTableData: { mapId, locationType: 6, longitude: 0, latitude: 0 },
  exterior: { buildings: [], exteriorData: { width: w, height: h, blockNames: names, mapId, locationId: mapId } },
});
const TEMPLATES = { towns: [template(901, ['A.RMB', 'B.RMB'], 2, 1), template(902, ['B.RMB', 'A.RMB'], 2, 1)], havens: [template(903, ['A.RMB', 'B.RMB', 'B.RMB', 'A.RMB'], 2, 2)], ruins: [template(904, ['B.RMB'], 1, 1)] };
const whole = (loc) => setLocationTiles(loc, mapsFile, blocksFile, new Uint8Array(WORLD_MAP_TILE_DIM * WORLD_MAP_TILE_DIM));

test('the basis alone is the basis the whole read rides on its outline', () => {
  for (const t of [...TEMPLATES.towns, ...TEMPLATES.havens, ...TEMPLATES.ruins]) {
    const a = locationBasisOf(t, mapsFile, blocksFile), b = whole(t).shape.basis;
    assert.deepEqual({ ...a, padded: [...a.padded], stamp: [...a.stamp] }, { ...b, padded: [...b.padded], stamp: [...b.stamp] }, t.name);
  }
  assert.equal(locationBasisOf({ ...TEMPLATES.towns[0], capital: {} }, mapsFile, blocksFile), null, 'a capital stands none');
});

test('the isles\' rects by the basis alone answer every isle as the whole read does, and draw no template\'s outline', () => {
  const reader = locationRectReader(mapsFile, blocksFile);
  assert.equal(typeof reader.basisOf, 'function');
  let wholeReads = 0;
  const counted = Object.assign((t) => { wholeReads++; return reader(t); }, { basisOf: reader.basisOf });
  const cheap = etherPlaceRects(TEMPLATES, counted), full = etherPlaceRects(TEMPLATES, whole);
  assert.equal(wholeReads, 0, 'no template is read whole where its basis answers');
  assert.deepEqual(cheap.bases, full.bases, 'the same bases, in the same order');
  for (const list of ['towns', 'havens', 'ruins']) assert.deepEqual(cheap[list].map((r) => r[4]), full[list].map((r) => r[4]), `${list}: the same basis a template`);
  const a = etherRectAt(cheap), b = etherRectAt(full), h = veilhaven();
  let asked = 0;
  for (const isle of [h, ...islesNear(h.px, h.py, 120)]) {
    const x = a(isle.px, isle.py), y = b(isle.px, isle.py);
    assert.deepEqual(x && { ...x, shape: [...x.shape] }, y && { ...y, shape: [...y.shape] }, `isle ${isle.key}`);
    if (x) asked++;
  }
  assert.ok(asked >= 3, 'isles with a place were asked');
  // a reader with no basis to give (a location of no block read) still answers its rect
  const bare = etherPlaceRects({ towns: [{}] }, Object.assign(() => ({ xMin: 1, xMax: 2, yMin: 3, yMax: 4 }), { basisOf: () => null }));
  assert.deepEqual(bare.towns, [[1, 2, 3, 4, -1]]);
});

test('a port block\'s name by its index: the first registered under an index, through every registration and a reset', () => {
  _resetWorldDataReplacement({ assets: true });
  assert.equal(getNewDFBlockName(900001), null);
  registerPortBlock('FIRST.RMB', {}, 900001);
  registerPortBlock('SECOND.RMB', {}, 900001);
  registerPortBlockOf('MADE.RMB', () => null, 900002);
  assert.equal(getNewDFBlockName(900001), 'FIRST.RMB', 'the first registered keeps the index');
  assert.equal(getNewDFBlockName(900002), 'MADE.RMB');
  registerPortBlock('LATE.RMB', {}, 900003);
  assert.equal(getNewDFBlockName(900003), 'LATE.RMB', 'a registration after a lookup is found');
  registerPortBlock('FIRST.RMB', {}, 900009);
  assert.equal(getNewDFBlockName(900001), 'SECOND.RMB', 'a name registered again under another index gives the old one up');
  assert.equal(getNewDFBlockName(900009), 'FIRST.RMB');
  _resetWorldDataReplacement({ assets: true });
  assert.equal(getNewDFBlockName(900001), null, 'a reset forgets them');
});
