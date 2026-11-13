// The new items' own pictures: every new item that would draw a borrowed Daggerfall record has a picture of its own,
// the item forge's render of a model of its own (tools/sprite-forge/itempics.py), each one different; its template's
// row points at it and drops the borrowed picture's dye; the texture door answers it, snapped to the player's palette
// with no grain; a placed piece's flat and the pack's icon both draw it, and an item's own picture (a spoiled food's)
// still wins. The renders are shaded as Daggerfall's icons are: lit on the top left, the edge away from the light
// sunk dark, no outline, in many tones.
import '../../modsOff.js';
import '../../../src/systems/item/knownItemsOnly.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { join } from 'node:path';
import {
  ITEM_ART,
  ITEM_ART_ARCHIVE,
  ITEM_ART_SPAN,
  ITEM_ART_FOLDER,
  itemArtAddress,
  itemArtPicture,
  hasItemArt,
} from '../../../src/systems/itemArt/itemArtTable.js';
import { registerItemArt, _resetItemArt, itemArtUrl } from '../../../src/systems/itemArt/itemArtInstall.js';
import {
  customTemplateRows,
  templateByIndex,
  inventoryItemImage,
  registerCustomTemplates,
} from '../../../src/systems/item/itemTemplates.js';
import { pseudoArchiveOwner, PSEUDO_ARCHIVE_FLOOR } from '../../../src/world/eliteGates/pseudoArchives.js';
import {
  addVendorTextures,
  preloadTextureRecord,
  setTextureDeriveContext,
  decodedTexture,
} from '../../../src/systems/textureReplacement.js';
import { setDfLookPalette } from '../../../src/world/dfLook.js';
import { itemDyeColor } from '../../../src/systems/item/itemDye.js';
import { DYE_COLORS } from '../../../src/characters/dyes.js';
import { decorItemFlat } from '../../../src/systems/decor/decorItems.js';
import { DECOR_RECORD_MAX } from '../../../src/net/decorLaw.js';
import { TROPHY_TEMPLATE } from '../../../src/net/trophyLaw.js';
import { forgeItemFile } from '../../../src/systems/studioArt/studioArt.js';
import { itemSpecs, itemSpecsText, ITEM_SPECS } from '../../../tools/sprite-forge/itemSpecs.mjs';
import { readPng } from '../../../tools/pngIO.mjs';

const ROOT = new URL('../../../', import.meta.url).pathname;
const STUDIO = join(ROOT, 'public/art/studio');
/** A render as the tree holds it: its bytes and its RGBA. */
const render = (index) => {
  const bytes = readFileSync(join(STUDIO, itemArtPicture(index)));
  return { bytes, ...readPng(bytes) };
};
const decode = async (bytes) => {
  const { width, height, data } = readPng(bytes);
  return { width, height, data: new Uint8Array(data) };
};
const lum = (data, o) => 0.2126 * data[o] + 0.7152 * data[o + 1] + 0.0722 * data[o + 2];

/** New items whose picture is the item's own, set when it is made: a trophy is pictured by its beast. */
const PICTURED_PER_ITEM = new Set([TROPHY_TEMPLATE]);
const borrows = (t) =>
  Number.isFinite(t.worldTextureArchive) &&
  t.worldTextureArchive <= PSEUDO_ARCHIVE_FLOOR &&
  !(t.worldTextureArchive === 0 && t.playerTextureArchive > PSEUDO_ARCHIVE_FLOOR);

test('every new item draws a picture of its own: none is left on a Daggerfall record but a trophy, pictured by its beast (mutants: a row taken out of the table; a new template on a borrowed record)', () => {
  const rows = customTemplateRows();
  assert.ok(rows.length >= 180, `only ${rows.length} new items registered - the item modules did not load`);
  assert.deepEqual(
    rows.filter((t) => borrows(t) && !PICTURED_PER_ITEM.has(t.index)).map((t) => `${t.index} ${t.name}`),
    [],
    'a new item on a borrowed picture: give it a row in systems/itemArt/itemArtTable.js',
  );
  assert.deepEqual(
    Object.keys(ITEM_ART).filter((k) => !templateByIndex(Number(k))?.custom),
    [],
    'a row for a template that is not a new item',
  );
  for (const t of PICTURED_PER_ITEM) assert.equal(hasItemArt(t), false, `${t} keeps its per-item picture`);
});

