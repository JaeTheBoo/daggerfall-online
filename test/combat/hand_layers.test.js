// The dagger in two layers (src/combat/handLayers.js, tools/sprite-forge/fplayers.py): the hand alone in each armour
// set and bare, the dagger alone in each metal's make, each pixel with its depth; the game dyes each by its own metal
// and draws the nearer at each pixel.
//
//   - the names: a layer of a first-person frame is named by its file, record, frame, layer, set or metal, and depth
//   - the laying: where both draw, the nearer; where one draws, it; where neither, clear
//   - the loader: the hand asked in the worn set, the dagger in its metal, each dyed apart; a frame without both whole
//     layers at the classic frame's size is no layered frame
//   - the folder: every frame's bare hand and steel's dagger, each set's hand and each metal's dagger, at its
//     canvas, hard-edged, the depth drawn where the picture is; a plate or chain set's hand grey where its metal is,
//     for the dye, as the fists' are, elven's gold, dwarven's bronze and daedric's black their own and never grey
//   - (ARENA2) a dagger in daedric gauntlets wears the layers laid, each dyed by its own metal
//
// The pictures the tests make are their own (tools/pngIO.mjs); the folder's are the forge's.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readPng } from '../../tools/pngIO.mjs';
import { readForgePng } from '../forgePng.mjs';
import { forgeCifLayerFile, forgeCifFile } from '../../src/systems/studioArt/studioArt.js';
import { composeLayers, forgeLayerFrames, BARE_HAND_DYE } from '../../src/combat/handLayers.js';
import { snapForgeFrame } from '../../src/combat/forgeFrames.js';
import { WEAPON_TYPES, loadFpsWeaponArt, frameToColor32 } from '../../src/combat/fpsWeapon.js';
import { WEAPON_MATERIALS, weaponDyeColor } from '../../src/characters/weapons.js';
import { armorDyeColor } from '../../src/systems/item/itemDye.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';
import { DFPalette } from '../../src/formats/dfPalette.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const folder = join(root, 'public/art/studio/forge/WEAPON02/layers');
const spec = JSON.parse(readFileSync(join(root, 'tools/sprite-forge/specs/WEAPON02.json'), 'utf8'));
const ARENA2 = process.env.ARENA2_PATH;
const SETS = ['Leather', 'Chain', 'Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony',
  'Orcish', 'Daedric'];
