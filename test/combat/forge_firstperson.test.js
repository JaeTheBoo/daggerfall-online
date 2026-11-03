// The first-person forge's frames: WEAPON04.CIF, the long blade, rendered from the forge's own blade seen by the eye,
// listed by the studio and worn by the first-person weapon in place of the classic frames, dyed by metal.
//
//   - the spec: the long blade's records in the game's own table, each canvas where the game draws it on the screen
//   - the folder: one picture a frame at its record's canvas, edges hard, every texel grey (all metal); a mirrored
//     record is its source's screen flipped
//   - the studio: lists the forge's frames by their weapon file and refuses one anywhere else
//   - the snap: grey into the metal band, every other colour outside it, clear below half alpha
//   - the loader: a forge frame stands in for the classic one, dyed; a mod's frame still answers first
//   - the tables: one pose a fitted frame, the hand off the screen and below its middle, within reach; the shape and
//     the grade in bounds
//   - the reference tool writes outside the repo only
//   - (ARENA2) the spec's canvases and frame counts are WEAPON04.CIF's own, and the loader wears the forge's frames
//
// The pictures and palettes the tests make are their own (tools/pngIO.mjs): no game data.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { writePng, readPng } from '../../tools/pngIO.mjs';
import { studioListing } from '../../scripts/studioArtIndex.mjs';
import {
  forgeCifFile, forgeWeaponPicture, installStudioArt, studioUrl, _resetStudioArt, STUDIO_INDEX, FORGE_FOLDER,
} from '../../src/systems/studioArt/studioArt.js';
import { snapForgeFrame, forgeBitmaps } from '../../src/combat/forgeFrames.js';
import {
  WEAPON_TYPES, WEAPON_FILE, STATE_INDEX, getWeaponAnims, fpsWeaponQuad, frameToColor32, loadFpsWeaponArt, NATIVE_W,
  NATIVE_H,
} from '../../src/combat/fpsWeapon.js';
import { METAL_DYE_BAND, DYE_COLORS } from '../../src/characters/dyes.js';
import { WEAPON_MATERIALS, weaponDyeColor } from '../../src/characters/weapons.js';
import { CifRciFile } from '../../src/formats/cifRciFile.js';
import { DFPalette } from '../../src/formats/dfPalette.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const specs = join(root, 'tools/sprite-forge/specs');
const spec = JSON.parse(readFileSync(join(specs, 'WEAPON04.json'), 'utf8'));
const folder = join(root, 'public/art/studio', FORGE_FOLDER, 'WEAPON04');
const ARENA2 = process.env.ARENA2_PATH;
const frameFile = (r, f) => `WEAPON04.CIF_${r}-${f}.png`;
const read = (r, f) => readPng(readFileSync(join(folder, frameFile(r, f))));

test('FP1: the spec is the long blade\'s table - each record its state\'s, its canvas where the game draws it', () => {
  assert.equal(spec.archive, WEAPON_FILE[WEAPON_TYPES.LongBlade]);
  assert.equal(spec.weapon, 'longblade');
  const anims = getWeaponAnims(WEAPON_TYPES.LongBlade);
  assert.equal(spec.records.length, 7);
  spec.records.forEach((rec, r) => {
    const anim = anims[STATE_INDEX[rec.state]];
    assert.equal(anim.Record, r, `record ${r} is ${rec.state}'s`);
    assert.equal(rec.frames, anim.NumFrames, `record ${r}`);
    const art = { weaponType: WEAPON_TYPES.LongBlade, anims, records: [] };
    art.records[r] = { width: rec.canvas[0], height: rec.canvas[1], frames: [null] };
    const q = fpsWeaponQuad({ width: NATIVE_W, height: NATIVE_H }, art, rec.state, 0, { flipHorizontal: false, offsetHeight: 0 });
    assert.deepEqual([q.rect.x, q.rect.y], rec.screen, `record ${r}: drawn at its screen place`);
    if ('mirror' in rec) {
      const src = spec.records[rec.mirror];
      assert.ok(!('mirror' in src), `record ${r} mirrors a record that is drawn`);
      assert.equal(rec.screen[0], NATIVE_W - src.screen[0] - src.canvas[0], `record ${r}: its source's place, mirrored`);
      assert.equal(rec.canvas[0], src.canvas[0], `record ${r}`);
    }
  });
});

