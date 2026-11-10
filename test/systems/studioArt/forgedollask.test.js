// The forge's doll pictures as the game wears them: a leather or chain piece asks its picture by its set's name, since
// Daggerfall asks leather, chain and silver by one dye; the studio reads a set's name only in the forge's doll folder;
// an armour picture's grey is dyed at decode as ChangeDye dyes the classic band, by its place in the dye's table; the
// weapons' pictures are their metals' own colours and stay as drawn.
//
// The pictures and the palette are the test's own (tools/pngIO.mjs): no game data (Port-Doctrine).
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { writePng, readPng } from '../../../tools/pngIO.mjs';
import { setValue } from '../../../src/systems/settings/settings.js';
import {
  clearVendorTextures, clearTextureReplacements, setBundleTextures, setTextureDeriveContext, preloadTextureRecord,
  decodedTextureTopDown,
} from '../../../src/systems/textureReplacement.js';
import { studioFile, studioUrl, installStudioArt, dyeForgeDoll, _resetStudioArt, STUDIO_INDEX } from '../../../src/systems/studioArt/studioArt.js';
import { dollAsk, dollSetOf, holdDollSets } from '../../../src/systems/studioArt/forgeDollAsk.js';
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
function served(files) {
  const fetch = async (url) => {
    if (url === studioUrl(STUDIO_INDEX)) return new Response(JSON.stringify({ studio: 1, files: Object.keys(files) }), { status: 200 });
    for (const [path, pic] of Object.entries(files)) if (url === studioUrl(path)) return new Response(Uint8Array.from(writePng(pic)), { status: 200 });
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