test('each picture is the forge\'s render of its own row: one a row under the item folder and none past them, its longest side the row\'s size within two texels (a ray\'s tip thinner than half a texel, a sparkle\'s arm) and at most 40, hard-edged with its ground clear, no two alike; the forge reads the table as it stands (mutants: a row with no render; a stray render; two rows drawn alike)', () => {
  const kept = JSON.parse(readFileSync(ITEM_SPECS, 'utf8')).items;
  const { items, missing } = itemSpecs(kept);
  assert.deepEqual(missing, [], 'every row has its size');
  assert.equal(itemSpecsText(items), readFileSync(ITEM_SPECS, 'utf8'), 'items.json is the table\'s: node tools/sprite-forge/itemSpecs.mjs');
  const folder = join(STUDIO, ITEM_ART_FOLDER);
  assert.deepEqual(
    readdirSync(folder).filter((name) => !forgeItemFile(`${ITEM_ART_FOLDER}/${name}`)),
    [],
    'every file in the item folder is a row\'s render',
  );
  const seen = new Map();
  for (const key of Object.keys(ITEM_ART)) {
    const index = Number(key);
    assert.ok(existsSync(join(STUDIO, itemArtPicture(index))), `${index}: rendered (python -I tools/sprite-forge/itempics.py --out public/art/studio/${ITEM_ART_FOLDER} --only ${index})`);
    const { bytes, width, height, data } = render(index);
    assert.ok(Math.abs(Math.max(width, height) - items[key].px) <= 2, `${index}: its longest side ${Math.max(width, height)} is its row's px ${items[key].px}`);
    assert.ok(width <= 40 && height <= 40, `${index} fits an item cell (${width}x${height})`);
    let shown = 0;
    for (let o = 0; o < data.length; o += 4) {
      assert.ok(data[o + 3] === 0 || data[o + 3] === 255, `${index}: a texel is drawn or clear, never half`);
      if (data[o + 3]) shown++;
      else assert.deepEqual([data[o], data[o + 1], data[o + 2]], [0, 0, 0], `${index}: a clear texel is black`);
    }
    assert.ok(shown >= 20, `${index} shows something (${shown} texels)`);
    const sig = createHash('sha256').update(bytes).digest('hex');
    assert.equal(seen.get(sig), undefined, `${index} draws the same picture as ${seen.get(sig)}`);
    seen.set(sig, index);
  }
  assert.equal(seen.size, Object.keys(ITEM_ART).length);
});

test('the renders are shaded as Daggerfall\'s icons are: lit toward the top left, the edge away from the light sunk darker than the edge toward it, in several tones from shadow to light - a cut stone\'s facets each one tone (mutants: the edge left lit; a flat fill)', () => {
  for (const key of Object.keys(ITEM_ART)) {
    const index = Number(key);
    const { width, height, data } = render(index);
    const drawn = (x, y) => x >= 0 && y >= 0 && x < width && y < height && data[(y * width + x) * 4 + 3] > 0;
    let away = 0, awayN = 0, toward = 0, towardN = 0, darkest = 255, lightest = 0;
    const tones = new Set();
    for (let y = 0; y < height; y++)
      for (let x = 0; x < width; x++) {
        if (!drawn(x, y)) continue;
        const o = (y * width + x) * 4;
        tones.add(`${data[o]},${data[o + 1]},${data[o + 2]}`);
        darkest = Math.min(darkest, lum(data, o));
        lightest = Math.max(lightest, lum(data, o));
        const shadowed = !drawn(x + 1, y) || !drawn(x, y + 1);
        const facing = !drawn(x - 1, y) || !drawn(x, y - 1);
        if (shadowed && !facing) (away += lum(data, o)), awayN++;
        if (facing && !shadowed) (toward += lum(data, o)), towardN++;
      }
    if (awayN && towardN) assert.ok(away / awayN < toward / towardN, `${index}: its shadowed edge is darker than its lit edge`);
    const least = Math.max(width, height) >= 16 ? 5 : 3;
    assert.ok(tones.size >= least, `${index}: shaded in ${tones.size} tones, at least ${least}`);
    assert.ok(lightest - darkest >= 50, `${index}: its light spans shadow to light (${Math.round(darkest)} to ${Math.round(lightest)})`);
  }
});

