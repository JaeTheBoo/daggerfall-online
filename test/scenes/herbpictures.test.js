// A herb patch's picture and name: each herb of the lands draws its own world picture on the ground, and the menu, the
// prompt and the Overworld name it by its item. A tree's herb draws none: its tree is the forest's own.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import '../../src/systems/professions/profTemplates.js'; // Resin's row and the new herbs'
import { herbKind, patchPlan, PATCH_FLATS } from '../../src/scenes/herbHost.js';
import { HERB_LANDS } from '../../src/net/herbLands.js';
import { FOOD_HERBS } from '../../src/net/professionLaw.js';
import { templateByIndex } from '../../src/systems/item/itemTemplates.js';
import { ALCHEMY_PICTURES, installAlchemyArt } from '../../src/systems/professions/alchemyArt.js';
import { clearVendorTextures, isVendorArchive } from '../../src/systems/textureReplacement.js';
import { readPng } from '../../tools/pngIO.mjs';

const ART = new URL('../../public/art/alchemy/', import.meta.url);
/** Daggerfall's item flats, where its plants' world pictures are. */
const DAGGERFALL_FLATS = 254;
const RESIN = 653;
const CORKBULB_ROOT = 745;
const HIST_SAP = 786;

/** A patch of `herb` as standPatches gives one. @param {number} herb */
const patchOf = (herb) => ({ key: `herb:${herb}`, slot: 0, herb, tier: 1, offSeason: false, local: [0, 0, 0] });

/**
 * Whether a picture's edge row or column holds an opaque pixel.
 * @param {{ width: number, height: number, data: Uint8Array }} picture
 * @param {'top' | 'bottom' | 'left' | 'right'} edge
 */
function edgeDrawn({ width, height, data }, edge) {
  const along = edge === 'top' || edge === 'bottom' ? width : height;
  for (let i = 0; i < along; i++) {
    const [x, y] =
      edge === 'top' ? [i, 0] : edge === 'bottom' ? [i, height - 1] : edge === 'left' ? [0, i] : [width - 1, i];
    if (data[(y * width + x) * 4 + 3] > 0) return true;
  }
  return false;
}

test("HERB PICTURES every herb's patch draws its own picture: Daggerfall's plants and Resin their item flats, a food Foraging's, a new herb its found picture, which the texture door holds; on a tree none (mutants: a new herb drawn on Daggerfall's flats; a tree's herb drawn on the ground)", () => {
  const kind = herbKind({ book: {} });
  clearVendorTextures();
  try {
    installAlchemyArt({ fetchBytes: async () => new Uint8Array() });
    for (const land of HERB_LANDS) {
      const template = templateByIndex(land.herb);
      const flats = kind.flatsOf(patchOf(land.herb));
      assert.equal(flats.length, 1, template?.name);
      const [{ archive, record, centers }] = flats;
      assert.equal(centers.length, PATCH_FLATS);
      if (land.dfu || land.herb === RESIN)
        assert.deepEqual([archive, record], [DAGGERFALL_FLATS, template.worldTextureRecord], template.name);
      else if (FOOD_HERBS.has(land.herb))
        assert.deepEqual([archive, record], [template.worldTextureArchive, template.worldTextureRecord], template.name);
      else {
        assert.deepEqual([archive, record], [land.herb, 0], template.name);
        assert.ok(isVendorArchive(archive), `${template.name}: its found picture stands on its archive`);
      }
      assert.deepEqual(kind.flatsOf({ ...patchOf(land.herb), tree: { id: 1 } }), [], `${template?.name} on a tree`);
    }
  } finally {
    clearVendorTextures();
  }
});

test("HERB PICTURES a new herb's found picture is cropped to the plant, so its patch stands on the ground and not above it (mutants: none - the pictures are data)", () => {
  const newHerbs = HERB_LANDS.filter((land) => !land.dfu && land.herb !== RESIN && !FOOD_HERBS.has(land.herb));
  assert.equal(newHerbs.length, 77);
  for (const land of newHerbs) {
    const found = ALCHEMY_PICTURES.find((picture) => picture.template === land.herb);
    assert.ok(found, `${land.herb} has a found picture`);
    const picture = readPng(readFileSync(new URL(found.file, ART)));
    for (const edge of /** @type {const} */ (['bottom', 'top', 'left', 'right']))
      assert.ok(edgeDrawn(picture, edge), `${found.file}: clear along its ${edge} edge`);
  }
});

test("HERB PICTURES a patch is named for its herb: the menu's title, the Overworld's mark and the prompt (mutants: none new - the names are the templates')", () => {
  const kind = herbKind({ book: {} });
  const patch = patchOf(CORKBULB_ROOT);
  assert.equal(kind.nodeName?.(patch), 'Corkbulb Root');
  assert.equal(kind.overworldOne?.(patch, { specs: () => ({}) }), 'Corkbulb Root');
  const plan = (/** @type {number} */ herb, /** @type {number} */ tier) =>
    patchPlan({
      patch: { ...patchOf(herb), tier },
      taken: false,
      counting: false,
      rank: 0,
      basket: true,
      sickle: true,
      storesFull: () => false,
      herbKeyOf: (h) => `herb:${h}`,
    });
  assert.deepEqual([plan(CORKBULB_ROOT, 1).verb, plan(CORKBULB_ROOT, 1).ready], ['Pick Corkbulb Root', true]);
  assert.deepEqual([plan(HIST_SAP, 5).verb, plan(HIST_SAP, 5).rest], ['Pick Hist Sap', 'needs Herbalism 55']);
});
