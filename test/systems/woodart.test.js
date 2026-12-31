// @ts-check
// The woods' pictures (src/systems/professions/woodArt.js): one for each log and plank, the Resin and the Heartwood,
// every file named with its photograph, its author and its licence and credited on the About screen. The found sounds'
// credits (src/systems/foundSounds.json) are read here too.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync, readdirSync } from 'node:fs';

import { WOOD_ART, WOOD_PICTURE_ARCHIVE, installWoodArt } from '../../src/systems/professions/woodArt.js';
import { CHARCOAL, LOGS, PLANKS, WOOD_TEMPLATES } from '../../src/net/professionLaw.js';
import { mintMaterialItem } from '../../src/systems/professions/profItems.js';
import { inventoryItemImage } from '../../src/systems/item/itemTemplates.js';
import { clearVendorTextures, isVendorArchive, textureReplacementBytes } from '../../src/systems/textureReplacement.js';
import { pictureCredits, soundCredits } from '../../src/ui/credits.js';
import { readPng } from '../../tools/pngIO.mjs';
import PICTURES from '../../src/systems/professions/woodPictures.json' with { type: 'json' };
import SOUNDS from '../../src/systems/foundSounds.json' with { type: 'json' };

const ART = new URL('../../public/art/wood/', import.meta.url);
const SFX = new URL('../../public/sfx/', import.meta.url);
/** The tallest and widest a wood's picture may be. */
const WOOD_SIDE = 42;

test('a picture for each log and plank, the Resin and the Heartwood: a file each, cleared, and one credit each', () => {
  assert.deepEqual(
    WOOD_ART.map((art) => art.key),
    WOOD_TEMPLATES.filter((wood) => wood.key !== CHARCOAL.key).map((wood) => wood.key),
  );
  const files = WOOD_ART.map((art) => art.file).sort();
  assert.ok(files.includes('log-ghostwood.png') && files.includes('plank-pine.png') && files.includes('resin.png'));
  assert.deepEqual(readdirSync(ART).sort(), files);
  assert.deepEqual([...PICTURES.Files].sort(), files);
  assert.deepEqual(PICTURES.Pictures.flatMap((picture) => picture.files).sort(), files);
  for (const file of files) {
    const { width, height, data } = readPng(readFileSync(new URL(file, ART)));
    assert.ok(width <= WOOD_SIDE && height <= WOOD_SIDE, `${file}: ${width}x${height}`);
    assert.ok(
      data.some((/** @type {number} */ value, /** @type {number} */ index) => index % 4 === 3 && value === 0),
      `${file} has no see-through background`,
    );
  }
});

test("each wood draws its own picture in a list, Charcoal's is with the crafting goods', and the file is fetched when a slot asks", async () => {
  WOOD_ART.forEach(({ key }, record) => {
    const image = inventoryItemImage(mintMaterialItem(key));
    assert.deepEqual([image?.archive, image?.record], [WOOD_PICTURE_ARCHIVE, record], key);
  });
  assert.notEqual(inventoryItemImage(mintMaterialItem(CHARCOAL.key))?.archive, WOOD_PICTURE_ARCHIVE);
  clearVendorTextures();
  try {
    /** @type {string[]} */
    const asked = [];
    const fetchBytes = async (/** @type {string} */ name) => (
      asked.push(name),
      new Uint8Array(readFileSync(new URL(name, ART)))
    );
    assert.equal(installWoodArt({ fetchBytes }), WOOD_ART.length);
    assert.equal(installWoodArt({ fetchBytes }), 0, 'once');
    assert.ok(isVendorArchive(WOOD_PICTURE_ARCHIVE));
    assert.deepEqual(asked, [], 'nothing fetched at boot');
    const oakPlank = LOGS.length + PLANKS.findIndex((plank) => plank.key === 'plank:oak');
    assert.deepEqual(
      await textureReplacementBytes(WOOD_PICTURE_ARCHIVE, oakPlank, 0, 'Albedo', null),
      new Uint8Array(readFileSync(new URL('plank-oak.png', ART))),
    );
    assert.deepEqual(asked, ['plank-oak.png']);
  } finally {
    clearVendorTextures();
  }
  const tick = readFileSync(new URL('../../src/systems/worldTick.js', import.meta.url), 'utf8');
  assert.match(tick, /^installWoodArt\(\);/m, 'the boot installs them');
});

test('each photograph and each recording is credited: its title, its author, its page and its licence with the deed', () => {
  const pictures = pictureCredits();
  for (const picture of PICTURES.Pictures) {
    const row = pictures.find((credit) => credit.link === picture.page);
    assert.deepEqual([row?.title, row?.author], [picture.name, picture.author]);
    assert.ok(row?.what.includes(picture.title), row?.what);
    assert.ok(
      !/\b(wide|palette|turned,|large)\b/.test(row?.what.split('Changes:')[1] ?? ''),
      'each change is said in words',
    );
    assert.ok(row?.terms.includes(picture.license), row?.terms);
  }
  const sounds = soundCredits();
  assert.equal(sounds.length, SOUNDS.Sounds.length);
  SOUNDS.Sounds.forEach((sound, index) => {
    assert.deepEqual([sounds[index].author, sounds[index].link], [sound.author, sound.page]);
    assert.ok(sounds[index].what.includes(sound.title));
    for (const file of sound.files) assert.ok(existsSync(new URL(file, SFX)), file);
    // a CC BY recording owes its licence's text as well as its author
    if (sound.license.startsWith('CC BY')) assert.match(sounds[index].terms, /https:\/\/creativecommons\.org\//);
  });
});
