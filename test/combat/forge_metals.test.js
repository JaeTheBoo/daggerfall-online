// Each metal's own long blade, battleaxe and flail in first person: tools/sprite-forge/fpmetals.py renders WEAPON04.CIF's,
// WEAPON08.CIF's and WEAPON06.CIF's frames once a metal (the battleaxe's: M5-M7, the flail's: M8-M10). For the long blade it renders WEAPON04.CIF's frames once a
// metal, each with that metal's blade (tools/sprite-forge/blades.py), and the first-person weapon wears a metal's own
// frame where there is one, else the frame every metal shares. Either way the blade is grey, and the game dyes it.
//
//   - the folder: each metal but steel has a frame for each of the file's frames, at its size, edges hard, grey (but
//     for a daedric blade's glowing veins), and its blade's own shape; steel has none of its own
//   - the studio: a metal's own frame for that metal, the shared one for a metal without its own
//   - the ask: the forge's frames of a file are asked with the weapon's metal
//   - (ARENA2) the loader asks the forge for the equipped weapon's metal
//
// The pictures the tests make are their own (tools/pngIO.mjs): no game data.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { writePng, readPng } from '../../tools/pngIO.mjs';
import {
  forgeCifFile, forgeWeaponPicture, installStudioArt, studioUrl, _resetStudioArt, STUDIO_INDEX,
} from '../../src/systems/studioArt/studioArt.js';
import { forgeBitmaps } from '../../src/combat/forgeFrames.js';
import { WEAPON_TYPES, loadFpsWeaponArt } from '../../src/combat/fpsWeapon.js';
import { WEAPON_MATERIALS } from '../../src/characters/weapons.js';
import { MATERIAL_NAMES } from '../../src/systems/item/itemInfo.js';
import { DFPalette } from '../../src/formats/dfPalette.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const folder = join(root, 'public/art/studio/forge/WEAPON04');
const spec = JSON.parse(readFileSync(join(root, 'tools/sprite-forge/specs/WEAPON04.json'), 'utf8'));
const SHAPED = MATERIAL_NAMES.filter((m) => m !== 'Steel');   // the metals with a blade of their own
const ARENA2 = process.env.ARENA2_PATH;
const frames = spec.records.flatMap((rec, r) => Array.from({ length: rec.frames }, (_, f) => `${spec.archive}_${r}-${f}`));
const png = (name) => readPng(readFileSync(join(folder, `${name}.png`)));
/** A picture of the test's own: `w` x `h`, every texel `rgba`. */
const picture = (w, h, rgba) => ({ width: w, height: h, data: Uint8Array.from({ length: w * h * 4 }, (_, i) => rgba[i % 4]) });

/** The metals whose blade glows (tools/sprite-forge/blades.py `veins`): its veins are drawn in a colour no dye touches. */
const GLOWS = ['Daedric'];

test('M1: each metal but steel has its own frame for each of the long blade\'s, at its size, hard-edged, grey but for a glow, its own shape', () => {
  const names = readdirSync(folder);
  const own = names.filter((n) => forgeCifFile(`forge/WEAPON04/${n}`)?.metal);
  assert.equal(own.length, SHAPED.length * frames.length, 'one frame a metal for each of the file\'s');
  assert.ok(!own.some((n) => n.endsWith('_Steel.png')), 'steel wears the frames every metal shares');
  for (const metal of SHAPED) {
    let differs = 0, greys = 0, glows = 0;
    for (const name of frames) {
      const at = `${name}_${metal}`, p = png(at), shared = png(name);
      assert.deepEqual([p.width, p.height], [shared.width, shared.height], at);
      let opaque = 0;
      for (let i = 0; i < p.data.length; i += 4) {
        assert.ok(p.data[i + 3] === 0 || p.data[i + 3] === 255, `${at}: alpha ${p.data[i + 3]}`);
        if (!p.data[i + 3]) continue;
        opaque++;
        if (p.data[i] === p.data[i + 1] && p.data[i + 1] === p.data[i + 2]) greys++;
        else glows++;
      }
      assert.ok(opaque > 40, `${at} draws`);   // a swing's last frames show only the point, a needle's a few dozen texels
      if (p.data.some((v, i) => i % 4 === 3 && v !== shared.data[i])) differs++;
    }
    assert.ok(differs > frames.length / 2, `${metal}: its outline is its own in ${differs} of ${frames.length} frames`);
    if (GLOWS.includes(metal)) assert.ok(glows > 500 && glows < greys / 10, `${metal}: ${glows} glowing, ${greys} grey`);
    else assert.equal(glows, 0, `${metal}: all metal, so all grey`);
  }
});

