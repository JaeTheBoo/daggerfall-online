// Each bow type its own first-person frames (src/combat/bowLook.js): the long bow wears the forge's frames as
// Daggerfall's are, the short bow its own (`_Short`, tools/sprite-forge/fpbowtypes.py), either's grip dyed by its metal;
// the studio lists the type's frames, every look's frames stand at the archive's canvas, and (ARENA2) the first-person
// loader asks a short bow's frames for every frame and dyes them by its metal.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readPng } from '../../tools/pngIO.mjs';
import { BOW_SETS, bowLookKey, bowLookOf, bowSetOf } from '../../src/combat/bowLook.js';
import { WEAPONS, WEAPON_MATERIALS, weaponDyeColor } from '../../src/characters/weapons.js';
import { forgeCifFile } from '../../src/systems/studioArt/studioArt.js';
import { WEAPON_TYPES, loadFpsWeaponArt } from '../../src/combat/fpsWeapon.js';
import { DFPalette } from '../../src/formats/dfPalette.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const folder = join(root, 'public/art/studio/forge/WEAPON09');
const spec = JSON.parse(readFileSync(join(root, 'tools/sprite-forge/specs/WEAPON09.json'), 'utf8'));
const ARENA2 = process.env.ARENA2_PATH;
const bow = (templateIndex, material) => ({ templateIndex, material });

test('BOW-LOOK the short bow wears its own frames, the long bow the archive\'s; each dyed by its metal, steel undyed', () => {
  assert.deepEqual({ ...BOW_SETS }, { [WEAPONS.Short_Bow]: 'Short' });
  assert.equal(bowSetOf(bow(WEAPONS.Short_Bow, WEAPON_MATERIALS.Iron)), 'Short');
  assert.equal(bowSetOf(bow(WEAPONS.Long_Bow, WEAPON_MATERIALS.Iron)), null, 'the long bow: Daggerfall\'s own frames');
  assert.equal(bowSetOf(bow(WEAPONS.Longsword, WEAPON_MATERIALS.Iron)), null);
  assert.equal(bowSetOf(null), null);
  const elven = bowLookOf(bow(WEAPONS.Short_Bow, WEAPON_MATERIALS.Elven));
  assert.deepEqual(elven(0), { set: 'Short', dye: weaponDyeColor(WEAPON_MATERIALS.Elven) });
  assert.deepEqual(bowLookOf(bow(WEAPONS.Short_Bow, WEAPON_MATERIALS.Steel))(0), { set: 'Short', dye: null }, 'steel is the files\' own colour');
  assert.equal(bowLookOf(bow(WEAPONS.Long_Bow, WEAPON_MATERIALS.Elven)), null, 'the loader\'s own ask');
  assert.equal(bowLookKey(bow(WEAPONS.Short_Bow, 0)), ':Short');
  assert.equal(bowLookKey(bow(WEAPONS.Long_Bow, 0)), '', 'two bows of one metal never share an atlas');
});

test('BOW-LOOK the studio lists a type\'s frames; every look has every frame, at the archive\'s canvas, edges hard', () => {
  assert.deepEqual(forgeCifFile('forge/WEAPON09/WEAPON09.CIF_0-3_Short.png'),
    { path: 'forge/WEAPON09/WEAPON09.CIF_0-3_Short.png', file: 'WEAPON09.CIF', record: 0, frame: 3, metal: 'Short', key: 'WEAPON09.CIF_0-3_Short' });
  const [rec] = spec.records;
  const names = readdirSync(folder);
  for (const set of [null, ...Object.values(BOW_SETS)]) {
    for (let f = 0; f < rec.frames; f++) {
      const name = `WEAPON09.CIF_0-${f}${set ? `_${set}` : ''}.png`;
      assert.ok(names.includes(name), name);
      const p = readPng(readFileSync(join(folder, name)));
      assert.deepEqual([p.width, p.height], rec.canvas, name);
      for (let i = 3; i < p.data.length; i += 4) assert.ok(p.data[i] === 0 || p.data[i] === 255, `${name}: alpha ${p.data[i]}`);
    }
  }
});

test('BOW-LOOK (ARENA2) a short bow asks its own frames for every frame, dyed by its metal', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, async () => {
  const pal = new DFPalette();
  pal.load(new Uint8Array(readFileSync(join(ARENA2, 'ART_PAL.COL'))));
  const bytes = async (name) => new Uint8Array(readFileSync(join(ARENA2, name)));
  const [rec] = spec.records;
  const asked = [];
  const forgeImage = async (file, r, f, set) => {
    asked.push(set);
    return { width: rec.canvas[0], height: rec.canvas[1], data: Uint8Array.from({ length: rec.canvas[0] * rec.canvas[1] * 4 }, () => 160) };
  };
  const keys = [];
  const renderer = { uploadTexture: (kind, key) => { keys.push(key); return key; } };
  const short = bow(WEAPONS.Short_Bow, WEAPON_MATERIALS.Daedric);
  await loadFpsWeaponArt(bytes, pal, renderer, WEAPON_TYPES.Bow, short.material, short, { customImage: async () => null, forgeImage, look: bowLookOf(short) });
  assert.equal(asked.length, rec.frames);
  assert.ok(asked.every((s) => s === 'Short'), 'every frame the short bow\'s');
  assert.ok(keys.every((k) => k.includes(':Short:')), 'each frame keyed by its type');
  asked.length = 0;
  const long = bow(WEAPONS.Long_Bow, WEAPON_MATERIALS.Daedric);
  await loadFpsWeaponArt(bytes, pal, renderer, WEAPON_TYPES.Bow, long.material, long, { customImage: async () => null, forgeImage, look: bowLookOf(long) });
  assert.ok(asked.every((s) => s === 'Daedric'), 'the long bow asks as every weapon does: its metal\'s own, else the shared');
});
