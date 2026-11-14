// The forge's doll pictures as the game wears them: a leather or chain piece asks its picture by its set's name, since
// Daggerfall asks leather, chain and silver by one dye; the studio reads a set's name only in the forge's doll folder;
// an armour picture's grey is dyed at decode as ChangeDye dyes the classic band, by its place in the dye's table; the
// weapons' pictures are their metals' own colours and stay as drawn; a clothing picture is drawn once, grey, and
// answers every dye a clothing item asks by, dyed on the clothing band, its hood's mask beside it under every dye.
//
// The pictures and the palette are the test's own (tools/pngIO.mjs): no game data (Port-Doctrine).
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { crc32 } from 'node:zlib';
import { writePng, readPng } from '../../../tools/pngIO.mjs';
import { setValue } from '../../../src/systems/settings/settings.js';
import {
  clearVendorTextures, clearTextureReplacements, setBundleTextures, setTextureDeriveContext, preloadTextureRecord,
  decodedTextureTopDown, textureReplacementRect,
} from '../../../src/systems/textureReplacement.js';
import { pngOffset } from '../../../src/formats/pngOffset.js';
import { studioFile, studioUrl, installStudioArt, dyeForgeDoll, _resetStudioArt, STUDIO_INDEX } from '../../../src/systems/studioArt/studioArt.js';
import { dollAsk, dollSetOf, holdDollSets, dollDyeEntries, CLOTH_DYE_NAMES, isClothingArchive } from '../../../src/systems/studioArt/forgeDollAsk.js';
import { setDfLookPalette } from '../../../src/world/dfLook.js';
import { DYE_COLORS, DYE_TARGETS, getDyeColorTable } from '../../../src/characters/dyes.js';
import { ARMOR_MATERIAL } from '../../../src/systems/armorMaterials.js';
import { inventoryItemImage } from '../../../src/systems/item/itemTemplates.js';

const decode = async (bytes) => readPng(bytes);
/** A palette of the test's own: greys under 128 (index i is 2i grey), every colour past them its own (i, 255 - i, 7). */
const PALETTE = {
  getRed: (i) => (i < 128 ? i * 2 : i), getGreen: (i) => (i < 128 ? i * 2 : 255 - i), getBlue: (i) => (i < 128 ? i * 2 : 7),
};
const colourOf = (i) => [PALETTE.getRed(i), PALETTE.getGreen(i), PALETTE.getBlue(i)];
/** One texel a step of the band, darkest first, as the forge lays it (`step * 16 + 8`), and one strap brown. */
function bandPicture() {
  const data = new Uint8Array(17 * 4);
  for (let k = 0; k < 16; k++) data.set([k * 16 + 8, k * 16 + 8, k * 16 + 8, 255], k * 4);
  data.set([90, 60, 30, 255], 16 * 4);
  return { width: 17, height: 1, data };
}
/** `pic` as PNG bytes with its place written in (an `oFFs` chunk after its header, `unit` 0 pixels), as the forge
 *  writes a doll picture (tools/sprite-forge/stage.py). */
function placedPng(pic, x, y, unit = 0) {
  const png = Buffer.from(writePng(pic));
  const body = Buffer.alloc(9);
  body.writeInt32BE(x, 0);
  body.writeInt32BE(y, 4);
  body[8] = unit;
  const chunk = Buffer.alloc(21);
  chunk.writeUInt32BE(9, 0);
  chunk.write('oFFs', 4, 'latin1');
  body.copy(chunk, 8);
  chunk.writeUInt32BE(crc32(chunk.subarray(4, 17)), 17);
  return new Uint8Array(Buffer.concat([png.subarray(0, 33), chunk, png.subarray(33)]));
}
function served(files) {
  const fetch = async (url) => {
    if (url === studioUrl(STUDIO_INDEX)) return new Response(JSON.stringify({ studio: 1, files: Object.keys(files) }), { status: 200 });
    for (const [path, pic] of Object.entries(files)) if (url === studioUrl(path)) return new Response(Uint8Array.from(pic instanceof Uint8Array ? pic : writePng(pic)), { status: 200 });
    return new Response('not here', { status: 404 });
  };
  return { fetch };
}
function reset() {
  _resetStudioArt(); clearVendorTextures(); clearTextureReplacements(); setBundleTextures([]); holdDollSets([]);
  setValue('Enhancements', 'AssetInjection', 'True');
  setTextureDeriveContext({ classicRgba: async () => null });
}