// The battleaxe's (tools/sprite-forge/axes.py `LOOK`, fpmetals.py --weapon battleaxe): its haft is wood, so a frame
// is grey only where the head is; a vein's glow is full red and green (the haft's brightest is never full green).
const axeFolder = join(root, 'public/art/studio/forge/WEAPON08');
const axeSpec = JSON.parse(readFileSync(join(root, 'tools/sprite-forge/specs/WEAPON08.json'), 'utf8'));
const axeFrames = axeSpec.records.flatMap((rec, r) => Array.from({ length: rec.frames }, (_, f) => `${axeSpec.archive}_${r}-${f}`));
const axePng = (name) => readPng(readFileSync(join(axeFolder, `${name}.png`)));

test('M5: each metal but steel has its own battleaxe frame for each of the file\'s, at its size, hard-edged, its own shape', () => {
  const own = readdirSync(axeFolder).filter((n) => forgeCifFile(`forge/WEAPON08/${n}`)?.metal);
  assert.equal(own.length, SHAPED.length * axeFrames.length, 'one frame a metal for each of the file\'s');
  assert.ok(!own.some((n) => n.endsWith('_Steel.png')), 'steel wears the frames every metal shares');
  for (const metal of SHAPED) {
    let differs = 0, greys = 0, wood = 0, glows = 0;
    for (const name of axeFrames) {
      const at = `${name}_${metal}`, p = axePng(at), shared = axePng(name);
      assert.deepEqual([p.width, p.height], [shared.width, shared.height], at);
      let opaque = 0;
      for (let i = 0; i < p.data.length; i += 4) {
        assert.ok(p.data[i + 3] === 0 || p.data[i + 3] === 255, `${at}: alpha ${p.data[i + 3]}`);
        if (!p.data[i + 3]) continue;
        opaque++;
        if (p.data[i] === p.data[i + 1] && p.data[i + 1] === p.data[i + 2]) greys++;
        else if (p.data[i] === 255 && p.data[i + 1] === 255) glows++;
        else wood++;
      }
      assert.ok(opaque > 400, `${at} draws`);
      if (p.data.some((v, i) => i % 4 === 3 && v !== shared.data[i])) differs++;
    }
    assert.ok(differs > axeFrames.length / 2, `${metal}: its outline is its own in ${differs} of ${axeFrames.length} frames`);
    assert.ok(greys > 1.5 * wood && wood > 1000, `${metal}: a grey head on a wooden haft (${greys} grey, ${wood} not)`);
    if (GLOWS.includes(metal)) assert.ok(glows > 500, `${metal}: ${glows} glowing`);
    else assert.ok(glows < 20, `${metal}: no glow (${glows})`);
  }
});

test('M6: the studio serves the battleaxe a metal\'s own frame, and the shared one to steel', async () => {
  _resetStudioArt();
  try {
    const shades = { 'forge/WEAPON08/WEAPON08.CIF_1-2.png': 90, 'forge/WEAPON08/WEAPON08.CIF_1-2_Orcish.png': 30 };
    const files = Object.keys(shades);
    const fetch = async (url) => {
      if (url === studioUrl(STUDIO_INDEX)) return new Response(JSON.stringify({ studio: 1, files }), { status: 200 });
      for (const [p, v] of Object.entries(shades)) {
        if (url === studioUrl(p)) return new Response(Uint8Array.from(writePng(picture(2, 2, [v, v, v, 255]))), { status: 200 });
      }
      return new Response('not here', { status: 404 });
    };
    await installStudioArt({ fetch, decode: async (b) => readPng(b) });
    assert.equal((await forgeWeaponPicture('WEAPON08.CIF', 1, 2, 'Orcish')).data[0], 30, 'the orcish axe\'s own');
    assert.equal((await forgeWeaponPicture('WEAPON08.CIF', 1, 2, 'Steel')).data[0], 90, 'steel: the shared');
  } finally {
    _resetStudioArt();
  }
});

