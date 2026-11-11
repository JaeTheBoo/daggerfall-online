// The left hand's forged frames (tools/sprite-forge/fpleft.py, src/combat/fpsWeapon.js loadFpsWeaponArt `mirrored`,
// mirroredTex): a frame drawn mirrored - a pair's left hand, a left-handed player's flip - is the forge's frame rendered
// again under the light mirrored across the eye, so both hands are lit from one side. Every forged frame the off hand
// can hold has its left-hand twin at its size; the studio names them; the loader bakes them beside the frames they
// stand for, dyed alike, a set's own else the shared; and every draw that mirrors a frame takes them.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readPng } from '../../tools/pngIO.mjs';
import { forgeCifFile, forgeCifLayerFile } from '../../src/systems/studioArt/studioArt.js';
import { LEFT_HAND } from '../../src/combat/forgeFrames.js';
import { fpsWeaponQuad, loadFpsWeaponArt, mirroredTex, WEAPON_TYPES } from '../../src/combat/fpsWeapon.js';
import { WEAPON_MATERIALS } from '../../src/characters/weapons.js';
import { DFPalette } from '../../src/formats/dfPalette.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const rd = (f) => readFileSync(join(root, f), 'utf8');
const ARENA2 = process.env.ARENA2_PATH;
/** The forged archives a hand of a pair holds: the long blade, the battleaxe (the war axe's), the fists. */
const PAIRED = ['WEAPON04', 'WEAPON08', 'WEAPON10'];

test('FORGE-LEFT the studio names a left-hand frame of every set, shared or a metal\'s or an armour set\'s', () => {
  assert.equal(LEFT_HAND, 'Left');
  assert.equal(forgeCifFile('forge/WEAPON04/WEAPON04.CIF_1-2_Left.png')?.metal, 'Left');
  for (const set of ['Iron', 'Steel', 'Daedric', 'Leather', 'Chain']) {
    assert.equal(forgeCifFile(`forge/WEAPON10/WEAPON10.CIF_0-0_${set}Left.png`)?.metal, `${set}Left`, set);
  }
  assert.equal(forgeCifFile('forge/WEAPON04/WEAPON04.CIF_1-2_GoldLeft.png'), null);
});

test('FORGE-LEFT every forged frame or layer a pair\'s hand holds has its left-hand twin, at its size, lit apart', () => {
  // the long blade's metals and armour sets are layers (fplayers.py), the others' are whole frames: both count
  for (const file of PAIRED) {
    const folder = join(root, 'public/art/studio/forge', file), layers = join(folder, 'layers');
    /** @type {Array<[string, (name: string) => string | null]>} each shelf and the set a picture on it is, or null */
    const shelves = [[folder, (name) => {
      const e = forgeCifFile(`forge/${file}/${name}`);
      return e ? e.metal ?? '' : null;
    }]];
    if (existsSync(layers)) {
      shelves.push([layers, (name) => {
        const e = forgeCifLayerFile(`forge/${file}/layers/${name}`);
        return e && !e.depth ? e.look ?? '' : null;
      }]);
    }
    let lit = 0, frames = 0, drawn = 0;
    for (const [dir, setOf] of shelves) {
      const names = new Set(readdirSync(dir));
      for (const name of names) {
        const set = setOf(name);
        if (set === null || set.endsWith(LEFT_HAND)) continue;
        const twin = name.replace(set ? `_${set}.png` : '.png', `_${set}${LEFT_HAND}.png`);
        assert.ok(names.has(twin), `${file}: ${name} has ${twin}`);
        const a = readPng(readFileSync(join(dir, name))), b = readPng(readFileSync(join(dir, twin)));
        assert.deepEqual([b.width, b.height], [a.width, a.height], twin);
        frames++;
        if (!a.data.some((v, i) => i % 4 === 3 && v > 0)) continue;   // a hand off the screen: nothing to light
        drawn++;
        if (Buffer.compare(Buffer.from(a.data), Buffer.from(b.data)) !== 0) lit++;
      }
    }
    assert.ok(frames > 100, `${file}: ${frames} frames`);
    assert.ok(lit > drawn * 0.9, `${file}: the left hand's are rendered apart (${lit} of ${drawn} drawn)`);
  }
});

