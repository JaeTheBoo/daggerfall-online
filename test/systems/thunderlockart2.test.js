// THE THUNDERLOCK'S SEVEN FRAMES, AS THE GAME DRAWS THEM (bible/05-Combat/Dwarven-Thunderlock.md): the forge's, read off
// the committed strip itself (public/art/thunderlock-frames.png), never a stand-in. The laws pinned:
//   - THE STRIP: seven 200x150 frames at a fixed stride, the canvas the anchor (no crop to content), the 1-bit cut, drawn
//     exactly as drawn - never stretched below the foot - and seated the kick's height under the screen's foot; the
//     records the canvas's size, drawn at 200 of the surface's 320.
//   - THE CYCLE IS SEVEN: the art, the anim table and the machine's frame count agree; the Pistolet keeps its six.
//   - THE MUZZLE is the flash's largest white-hot body - the ball at the barrel's end, not the bolt's sparks.
//   - THE GOLD AND THE SHIMMER are the gun's: the brass gilded on every frame, the gloves and the grey sleeve never, the
//     flash never gilded; the enchanted shimmer on the brass and the bright, the hands left be.
// tools/mutants/thunderlockart.json.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { readPng } from '../../tools/pngIO.mjs';
import {
  thunderlockFrames, thunderlockGildKeep, loadThunderlockArt, THUNDERLOCK_STRIP, THUNDERLOCK_ART,
} from '../../src/combat/thunderlockArt.js';
import { FLASH_LUMA as TL_FLASH_LUMA, flashBodyPoint } from '../../src/combat/gun/gunFlash.js';
import { muzzleGlow, MUZZLE_CURVE, THUNDERLOCK_MUZZLE_CURVE } from '../../src/combat/gun/gunFeel.js';
import { THUNDERLOCK_ANIMS, PISTOLET_ANIMS, getWeaponAnims, WEAPON_TYPES } from '../../src/combat/fpsWeapon.js';
import { THUNDERLOCK_NUM_FRAMES } from '../../src/characters/weaponStates.js';
import { PISTOL_STRIP, stripCellRect, cropImage, hardenAlpha } from '../../src/combat/gun/pistolStrip.js';
import { GUN_FEEL } from '../../src/combat/gun/gunFeel.js';

const strip = readPng(readFileSync(new URL('../../public/art/thunderlock-frames.png', import.meta.url)));
const px = (img, x, y) => [...img.data.subarray((y * img.width + x) * 4, (y * img.width + x) * 4 + 4)];
const luma = ([r, g, b]) => r * 0.299 + g * 0.587 + b * 0.114;