test('M7 (ARENA2): the first-person battleaxe asks the forge for its metal', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, async () => {
  const pal = new DFPalette();
  pal.load(new Uint8Array(readFileSync(join(ARENA2, 'ART_PAL.COL'))));
  const bytes = async (name) => new Uint8Array(readFileSync(join(ARENA2, name)));
  const renderer = { uploadTexture: (kind, key) => key };
  for (const material of [WEAPON_MATERIALS.Ebony, WEAPON_MATERIALS.Steel]) {
    const asked = new Set();
    const forgeImage = async (file, r, f, metal) => { asked.add(`${file} ${metal}`); return null; };
    await loadFpsWeaponArt(bytes, pal, renderer, WEAPON_TYPES.Battleaxe, material, null,
      { customImage: async () => null, forgeImage });
    assert.deepEqual([...asked], [`WEAPON08.CIF ${MATERIAL_NAMES[material]}`], `${MATERIAL_NAMES[material]}`);
  }
});

// The flail's (tools/sprite-forge/flails.py `LOOK`, fpmetals.py --weapon flail): its handle is wood, so a frame is
// grey only where its metal is; a glowing socket is full red and green (the wood's brightest is never full green).
const flailFolder = join(root, 'public/art/studio/forge/WEAPON06');
const flailSpec = JSON.parse(readFileSync(join(root, 'tools/sprite-forge/specs/WEAPON06.json'), 'utf8'));
const flailFrames = flailSpec.records.flatMap((rec, r) => [...Array.from({ length: rec.frames }, (_, f) => `${flailSpec.archive}_${r}-${f}`),
  ...(rec.sway ? Array.from({ length: rec.sway.frames }, (_, k) => `${flailSpec.archive}_${rec.sway.record}-${k}`) : [])]);   // the idle's swing too
const flailPng = (name) => readPng(readFileSync(join(flailFolder, `${name}.png`)));

test('M8: each metal but steel has its own flail frame for each of the file\'s, at its size, hard-edged, its own shape', () => {
  const own = readdirSync(flailFolder).filter((n) => forgeCifFile(`forge/WEAPON06/${n}`)?.metal);
  assert.equal(own.length, SHAPED.length * flailFrames.length, 'one frame a metal for each of the file\'s');
  assert.ok(!own.some((n) => n.endsWith('_Steel.png')), 'steel wears the frames every metal shares');
  for (const metal of SHAPED) {
    let differs = 0, greys = 0, wood = 0, glows = 0;
    for (const name of flailFrames) {
      const at = `${name}_${metal}`, p = flailPng(at), shared = flailPng(name);
      assert.deepEqual([p.width, p.height], [shared.width, shared.height], at);
      let opaque = 0;
      for (let i = 0; i < p.data.length; i += 4) {
        assert.ok(p.data[i + 3] === 0 || p.data[i + 3] === 255, `${at}: alpha ${p.data[i + 3]}`);
        if (!p.data[i + 3]) continue;
        opaque++;
        if (p.data[i] === p.data[i + 1] && p.data[i + 1] === p.data[i + 2]) greys++;
        else if (p.data[i] === 255 && p.data[i + 1] === 255) glows++;
        else wood++;
      }
      assert.ok(opaque > 100, `${at} draws`);
      if (p.data.some((v, i) => i % 4 === 3 && v !== shared.data[i])) differs++;
    }
    assert.ok(differs > flailFrames.length / 2, `${metal}: its outline is its own in ${differs} of ${flailFrames.length} frames`);
    assert.ok(greys > 2 * wood && wood > 1000, `${metal}: a grey head and chain on a wooden handle (${greys} grey, ${wood} not)`);
    if (GLOWS.includes(metal)) assert.ok(glows > 100, `${metal}: ${glows} glowing`);
    else assert.ok(glows < 20, `${metal}: no glow (${glows})`);
  }
});

test('M9: the studio serves the flail a metal\'s own frame, and the shared one to steel', async () => {
  _resetStudioArt();
  try {
    const shades = { 'forge/WEAPON06/WEAPON06.CIF_3-2.png': 90, 'forge/WEAPON06/WEAPON06.CIF_3-2_Dwarven.png': 30 };
    const files = Object.keys(shades);
    const fetch = async (url) => {
      if (url === studioUrl(STUDIO_INDEX)) return new Response(JSON.stringify({ studio: 1, files }), { status: 200 });
      for (const [p, v] of Object.entries(shades)) {
        if (url === studioUrl(p)) return new Response(Uint8Array.from(writePng(picture(2, 2, [v, v, v, 255]))), { status: 200 });
      }
      return new Response('not here', { status: 404 });
    };
    await installStudioArt({ fetch, decode: async (b) => readPng(b) });
    assert.equal((await forgeWeaponPicture('WEAPON06.CIF', 3, 2, 'Dwarven')).data[0], 30, 'the dwarven flail\'s own');
    assert.equal((await forgeWeaponPicture('WEAPON06.CIF', 3, 2, 'Steel')).data[0], 90, 'steel: the shared');
  } finally {
    _resetStudioArt();
  }
});

