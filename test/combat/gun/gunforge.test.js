// The guns' first-person frames from the forge's layers (src/combat/gun/gunForge.js): each frame the gun's layer with
// the hands over it in the gauntlets worn, laid side by side in the strip's own shape; the gold leaf its own layer; the
// hands dyed as the fists' are once a palette is in; nothing when a layer is missing, so the shipped strip stands. The
// studio lists the guns' layers among the held ones (systems/studioArt/studioArt.js forgeHeldFile).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { forgeGunStrip, forgeGunFrames, dyedHands, GUN_ARCHIVE, GUN_LAYER, GILDED_LAYER } from '../../../src/combat/gun/gunForge.js';
import { forgeHeldFile } from '../../../src/systems/studioArt/studioArt.js';
import { THUNDERLOCK_STRIP, FORGE_THUNDERLOCK_STRIP } from '../../../src/combat/gun/thunderlockStrip.js';
import { PISTOL_STRIP, FORGE_PISTOL_STRIP } from '../../../src/combat/gun/pistolStrip.js';
import { loadThunderlockArt, thunderlockFrames, FORGE_THUNDERLOCK_ART } from '../../../src/combat/thunderlockArt.js';
import { loadPistoletArt } from '../../../src/combat/gun/pistoletArt.js';
import { GUN_FEEL, PISTOLET_FEEL, PISTOLET_FORGE_POSE } from '../../../src/combat/gun/gunFeel.js';
import { readPng } from '../../../tools/pngIO.mjs';
import { RUN_SETS } from '../../../src/combat/runForge.js';
import { CROSSBOW_SPRINT } from '../../../src/combat/crossbowSprint.js';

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

test('GUNFORGE4 the studio lists the guns\' layers among the held ones, by their own archives; the forge\'s strips are 200 x 150 a frame, the owner\'s their own (mutants: a gun\'s archive read as a number; the gold leaf not listed)', () => {
  assert.deepEqual(forgeHeldFile('forge/held/THUNDERLOCK_0-1_GunGilded.png'),
    { path: 'forge/held/THUNDERLOCK_0-1_GunGilded.png', archive: 'THUNDERLOCK', record: 0, frame: 1, layer: 'GunGilded',
      key: 'THUNDERLOCK_0-1_GunGilded' });
  assert.equal(forgeHeldFile('forge/held/PISTOLET_0-5_HandsKnights.png')?.key, 'PISTOLET_0-5_HandsKnights');
  assert.equal(forgeHeldFile('forge/held/112359_0-0_Torch.png')?.archive, 112359, 'a mod\'s archive still a number');
  assert.equal(forgeHeldFile('forge/held/MUSKET_0-0_Gun.png'), null);
  for (const s of [FORGE_THUNDERLOCK_STRIP, FORGE_PISTOL_STRIP]) assert.deepEqual([s.cellW, s.cellH], [200, 150]);
  assert.deepEqual([THUNDERLOCK_STRIP.cellW, THUNDERLOCK_STRIP.cellH, PISTOL_STRIP.cellW, PISTOL_STRIP.cellH], [160, 98, 88, 113]);
  assert.deepEqual([FORGE_THUNDERLOCK_STRIP.frames, FORGE_PISTOL_STRIP.frames], [THUNDERLOCK_STRIP.frames, PISTOL_STRIP.frames], 'the cycles the machines run');
});

const publicArt = async (file) => readPng(readFileSync(`public/${file}`));
const io = { fetch: async (file) => readFileSync(`public/${file}`), decode: async (bytes) => readPng(bytes) };
const keys = () => {
  const ups = [];
  return { ups, renderer: { uploadTexture: (kind, key) => { ups.push(key); return key; } } };
};

test('GUNFORGE5 each strip file is its own shape: the owner\'s two as the game shipped them, the forge\'s two beside them under their own names (mutants: a forge render over the owner\'s file)', () => {
  for (const s of [THUNDERLOCK_STRIP, PISTOL_STRIP, FORGE_THUNDERLOCK_STRIP, FORGE_PISTOL_STRIP]) {
    const png = readPng(readFileSync(`public/art/${s.file}`));
    assert.deepEqual([png.width, png.height], [s.frames * s.cellW, s.cellH], s.file);
  }
  assert.deepEqual([THUNDERLOCK_STRIP.file, PISTOL_STRIP.file], ['thunderlock-frames.png', 'pistol-frames.png']);
  assert.notEqual(FORGE_THUNDERLOCK_STRIP.file, THUNDERLOCK_STRIP.file);
  assert.notEqual(FORGE_PISTOL_STRIP.file, PISTOL_STRIP.file);
});