test('the addresses: one archive a 512 indices, inside the registered block, every record within a placed flat\'s 0..511 (mutants: the record unmasked; an archive past the block)', () => {
  assert.equal(pseudoArchiveOwner(ITEM_ART_ARCHIVE)?.name, 'ITEM_ART_ARCHIVE');
  assert.equal(pseudoArchiveOwner(ITEM_ART_ARCHIVE)?.to, ITEM_ART_ARCHIVE + ITEM_ART_SPAN - 1);
  assert.deepEqual(itemArtAddress(610), { archive: ITEM_ART_ARCHIVE + 1, record: 98 });
  assert.deepEqual(itemArtAddress(1931), { archive: ITEM_ART_ARCHIVE + 3, record: 395 });
  const used = new Set();
  for (const key of Object.keys(ITEM_ART)) {
    const { archive, record } = itemArtAddress(Number(key));
    assert.ok(archive >= ITEM_ART_ARCHIVE && archive < ITEM_ART_ARCHIVE + ITEM_ART_SPAN, `${key}: in the block`);
    assert.ok(record >= 0 && record <= DECOR_RECORD_MAX, `${key}: a flat's record`);
    assert.equal(used.has(`${archive}_${record}`), false, `${key}: its own address`);
    used.add(`${archive}_${record}`);
  }
});

test('a template\'s row points at its picture and drops the dye that told borrowed pictures apart; the pack draws it undyed; an item\'s own picture still wins (mutants: the dye kept; the item\'s own fields read second)', () => {
  for (const i of [610, 627, 692, 1903, 600]) {
    const t = templateByIndex(i);
    const { archive, record } = itemArtAddress(i);
    assert.deepEqual([t.worldTextureArchive, t.worldTextureRecord, t.worldTexArchive, t.worldTexRecord], [archive, record, archive, record], `${i} ${t.name}`);
    assert.equal(Number.isFinite(t.iconDye), false, `${i}: no dye`);
    assert.equal(Boolean(t.kitDye), false, `${i}: no kit dye`);
    const item = { templateIndex: i, group: 'UselessItems2', kitMetal: 7 };
    const img = inventoryItemImage(item);
    assert.deepEqual([img.archive, img.record, img.dye], [archive, record, itemDyeColor(item)], `${i}: the pack's picture, its own dye`);
    assert.notEqual(img.dye, DYE_COLORS.Ebony, `${i}: no metal's dye laid on it`);
  }
  const stale = inventoryItemImage({ templateIndex: 535, group: 'UselessItems2', worldTextureArchive: 535, worldTextureRecord: 0 });
  assert.deepEqual([stale.archive, stale.record], [535, 0], 'a spoiled food keeps its own picture');
  registerCustomTemplates([{ index: 99990, name: 'Probe', baseWeight: 1, worldTextureArchive: 254, worldTextureRecord: 3 }]);
  assert.deepEqual([templateByIndex(99990).worldTextureArchive, templateByIndex(99990).worldTextureRecord], [254, 3], 'a row with no picture of its own keeps the one it names');
});

test('a placed piece\'s flat is the new item\'s own picture (decorItemFlat)', () => {
  const { archive, record } = itemArtAddress(1700);
  assert.deepEqual(decorItemFlat({ templateIndex: 1700 }), [archive, record]);
});

