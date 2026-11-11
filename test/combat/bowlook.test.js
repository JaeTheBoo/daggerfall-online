// The bow in first and third person (src/combat/bowLook.js, tools/sprite-forge/fpbowlayers.py and bowpics.py): each
// bow type in each metal its own bow, laid under the hands in the gauntlets worn, each layer dyed by its own metal;
// the studio names every layer, every layer stands at the archive's canvas with hard edges, each metal's held bow
// picture is there for the layered bodies and is held over the doll's, and (ARENA2) the first-person loader asks the
// bow's layer and the hands' alone and lays the hands over the bow.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readPng, writePng } from '../../tools/pngIO.mjs';
import { BOW_LAYERS, BOW_TYPES, HAND_SETS, bowLayerOf, bowLookKey, bowLookOf } from '../../src/combat/bowLook.js';
import { GAUNTLETS_TEMPLATE, fistArmourOf } from '../../src/combat/fistArmour.js';
import { WEAPONS, WEAPON_MATERIALS, weaponDyeColor } from '../../src/characters/weapons.js';
import { EQUIP_SLOTS } from '../../src/systems/equip.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';
import { armorDyeColor } from '../../src/systems/item/itemDye.js';
import { MATERIAL_NAMES } from '../../src/systems/item/itemInfo.js';
import {
  forgeBowFile, forgeBowPicture, forgeCifFile, forgeWeaponPicture, installStudioArt, studioUrl, _resetStudioArt, STUDIO_INDEX,
} from '../../src/systems/studioArt/studioArt.js';
import { studioListing } from '../../scripts/studioArtIndex.mjs';
import { WEAPON_TYPES, frameToColor32, layFrame, loadFpsWeaponArt } from '../../src/combat/fpsWeapon.js';
import { forgeBitmaps, snapForgeFrame } from '../../src/combat/forgeFrames.js';
import { bottomUp, heldBow, loadHeldPicture } from '../../src/player/eyeOfTheBeholder/layeredWeapon.js';
import { DFPalette } from '../../src/formats/dfPalette.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const folder = join(root, 'public/art/studio/forge/WEAPON09');
const pictures = join(root, 'public/art/studio/forge/bows');
const spec = JSON.parse(readFileSync(join(root, 'tools/sprite-forge/specs/WEAPON09.json'), 'utf8'));
const ARENA2 = process.env.ARENA2_PATH;
const bow = (templateIndex, material) => ({ templateIndex, material });
const gauntlets = (material) => fistArmourOf({ [EQUIP_SLOTS.Gloves]: { templateIndex: GAUNTLETS_TEMPLATE, material } });

test('BOW-LOOK a bow is its type in its metal, dyed by the metal, under the hands in the gauntlets worn', () => {
  assert.deepEqual({ ...BOW_TYPES }, { [WEAPONS.Long_Bow]: 'Long', [WEAPONS.Short_Bow]: 'Short' });
  assert.equal(bowLayerOf(bow(WEAPONS.Long_Bow, WEAPON_MATERIALS.Iron)), 'LongIron');
  assert.equal(bowLayerOf(bow(WEAPONS.Short_Bow, WEAPON_MATERIALS.Daedric)), 'ShortDaedric');
  assert.equal(bowLayerOf(bow(WEAPONS.Longsword, WEAPON_MATERIALS.Iron)), null);
  assert.equal(bowLayerOf(null), null);
  assert.deepEqual(bowLookOf(bow(WEAPONS.Long_Bow, WEAPON_MATERIALS.Steel))(0),
    { set: 'LongSteel', dye: null, over: { set: 'Hands', dye: null } }, 'steel the files\' own colour, the bare glove');
  assert.deepEqual(bowLookOf(bow(WEAPONS.Short_Bow, WEAPON_MATERIALS.Elven), gauntlets(ARMOR_MATERIAL.Daedric))(0),
    { set: 'ShortElven', dye: weaponDyeColor(WEAPON_MATERIALS.Elven),
      over: { set: 'HandsDaedric', dye: armorDyeColor(ARMOR_MATERIAL.Daedric) } }, 'each layer its own metal\'s dye');
  assert.deepEqual(bowLookOf(bow(WEAPONS.Long_Bow, WEAPON_MATERIALS.Iron), gauntlets(ARMOR_MATERIAL.Leather))(0).over,
    { set: 'HandsLeather', dye: null }, 'leather takes no dye');
  assert.equal(bowLookOf(bow(WEAPONS.Longsword, WEAPON_MATERIALS.Iron)), null);
  const keys = [bowLookKey(bow(WEAPONS.Long_Bow, 1)), bowLookKey(bow(WEAPONS.Short_Bow, 1)), bowLookKey(bow(WEAPONS.Long_Bow, 0)),
    bowLookKey(bow(WEAPONS.Long_Bow, 1), gauntlets(ARMOR_MATERIAL.Iron))];
  assert.equal(new Set(keys).size, keys.length, 'no two bows, metals or gauntlets share an atlas');
  assert.equal(bowLookKey(bow(WEAPONS.Longsword, 1)), '');
});

