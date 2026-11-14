// A flail's chain swings as its bearer walks (src/combat/forgeSway.js): the forge renders the idle once more with its
// ball swung through an arc (tools/sprite-forge/fpforge.py, a spec's `sway`), and a pendulum stepped by the walk picks
// the frame worn as the idle.
//
//   - the catalogue is the spec's: a record past the file's own, its frames, canvas and arc; the folder holds them
//   - the pendulum: still at rest, swinging with the walk, wider at a run, settling once stopped, kicked by a strafe
//   - wearing: the idle record's frame and size are the swing's frame for where the ball hangs; the door wants all
//   - (ARENA2) the flail's art carries the swing; a mod's idle, or another weapon, carries none
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readPng } from '../../tools/pngIO.mjs';
import { readForgePng } from '../forgePng.mjs';
import { FORGE_SWAY, SWING, createChainSwing, swayFrame, wearSway, forgeSwayFrames } from '../../src/combat/forgeSway.js';
import { WEAPON_TYPES, loadFpsWeaponArt } from '../../src/combat/fpsWeapon.js';
import { WEAPON_MATERIALS } from '../../src/characters/weapons.js';
import { MATERIAL_NAMES } from '../../src/systems/item/itemInfo.js';
import { CifRciFile } from '../../src/formats/cifRciFile.js';
import { DFPalette } from '../../src/formats/dfPalette.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const ARENA2 = process.env.ARENA2_PATH;
const spec = JSON.parse(readFileSync(join(root, 'tools/sprite-forge/specs/WEAPON06.json'), 'utf8'));
const folder = join(root, 'public/art/studio/forge/WEAPON06');
const SHAPED = MATERIAL_NAMES.filter((m) => m !== 'Steel');
const pic = (name) => readPng(readFileSync(join(folder, `${name}.png`)));
const WALK = { grounded: true, speedRatio: 1, baseSpeed: 3, localVel: [0, 0, 3] };
const STILL = { grounded: true, standing: true, speedRatio: 0, baseSpeed: 3, localVel: [0, 0, 0] };
/** Step a pendulum `secs` at 60 a second: its least and most over the last half. */
const run = (sw, secs, motion) => {
  let lo = Infinity, hi = -Infinity;
  for (let i = 0; i < secs * 60; i++) {
    const at = sw.step(1 / 60, motion);
    if (i >= secs * 30) [lo, hi] = [Math.min(lo, at), Math.max(hi, at)];
  }
  return [lo, hi];
};

test('SW1: the catalogue is the spec\'s swing - a record past the file\'s own, its frames, its canvas, its arc', () => {
  const idle = spec.records[0];
  assert.deepEqual(Object.keys(FORGE_SWAY), [spec.archive]);
  const sway = FORGE_SWAY['WEAPON06.CIF'];
  assert.deepEqual([sway.record, sway.frames, sway.width, sway.height, sway.angle],
    [idle.sway.record, idle.sway.frames, ...idle.sway.canvas, idle.sway.angle]);
  assert.equal(sway.record, spec.records.length, 'the record after the file\'s last');
  assert.ok(sway.frames % 2 === 1, 'a middle frame: the ball at rest');
  // the canvas holds the idle's and shares its bottom-right corner, on the screen
  assert.ok(sway.width >= idle.canvas[0] && sway.height >= idle.canvas[1], 'it holds the idle\'s canvas');
  assert.ok(idle.screen[0] + idle.canvas[0] - sway.width >= 0 && idle.screen[1] + idle.canvas[1] - sway.height >= 0, 'on the screen');
});

test('SW2: the folder holds every swing frame at its canvas, hard-edged, for steel and each metal shaped apart', () => {
  const sway = FORGE_SWAY['WEAPON06.CIF'];
  for (const metal of [null, ...SHAPED]) {
    for (let k = 0; k < sway.frames; k++) {
      const name = `${spec.archive}_${sway.record}-${k}${metal ? `_${metal}` : ''}`;
      assert.ok(existsSync(join(folder, `${name}.png`)), `${name} is there`);
      const p = pic(name);
      const own = spec.records[0].sway.drawn;   // grown round the swing's canvas (fpgrow.py)
      assert.deepEqual([p.width, p.height], own ? own.slice(2) : [sway.width, sway.height], name);
      let opaque = 0;
      for (let i = 3; i < p.data.length; i += 4) {
        assert.ok(p.data[i] === 0 || p.data[i] === 255, `${name}: alpha ${p.data[i]}`);
        if (p.data[i]) opaque++;
      }
      assert.ok(opaque > 1500, `${name} draws (${opaque})`);
    }
  }
  // the ball moves: the far frames differ from each other and from the middle
  const ends = [0, (sway.frames - 1) / 2, sway.frames - 1].map((k) => pic(`${spec.archive}_${sway.record}-${k}`).data);
  const alphaDiff = (a, b) => a.filter((v, i) => i % 4 === 3 && v !== b[i]).length;
  assert.ok(alphaDiff(ends[0], ends[1]) > 300 && alphaDiff(ends[1], ends[2]) > 100, 'the ball swings across the frames');
});

