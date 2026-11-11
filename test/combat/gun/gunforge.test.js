// The guns' first-person frames from the forge's layers (src/combat/gun/gunForge.js): each frame the gun's layer with
// the hands over it in the gauntlets worn, laid side by side in the strip's own shape; the gold leaf its own layer; the
// hands dyed as the fists' are once a palette is in; nothing when a layer is missing, so the shipped strip stands. The
// studio lists the guns' layers among the held ones (systems/studioArt/studioArt.js forgeHeldFile).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { forgeGunStrip, dyedHands, GUN_ARCHIVE, GUN_LAYER, GILDED_LAYER } from '../../../src/combat/gun/gunForge.js';
import { forgeHeldFile } from '../../../src/systems/studioArt/studioArt.js';
import { THUNDERLOCK_STRIP } from '../../../src/combat/gun/thunderlockStrip.js';
import { PISTOL_STRIP } from '../../../src/combat/gun/pistolStrip.js';

const STRIP = { frames: 3, cellW: 4, cellH: 2 };
/** A layer `w` x `h`, every texel `rgba` where `drawn(x, y)`. */
const layer = (w, h, rgba, drawn = () => true) => {
  const data = new Uint8ClampedArray(w * h * 4);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) if (drawn(x, y)) data.set(rgba, (y * w + x) * 4);
  return { width: w, height: h, data };
};
const at = (im, x, y) => Array.from(im.data.slice((y * im.width + x) * 4, (y * im.width + x) * 4 + 4));

test('GUNFORGE1 the strip: each frame the gun, the hands over it where they are drawn, side by side; the gold leaf and a set\'s hands asked by name (mutants: the hands under the gun; the frames stacked; the plain gun when gilded)', async () => {
  const asked = [];
  const ask = (archive, record, frame, name) => {
    asked.push(`${archive}_${record}-${frame}_${name}`);
    if (name.startsWith('Hands')) return layer(4, 2, [10, 20, 30, 255], (x) => x === 0);
    return layer(4, 2, [200 + frame, 100, 50, 255]);
  };
  const strip = await forgeGunStrip('thunderlock', STRIP, { gilded: true, hand: 'Daedric', ask });
  assert.deepEqual([strip.width, strip.height], [12, 2]);
  assert.deepEqual(at(strip, 0, 0), [10, 20, 30, 255], 'the hands over the gun');
  assert.deepEqual(at(strip, 1, 0), [200, 100, 50, 255], 'the gun where the hands are clear');
  assert.deepEqual(at(strip, 9, 1), [202, 100, 50, 255], 'the third frame in the third cell');
  assert.ok(asked.includes(`${GUN_ARCHIVE.thunderlock}_0-2_${GILDED_LAYER}`), asked.join());
  assert.ok(asked.includes('THUNDERLOCK_0-1_HandsDaedric'), asked.join());
  const bare = [];
  await forgeGunStrip('pistolet', STRIP, { ask: (a, r, f, n) => { bare.push(`${a}_${n}`); return layer(4, 2, [1, 2, 3, 255]); } });
  assert.ok(bare.includes(`PISTOLET_${GUN_LAYER}`) && bare.includes('PISTOLET_Hands'), bare.join());
});

test('GUNFORGE2 nothing when a layer is missing or not the cell\'s size: the shipped strip stands (mutants: a missing frame left clear; any size laid)', async () => {
  const missing = (archive, record, frame, name) => (frame === 1 && name === 'Hands' ? null : layer(4, 2, [9, 9, 9, 255]));
  assert.equal(await forgeGunStrip('thunderlock', STRIP, { ask: missing }), null);
  const wrong = () => layer(5, 2, [9, 9, 9, 255]);
  assert.equal(await forgeGunStrip('pistolet', STRIP, { ask: wrong }), null);
  const throws = () => Promise.reject(new Error('gone'));
  assert.equal(await forgeGunStrip('pistolet', STRIP, { ask: throws }), null);
});

test('GUNFORGE3 the hands dyed as the fists\' once a palette is in, as drawn without one (mutants: the dye never laid; the palette asked of nothing)', () => {
  const grey = layer(2, 1, [128, 128, 128, 255], (x) => x === 0);
  assert.equal(dyedHands(grey, null, 3), grey, 'no palette: as drawn');
  const colours = Array.from({ length: 256 }, (_, i) => [i, i, i]);
  colours[200] = [128, 128, 128];
  const palette = { getRed: (i) => colours[i][0], getGreen: (i) => colours[i][1], getBlue: (i) => colours[i][2],
    get: (i) => ({ r: colours[i][0], g: colours[i][1], b: colours[i][2] }) };
  const laid = dyedHands(grey, palette, null);
  assert.equal(laid.data[3], 255, 'drawn where the layer is');
  assert.equal(laid.data[7], 0, 'clear where it is clear');
});

test('GUNFORGE4 the studio lists the guns\' layers among the held ones, by their own archives; the strips are 200 x 150 a frame (mutants: a gun\'s archive read as a number; the gold leaf not listed)', () => {
  assert.deepEqual(forgeHeldFile('forge/held/THUNDERLOCK_0-1_GunGilded.png'),
    { path: 'forge/held/THUNDERLOCK_0-1_GunGilded.png', archive: 'THUNDERLOCK', record: 0, frame: 1, layer: 'GunGilded',
      key: 'THUNDERLOCK_0-1_GunGilded' });
  assert.equal(forgeHeldFile('forge/held/PISTOLET_0-5_HandsKnights.png')?.key, 'PISTOLET_0-5_HandsKnights');
  assert.equal(forgeHeldFile('forge/held/112359_0-0_Torch.png')?.archive, 112359, 'a mod\'s archive still a number');
  assert.equal(forgeHeldFile('forge/held/MUSKET_0-0_Gun.png'), null);
  for (const s of [THUNDERLOCK_STRIP, PISTOL_STRIP]) assert.deepEqual([s.cellW, s.cellH], [200, 150]);
});