test('FORGE-LEFT a frame drawn flipped is the left hand\'s where the forge has one, the frame itself where not', () => {
  const rec = { width: 10, height: 10, frames: ['r0', 'r1'], mirrored: ['l0', null] };
  assert.equal(mirroredTex(rec, 0), 'l0');
  assert.equal(mirroredTex(rec, 1), 'r1', 'none: the frame flipped as it always was');
  assert.equal(mirroredTex({ frames: ['r0'] }, 0), 'r0');
  const art = { weaponType: WEAPON_TYPES.LongBlade, anims: [{ Record: 0, Alignment: 2, Offset: 0, NumFrames: 2 }],
    records: [rec] };
  const canvas = { width: 320, height: 200 };
  assert.equal(fpsWeaponQuad(canvas, art, 'Idle', 0, { flipHorizontal: true, offsetHeight: 0 }).tex, 'l0', 'the left-handed flip');
  assert.equal(fpsWeaponQuad(canvas, art, 'Idle', 0, { flipHorizontal: false, offsetHeight: 0 }).tex, 'r0');
  // the pair's hand drawn mirrored, the running hands, and the Weapon Widget's clone ask the same door
  const two = rd('src/combat/twoHands/twoHands.js');
  assert.match(two, /const tex = mirror \? mirroredTex\(q\.rec, q\.frame\) : q\.tex;/);
  assert.match(two, /tex = mirror \? mirroredTex\(q\.rec, q\.frame\) : q\.tex,/);
  assert.match(two, /tex: flip \? mirroredTex\(q\.rec, q\.frame\) : q\.tex,/);
  const widget = rd('src/combat/weapon/weaponWidget.js');
  assert.match(widget, /const flipped = \(w\.curAnimRect\.u0 === 1\) !== !!mirror;/, 'flipped twice is unflipped');
  assert.match(widget, /\(flipped \? mirroredTex\(rec, shown\) : rec\.frames\[shown\]\)/);
});

test('FORGE-LEFT (ARENA2) the loader bakes each forged frame\'s left twin beside it, dyed alike; the classic frame has none', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, async () => {
  const pal = new DFPalette();
  pal.load(new Uint8Array(readFileSync(join(ARENA2, 'ART_PAL.COL'))));
  const bytes = async (name) => new Uint8Array(readFileSync(join(ARENA2, name)));
  const sizes = new Map();
  const cif = (await import('../../src/formats/cifRciFile.js')).CifRciFile;
  const file = new cif();
  file.load(await bytes('WEAPON04.CIF'), 'WEAPON04.CIF', pal);
  for (let r = 0; r < file.recordCount; r++) sizes.set(r, file.getSize(r));
  const asked = [];
  const forgeImage = async (name, r, f, metal, how) => {
    asked.push(`${r} ${metal} ${!!how?.exact}`);
    if (r === 1) return null;   // a record the forge has not drawn: neither hand's
    if (metal === 'DaedricLeft') return null;   // a set with no left frame of its own: the shared left one
    const { width, height } = sizes.get(r);
    const v = metal === 'Left' ? 90 : 160;
    return { width, height, data: Uint8Array.from({ length: width * height * 4 }, (_, i) => (i % 4 === 3 ? 255 : v)) };
  };
  const uploads = [];
  const renderer = { uploadTexture: (kind, key, c32) => { uploads.push([key, c32]); return key; } };
  const art = await loadFpsWeaponArt(bytes, pal, renderer, WEAPON_TYPES.LongBlade, WEAPON_MATERIALS.Daedric, null,
    { customImage: async () => null, forgeImage });
  assert.ok(art.records[0].mirrored.every((k, f) => k === `${art.records[0].frames[f]}:left`), 'each its twin, keyed apart');
  assert.equal(art.records[1].mirrored, undefined, 'a classic frame is flipped as it was');
  assert.ok(!asked.some((a) => a.startsWith('1 ') && a.includes('Left')), 'never asked where the forge drew nothing');
  const colour = (key) => uploads.find(([k]) => k === key)[1].colors[0];
  assert.notEqual(colour(art.records[0].mirrored[0]), colour(art.records[0].frames[0]), 'the shared left frame, dyed by the metal');
});