test('M10 (ARENA2): the first-person flail asks the forge for its metal', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, async () => {
  const pal = new DFPalette();
  pal.load(new Uint8Array(readFileSync(join(ARENA2, 'ART_PAL.COL'))));
  const bytes = async (name) => new Uint8Array(readFileSync(join(ARENA2, name)));
  const renderer = { uploadTexture: (kind, key) => key };
  for (const material of [WEAPON_MATERIALS.Daedric, WEAPON_MATERIALS.Steel]) {
    const asked = new Set();
    const forgeImage = async (file, r, f, metal) => { asked.add(`${file} ${metal}`); return null; };
    await loadFpsWeaponArt(bytes, pal, renderer, WEAPON_TYPES.Flail, material, null,
      { customImage: async () => null, forgeImage });
    assert.deepEqual([...asked], [`WEAPON06.CIF ${MATERIAL_NAMES[material]}`], `${MATERIAL_NAMES[material]}`);
  }
});

test('M2: the studio serves a metal its own frame where the forge made one, and the shared frame where it did not', async () => {
  _resetStudioArt();
  try {
    const shades = { 'forge/WEAPON04/WEAPON04.CIF_0-0.png': 90, 'forge/WEAPON04/WEAPON04.CIF_0-0_Daedric.png': 40 };
    const files = Object.keys(shades);
    const fetch = async (url) => {
      if (url === studioUrl(STUDIO_INDEX)) return new Response(JSON.stringify({ studio: 1, files }), { status: 200 });
      for (const [p, v] of Object.entries(shades)) {
        if (url === studioUrl(p)) return new Response(Uint8Array.from(writePng(picture(2, 2, [v, v, v, 255]))), { status: 200 });
      }
      return new Response('not here', { status: 404 });
    };
    await installStudioArt({ fetch, decode: async (b) => readPng(b) });
    assert.equal((await forgeWeaponPicture('WEAPON04.CIF', 0, 0, 'Daedric')).data[0], 40, 'the daedric blade\'s own');
    assert.equal((await forgeWeaponPicture('WEAPON04.CIF', 0, 0, 'Iron')).data[0], 90, 'iron without its own: the shared');
    assert.equal((await forgeWeaponPicture('WEAPON04.CIF', 0, 0)).data[0], 90, 'no metal: the shared');
    assert.equal(await forgeWeaponPicture('WEAPON04.CIF', 1, 0, 'Daedric'), null, 'no frame at all: none');
  } finally {
    _resetStudioArt();
  }
});

test('M3: the forge\'s frames of a file are asked with the weapon\'s metal', async () => {
  const shape = { recordCount: 1, getFrameCount: () => 2, getSize: () => ({ width: 2, height: 2 }) };
  const asked = [];
  const ask = async (file, r, f, metal) => { asked.push(`${file} ${r}-${f} ${metal}`); return null; };
  await forgeBitmaps('WEAPON04.CIF', shape, null, ask, 'Orcish');
  assert.deepEqual(asked.sort(), ['WEAPON04.CIF 0-0 Orcish', 'WEAPON04.CIF 0-1 Orcish']);
});

test('M4 (ARENA2): the first-person weapon asks the forge for the equipped blade\'s metal', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, async () => {
  const pal = new DFPalette();
  pal.load(new Uint8Array(readFileSync(join(ARENA2, 'ART_PAL.COL'))));
  const bytes = async (name) => new Uint8Array(readFileSync(join(ARENA2, name)));
  const renderer = { uploadTexture: (kind, key) => key };
  for (const material of [WEAPON_MATERIALS.Daedric, WEAPON_MATERIALS.Steel]) {
    const metals = new Set();
    const forgeImage = async (file, r, f, metal) => { metals.add(metal); return null; };
    await loadFpsWeaponArt(bytes, pal, renderer, WEAPON_TYPES.LongBlade, material, null,
      { customImage: async () => null, forgeImage });
    assert.deepEqual([...metals], [MATERIAL_NAMES[material]], `${MATERIAL_NAMES[material]}`);
  }
});