test('a set\'s name is a doll picture\'s only in the forge\'s doll folder, its mask beside it (mutants: any folder reads `_Leather`; a set no doll asks)', () => {
  assert.equal(studioFile('forge/doll/251_27-0_Leather.png').dye, 'Leather');
  assert.equal(studioFile('forge/doll/251_27-0_Chain.png').key, '251_27-0_Chain');
  assert.deepEqual([studioFile('forge/doll/251_27-0_Leather_Mask.png').map, studioFile('forge/doll/251_27-0_Mask.png').map], ['Mask', 'Mask']);
  assert.equal(studioFile('trashBattery/251_27-0_Leather.png'), null, 'an artist\'s picture asks by a dye alone');
  assert.equal(studioFile('forge/doll/251_27-0_Wood.png'), null, 'no set the doll asks by');
  assert.equal(studioFile('forge/doll/251_27-0_Steel.png').dye, 'Steel', 'a metal by its dye, as ever');
});

test('a leather or chain piece asks by its set where the studio holds its picture, else by its dye (mutants: the set asked with no picture; a plate piece by a set; a sword by a set)', () => {
  reset();
  const leather = { group: 'Armor', material: ARMOR_MATERIAL.Leather };
  const chain = { group: 'Armor', material: ARMOR_MATERIAL.Chain };
  const plate = { group: 'Armor', material: ARMOR_MATERIAL.Steel };
  assert.deepEqual([dollSetOf(leather), dollSetOf(chain), dollSetOf(plate), dollSetOf({ group: 'Weapons', material: 0 })], ['Leather', 'Chain', null, null]);
  assert.equal(dollAsk(leather, 251, 27, DYE_COLORS.Unchanged), DYE_COLORS.Unchanged, 'no picture held: the dye');
  holdDollSets([{ archive: 251, record: 27, dye: 'Leather' }, { archive: 251, record: 9, dye: 'Chain' }, { archive: 251, record: 4, dye: 'Steel' }]);
  assert.equal(dollAsk(leather, 251, 27, DYE_COLORS.Unchanged), 'Leather');
  assert.equal(dollAsk(leather, 251, 28, DYE_COLORS.Unchanged), DYE_COLORS.Unchanged, 'another record: the dye');
  assert.equal(dollAsk(chain, 251, 9, DYE_COLORS.Unchanged), 'Chain');
  assert.equal(dollAsk(plate, 251, 4, DYE_COLORS.Steel), DYE_COLORS.Steel);
  holdDollSets([]);
});

test('the pack asks a leather piece\'s picture by its set too (mutants: the pack\'s ask left at the dye)', () => {
  reset();
  const helm = { templateIndex: 107, group: 'Armor', material: ARMOR_MATERIAL.Leather, variant: 0 };
  const plain = inventoryItemImage(helm);
  assert.ok(plain && plain.dye !== 'Leather');
  holdDollSets([{ archive: plain.archive, record: plain.record, dye: 'Leather' }]);
  const asked = inventoryItemImage(helm);
  assert.deepEqual([asked.archive, asked.record, asked.dye], [plain.archive, plain.record, 'Leather']);
  holdDollSets([]);
});

test('an armour picture\'s grey is dyed by its place in the dye\'s table, as ChangeDye dyes the band; every other colour stays (mutants: the table sorted by light; the steps counted from the bright end; a strap dyed)', () => {
  setDfLookPalette(PALETTE);
  try {
    for (const [token, dye] of [['Orcish', DYE_COLORS.Orcish], ['Iron', DYE_COLORS.Iron], ['Leather', DYE_COLORS.Unchanged], [null, DYE_COLORS.Unchanged]]) {
      const run = getDyeColorTable(dye, DYE_TARGETS.WeaponsAndArmor);
      const out = dyeForgeDoll(bandPicture(), token);
      for (let k = 0; k < 16; k++) assert.deepEqual([...out.data.subarray(k * 4, k * 4 + 3)], colourOf(run[15 - k]), `${token}: step ${k}`);
      assert.deepEqual([...out.data.subarray(64, 67)], [90, 60, 30], `${token}: the strap as drawn`);
    }
  } finally { setDfLookPalette(null); }
});