test('GUNFORGE6 the forge\'s frames: its layers, else its own strip read at its own size, else none - the owner\'s stands (mutants: a strip of another size taken; a failed read thrown)', async () => {
  const none = () => null;
  const flat = await forgeGunFrames('thunderlock', FORGE_THUNDERLOCK_STRIP, { ask: none, read: publicArt });
  assert.equal(flat.layered, false);
  assert.equal(flat.strip.width, FORGE_THUNDERLOCK_STRIP.frames * FORGE_THUNDERLOCK_STRIP.cellW);
  const S = { frames: 2, cellW: 3, cellH: 2, file: 'x.png' };
  const laid = await forgeGunFrames('pistolet', S, { ask: () => ({ width: 3, height: 2, data: new Uint8ClampedArray(24).fill(255) }), read: publicArt });
  assert.equal(laid.layered, true, 'its layers first');
  assert.equal(await forgeGunFrames('pistolet', S, { ask: none, read: async () => ({ width: 7, height: 2, data: new Uint8ClampedArray(56) }) }), null, 'another size: none');
  assert.equal(await forgeGunFrames('pistolet', S, { ask: none, read: async () => { throw new Error('gone'); } }), null, 'none to read: none');
  assert.equal(await forgeGunFrames('pistolet', S, { ask: none }), null, 'nothing to read with');
});

test('GUNFORGE7 the forge\'s art off, the guns are the owner\'s strips at the owner\'s place with no carry at a run, the forge never asked; on, the forge\'s strips at its own place with its carry (mutants: the switch unread; the forge\'s place for the owner\'s strip; the carry with the art off)', async () => {
  const asked = [];
  const ask = (...a) => { asked.push(a.join('_')); return null; };
  const off = keys();
  const rifle = await loadThunderlockArt(off.renderer, { ...io, ask, forge: false });
  assert.deepEqual(rifle.pose, { widthPct: 0.44, raise: -11, offset: 0.085, designScale: false }, 'the owner\'s strip keeps its own shape');
  assert.deepEqual(rifle.native, { w: 160, h: 98 });
  assert.equal(rifle.sprint, null);
  const pistol = await loadPistoletArt(off.renderer, { ...io, ask, forge: false });
  assert.deepEqual([pistol.pose.raise, pistol.pose.offset, pistol.pose.designScale], [PISTOLET_FEEL.raise, PISTOLET_FEEL.offset, false]);
  assert.equal(pistol.sprint, null);
  assert.deepEqual(asked, [], 'the forge\'s layers never asked');
  const on = keys();
  const forged = await loadThunderlockArt(on.renderer, { ...io, ask, forge: true });
  assert.deepEqual(forged.pose, { widthPct: FORGE_THUNDERLOCK_STRIP.cellW / 320, raise: -GUN_FEEL.kick, offset: 0, designScale: true }, 'the forge\'s strip laid on the 320 x 200 screen');
  assert.deepEqual(forged.native, { w: 200, h: 150 });
  assert.ok(forged.sprint?.record?.frames?.length, 'its carry at a run');
  const forgedPistol = await loadPistoletArt(on.renderer, { ...io, ask, forge: true });
  assert.deepEqual([forgedPistol.pose.raise, forgedPistol.pose.offset, forgedPistol.pose.designScale], [PISTOLET_FORGE_POSE.raise, PISTOLET_FORGE_POSE.offset, true]);
  assert.ok(forgedPistol.sprint);
  assert.ok(asked.length > 0, 'the forge\'s layers asked first');
  // the forge's strip not in: the owner's, at the owner's place
  const missing = { fetch: async (file) => (file.includes('forge') ? Promise.reject(new Error('gone')) : readFileSync(`public/${file}`)), decode: io.decode };
  const fallback = await loadThunderlockArt(keys().renderer, { ...missing, ask, forge: true });
  assert.deepEqual(fallback.native, { w: 160, h: 98 });
  assert.equal(fallback.sprint, null);
});