test('FP2: the folder holds one picture a frame at its canvas, edges hard, every texel grey: the blade is all metal', () => {
  const want = spec.records.flatMap((rec, r) => Array.from({ length: rec.frames }, (_, f) => frameFile(r, f)));
  assert.deepEqual(readdirSync(folder).sort(), want.sort());
  spec.records.forEach((rec, r) => {
    for (let f = 0; f < rec.frames; f++) {
      const p = read(r, f);
      assert.deepEqual([p.width, p.height], rec.canvas, frameFile(r, f));
      let opaque = 0;
      for (let i = 0; i < p.data.length; i += 4) {
        assert.ok(p.data[i + 3] === 0 || p.data[i + 3] === 255, `${frameFile(r, f)}: alpha ${p.data[i + 3]}`);
        if (!p.data[i + 3]) continue;
        opaque++;
        assert.ok(p.data[i] === p.data[i + 1] && p.data[i + 1] === p.data[i + 2], `${frameFile(r, f)}: texel ${i / 4} is not grey`);
      }
      assert.ok(opaque > 100, `${frameFile(r, f)} draws the blade`);
    }
  });
});

test('FP3: a mirrored record is its source\'s screen flipped, as Daggerfall\'s own is', () => {
  spec.records.forEach((rec, r) => {
    if (!('mirror' in rec)) return;
    const src = spec.records[rec.mirror];
    const cut = src.canvas[1] - rec.canvas[1];   // both stand on the screen's foot: the shorter loses rows at its top
    assert.ok(cut >= 0);
    for (let f = 0; f < rec.frames; f++) {
      const a = read(r, f), b = read(rec.mirror, f);
      for (let y = 0; y < a.height; y++) {
        for (let x = 0; x < a.width; x++) {
          const i = (y * a.width + x) * 4, j = ((y + cut) * b.width + (b.width - 1 - x)) * 4;
          assert.deepEqual([...a.data.subarray(i, i + 4)], [...b.data.subarray(j, j + 4)], `${frameFile(r, f)} at ${x},${y}`);
        }
      }
    }
  });
});

test('FP4: the studio lists the forge\'s first-person frames by their weapon file, and none anywhere else', () => {
  const { files, problems } = studioListing(root);
  assert.deepEqual(problems, []);
  const own = files.filter((p) => p.startsWith(`${FORGE_FOLDER}/WEAPON04/`));
  assert.equal(own.length, spec.records.reduce((n, rec) => n + rec.frames, 0));
  assert.deepEqual(forgeCifFile('forge/WEAPON04/WEAPON04.CIF_1-2.png'),
    { path: 'forge/WEAPON04/WEAPON04.CIF_1-2.png', file: 'WEAPON04.CIF', record: 1, frame: 2, key: 'WEAPON04.CIF_1-2' });
  assert.equal(forgeCifFile('forge/weapon04.cif_0-0.png').file, 'WEAPON04.CIF', 'read as the game asks it');
  assert.equal(forgeCifFile('maya/WEAPON04.CIF_0-0.png'), null, 'an artist\'s first-person frame has no door');
  assert.equal(forgeCifFile('forge/WEAPON04.CIF_0-0_Iron.png'), null, 'the forge names no metal: it is dyed as worn');
  assert.equal(forgeCifFile('forge/488/488_0-0.png'), null, 'a class sprite is a texture, not a first-person frame');
});

/** A picture of the test's own: `w` x `h`, every texel `rgba`. */
const picture = (w, h, rgba) => ({ width: w, height: h, data: Uint8Array.from({ length: w * h * 4 }, (_, i) => rgba[i % 4]) });
/** A palette of the test's own: the metal band grey steps 10 apart from 220 down, every other index a colour. */
const palette = {
  getRed: (i) => (i >= METAL_DYE_BAND && i < METAL_DYE_BAND + 16 ? 220 - 10 * (i - METAL_DYE_BAND) : (i * 37) % 256),
  getGreen: (i) => (i >= METAL_DYE_BAND && i < METAL_DYE_BAND + 16 ? 220 - 10 * (i - METAL_DYE_BAND) : (i * 91) % 256),
  getBlue: (i) => (i >= METAL_DYE_BAND && i < METAL_DYE_BAND + 16 ? 220 - 10 * (i - METAL_DYE_BAND) : (i * 53) % 256),
};

test('FP5: the snap - grey into the metal band\'s nearest step, any other colour outside it, clear below half alpha', () => {
  const grey = snapForgeFrame(picture(2, 2, [171, 171, 171, 255]), palette);
  assert.deepEqual([...grey.data], Array(4).fill(METAL_DYE_BAND + 5), '171 is the step at 170');
  assert.equal(snapForgeFrame(picture(1, 1, [255, 255, 255, 255]), palette).data[0], METAL_DYE_BAND, 'past the band: its end');
  assert.equal(snapForgeFrame(picture(1, 1, [5, 5, 5, 255]), palette).data[0], METAL_DYE_BAND + 15);
  const nearly = snapForgeFrame(picture(1, 1, [171, 170, 171, 255]), palette).data[0];
  assert.ok(nearly && (nearly < METAL_DYE_BAND || nearly >= METAL_DYE_BAND + 16), `not grey is not metal: ${nearly}`);
  assert.equal(snapForgeFrame(picture(1, 1, [171, 171, 171, 127]), palette).data[0], 0, 'clear');
  assert.equal(snapForgeFrame(picture(1, 1, [171, 171, 171, 128]), palette).data[0], METAL_DYE_BAND + 5);
});