test('THUNDERLOCK-ART2 THE STRIP: seven 200x150 frames at a fixed stride, the forge\'s canvas the anchor, cut to 1 bit and drawn as drawn - nothing stretched below the foot (the owner: "Why is it stretched at the bottom. You need to place it correctly") - seated the kick\'s height under the screen\'s foot; the records the canvas\'s size, at its share of the surface (mutants: the canvas cropped; the foot seated where the kick shows it; a strip cut short)', async () => {
  assert.deepEqual([strip.width, strip.height], [THUNDERLOCK_STRIP.frames * THUNDERLOCK_STRIP.cellW, THUNDERLOCK_STRIP.cellH]);
  assert.deepEqual([THUNDERLOCK_STRIP.frames, THUNDERLOCK_STRIP.cellW, THUNDERLOCK_STRIP.cellH], [7, 200, 150]);
  const set = thunderlockFrames(strip);
  assert.equal(set.frames.length, 7);
  assert.deepEqual(set.anchor, { x: 0, y: 0, w: 200, h: 150 }, 'the canvas, as the forge placed the gun in it');
  assert.deepEqual(set.union, { x: 0, y: 0, w: 200, h: 150 }, 'the canvas and nothing under it');
  set.frames.forEach((f, i) => {
    const own = cropImage(strip, stripCellRect(i, THUNDERLOCK_STRIP));
    hardenAlpha(own, THUNDERLOCK_ART.alphaCut);
    assert.deepEqual([f.width, f.height], [200, 150]);
    assert.ok(Buffer.from(f.data).equals(Buffer.from(own.data)), `frame ${i} is the strip's, texel for texel`);
    for (let p = 3; p < f.data.length; p += 4) assert.ok(f.data[p] === 0 || f.data[p] === 255, 'every texel drawn or not');
  });
  // seated so the shot's lift never shows the cut foot: Weapon Widget's floor keeps the foot where it is seated, and the
  // kick lifts it at most GUN_FEEL.kick design pixels
  assert.ok(THUNDERLOCK_ART.raise <= -GUN_FEEL.kick, `raise ${THUNDERLOCK_ART.raise} under the kick's ${GUN_FEEL.kick}`);
  // the art as the rig takes it
  const ups = [];
  const art = await loadThunderlockArt({ uploadTexture: (k, key, img) => { ups.push(key); return key; } }, { fetch: async () => new Uint8Array([1]), decode: async () => strip });
  assert.equal(ups.length, 7);
  assert.equal(art.records[1].frames.length, 7);
  assert.deepEqual([art.records[0].width, art.records[0].height], [200 * THUNDERLOCK_ART.scale, 150 * THUNDERLOCK_ART.scale]);
  assert.deepEqual(art.native, { w: 200, h: 150 });
  assert.deepEqual(art.pose, { widthPct: 200 / 320, raise: -GUN_FEEL.kick, offset: 0 }, 'flush in the corner at its own size, as the forge drew it on the 320 x 200 screen');
  assert.ok(Math.abs(art.records[0].width / 320 - art.pose.widthPct) < 1e-12, 'the records at the size the pose draws them');
  assert.equal(thunderlockFrames({ width: 200, height: 150, data: new Uint8ClampedArray(200 * 150 * 4) }), null, 'not seven frames wide: nothing');
  // exactly the seven - an eighth frame, or a padded strip, is refused, never cut short
  for (const [w, h] of [[200 * 8, 150], [200 * 7, 160]]) {
    const big = { width: w, height: h, data: new Uint8ClampedArray(w * h * 4) };
    for (let y = 0; y < 150; y++) big.data.set(strip.data.subarray(y * strip.width * 4, (y + 1) * strip.width * 4), y * w * 4);
    assert.equal(thunderlockFrames(big), null, `${w}x${h} refused`);
  }
});

test('THUNDERLOCK-ART2 THE CYCLE IS SEVEN: the strip, the anim table and the machine\'s frame count agree - the rest frame first, the flash on the second; the Pistolet keeps its six (mutants: the table left at six; the Pistolet on the Thunderlock\'s)', () => {
  assert.ok(THUNDERLOCK_ANIMS.slice(1).every((a) => a.NumFrames === THUNDERLOCK_STRIP.frames && a.Record === 1));
  assert.equal(THUNDERLOCK_ANIMS[0].NumFrames, 1);
  assert.ok(Object.entries(THUNDERLOCK_NUM_FRAMES).every(([k, n]) => (k === 'Idle' ? n === 1 : n === THUNDERLOCK_STRIP.frames)));
  assert.ok(PISTOLET_ANIMS.slice(1).every((a) => a.NumFrames === PISTOL_STRIP.frames));
  for (const t of [WEAPON_TYPES.Pistolet, WEAPON_TYPES.Pistolet_Magic]) assert.equal(getWeaponAnims(t), PISTOLET_ANIMS, 'the Pistolet asks its own six');
  for (const t of [WEAPON_TYPES.Thunderlock, WEAPON_TYPES.Thunderlock_Magic]) assert.equal(getWeaponAnims(t), THUNDERLOCK_ANIMS);
  const set = thunderlockFrames(strip);
  const hot = (f) => { let n = 0; for (let i = 0; i < f.width * f.height; i++) if (f.data[i * 4 + 3] && luma(px(f, i % f.width, (i / f.width) | 0)) >= TL_FLASH_LUMA) n++; return n; };
  assert.deepEqual(set.frames.map(hot).map((n) => n > 0), [false, true, false, false, false, false, false], 'the flash on the second frame alone');
});