const METALS = ['Iron', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony', 'Orcish', 'Daedric'];
// the sets whose hand the forge draws in their own colours, never grey (tools/sprite-forge/armour.py ELVEN_GOLD,
// DWARVEN_BRONZE, DAEDRIC_BLACK)
const OWN_COLOURS = ['Elven', 'Dwarven', 'Adamantium', 'Daedric'];
const frames = spec.records.flatMap((rec, r) => Array.from({ length: rec.frames }, (_, f) => ({ r, f, rec })));
const layerName = (r, f, layer, look = null, depth = false) =>
  `${spec.archive}_${r}-${f}_${layer}${look ? `_${look}` : ''}${depth ? '_z' : ''}.png`;
/** A layer as the studio decodes it: its pixels, its place and, grown, its box. */
const png = (name) => readForgePng(readFileSync(join(folder, name)));
const grey = (d, i) => d[i] === d[i + 1] && d[i + 1] === d[i + 2];

test('HL1: a layer of a first-person frame is named by its file, record, frame, layer, look and depth', () => {
  assert.deepEqual(forgeCifLayerFile('forge/WEAPON02/layers/WEAPON02.CIF_1-2_hand_Daedric_z.png'), {
    path: 'forge/WEAPON02/layers/WEAPON02.CIF_1-2_hand_Daedric_z.png', file: 'WEAPON02.CIF', record: 1, frame: 2,
    layer: 'hand', look: 'Daedric', depth: true, slot: 'WEAPON02.CIF_1-2:hand_Daedric', key: 'WEAPON02.CIF_1-2:hand_Daedric_z' });
  assert.equal(forgeCifLayerFile('forge/WEAPON02/layers/WEAPON02.CIF_0-0_weapon.png').key, 'WEAPON02.CIF_0-0:weapon');
  assert.equal(forgeCifLayerFile('forge/WEAPON02/layers/WEAPON02.CIF_0-0_weapon_z.png').slot, 'WEAPON02.CIF_0-0:weapon', 'its depth the same slot');
  assert.equal(forgeCifLayerFile('forge/WEAPON02/layers/WEAPON02.CIF_0-0_hand_z.png').look, null, 'the bare hand\'s depth');
  assert.equal(forgeCifLayerFile('forge/WEAPON02/layers/WEAPON02.CIF_0-0_hand_Glass.png'), null, 'a set the forge does not make');
  assert.equal(forgeCifLayerFile('forge/WEAPON02/layers/WEAPON02.CIF_0-0_foot.png'), null, 'a hand or a weapon, nothing else');
  assert.equal(forgeCifLayerFile('maya/WEAPON02.CIF_0-0_hand.png'), null, 'only the forge\'s folder');
  assert.equal(forgeCifFile('forge/WEAPON02/layers/WEAPON02.CIF_0-0_hand.png'), null, 'a layer is no whole frame');
});

const frame = (w, h, colours) => ({ width: w, height: h, colors: Uint32Array.from(colours) });
const depth = (values) => ({ data: Uint8Array.from(values.flatMap((v) => [v >> 8, v & 255, 0, v ? 255 : 0])) });

test('HL2: where both layers draw, the nearer; where one does, it; where neither, clear', () => {
  const hand = { c32: frame(4, 1, [0, 11, 12, 13]), depth: depth([0, 5000, 4000, 6000]) };
  const weapon = { c32: frame(4, 1, [0, 0, 22, 23]), depth: depth([0, 0, 4500, 5500]) };
  assert.deepEqual([...composeLayers(hand, weapon).colors], [0, 11, 12, 23]);
});

test('HL3: the hand is asked in the worn set, the dagger in its metal, each dyed apart; no whole pair, no frame', async () => {
  const shape = { recordCount: 2, getFrameCount: () => 1, getSize: () => ({ width: 1, height: 1 }) };
  const pic = (rgb) => ({ width: 1, height: 1, data: Uint8Array.from([...rgb, 255]) });
  const z = (v) => ({ width: 1, height: 1, data: Uint8Array.from([v >> 8, v & 255, 0, 255]) });
  const asked = [];
  const ask = async (file, r, f, layer, look) => {
    asked.push(`${r} ${layer} ${look}`);
    if (r === 1 && layer === 'weapon') return null;
    return layer === 'hand' ? { colour: pic([90, 60, 30]), depth: z(3000) } : { colour: pic([90, 60, 30]), depth: z(2000) };
  };
  const palette = { getRed: (i) => i, getGreen: (i) => i, getBlue: (i) => i };
  const dyes = [];
  const toColor32 = (bmp, pal, dye) => { dyes.push(dye); return frame(1, 1, [dye ?? 1]); };
  const out = await forgeLayerFrames('WEAPON02.CIF', shape, palette,
    { hand: 'Daedric', metal: 'Ebony', handDye: 7, weaponDye: 9, toColor32, ask });
  assert.deepEqual(asked.sort(), ['0 hand Daedric', '0 weapon Ebony', '1 hand Daedric', '1 weapon Ebony']);
  assert.deepEqual([...out[0][0].colors], [9], 'the dagger nearer: its colour, in its own dye');
  assert.deepEqual(dyes.sort(), [7, 9], 'the hand dyed by its set, the dagger by its metal');
  assert.equal(out[1][0], null, 'a layer missing: no layered frame');
  const wrong = await forgeLayerFrames('WEAPON02.CIF', { ...shape, getSize: () => ({ width: 2, height: 1 }) }, palette,
    { hand: null, metal: null, handDye: BARE_HAND_DYE, weaponDye: null, toColor32, ask });
  assert.ok(wrong.every((row) => row[0] === null), 'not the classic frame\'s size: no layered frame');
});

test('HL4: every frame has its hands and daggers, at its canvas, hard-edged, the depth where the picture is', () => {
  const looks = [['hand', null], ['weapon', null], ...SETS.map((s) => ['hand', s]), ...METALS.map((m) => ['weapon', m])];
  for (const { r, f, rec } of frames) {
    for (const [layer, look] of looks) {
      const name = layerName(r, f, layer, look);
      assert.ok(existsSync(join(folder, name)) && existsSync(join(folder, layerName(r, f, layer, look, true))), `${name} and its depth`);
      const p = png(name), d = png(layerName(r, f, layer, look, true));
      const size = spec.grown ? rec.drawn.slice(2) : rec.canvas;   // grown round its box (fpgrow.py)
      assert.deepEqual([p.width, p.height], size, name);
      assert.deepEqual([d.width, d.height], size, `${name}: its depth`);
      let greys = 0, drawn = 0;
      for (let i = 0; i < p.data.length; i += 4) {
        assert.ok(p.data[i + 3] === 0 || p.data[i + 3] === 255, `${name}: alpha ${p.data[i + 3]}`);
        assert.equal(d.data[i + 3], p.data[i + 3], `${name}: its depth drawn where it is, texel ${i / 4}`);
        if (!p.data[i + 3]) continue;
        const metres = (d.data[i] * 256 + d.data[i + 1]) / 10000;
        assert.ok(metres > 0.02 && metres < 3, `${name}: texel ${i / 4} ${metres} m before the eye`);
        drawn++;
        if (grey(p.data, i)) greys++;
      }
      if (layer === 'hand' && OWN_COLOURS.includes(look)) assert.equal(greys, 0, `${name}: in its own colours, never grey, so no dye touches it`);
      else if (layer === 'hand' && look && look !== 'Leather' && drawn) assert.ok(greys > 0, `${name}: its plate or mail grey, for the dye`);
    }
  }
});

test('HL5 (ARENA2): a dagger in daedric gauntlets wears the layers laid, the hand dyed by the gauntlets, the dagger by its metal', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, async () => {
  const pal = new DFPalette();
  pal.load(new Uint8Array(readFileSync(join(ARENA2, 'ART_PAL.COL'))));
  const bytes = async (name) => new Uint8Array(readFileSync(join(ARENA2, name)));
  const forgeLayer = async (file, r, f, layer, look) => {
    const at = [look, null].find((l) => existsSync(join(folder, layerName(r, f, layer, l))));
    return at === undefined ? null : { colour: png(layerName(r, f, layer, at)), depth: png(layerName(r, f, layer, at, true)) };
  };
  const uploads = new Map();
  const renderer = { uploadTexture: (kind, key, c32) => { uploads.set(key, c32); return key; } };
  const handDye = armorDyeColor(ARMOR_MATERIAL.Daedric);   // the gauntlets' dye, as the fists' (combat/fistArmour.js)
  const art = await loadFpsWeaponArt(bytes, pal, renderer, WEAPON_TYPES.Dagger, WEAPON_MATERIALS.Daedric, null,
    { customImage: async () => null, forgeImage: async () => null, hand: 'Daedric', handDye, forgeLayer });
  const key = art.records[3].frames[2];
  assert.equal(key, `fpw:layers:WEAPON02.CIF:${WEAPON_MATERIALS.Daedric}:Daedric:3:2`);
  const want = composeLayers(
    { c32: frameToColor32(snapForgeFrame(png(layerName(3, 2, 'hand', 'Daedric')), pal), pal, handDye), depth: png(layerName(3, 2, 'hand', 'Daedric', true)) },
    { c32: frameToColor32(snapForgeFrame(png(layerName(3, 2, 'weapon', 'Daedric')), pal), pal, weaponDyeColor(WEAPON_MATERIALS.Daedric)), depth: png(layerName(3, 2, 'weapon', 'Daedric', true)) });
  assert.deepEqual(uploads.get(key).colors, want.colors);
  const bare = await loadFpsWeaponArt(bytes, pal, renderer, WEAPON_TYPES.Dagger, WEAPON_MATERIALS.Steel, null,
    { customImage: async () => null, forgeImage: async () => null, hand: null, forgeLayer });
  assert.equal(bare.records[0].frames[0], `fpw:layers:WEAPON02.CIF:${WEAPON_MATERIALS.Steel}::0:0`, 'bare: the hand every picture wears');
});