test('FP6: the forge\'s frames of a file, asked all at once; one not the classic frame\'s size is no frame', async () => {
  const shape = { recordCount: 2, getFrameCount: (r) => (r ? 2 : 1), getSize: (r) => (r ? { width: 3, height: 2 } : { width: 2, height: 2 }) };
  const asked = [];
  const ask = async (file, r, f) => {
    asked.push(`${file}:${r}:${f}`);
    if (r === 0) return picture(2, 2, [120, 120, 120, 255]);
    return f === 0 ? picture(2, 2, [120, 120, 120, 255]) : null;
  };
  const out = await forgeBitmaps('WEAPON04.CIF', shape, palette, ask);
  assert.deepEqual(asked.sort(), ['WEAPON04.CIF:0:0', 'WEAPON04.CIF:1:0', 'WEAPON04.CIF:1:1']);
  assert.equal(out[0][0].data[0], METAL_DYE_BAND + 10);
  assert.equal(out[1][0], null, 'the wrong size');
  assert.equal(out[1][1], null, 'none');
  const failing = await forgeBitmaps('WEAPON04.CIF', shape, palette, async () => { throw new Error('gone'); });
  assert.deepEqual(failing, [[null], [null, null]], 'a failed ask is the classic frame');
});

test('FP7: the studio serves a forge frame by its weapon file once its listing lands, and only the forge\'s', async () => {
  _resetStudioArt();
  try {
    const bytes = writePng(picture(2, 2, [90, 90, 90, 255]));
    const files = ['forge/WEAPON04/WEAPON04.CIF_0-0.png', 'maya/WEAPON04.CIF_1-0.png'];
    const fetch = async (url) => {
      if (url === studioUrl(STUDIO_INDEX)) return new Response(JSON.stringify({ studio: 1, files }), { status: 200 });
      if (files.some((p) => url === studioUrl(p))) return new Response(Uint8Array.from(bytes), { status: 200 });
      return new Response('not here', { status: 404 });
    };
    assert.equal(await installStudioArt({ fetch, decode: async (b) => readPng(b) }), 0, 'no texture of the studio\'s: a first-person frame is not one');
    const pic = await forgeWeaponPicture('WEAPON04.CIF', 0, 0);
    assert.deepEqual([pic.width, pic.height, ...pic.data.subarray(0, 4)], [2, 2, 90, 90, 90, 255]);
    assert.equal(await forgeWeaponPicture('weapon04.cif', 0, 0), pic, 'asked once, by the name the game asks');
    assert.equal(await forgeWeaponPicture('WEAPON04.CIF', 1, 0), null, 'an artist\'s is not the forge\'s');
    assert.equal(await forgeWeaponPicture('WEAPON04.CIF', 2, 0), null);
  } finally {
    _resetStudioArt();
  }
  assert.equal(await forgeWeaponPicture('WEAPON04.CIF', 0, 0), null, 'no listing asked: no frame, and no wait');
});

test('FP8: the poses - one a fitted frame, the hand off the screen and below its middle, within an arm\'s reach', () => {
  const fit = JSON.parse(readFileSync(join(specs, 'WEAPON04-fit.json'), 'utf8'));
  const want = spec.records.flatMap((rec, r) => ('mirror' in rec ? [] : Array.from({ length: rec.frames }, (_, f) => `${r}:${f}`)));
  assert.deepEqual(Object.keys(fit).sort(), want.sort());
  for (const [key, p] of Object.entries(fit)) {
    assert.deepEqual(Object.keys(p).sort(), ['base', 'depth', 'roll', 'tip'], key);
    const [u, v] = p.base;
    assert.ok(u <= 0 || u >= NATIVE_W || v >= NATIVE_H, `${key}: the hand at ${u}, ${v} is on the screen`);
    assert.ok(v >= NATIVE_H / 2, `${key}: the hand over the eye`);
    assert.ok(p.depth >= 0.12 && p.depth <= 0.9, `${key}: depth ${p.depth}`);
    for (const n of [...p.base, ...p.tip, p.roll]) assert.ok(Number.isFinite(n), key);
  }
});