test('the texture door answers each picture with its own render, fetched when first asked, at its size, snapped to the player\'s palette with no grain; a built stand-in that asks the look is snapped too (mutants: another row\'s render; the install registering twice; no snap of a fetched or a built picture)', async () => {
  _resetItemArt();
  const seen = [];
  const asked = [];
  const fromTree = async (index) => (asked.push(index), new Uint8Array(render(index).bytes));
  assert.equal(registerItemArt((entries) => (seen.push(...entries), entries.length), fromTree), Object.keys(ITEM_ART).length);
  assert.equal(registerItemArt(() => 99), 0, 'once');
  const e = seen.find((x) => x.fileName === 'item-art-659');
  assert.deepEqual([e.archive, e.record, e.frame, e.standIn], [itemArtAddress(659).archive, itemArtAddress(659).record, 0, true]);
  assert.ok(seen.every((x) => x.look === true && !x.grain), 'every picture snapped to the palette, never grained');
  assert.deepEqual(asked, [], 'nothing fetched until a picture is asked for');
  assert.equal(itemArtUrl(659, 'https://example.test/'), `https://example.test/art/studio/${ITEM_ART_FOLDER}/659.png`);
  // a palette of the test's own: sixteen greys and sixteen reds, every other index black (no game data)
  const palette = { getRed: (i) => (i < 16 ? i * 16 : i < 32 ? (i - 16) * 16 : 0), getGreen: (i) => (i < 16 ? i * 16 : 0),
    getBlue: (i) => (i < 16 ? i * 16 : 0) };
  const colours = new Set(Array.from({ length: 256 }, (_, i) => [palette.getRed(i), palette.getGreen(i), palette.getBlue(i)].join()));
  const inPalette = (shown, what) => {
    const rgba = shown.colors;
    for (let o = 0; o < rgba.length; o += 4)
      if (rgba[o + 3]) assert.ok(colours.has([rgba[o], rgba[o + 1], rgba[o + 2]].join()), `${what}: a palette colour`);
  };
  setTextureDeriveContext({});
  setDfLookPalette(palette);
  try {
    addVendorTextures(seen);
    for (const i of [530, 659, 1342, 1931]) {
      const { archive, record } = itemArtAddress(i);
      const got = await preloadTextureRecord(archive, record, 0, 'Albedo', null, { decode });
      const pic = render(i);
      assert.ok(got, `${i}: answered`);
      assert.deepEqual([got.width, got.height], [pic.width, pic.height], `${i}: its own render's size`);
      assert.ok(asked.includes(i), `${i}: its own render fetched`);
      inPalette(decodedTexture(archive, record), `${i}`);
    }
    // the built door's law, on a stand-in of the test's own past the block
    const probe = ITEM_ART_ARCHIVE + ITEM_ART_SPAN - 1;
    addVendorTextures([{ archive: probe, record: 500, frame: 0, standIn: true, look: true, fileName: 'probe-built',
      build: async () => ({ width: 2, height: 1, data: new Uint8Array([200, 30, 30, 255, 90, 90, 90, 255]) }) }]);
    assert.ok(await preloadTextureRecord(probe, 500), 'the built probe answered');
    inPalette(decodedTexture(probe, 500), 'a built picture that asks the look');
  } finally {
    setDfLookPalette(null);
    setTextureDeriveContext(null);
  }
});

test('the studio\'s listing takes a render by its row and refuses a file in the item folder that is no row\'s; the folder test holds the whole folder to the listing (mutants: a stray render worn)', () => {
  assert.deepEqual(forgeItemFile(`${ITEM_ART_FOLDER}/1900.png`), { path: `${ITEM_ART_FOLDER}/1900.png`, index: 1900, key: 'item:1900' });
  assert.equal(forgeItemFile(`${ITEM_ART_FOLDER}/1.png`), null, 'a template with no row is no picture');
  assert.equal(forgeItemFile(`${ITEM_ART_FOLDER}/1900.webp`), null);
  assert.equal(forgeItemFile(`elsewhere/1900.png`), null);
  for (const key of Object.keys(ITEM_ART)) assert.ok(forgeItemFile(itemArtPicture(Number(key))), `${key}: a picture the listing ships`);
});
