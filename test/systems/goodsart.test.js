// @ts-check
// The crafting goods' own pictures (src/systems/professions/goodsArt.js): a file each, named with its photograph and
// credited on the About screen, drawn by the item in a list and fetched when a slot first asks.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';

import { GOODS_ART, GOODS_PICTURE_ARCHIVE, installGoodsArt } from '../../src/systems/professions/goodsArt.js';
import { WOOD_ART, WOOD_PICTURE_ARCHIVE, installWoodArt } from '../../src/systems/professions/woodArt.js';
import { HIDE_TEMPLATES, METALS, MINED_KEYS, MORTAR, WOOD_TEMPLATES } from '../../src/net/professionLaw.js';
import { materialLabel, mintMaterialItem } from '../../src/systems/professions/profItems.js';
import { inventoryItemImage } from '../../src/systems/item/itemTemplates.js';
import { clearVendorTextures, isVendorArchive, textureReplacementBytes } from '../../src/systems/textureReplacement.js';
import { pictureCredits } from '../../src/ui/credits.js';
import { readPng } from '../../tools/pngIO.mjs';
import PICTURES from '../../src/systems/professions/goodsPictures.json' with { type: 'json' };

const ART = new URL('../../public/art/goods/', import.meta.url);
/** The tallest and widest a good's picture may be. */
const GOODS_SIDE = 42;

test('a file for each good with a picture, cleared behind it, and one credit each', () => {
  const files = GOODS_ART.map((art) => art.file).sort();
  assert.ok(
    ['metal-zinc.png', 'ingot-daedric.png', 'hide-dreugh.png', 'cloth-silk.png'].every((file) => files.includes(file)),
  );
  assert.deepEqual(readdirSync(ART).sort(), files);
  assert.deepEqual([...PICTURES.Files].sort(), files);
  assert.deepEqual(PICTURES.Pictures.flatMap((picture) => picture.files).sort(), files);
  for (const file of files) {
    const { width, height, data } = readPng(readFileSync(new URL(file, ART)));
    assert.ok(width <= GOODS_SIDE && height <= GOODS_SIDE, `${file}: ${width}x${height}`);
    assert.ok(
      data.some((/** @type {number} */ value, /** @type {number} */ index) => index % 4 === 3 && value === 0),
      `${file} has no see-through background`,
    );
  }
  const credits = pictureCredits();
  for (const picture of PICTURES.Pictures) {
    const row = credits.find((credit) => credit.link === picture.page);
    assert.deepEqual([row?.title, row?.author], [picture.name, picture.author]);
    assert.ok(row?.what.includes('scaled to 42 pixels at most'), `${picture.name} says what was changed`);
    const deed = /** @type {Record<string, string>} */ (PICTURES.Licenses)[picture.license];
    assert.equal(row?.terms, deed ? `License: ${picture.license} (${deed}).` : 'Public domain.');
    assert.equal(deed === undefined, picture.license === 'Public domain', `${picture.license} names its deed`);
  }
  const ingot = credits.find((credit) => credit.title === 'Ingot');
  assert.match(ingot?.what ?? '', /recoloured,? and used more than once\.$/, "the Warforged Steel Ingot's two bars");
});

test('no two metals, stones, woods, hides, leathers or cloths draw the same picture', () => {
  /** @type {Map<string, string>} */
  const drawnBy = new Map();
  const crafted = [...METALS, ...WOOD_TEMPLATES, ...HIDE_TEMPLATES, MORTAR].map((good) => good.key);
  const mined = MINED_KEYS.filter((key) => /^(metal|ore|ingot|stone):/.test(key));
  for (const key of new Set([...crafted, ...mined])) {
    const image = inventoryItemImage(mintMaterialItem(key));
    assert.ok(image, `${key} has a picture`);
    // an ore is Lodestone's lump in its metal's dye, so its dye is part of its picture
    const picture = `${image.archive}/${image.record}/${image.dyeTarget == null ? 'as it is' : image.dye}`;
    assert.equal(drawnBy.get(picture), undefined, `${materialLabel(key)} is drawn as another good is`);
    drawnBy.set(picture, key);
  }
  assert.ok(drawnBy.size > 60, `${drawnBy.size} goods`);
});

test("each good draws its own picture in a list; the file is fetched when a slot asks, and each set's is its own", async () => {
  GOODS_ART.forEach(({ key }, record) => {
    const image = inventoryItemImage(mintMaterialItem(key));
    assert.deepEqual([image?.archive, image?.record], [GOODS_PICTURE_ARCHIVE, record], key);
  });
  clearVendorTextures();
  try {
    /** @type {string[]} */
    const asked = [];
    const fetchBytes = async (/** @type {string} */ name) => (asked.push(name), new Uint8Array([asked.length]));
    assert.equal(installWoodArt({ fetchBytes }), WOOD_ART.length);
    assert.equal(installGoodsArt({ fetchBytes }), GOODS_ART.length, "the woods' are in already, and the goods' go in");
    assert.equal(installGoodsArt({ fetchBytes }), 0, 'once');
    assert.ok(isVendorArchive(GOODS_PICTURE_ARCHIVE));
    assert.deepEqual(asked, [], 'nothing fetched at boot');
    const zinc = GOODS_ART.findIndex((art) => art.key === 'metal:zinc');
    await textureReplacementBytes(GOODS_PICTURE_ARCHIVE, zinc, 0, 'Albedo', null);
    await textureReplacementBytes(WOOD_PICTURE_ARCHIVE, 0, 0, 'Albedo', null);
    assert.deepEqual(asked, ['metal-zinc.png', WOOD_ART[0].file]);
    const steel = GOODS_ART.findIndex((art) => art.key === 'ingot:steel');
    const { dye } = inventoryItemImage(mintMaterialItem('ingot:steel')) ?? {};
    assert.ok(dye, "an ingot's item keeps its metal's dye");
    assert.ok(
      await textureReplacementBytes(GOODS_PICTURE_ARCHIVE, steel, 0, 'Albedo', dye),
      'and draws its one picture by it',
    );
    assert.equal(asked.at(-1), 'ingot-steel.png');
  } finally {
    clearVendorTextures();
  }
  const tick = readFileSync(new URL('../../src/systems/worldTick.js', import.meta.url), 'utf8');
  assert.match(tick, /^installGoodsArt\(\);/m, 'the boot installs them');
});
