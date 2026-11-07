// Each metal's own long blade, battleaxe, mace, staff and flail in first person: tools/sprite-forge/fpmetals.py renders
// WEAPON04.CIF's, WEAPON08.CIF's, WEAPON05.CIF's, WEAPON01.CIF's and WEAPON06.CIF's frames once a metal, each with that
// metal's blade (blades.py), battleaxe (axes.py; M5-M7), mace (fpmaces.py; M8-M9), staff (fpstaffs.py) or flail
// (fpflails.py; M10-M12), and the first-person weapon
// wears a metal's own frame where there is one, else the frame every metal shares. Its metal is grey for the dye, or
// in the forge's own colours where the forge grades it so.
//
//   - the folder: each metal but steel has a frame for each of the file's frames, at its size, edges hard, grey for
//     the dye or in its own colours, and its own shape; the mace, staff and flail have steel's too
//   - the studio: a metal's own frame for that metal, the shared one for a metal without its own
//   - the ask: the forge's frames of a file are asked with the weapon's metal
//   - (ARENA2) the loader asks the forge for the equipped weapon's metal
//   - the warhammer: each metal, steel too, has its own head (tools/sprite-forge/fpwarhammers.py) in a frame for each
//     of WEAPON07.CIF's, at its size, edges hard, the head grey for the dye (elven's, dwarven's, adamantium's and
//     daedric's in the forge's own colours), its own outline; Daggerfall's is shared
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
/** The long blades graded in the forge's own colours (fpmetals.py `OWN` `colours`), so no dye touches them. */
const OWN_BLADES = ['Elven', 'Dwarven', 'Adamantium', 'Daedric'];

test('M1: each metal but steel has its own frame for each of the long blade\'s, at its size, hard-edged, its own shape, grey for the dye or in its own colours', () => {
  const names = readdirSync(folder);
  const own = names.filter((n) => forgeCifFile(`forge/WEAPON04/${n}`)?.metal && !n.endsWith('Left.png'));   // the right hand's: the left's are forge_left.test.js's
  assert.equal(own.length, SHAPED.length * frames.length, 'one frame a metal for each of the file\'s');
  assert.ok(!own.some((n) => n.endsWith('_Steel.png')), 'steel wears the frames every metal shares');
  for (const metal of SHAPED) {
    let differs = 0, greys = 0, glows = 0, seams = 0;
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
        if (p.data[i] > 120 && p.data[i] > 2 * p.data[i + 1]) seams++;
      }
      assert.ok(opaque > 40, `${at} draws`);   // a swing's last frames show only the point, a needle's a few dozen texels
      if (p.data.some((v, i) => i % 4 === 3 && v !== shared.data[i])) differs++;
    }
    assert.ok(differs > frames.length / 2, `${metal}: its outline is its own in ${differs} of ${frames.length} frames`);
    if (OWN_BLADES.includes(metal)) assert.equal(greys, 0, `${metal}: in its own colours, none grey for the dye`);
    else assert.equal(glows, 0, `${metal}: all metal, so all grey`);
    if (metal === 'Daedric') assert.ok(seams > 500, `${metal}: its seam glows its armour's deep red (${seams})`);
  }
});

// The battleaxe's (tools/sprite-forge/axes.py `LOOK`, `MAKES`; fpmetals.py --weapon battleaxe): each metal's own make,
// its metal grey for the dye or graded in its long blade's own colours (fpmetals.py `OWN`), as the long blade is.
const axeFolder = join(root, 'public/art/studio/forge/WEAPON08');
const axeSpec = JSON.parse(readFileSync(join(root, 'tools/sprite-forge/specs/WEAPON08.json'), 'utf8'));
const axeFrames = axeSpec.records.flatMap((rec, r) => Array.from({ length: rec.frames }, (_, f) => `${axeSpec.archive}_${r}-${f}`));
const axePng = (name) => readPng(readFileSync(join(axeFolder, `${name}.png`)));