test('BOW-LOOK the studio names every layer; every layer has every frame, at the record\'s grown canvas, edges hard', () => {
  assert.equal(BOW_LAYERS.length, 2 * MATERIAL_NAMES.length + 1 + HAND_SETS.length);
  for (const name of BOW_LAYERS) {
    assert.equal(forgeCifFile(`forge/WEAPON09/WEAPON09.CIF_0-3_${name}.png`)?.metal, name, name);
  }
  const [rec] = spec.records;
  const names = readdirSync(folder);
  for (const set of [null, 'Short', ...BOW_LAYERS]) {
    for (let f = 0; f < rec.frames; f++) {
      const name = `WEAPON09.CIF_0-${f}${set ? `_${set}` : ''}.png`;
      assert.ok(names.includes(name), name);
      const p = readPng(readFileSync(join(folder, name)));
      assert.deepEqual([p.width, p.height], spec.grown ? rec.drawn.slice(2) : rec.canvas, name);   // grown round its box (fpgrow.py)
      for (let i = 3; i < p.data.length; i += 4) assert.ok(p.data[i] === 0 || p.data[i] === 255, `${name}: alpha ${p.data[i]}`);
    }
  }
});

// a metal the forge keeps in its own colours, as its armour (fpbowlayers.py `own_grade`)
const OWN_COLOURS = ['Elven', 'Dwarven', 'Adamantium', 'Daedric'];

test('BOW-LOOK elven\'s, dwarven\'s, adamantium\'s and daedric\'s bows hold no grey, so no dye touches them; every other metal\'s holds grey for its dye', () => {
  const [rec] = spec.records;
  for (const type of Object.values(BOW_TYPES)) {
    for (const metal of MATERIAL_NAMES) {
      for (let f = 0; f < rec.frames; f++) {
        const name = `WEAPON09.CIF_0-${f}_${type}${metal}.png`;
        const p = readPng(readFileSync(join(folder, name)));
        let greys = 0;
        for (let i = 0; i < p.data.length; i += 4) {
          if (p.data[i + 3] && p.data[i] === p.data[i + 1] && p.data[i + 1] === p.data[i + 2]) greys++;
        }
        if (OWN_COLOURS.includes(metal)) assert.equal(greys, 0, `${name}: ${greys} grey texels`);
        else assert.ok(greys > 300, `${name}: only ${greys} grey texels for its dye`);
      }
    }
  }
});

test('BOW-LOOK each type in each metal has a held picture the layered body finds its grip in', () => {
  for (const shape of ['lb', 'sb']) {
    for (let m = 0; m < MATERIAL_NAMES.length; m++) {
      const pic = readPng(readFileSync(join(pictures, `${shape}${m}.png`)));
      assert.ok(heldBow(bottomUp(pic)), `${shape}${m}: a string and a gap in the limb for the hand`);
    }
  }
});

test('BOW-LOOK the studio serves a metal\'s held bow, and the layered body holds it over the doll\'s', async () => {
  const listed = studioListing(root).files.filter((p) => forgeBowFile(p));
  assert.deepEqual(listed.map((p) => forgeBowFile(p).code),
    ['lb', 'sb'].flatMap((shape) => MATERIAL_NAMES.map((_, m) => `${shape}${m}`)), 'the served index lists every held bow');
  _resetStudioArt();
  try {
    const pic = { width: 2, height: 2, data: Uint8Array.from([1, 2, 3, 255, 4, 5, 6, 255, 7, 8, 9, 255, 10, 11, 12, 255]) };
    const files = ['forge/bows/lb9.png'];
    const fetch = async (url) => {
      if (url === studioUrl(STUDIO_INDEX)) return new Response(JSON.stringify({ studio: 1, files }), { status: 200 });
      if (url === studioUrl(files[0])) return new Response(Uint8Array.from(writePng(pic)), { status: 200 });
      return new Response('not here', { status: 404 });
    };
    await installStudioArt({ fetch, decode: async (b) => readPng(b) });
    assert.deepEqual([...(await forgeBowPicture('lb9')).data], [...pic.data]);
    assert.equal(await forgeBowPicture('lb3'), null, 'a metal with none: none');
    const held = await loadHeldPicture('lb9', 'male');
    assert.deepEqual([...held.colors], [7, 8, 9, 255, 10, 11, 12, 255, 1, 2, 3, 255, 4, 5, 6, 255], 'row 0 the bottom');
  } finally {
    _resetStudioArt();
  }
});