test('the studio dyes an armour archive\'s forge picture as it decodes and leaves a weapon\'s as drawn (mutants: no tint on the door; the weapons dyed)', async () => {
  reset();
  setDfLookPalette(PALETTE);
  try {
    const files = { 'forge/doll/251_4-0_Orcish.png': bandPicture(), 'forge/doll/234_2-0_Orcish.png': bandPicture() };
    assert.equal(await installStudioArt({ fetch: served(files).fetch, decode }), 2);
    await preloadTextureRecord(251, 4, 0, 'Albedo', 'Orcish', { decode });
    await preloadTextureRecord(234, 2, 0, 'Albedo', 'Orcish', { decode });
    const run = getDyeColorTable(DYE_COLORS.Orcish, DYE_TARGETS.WeaponsAndArmor);
    const armour = decodedTextureTopDown(251, 4, 0, 'Albedo', 'Orcish');
    const weapon = decodedTextureTopDown(234, 2, 0, 'Albedo', 'Orcish');
    // a render is snapped to the palette as decoded (dfLook's lookup is six bits a channel): a dyed texel lands on its
    // own palette colour or the next
    const near = (got, want) => got.every((v, c) => Math.abs(v - want[c]) <= 2);
    for (const k of [0, 7, 15]) {
      const got = [...armour.rgba.subarray(k * 4, k * 4 + 3)];
      assert.ok(near(got, colourOf(run[15 - k])), `step ${k} on the table's place ${15 - k}: ${got}`);
    }
    assert.ok(near([...weapon.rgba.subarray(0, 3)], [8, 8, 8]), 'a weapon\'s picture as drawn (its grey on the palette\'s own)');
  } finally { setDfLookPalette(null); reset(); }
});

test('a PNG\'s place: its oFFs in pixels before its image, else nothing (mutants: the unit ignored; a chunk past the image read; the place read unsigned)', () => {
  const pic = { width: 2, height: 1, data: new Uint8Array([9, 9, 9, 255, 9, 9, 9, 255]) };
  assert.deepEqual(pngOffset(placedPng(pic, 12, -7)), { x: 12, y: -7 }, 'a helm above the doll\'s top stands at a negative row');
  assert.equal(pngOffset(placedPng(pic, 12, 7, 1)), null, 'a place in microns is no doll\'s place');
  assert.equal(pngOffset(Uint8Array.from(writePng(pic))), null);
  assert.equal(pngOffset(new Uint8Array([1, 2, 3])), null);
  assert.equal(readPng(placedPng(pic, 3, 4)).width, 2, 'the chunk leaves the picture as it was');
});

test('a forge doll picture is drawn whole at its own place: the door answers its PNG\'s place as its rect once decoded; one with no place, or an artist\'s, keeps the classic box (mutants: the place not read; the rect not handed on; every studio picture placed)', async () => {
  reset();
  try {
    const pic = { width: 3, height: 2, data: new Uint8Array(3 * 2 * 4).fill(200) };
    const files = {
      'forge/doll/251_4-0_Steel.png': placedPng(pic, -4, 31),
      'forge/doll/251_5-0_Steel.png': pic,
      'trashBattery/251_6-0_Steel.png': placedPng(pic, 5, 5),
    };
    assert.equal(await installStudioArt({ fetch: served(files).fetch, decode }), 3);
    for (const record of [4, 5, 6]) await preloadTextureRecord(251, record, 0, 'Albedo', 'Steel', { decode });
    assert.deepEqual(textureReplacementRect(251, 4, 0, 'Albedo', 'Steel'), { x: -4, y: 31, width: 3, height: 2 });
    assert.equal(textureReplacementRect(251, 5, 0, 'Albedo', 'Steel'), null, 'no place: the classic box');
    assert.equal(textureReplacementRect(251, 6, 0, 'Albedo', 'Steel'), null, 'an artist\'s picture is drawn in the record\'s box');
  } finally { reset(); }
});