test('THUNDERLOCK-ART2 THE MUZZLE IS THE FLASH\'S BALL AND ITS LIGHT THE FLASH\'S FRAME: the largest white-hot body of the shot frame, at the barrel\'s end - never pulled down the barrel by the bolt\'s sparks; null with no flash; the room\'s light at its height on the flash frame alone and falling from the smoke, the Pistolet\'s curve its own (mutants: every hot texel averaged; the last body; the smoke lit)', () => {
  const set = thunderlockFrames(strip);
  const m = set.muzzle, x = m.x * set.union.w, y = m.y * set.union.h;
  assert.ok(x > 60.5 && x < 65 && y > 35 && y < 40, `the ball at (${x.toFixed(1)}, ${y.toFixed(1)}), at the muzzle up the barrel's line`);
  assert.equal(flashBodyPoint(set.frames[0]), null, 'the rest frame has no flash');
  // THUNDERLOCK-ART2's audit: the strip burns its flash on frame 1 alone, so the light is at its height there and falls
  // from the next frame's smoke - never the sheet's 0.82 on a frame with no flash drawn
  const lit = set.frames.map((f) => flashBodyPoint(f) !== null);
  set.frames.forEach((_, i) => assert.ok(lit[i] ? muzzleGlow(true, i, THUNDERLOCK_MUZZLE_CURVE) === 1 : muzzleGlow(true, i, THUNDERLOCK_MUZZLE_CURVE) <= 0.3, `frame ${i}`));
  assert.equal(THUNDERLOCK_MUZZLE_CURVE.length, THUNDERLOCK_STRIP.frames);
  assert.equal(muzzleGlow(true, 2), MUZZLE_CURVE[2], 'the Pistolet\'s, the default, unmoved');
});

test('THUNDERLOCK-ART2 THE GOLD AND THE SHIMMER ARE THE GUN\'S: gilded, the brass leans gold on every frame and the gloves, the grey sleeve and the flash - its core and the painted glow grown out of it - stay as drawn; enchanted, the brass and the flash shimmer and the hands do not (mutants: the gloves gilded; the flash gilded; the glow gilded; the whole frame shimmered)', () => {
  const plain = thunderlockFrames(strip), gold = thunderlockFrames(strip, { gilded: true }), magic = thunderlockFrames(strip, { magic: true });
  const brass = [69, 57], glove = [154, 128], sleeve = [68, 126];   // (129,92,41) the brass's shade, (136,102,67) the glove's, (150,150,150) the sleeve's
  const keep = thunderlockGildKeep(plain.frames[0]), W = THUNDERLOCK_STRIP.cellW;
  assert.equal(keep[brass[1] * W + brass[0]], 1, 'the brass kept');
  assert.equal(keep[glove[1] * W + glove[0]], 0, 'the glove not');
  assert.equal(keep[sleeve[1] * W + sleeve[0]], 0, 'the sleeve not');
  const g = px(gold.frames[0], ...brass), p = px(plain.frames[0], ...brass);
  assert.notDeepEqual(g, p);
  assert.ok(g[0] >= g[1] && g[1] > g[2] * 1.4 && luma(g) > luma(p), `gold leaf, brighter: ${g} from ${p}`);
  for (const at of [glove, sleeve]) assert.deepEqual(px(gold.frames[0], ...at), px(plain.frames[0], ...at), `${at} as drawn`);
  // the flash's texels on the shot frame untouched by the gold
  const shot = plain.frames[1];
  let flash = 0;
  for (let i = 0; i < shot.width * shot.height; i++) {
    const x = i % shot.width, y = (i / shot.width) | 0, c = px(shot, x, y);
    if (!c[3] || luma(c) < TL_FLASH_LUMA) continue;
    assert.deepEqual(px(gold.frames[1], x, y), c, `the flash at (${x}, ${y})`);
    flash++;
  }
  assert.ok(flash > 100);
  // ...nor the blast's blue round the ball: its halo, its tongue, its arcs
  let glow = 0;
  for (let i = 0; i < shot.width * shot.height; i++) {
    const x = i % shot.width, y = (i / shot.width) | 0, c = px(shot, x, y);
    if (!c[3] || !(c[2] > c[0] + 40 && c[2] > 150) || luma(c) >= TL_FLASH_LUMA) continue;
    assert.deepEqual(px(gold.frames[1], x, y), c, `the blast's blue at (${x}, ${y})`);
    glow++;
  }
  assert.ok(glow > 30, `the glow's own texels (${glow})`);
  assert.notDeepEqual(px(magic.frames[0], ...brass), p, 'the brass shimmers');
  for (const at of [glove, sleeve]) assert.deepEqual(px(magic.frames[0], ...at), px(plain.frames[0], ...at), `${at} left be`);
  const [fx, fy] = [Math.round(plain.muzzle.x * plain.union.w), Math.round(plain.muzzle.y * plain.union.h)];
  assert.notDeepEqual(px(magic.frames[1], fx, fy), px(plain.frames[1], fx, fy), 'the flash goes white-blue');
});