test('BOW-LOOK a layer is laid where it is drawn; asked alone, it is never the shared frame, nor asked where none is named', async () => {
  const c32 = (rgba) => ({ width: 2, height: 1, colors: new Uint32Array(new Uint8Array(rgba).buffer) });
  const laid = layFrame(c32([1, 1, 1, 255, 2, 2, 2, 255]), c32([9, 9, 9, 255, 0, 0, 0, 0]));
  assert.deepEqual([...new Uint8Array(laid.colors.buffer)], [9, 9, 9, 255, 2, 2, 2, 255]);
  const shape = { recordCount: 2, getFrameCount: () => 1, getSize: () => ({ width: 2, height: 2 }) };
  const asked = [];
  await forgeBitmaps('WEAPON09.CIF', shape, null, async (file, r, f, set, how) => { asked.push(`${r} ${set} ${how?.exact}`); return null; },
    (r) => (r ? 'HandsIron' : null), true);
  assert.deepEqual(asked, ['1 HandsIron true'], 'a record that names no layer is asked for none');
  _resetStudioArt();
  try {
    const files = ['forge/WEAPON09/WEAPON09.CIF_0-0.png'];
    const fetch = async (url) => {
      if (url === studioUrl(STUDIO_INDEX)) return new Response(JSON.stringify({ studio: 1, files }), { status: 200 });
      if (url === studioUrl(files[0])) return new Response(Uint8Array.from(writePng({ width: 1, height: 1, data: Uint8Array.of(5, 5, 5, 255) })), { status: 200 });
      return new Response('not here', { status: 404 });
    };
    await installStudioArt({ fetch, decode: async (b) => readPng(b) });
    assert.ok(await forgeWeaponPicture('WEAPON09.CIF', 0, 0, 'HandsIron'), 'asked as a weapon is: the shared frame');
    assert.equal(await forgeWeaponPicture('WEAPON09.CIF', 0, 0, 'HandsIron', { exact: true }), null, 'alone: none');
  } finally {
    _resetStudioArt();
  }
});

test('BOW-LOOK (ARENA2) the loader asks the bow\'s layer and the hands\' alone, and lays the hands over the bow', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, async () => {
  const pal = new DFPalette();
  pal.load(new Uint8Array(readFileSync(join(ARENA2, 'ART_PAL.COL'))));
  const bytes = async (name) => new Uint8Array(readFileSync(join(ARENA2, name)));
  const [rec] = spec.records;
  const [w, h] = rec.canvas;
  const grey = (v, half) => ({ width: w, height: h, data: Uint8Array.from({ length: w * h * 4 }, (_, i) =>
    (i % 4 === 3 ? (half && (i >> 2) % w >= w / 2 ? 0 : 255) : v)) });
  const pics = { LongDaedric: grey(150, false), HandsIron: grey(90, true) };
  const asked = [];
  const forgeImage = async (file, r, f, set, how) => { asked.push(`${set}${how?.exact ? '!' : ''}`); return pics[set] ?? null; };
  const uploads = new Map();
  const renderer = { uploadTexture: (kind, key, c32) => { uploads.set(key, c32); return key; } };
  const item = bow(WEAPONS.Long_Bow, WEAPON_MATERIALS.Daedric);
  const art = await loadFpsWeaponArt(bytes, pal, renderer, WEAPON_TYPES.Bow, item.material, item,
    { customImage: async () => null, forgeImage, look: bowLookOf(item, gauntlets(ARMOR_MATERIAL.Iron)) });
  assert.equal(asked.filter((a) => a === 'LongDaedric').length, rec.frames, 'the bow\'s own layer, as any weapon asks');
  assert.equal(asked.filter((a) => a === 'HandsIron!').length, rec.frames, 'the hands\' layer alone, never the shared');
  const key = art.records[0].frames[2];
  assert.ok(key.includes(':LongDaedric+HandsIron:'), key);
  const under = frameToColor32(snapForgeFrame(pics.LongDaedric, pal), pal, weaponDyeColor(WEAPON_MATERIALS.Daedric)).colors;
  const over = frameToColor32(snapForgeFrame(pics.HandsIron, pal), pal, armorDyeColor(ARMOR_MATERIAL.Iron)).colors;
  const got = uploads.get(key).colors;
  assert.equal(got[0], over[0], 'the hands where they are drawn, in the gauntlets\' dye');
  assert.equal(got[w - 1], under[w - 1], 'the bow where they are not, in its metal\'s dye');
  assert.notEqual(over[0], under[w - 1]);
});