test('M5: each metal but steel has its own battleaxe frame for each of the file\'s, at its size, hard-edged, its own shape, grey for the dye or in its sword\'s own colours', () => {
  const own = readdirSync(axeFolder).filter((n) => forgeCifFile(`forge/WEAPON08/${n}`)?.metal && !n.endsWith('Left.png'));   // the right hand's
  assert.equal(own.length, SHAPED.length * axeFrames.length, 'one frame a metal for each of the file\'s');
  assert.ok(!own.some((n) => n.endsWith('_Steel.png')), 'steel wears the frames every metal shares');
  for (const metal of SHAPED) {
    let differs = 0, greys = 0, drawn = 0, seams = 0;
    for (const name of axeFrames) {
      const at = `${name}_${metal}`, p = axePng(at), shared = axePng(name);
      assert.deepEqual([p.width, p.height], [shared.width, shared.height], at);
      let opaque = 0;
      for (let i = 0; i < p.data.length; i += 4) {
        assert.ok(p.data[i + 3] === 0 || p.data[i + 3] === 255, `${at}: alpha ${p.data[i + 3]}`);
        if (!p.data[i + 3]) continue;
        opaque++;
        if (p.data[i] === p.data[i + 1] && p.data[i + 1] === p.data[i + 2]) greys++;
        if (p.data[i] > 120 && p.data[i] > 2 * p.data[i + 1]) seams++;
      }
      assert.ok(opaque > 400, `${at} draws`);
      drawn += opaque;
      if (p.data.some((v, i) => i % 4 === 3 && v !== shared.data[i])) differs++;
    }
    assert.ok(differs > axeFrames.length / 2, `${metal}: its outline is its own in ${differs} of ${axeFrames.length} frames`);
    if (OWN_BLADES.includes(metal)) assert.equal(greys, 0, `${metal}: in its sword's own colours, none grey for the dye`);
    else assert.ok(greys > drawn / 2, `${metal}: its head grey for the dye (${greys} of ${drawn} texels)`);
    if (metal === 'Daedric') assert.ok(seams > 300, `${metal}: its seam glows its armour's deep red (${seams})`);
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

// The mace's (tools/sprite-forge/fpmaces.py): each metal's own head, collar and haft, steel's too. Its metal is grey for
// the dye, or in the forge's own colours (elven's, dwarven's, adamantium's and daedric's), as the warhammer's is.
const maceFolder = join(root, 'public/art/studio/forge/WEAPON05');
const maceSpec = JSON.parse(readFileSync(join(root, 'tools/sprite-forge/specs/WEAPON05.json'), 'utf8'));
const maceFrames = maceSpec.records.flatMap((rec, r) => Array.from({ length: rec.frames }, (_, f) => `${maceSpec.archive}_${r}-${f}`));
const macePng = (name) => readPng(readFileSync(join(maceFolder, `${name}.png`)));

test('M8: each metal, steel too, has its own mace in a frame for each of WEAPON05\'s, at its size, hard-edged, the head grey for the dye or in the forge\'s own colours', () => {
  const own = readdirSync(maceFolder).filter((n) => forgeCifFile(`forge/WEAPON05/${n}`)?.metal);
  const OWN_COLOURS = ['Elven', 'Dwarven', 'Adamantium', 'Daedric'];
  assert.equal(own.length, MATERIAL_NAMES.length * maceFrames.length, 'one frame a metal for each of the file\'s');
  for (const metal of MATERIAL_NAMES) {
    let differs = 0, greys = 0, drawn = 0, red = 0;
    for (const name of maceFrames) {
      const at = `${name}_${metal}`, p = macePng(at), shared = macePng(name);
      assert.deepEqual([p.width, p.height], [shared.width, shared.height], at);
      let opaque = 0;
      for (let i = 0; i < p.data.length; i += 4) {
        assert.ok(p.data[i + 3] === 0 || p.data[i + 3] === 255, `${at}: alpha ${p.data[i + 3]}`);
        if (!p.data[i + 3]) continue;
        opaque++;
        if (p.data[i] === p.data[i + 1] && p.data[i + 1] === p.data[i + 2]) greys++;
        if (p.data[i] > 120 && p.data[i] > 2 * p.data[i + 1]) red++;
      }
      drawn += opaque;
      assert.ok(opaque > 400, `${at} draws`);
      if (p.data.some((v, i) => i % 4 === 3 && v !== shared.data[i])) differs++;
    }
    assert.ok(differs > maceFrames.length / 2, `${metal}: its outline is its own in ${differs} of ${maceFrames.length} frames`);
    if (OWN_COLOURS.includes(metal)) assert.ok(greys < 0.01 * drawn, `${metal}: its own colours, not the dye's (${greys} grey)`);
    else assert.ok(greys > 5000, `${metal}: its head grey, for the dye (${greys} texels)`);
    // daedric's core glows its armour's deep red (fpmaces.py GLOW_LIGHT)
    if (metal === 'Daedric') assert.ok(red > 2000, `${metal}: its core glows (${red} red texels)`);
  }
});

test('M9 (ARENA2): the first-person mace asks the forge for its metal', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, async () => {
  const pal = new DFPalette();
  pal.load(new Uint8Array(readFileSync(join(ARENA2, 'ART_PAL.COL'))));
  const bytes = async (name) => new Uint8Array(readFileSync(join(ARENA2, name)));
  const renderer = { uploadTexture: (kind, key) => key };
  for (const material of [WEAPON_MATERIALS.Daedric, WEAPON_MATERIALS.Steel]) {
    const asked = new Set();
    const forgeImage = async (file, r, f, metal) => { asked.add(`${file} ${metal}`); return null; };
    await loadFpsWeaponArt(bytes, pal, renderer, WEAPON_TYPES.Mace, material, null, { customImage: async () => null, forgeImage });
    assert.deepEqual([...asked], [`WEAPON05.CIF ${MATERIAL_NAMES[material]}`], `${MATERIAL_NAMES[material]}`);
  }
});

// The staff's (tools/sprite-forge/fpstaffs.py, staffs.py): each metal's own head and dressed pole, steel's too, in its
// warhammer's colours. Its metal is grey for the dye, or in the forge's own colours (elven's, dwarven's, adamantium's
// and daedric's).
test('M1b: each metal, steel too, has its own staff in a frame for each of WEAPON01\'s, at its size, hard-edged, its own shape, its metal grey for the dye or in the forge\'s own colours', () => {
  const staffSpec = JSON.parse(readFileSync(join(root, 'tools/sprite-forge/specs/WEAPON01.json'), 'utf8'));
  const staffFolder = join(root, 'public/art/studio/forge/WEAPON01');
  const staffFrames = staffSpec.records.flatMap((rec, r) => Array.from({ length: rec.frames }, (_, f) => `${staffSpec.archive}_${r}-${f}`));
  const read = (name) => readPng(readFileSync(join(staffFolder, `${name}.png`)));
  const own = readdirSync(staffFolder).filter((n) => forgeCifFile(`forge/WEAPON01/${n}`)?.metal);
  const OWN_COLOURS = ['Elven', 'Dwarven', 'Adamantium', 'Daedric'];
  assert.equal(own.length, MATERIAL_NAMES.length * staffFrames.length, 'one frame a metal for each of the file\'s');
  for (const metal of MATERIAL_NAMES) {
    let differs = 0, greys = 0, drawn = 0;
    for (const name of staffFrames) {
      const at = `${name}_${metal}`, p = read(at), shared = read(name);
      assert.deepEqual([p.width, p.height], [shared.width, shared.height], at);
      for (let i = 0; i < p.data.length; i += 4) {
        assert.ok(p.data[i + 3] === 0 || p.data[i + 3] === 255, `${at}: alpha ${p.data[i + 3]}`);
        if (!p.data[i + 3]) continue;
        drawn++;
        if (p.data[i] === p.data[i + 1] && p.data[i + 1] === p.data[i + 2]) greys++;
      }
      if (p.data.some((v, i) => i % 4 === 3 && v !== shared.data[i])) differs++;
    }
    assert.ok(differs > staffFrames.length / 2, `${metal}: its outline is its own in ${differs} of ${staffFrames.length} frames`);
    if (OWN_COLOURS.includes(metal)) assert.ok(greys < 0.01 * drawn, `${metal}: its own colours, not the dye's (${greys} grey)`);
    else assert.ok(greys > 1000, `${metal}: its metal grey, for the dye (${greys} texels)`);
  }
});

// The flail's (tools/sprite-forge/fpflails.py): each metal's own head, links and handle, steel's too. Its metal is grey
// for the dye, or in the forge's own colours (elven's, dwarven's, adamantium's and daedric's), as the warhammer's is.
const flailFolder = join(root, 'public/art/studio/forge/WEAPON06');
const flailSpec = JSON.parse(readFileSync(join(root, 'tools/sprite-forge/specs/WEAPON06.json'), 'utf8'));
const flailFrames = flailSpec.records.flatMap((rec, r) => [...Array.from({ length: rec.frames }, (_, f) => `${flailSpec.archive}_${r}-${f}`),
  ...(rec.sway ? Array.from({ length: rec.sway.frames }, (_, k) => `${flailSpec.archive}_${rec.sway.record}-${k}`) : [])]);   // the idle's swing too
const flailPng = (name) => readPng(readFileSync(join(flailFolder, `${name}.png`)));

test('M10: each metal, steel too, has its own flail frame for each of the file\'s, at its size, hard-edged, the head grey for the dye or in the forge\'s own colours', () => {
  const own = readdirSync(flailFolder).filter((n) => forgeCifFile(`forge/WEAPON06/${n}`)?.metal);
  assert.equal(own.length, MATERIAL_NAMES.length * flailFrames.length, 'one frame a metal for each of the file\'s');
  const OWN_COLOURS = ['Elven', 'Dwarven', 'Adamantium', 'Daedric'];
  for (const metal of MATERIAL_NAMES) {
    let differs = 0, greys = 0, drawn = 0;
    for (const name of flailFrames) {
      const at = `${name}_${metal}`, p = flailPng(at), shared = flailPng(name);
      assert.deepEqual([p.width, p.height], [shared.width, shared.height], at);
      let opaque = 0;
      for (let i = 0; i < p.data.length; i += 4) {
        assert.ok(p.data[i + 3] === 0 || p.data[i + 3] === 255, `${at}: alpha ${p.data[i + 3]}`);
        if (!p.data[i + 3]) continue;
        opaque++;
        if (p.data[i] === p.data[i + 1] && p.data[i + 1] === p.data[i + 2]) greys++;
      }
      assert.ok(opaque > 100, `${at} draws`);
      drawn += opaque;
      if (p.data.some((v, i) => i % 4 === 3 && v !== shared.data[i])) differs++;
    }
    assert.ok(differs > flailFrames.length / 2, `${metal}: its outline is its own in ${differs} of ${flailFrames.length} frames`);
    if (OWN_COLOURS.includes(metal)) assert.ok(greys < 0.01 * drawn, `${metal}: its own colours, not the dye's (${greys} grey)`);
    else assert.ok(greys > 5000, `${metal}: its head grey, for the dye (${greys} texels)`);
  }
});

test('M11: the studio serves the flail a metal\'s own frame, and the shared one to a metal without its own', async () => {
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

test('M12 (ARENA2): the first-person flail asks the forge for its metal', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, async () => {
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

test('M5: each metal, steel too, has its own warhammer in a frame for each of WEAPON07\'s, at its size, hard-edged, the head grey for the dye or in the forge\'s own colours', () => {
  const hammers = join(root, 'public/art/studio/forge/WEAPON07');
  const spec7 = JSON.parse(readFileSync(join(root, 'tools/sprite-forge/specs/WEAPON07.json'), 'utf8'));
  const frames7 = spec7.records.flatMap((rec, r) => Array.from({ length: rec.frames }, (_, f) => `${spec7.archive}_${r}-${f}`));
  const own = readdirSync(hammers).filter((n) => forgeCifFile(`forge/WEAPON07/${n}`)?.metal);
  const OWN_COLOURS = ['Elven', 'Dwarven', 'Adamantium', 'Daedric'];
  assert.equal(own.length, MATERIAL_NAMES.length * frames7.length, 'one frame a metal for each of the file\'s');
  for (const metal of MATERIAL_NAMES) {
    let differs = 0, greys = 0, drawn = 0;
    for (const name of frames7) {
      const at = `${name}_${metal}`;
      const p = readPng(readFileSync(join(hammers, `${at}.png`))), shared = readPng(readFileSync(join(hammers, `${name}.png`)));
      assert.deepEqual([p.width, p.height], [shared.width, shared.height], at);
      for (let i = 0; i < p.data.length; i += 4) {
        assert.ok(p.data[i + 3] === 0 || p.data[i + 3] === 255, `${at}: alpha ${p.data[i + 3]}`);
        if (p.data[i + 3]) drawn++;
        if (p.data[i + 3] && p.data[i] === p.data[i + 1] && p.data[i + 1] === p.data[i + 2]) greys++;
      }
      if (p.data.some((v, i) => i % 4 === 3 && v !== shared.data[i])) differs++;
    }
    // the swing's first frames show the haft alone, the same in every make
    assert.ok(differs > frames7.length / 2, `${metal}: its outline is its own in ${differs} of ${frames7.length} frames`);
    // elven's, dwarven's, adamantium's and daedric's are in the forge's own colours, as their armour is (armour.py
    // ELVEN_GOLD, DWARVEN_BRONZE, ADAMANTIUM_STEEL, DAEDRIC_BLACK): never grey, so no dye touches them
    if (OWN_COLOURS.includes(metal)) {
      assert.ok(greys < 0.01 * drawn, `${metal}: its own colours, not the dye's (${greys} grey)`);
    }
    else assert.ok(greys > 5000, `${metal}: its head grey, for the dye (${greys} texels)`);
  }
});