test('a forge clothing picture, its mask too, answers every dye a clothing item is asked by; an armour, a weapon or an artist\'s picture only its own (mutants: no fan-out; a dye left out; armour fanned)', () => {
  assert.deepEqual([...CLOTH_DYE_NAMES].sort(), Object.entries(DYE_COLORS).filter(([, v]) => v < 10).map(([n]) => n).sort(),
    'the ten clothing dyes, each as the game asks it');
  assert.ok(isClothingArchive(235) && isClothingArchive(242) && !isClothingArchive(234) && !isClothingArchive(245));
  const e = (path, archive, map = 'Albedo', dye = null) => ({ path, archive, record: 23, frame: 0, map, dye });
  const out = dollDyeEntries([e('forge/doll/241_23-0.png', 241), e('forge/doll/241_23-0_Mask.png', 241, 'Mask'),
    e('forge/doll/251_4-0_Orcish.png', 251, 'Albedo', 'Orcish'), e('forge/doll/234_2-0.png', 234),
    e('artist/241_23-0.png', 241)]);
  for (const map of ['Albedo', 'Mask']) {
    const dyes = out.filter((x) => x.path.startsWith('forge/doll/241_') && x.map === map).map((x) => x.dye);
    assert.deepEqual(dyes, [null, ...CLOTH_DYE_NAMES], `${map}: the bare name, then every dye`);
  }
  assert.equal(out.filter((x) => x.archive === 251).length, 1, 'an armour picture stays its metal\'s');
  assert.equal(out.filter((x) => x.archive === 234).length, 1, 'a weapon\'s stays one');
  assert.equal(out.filter((x) => x.path.startsWith('artist/')).length, 1, 'an artist\'s stays one');
});

test('a clothing picture\'s grey is dyed on the clothing band, by its place in the dye\'s clothing table (mutants: the armour\'s table; the steps counted from the bright end)', () => {
  setDfLookPalette(PALETTE);
  try {
    for (const [token, dye] of [['Red', DYE_COLORS.Red], ['Blue', DYE_COLORS.Blue], [null, DYE_COLORS.Unchanged]]) {
      const run = getDyeColorTable(dye, DYE_TARGETS.Clothing);
      const out = dyeForgeDoll(bandPicture(), token, DYE_TARGETS.Clothing);
      for (let k = 0; k < 16; k++) assert.deepEqual([...out.data.subarray(k * 4, k * 4 + 3)], colourOf(run[15 - k]), `${token}: step ${k}`);
      assert.deepEqual([...out.data.subarray(64, 67)], [90, 60, 30], `${token}: a trim as drawn`);
    }
    assert.notDeepEqual(getDyeColorTable(DYE_COLORS.Red, DYE_TARGETS.Clothing), getDyeColorTable(DYE_COLORS.Red, DYE_TARGETS.WeaponsAndArmor));
  } finally { setDfLookPalette(null); }
});

test('the studio dyes a clothing record\'s one forge picture for whichever dye is asked, and its hood\'s mask answers under every dye, undyed (mutants: the armour\'s table; one dye only; the mask missing)', async () => {
  reset();
  setDfLookPalette(PALETTE);
  try {
    const mask = { width: 1, height: 1, data: new Uint8Array([0, 0, 0, 255]) };
    const files = { 'forge/doll/241_23-0.png': bandPicture(), 'forge/doll/241_23-0_Mask.png': mask };
    assert.ok(await installStudioArt({ fetch: served(files).fetch, decode }) >= 2);
    const near = (got, want) => got.every((v, c) => Math.abs(v - want[c]) <= 2);
    for (const token of ['Red', 'Green', null]) {
      await preloadTextureRecord(241, 23, 0, 'Albedo', token, { decode });
      const pic = decodedTextureTopDown(241, 23, 0, 'Albedo', token);
      assert.ok(pic, `${token}: answered`);
      const run = getDyeColorTable(token ? DYE_COLORS[token] : DYE_COLORS.Unchanged, DYE_TARGETS.Clothing);
      for (const k of [0, 7, 15]) {
        const got = [...pic.rgba.subarray(k * 4, k * 4 + 3)];
        assert.ok(near(got, colourOf(run[15 - k])), `${token}: step ${k} on the clothing table's place ${15 - k}: ${got}`);
      }
      assert.ok(await preloadTextureRecord(241, 23, 0, 'Mask', token, { decode }), `${token}: its mask`);
      assert.equal(decodedTextureTopDown(241, 23, 0, 'Mask', token).rgba[3], 255, `${token}: the mask as drawn`);
    }
  } finally { setDfLookPalette(null); reset(); }
});