test('FP9: the shape, the lamp and the grade - finite, in bounds, each grade curve rising within 0-255', () => {
  const S = JSON.parse(readFileSync(join(specs, 'WEAPON04-shape.json'), 'utf8'));
  for (const [k, v] of Object.entries(S)) assert.ok(Number.isFinite(v) && v >= -0.15, `${k}: ${v}`);
  assert.ok(S.focal > 100 && S.focal < 1000, `focal ${S.focal}`);
  assert.ok(S.blade_w > 0 && S.blade_w < S.blade_len, 'a blade longer than wide');
  const L = JSON.parse(readFileSync(join(specs, 'WEAPON04-light.json'), 'utf8'));
  assert.equal(L.lamp.length, 4);
  assert.ok(L.lamp.every(Number.isFinite) && L.lamp[3] > 0 && L.world >= 0);
  const grade = JSON.parse(readFileSync(join(specs, 'WEAPON04-grade.json'), 'utf8'));
  assert.deepEqual(Object.keys(grade), ['blade']);
  const [src, dst] = grade.blade.lum;
  assert.equal(src.length, dst.length);
  for (const side of [src, dst]) {
    side.forEach((n, i) => {
      assert.ok(n >= 0 && n <= 255, `${n}`);
      if (i) assert.ok(n >= side[i - 1], `falls at ${i}`);
    });
  }
});

test('FP10: the reference tool will not write a first-person reference into the repo', () => {
  let code = 0, said = '';
  try {
    execFileSync(process.execPath, [join(root, 'tools/sprite-forge/reference.mjs'), 'WEAPON04.CIF', join(root, 'ref.json')], {
      env: { ...process.env, ARENA2_PATH: '/nowhere' }, stdio: 'pipe',
    });
  } catch (e) { code = e.status; said = String(e.stderr); }
  assert.equal(code, 2);
  assert.match(said, /outside the repo/);
});

const arena2Bytes = async (name) => new Uint8Array(readFileSync(join(ARENA2, name)));
const artPalette = () => {
  const pal = new DFPalette();
  pal.load(new Uint8Array(readFileSync(join(ARENA2, 'ART_PAL.COL'))));
  return pal;
};

test('FP11 (ARENA2): the spec\'s canvases and frame counts are WEAPON04.CIF\'s own', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, () => {
  const cif = new CifRciFile();
  cif.load(new Uint8Array(readFileSync(join(ARENA2, spec.archive))), spec.archive, null);
  assert.equal(cif.recordCount, spec.records.length);
  spec.records.forEach((rec, r) => {
    assert.equal(cif.getFrameCount(r), rec.frames, `record ${r}`);
    const { width, height } = cif.getSize(r);
    assert.deepEqual([width, height], rec.canvas, `record ${r}`);
  });
});

test('FP12 (ARENA2): the long blade wears the forge\'s frames, dyed as the classic ones are; a mod\'s frame answers first', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, async () => {
  const pal = artPalette();
  const uploads = new Map();
  const renderer = { uploadTexture: (kind, key, c32) => { uploads.set(key, c32); return key; } };
  const forgeImage = async (file, r, f) => (file === spec.archive ? read(r, f) : null);
  const modded = picture(117, 200, [1, 2, 3, 255]);
  const customImage = async (name) => (name === 'WEAPON04.CIF_1-1_Iron' ? { width: 117, height: 200, colors: modded.data } : null);
  const art = await loadFpsWeaponArt(arena2Bytes, pal, renderer, WEAPON_TYPES.LongBlade, WEAPON_MATERIALS.Iron, null, { customImage, forgeImage });
  assert.equal(art.records.length, 7);
  const want = frameToColor32(snapForgeFrame(read(1, 2), pal), pal, weaponDyeColor(WEAPON_MATERIALS.Iron));
  assert.equal(art.records[1].frames[2], `fpw:forge:${spec.archive}:${WEAPON_MATERIALS.Iron}:1:2`);
  assert.deepEqual(uploads.get(art.records[1].frames[2]).colors, want.colors, 'the forge\'s frame, snapped and dyed iron');
  assert.equal(art.records[1].frames[1], 'fpw:WEAPON04.CIF_1-1_Iron', 'the mod\'s frame');
  assert.equal(uploads.get(art.records[1].frames[1]).colors, modded.data, 'the mod\'s pixels, over the forge\'s');
  const ebony = frameToColor32(snapForgeFrame(read(1, 2), pal), pal, DYE_COLORS.Ebony).colors;
  assert.notDeepEqual(ebony, want.colors, 'another metal, another colour');
  const steel = await loadFpsWeaponArt(arena2Bytes, pal, renderer, WEAPON_TYPES.LongBlade, WEAPON_MATERIALS.Steel, null, { customImage: async () => null, forgeImage: async () => null });
  assert.equal(steel.records[1].frames[2], `fpw:${spec.archive}:${WEAPON_MATERIALS.Steel}:1:2`, 'no forge frame: the classic one');
});