test('GUNFORGE8 the forge\'s Thunderlock strip as drawn: seven 200 x 150 frames, its canvas the anchor, seated flush at its own share of the width, the muzzle on the blast\'s ball (mutants: the owner\'s numbers for it)', () => {
  const strip = readPng(readFileSync(`public/art/${FORGE_THUNDERLOCK_STRIP.file}`));
  const set = thunderlockFrames(strip, { geometry: FORGE_THUNDERLOCK_STRIP, place: FORGE_THUNDERLOCK_ART });
  assert.equal(set.frames.length, 7);
  assert.deepEqual(set.anchor, { x: 0, y: 0, w: 200, h: 150 });
  assert.equal(thunderlockFrames(strip), null, 'never cut by the owner\'s numbers');
  const x = set.muzzle.x * set.union.w, y = set.muzzle.y * set.union.h;
  assert.ok(x > 60.5 && x < 65 && y > 35 && y < 40, `the ball at (${x.toFixed(1)}, ${y.toFixed(1)})`);
  assert.deepEqual([FORGE_THUNDERLOCK_ART.widthPct, FORGE_THUNDERLOCK_ART.scale, FORGE_THUNDERLOCK_ART.offset, FORGE_THUNDERLOCK_ART.raise], [200 / 320, 1, 0, -GUN_FEEL.kick]);
});

test('GUNFORGE-SETS every set the fists wear holds the guns and the crossbow: its hands at every frame the bare hands are, at their size, and laid in a guild\'s gauntlets', async () => {
  const dir = 'public/art/studio/forge/held/';
  const bare = readdirSync(dir).filter((f) => /^(THUNDERLOCK|PISTOLET|CROSSBOW)_\d+-\d+_Hands\.png$/.test(f));
  assert.ok(bare.length >= 31, `the bare hands' frames (${bare.length})`);
  for (const file of bare) {
    const size = readPng(readFileSync(dir + file));
    for (const set of RUN_SETS) {
      const worn = dir + file.replace('_Hands.png', `_Hands${set}.png`);
      assert.ok(existsSync(worn), worn);
      const p = readPng(readFileSync(worn));
      assert.deepEqual([p.width, p.height], [size.width, size.height], worn);
    }
  }
  const ask = (archive, record, frame, name) => {
    const f = `${dir}${archive}_${record}-${frame}_${name}.png`;
    return existsSync(f) ? readPng(readFileSync(f)) : null;
  };
  for (const set of ['Mages', 'Knights']) {
    assert.ok(await forgeGunStrip('thunderlock', FORGE_THUNDERLOCK_STRIP, { hand: set, ask }), `the Thunderlock in ${set}'s gauntlets`);
    assert.ok(await forgeGunStrip('pistolet', FORGE_PISTOL_STRIP, { hand: set, ask }), `the Pistolet in ${set}'s gauntlets`);
  }
  assert.ok(existsSync(`${dir}${CROSSBOW_SPRINT.archive}_0-5_HandsThieves.png`), 'the crossbow\'s carry in the thieves\' gauntlets');
});

test('GUNFORGE12: the forge\'s gun and crossbow art is laid on the 320 x 200 screen as every first-person picture is, stretched with the screen; the owner\'s strips keep their own shape (mutants: the forge\'s art kept square; every strip stretched)', async () => {
  const { placeSprite } = await import('../../../src/combat/gun/gunPlacement.js');
  const { unionDrawRect } = await import('../../../src/combat/gun/gunSheet.js');
  const at = { canvasW: 1280, canvasH: 720, frameW: 200, frameH: 150, widthPct: 200 / 320, align: 2 };
  const forged = placeSprite({ ...at, designScale: true });
  assert.deepEqual([forged.w, forged.h], [800, 540], 'a texel 4 wide and 3.6 tall at 1280 x 720, as the sword\'s');
  assert.equal(forged.y, 720 - 540, 'its foot on the screen\'s');
  const owner = placeSprite(at);
  assert.deepEqual([owner.w, owner.h], [800, 600], 'the owner\'s strip square to its own pixels');
  const anchor = { x: 10, y: 20, w: 200, h: 150 }, union = { x: 0, y: 0, w: 220, h: 170 };
  assert.deepEqual(unionDrawRect({ x: 100, y: 200, w: 800, h: 540 }, anchor, union, true), { x: 60, y: 128, w: 880, h: 612 });
  assert.deepEqual(unionDrawRect({ x: 100, y: 200, w: 800, h: 600 }, anchor, union), { x: 60, y: 120, w: 880, h: 680 });
});