test('SW3: the pendulum - still at rest, swinging with the walk and wider at a run, settling once stopped', () => {
  const sw = createChainSwing();
  assert.deepEqual(run(sw, 2, STILL), [0, 0], 'a still bearer, a still chain');
  const [wlo, whi] = run(sw, 4, WALK);
  assert.ok(whi > 0.35 && wlo < -0.35, `a walk swings it (${wlo.toFixed(2)}..${whi.toFixed(2)})`);
  const [rlo, rhi] = run(sw, 4, { ...WALK, speedRatio: 1.8 });
  assert.ok(rhi - rlo > whi - wlo + 0.2, `wider at a run (${rlo.toFixed(2)}..${rhi.toFixed(2)})`);
  for (const m of [{ ...WALK, crouching: true }, { ...WALK, grounded: false }]) {
    const s = createChainSwing();
    const [lo, hi] = run(s, 4, m);
    assert.ok(hi - lo < whi - wlo, `less for a crouch or a fall (${lo.toFixed(2)}..${hi.toFixed(2)})`);
  }
  const [flo, fhi] = run(sw, 1, STILL);
  assert.ok(fhi - flo > 0.1, `stopped, it swings on a while (${flo.toFixed(2)}..${fhi.toFixed(2)})`);
  const [slo, shi] = run(sw, 6, STILL);
  assert.ok(Math.max(Math.abs(slo), Math.abs(shi)) < 0.05, `and settles (${slo.toFixed(3)}..${shi.toFixed(3)})`);
  for (let i = 0; i < 600; i++) assert.ok(Math.abs(sw.step(1 / 60, { ...WALK, speedRatio: 3 })) <= 1, 'never past the arc');
});

test('SW4: a strafe kicks the ball the other way, and a long frame steps no further than its bound', () => {
  const sw = createChainSwing();
  sw.step(1 / 60, STILL);
  let low = 0;
  for (let i = 0; i < 30; i++) low = Math.min(low, sw.step(1 / 60, { ...STILL, localVel: [3, 0, 0] }));
  assert.ok(low < -0.05, `stepping right, the ball lags left (${low.toFixed(3)})`);
  const a = createChainSwing(), b = createChainSwing();
  a.step(SWING.maxDt, WALK);
  b.step(5, WALK);
  assert.equal(a.at(), b.at(), 'a hitch steps as far as the bound');
  assert.equal(createChainSwing().step(0, WALK), 0, 'no time, no step');
});

test('SW5: wearing - the idle record\'s frame and size are the swing\'s for where the ball hangs; none is left be', () => {
  assert.deepEqual([-1, -0.5, 0, 0.5, 1, 7, -7].map((at) => swayFrame(at, 9)), [0, 2, 4, 6, 8, 8, 0]);
  const art = { records: [{ width: 87, height: 109, frames: ['idle'] }, { width: 1, height: 1, frames: ['x'] }],
    sway: { width: 130, height: 109, frames: Array.from({ length: 9 }, (_, k) => `sway${k}`) } };
  wearSway(art, 0);
  assert.deepEqual(art.records[0], { width: 130, height: 109, frames: ['sway4'] });
  wearSway(art, -1);
  assert.equal(art.records[0].frames[0], 'sway0');
  assert.deepEqual(art.records[1], { width: 1, height: 1, frames: ['x'] }, 'the strikes untouched');
  const plain = { records: [{ width: 87, height: 109, frames: ['idle'] }] };
  wearSway(plain, 1);
  wearSway(null, 1);
  assert.deepEqual(plain.records[0], { width: 87, height: 109, frames: ['idle'] }, 'no swing, the idle as it was');
});

test('SW6: the door wants every frame at its canvas - a swing missing one, or one another size, is none', async () => {
  const sway = FORGE_SWAY['WEAPON06.CIF'];
  const palette = { getRed: (i) => i, getGreen: (i) => i, getBlue: (i) => i };
  const frame = (w = sway.width, h = sway.height) => ({ width: w, height: h, data: new Uint8Array(w * h * 4).fill(255) });
  const asked = [];
  const all = await forgeSwayFrames('WEAPON06.CIF', palette, (bmp, k) => `tex${k}:${bmp.width}`, 'Iron',
    async (file, r, f, metal) => { asked.push(`${file} ${r}-${f} ${metal}`); return frame(); });
  assert.deepEqual(all.frames, Array.from({ length: sway.frames }, (_, k) => `tex${k}:${sway.width}`));
  assert.deepEqual(asked, Array.from({ length: sway.frames }, (_, k) => `WEAPON06.CIF ${sway.record}-${k} Iron`), 'asked with the metal');
  assert.equal(await forgeSwayFrames('WEAPON06.CIF', palette, () => 1, null, async (f, r, k) => (k === 3 ? null : frame())), null);
  assert.equal(await forgeSwayFrames('WEAPON06.CIF', palette, () => 1, null, async (f, r, k) => frame(k === 2 ? 87 : sway.width)), null);
  assert.equal(await forgeSwayFrames('WEAPON06.CIF', palette, () => 1, null, async () => { throw new Error('gone'); }), null);
  assert.equal(await forgeSwayFrames('WEAPON04.CIF', palette, () => 1, null, async () => frame()), null, 'a blade does not swing');
});

test('SW7 (ARENA2): the flail\'s art carries the forge\'s swing; a mod\'s idle frame, or another weapon, carries none', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, async () => {
  const pal = new DFPalette();
  pal.load(new Uint8Array(readFileSync(join(ARENA2, 'ART_PAL.COL'))));
  const bytes = async (name) => new Uint8Array(readFileSync(join(ARENA2, name)));
  const renderer = { uploadTexture: (kind, key) => key };
  const forgeImage = async (file, r, f, metal) => {
    const own = join(root, 'public/art/studio/forge', file.replace('.CIF', ''), `${file}_${r}-${f}${metal ? `_${metal}` : ''}.png`);
    const shared = join(root, 'public/art/studio/forge', file.replace('.CIF', ''), `${file}_${r}-${f}.png`);
    const path = existsSync(own) ? own : shared;
    return existsSync(path) ? readForgePng(readFileSync(path)) : null;   // its place and box, as the studio reads them
  };
  const art = await loadFpsWeaponArt(bytes, pal, renderer, WEAPON_TYPES.Flail, WEAPON_MATERIALS.Dwarven, null, { customImage: async () => null, forgeImage });
  const sway = FORGE_SWAY['WEAPON06.CIF'];
  assert.equal(art.sway?.frames.length, sway.frames);
  const grown = spec.records[0].sway.drawn;   // grown round the swing's canvas (fpgrow.py): at its own rect's place
  assert.deepEqual([art.sway.width, art.sway.height], grown ? grown.slice(2) : [sway.width, sway.height]);
  if (grown) assert.deepEqual(art.sway.place, grown.slice(0, 2));
  assert.match(art.sway.frames[0], /^fpw:forge:WEAPON06\.CIF:\d+:sway:0$/);
  const cif = new CifRciFile();
  cif.load(await bytes('WEAPON06.CIF'), 'WEAPON06.CIF', pal);
  assert.equal(cif.recordCount, sway.record, 'the swing\'s record is past the file\'s own');
  const [w, h] = spec.records[0].canvas;
  const modded = { width: w, height: h, colors: new Uint8Array(w * h * 4) };
  const idle = async (/** @type {string} */ name) => (name === 'WEAPON06.CIF_0-0_Dwarven' ? modded : null);
  const withMod = await loadFpsWeaponArt(bytes, pal, renderer, WEAPON_TYPES.Flail, WEAPON_MATERIALS.Dwarven, null,
    { customImage: idle, attachedImage: idle, forgeImage });
  assert.equal(withMod.sway, undefined, 'the idle frame of a mod the player attached is worn still');
  const shipped = await loadFpsWeaponArt(bytes, pal, renderer, WEAPON_TYPES.Flail, WEAPON_MATERIALS.Dwarven, null,
    { customImage: idle, attachedImage: async () => null, forgeImage });
  assert.equal(shipped.sway?.frames.length, sway.frames, 'the mod set the port ships yields: the forge\'s idle swings');
  const blade = await loadFpsWeaponArt(bytes, pal, renderer, WEAPON_TYPES.LongBlade, WEAPON_MATERIALS.Iron, null, { customImage: async () => null, forgeImage });
  assert.equal(blade.sway, undefined, 'a blade has no chain');
});
