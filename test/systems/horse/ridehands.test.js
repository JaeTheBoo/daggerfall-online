// The rider's hands on the reins (src/systems/horse/rideHands.js, tools/sprite-forge/fpreins.py): each rein from its fist
// to the Courser's bit in every shot the ride is drawn in, and each fist apart, in every set the running hands wear.
//
//   - the frames: every rein and fist on the one canvas, hard-edged, each hand on the screen's right (the left is drawn
//     as a right hand), the fists leaving through the screen's foot
//   - each hand its own: the two hands' holds differ; a stride's give is the rider's, a few rows and no more, and the
//     left plays it a beat behind; in a turn the inside hand draws out and back and the outside one gives in
//   - the law: the fist a shot's hand holds, as the forge reads it
//   - the loader: every rein, and the set's fists dyed as the fists' punch is, else the leather glove's; all or nothing
//   - the busy hands: a weapon takes the main hand, a light or a shield the other, a pair or a spell both
//   - the draw: each free hand's rein and then its fist, on the ride's foot in its middle, the left turned back
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { readPng } from '../../../tools/pngIO.mjs';
import { FIST_PHASE, FIST_POSES, RIDE_HANDS_CANVAS, RIDE_SIDES, fistFile, fistFilesOf, fistPoseOf, reinFile, reinFiles, rideHandsFiles, rideShotKeys } from '../../../src/systems/horse/rideForge.js';
import { BOTH_BUSY, createRideHands, handsBusy, handsBusyOf, loadRideHandsArt, noteHandsBusy, rideHandsRect } from '../../../src/systems/horse/rideHands.js';
import { RUN_SETS, RUN_FORGE_DIR } from '../../../src/combat/runForge.js';
import { MIRROR_UV } from '../../../src/combat/twoHands/handsLaw.js';
import { fistRecordLook } from '../../../src/combat/fistArmour.js';

const root = new URL('../../../', import.meta.url);
const rd = (p) => readFileSync(new URL(p, root));
const png = (file) => readPng(rd(`public/${file}`));
const palette = { getRed: (i) => i, getGreen: (i) => i, getBlue: (i) => i, get: (i) => ({ r: i, g: i, b: i }) };
const IRON = { hand: 'Iron', foot: null, handMaterial: 1, footMaterial: null };

/** Where a frame's drawn pixels sit: how many, their share on the canvas's right half, their top row and mean column,
 *  and whether any touches the foot. */
function measure(pic) {
  let n = 0, right = 0, top = pic.height, cols = 0, foot = false;
  for (let y = 0; y < pic.height; y++)
    for (let x = 0; x < pic.width; x++) {
      if (!pic.data[(y * pic.width + x) * 4 + 3]) continue;
      n++;
      cols += x;
      top = Math.min(top, y);
      if (x >= pic.width / 2) right++;
      if (y === pic.height - 1) foot = true;
    }
  return { n, right: n ? right / n : 0, top, col: n ? cols / n : 0, foot };
}

test('RIDE-HANDS the frames: every rein and fist on the one canvas, each hand on the screen\'s right, the fists through the foot', () => {
  assert.equal(reinFiles().length, rideShotKeys().length * 2);
  assert.equal(fistFilesOf(null).length, FIST_POSES.length * 2);
  assert.equal(rideHandsFiles().length, reinFiles().length + FIST_POSES.length * 2 * (1 + RUN_SETS.length));
  assert.equal(reinFile('gallop-3_tL', 'L'), 'art/ride/REIN_gallop-3_tL_L.png');
  assert.equal(fistFile('steerIn', 'R', 'Daedric'), 'art/ride/FIST_steerIn_R_Daedric.png');
  const run = new Set(readdirSync(new URL(`public/${RUN_FORGE_DIR}`, root)).filter((f) => f.startsWith('RUN_0-0_')).map((f) => f.slice(8, -4)));
  assert.deepEqual([...run].sort(), [...RUN_SETS].sort(), 'fpreins.py renders the sets the run folder holds');
  let drawn = 0;
  for (const file of rideHandsFiles()) {
    const pic = png(file);
    assert.deepEqual([pic.width, pic.height], [RIDE_HANDS_CANVAS.width, RIDE_HANDS_CANVAS.height], file);
    for (let o = 3; o < pic.data.length; o += 4) assert.ok(pic.data[o] === 0 || pic.data[o] === 255, `${file}: hard edges`);
    const m = measure(pic);
    if (file.includes('FIST_')) {
      assert.ok(m.n > 400, `${file}: a fist is drawn`);
      assert.ok(m.right > 0.95, `${file}: on the right half (${m.right.toFixed(3)})`);
      assert.ok(m.foot, `${file}: the arm leaves through the screen's foot`);
    } else if (m.n) {
      drawn++;
      assert.ok(m.right > 0.8, `${file}: its rein from the right hand (${m.right.toFixed(3)})`);
    }
  }
  assert.ok(drawn > reinFiles().length * 0.9, `nearly every rein shows past the head (${drawn} of ${reinFiles().length})`);
});

test('RIDE-HANDS each hand its own: their holds differ, the give is the rider\'s, the left a beat behind; a turn draws the inside hand', () => {
  const forge = rd('tools/sprite-forge/fpreins.py').toString();
  assert.match(forge, /^PHASE = \{'R': 0, 'L': 1\}/m);
  assert.deepEqual({ ...FIST_PHASE }, { R: 0, L: 1 });
  const poses = /^POSES = \('stand-0', \*\(f'\{g\}-\{k\}' for g in \('walk', 'gallop'\) for k in range\(4\)\), 'steerIn', 'steerOut'\)/m;
  assert.match(forge, poses, 'the forge\'s poses, in the catalogue\'s order');
  for (const set of [null, 'Iron']) {
    const at = (pose, side) => measure(png(fistFile(pose, side, set)));
    const r = at('stand-0', 'R'), l = at('stand-0', 'L');
    assert.ok(Math.abs(r.top - l.top) >= 2 || Math.abs(r.col - l.col) >= 2, `${set}: the two hands hold apart (${r.top}/${l.top}, ${r.col.toFixed(1)}/${l.col.toFixed(1)})`);
    for (const gait of ['walk', 'gallop']) {
      const tops = [0, 1, 2, 3].map((beat) => at(`${gait}-${beat}`, 'R').top);
      const spread = Math.max(...tops) - Math.min(...tops);
      assert.ok(spread >= 1 && spread <= 5, `${set} ${gait}: the rider's give, a few rows (${spread})`);
    }
    const steerIn = at('steerIn', 'R'), steerOut = at('steerOut', 'R');
    assert.ok(steerIn.col > r.col + 6 && steerIn.top >= r.top, `${set}: the inside hand draws out and back`);
    assert.ok(steerOut.col < r.col - 2, `${set}: the outside hand gives in`);
  }
  assert.equal(fistPoseOf('gallop', 1, '', 'R'), 'gallop-1', 'a beat a frame');
  assert.equal(fistPoseOf('gallop', 1, '', 'L'), 'gallop-2', 'the left a beat behind');
  assert.equal(fistPoseOf('walk', 3, '', 'L'), 'walk-0');
  assert.equal(fistPoseOf('gallop', 2, 'L', 'L'), 'steerIn');
  assert.equal(fistPoseOf('gallop', 2, 'L', 'R'), 'steerOut');
  assert.equal(fistPoseOf('earL', 2, '', 'R'), 'stand-0', 'a fidget: the hands still');
});

const canvasPic = () => ({ width: RIDE_HANDS_CANVAS.width, height: RIDE_HANDS_CANVAS.height, data: new Uint8Array(RIDE_HANDS_CANVAS.width * RIDE_HANDS_CANVAS.height * 4).fill(200) });
const recorder = () => {
  const up = [];
  return { up, renderer: { uploadTexture: (_kind, name) => { up.push(name); return name; } } };
};

test('RIDE-HANDS the loader: every rein, and the set\'s fists dyed as the fists\' punch, else the leather glove\'s; all or nothing', async () => {
  const fetched = [];
  const { up, renderer } = recorder();
  const art = await loadRideHandsArt(palette, renderer, IRON, { fetchArt: async (f) => (fetched.push(f), f), decode: async () => canvasPic() });
  assert.equal(art.set, 'Iron');
  assert.equal(Object.keys(art.reins).length, reinFiles().length);
  assert.equal(Object.keys(art.fists).length, FIST_POSES.length * 2);
  assert.ok(fetched.filter((f) => f.includes('FIST_')).every((f) => f.endsWith('_Iron.png')), 'the set\'s own fists');
  const dye = fistRecordLook(IRON, 2).dye;
  assert.ok(up.filter((n) => n.includes('FIST_')).every((n) => n.endsWith(`:${dye ?? '-'}`)), 'the fists dyed as the punch');
  assert.ok(up.filter((n) => n.includes('REIN_')).every((n) => n.endsWith(':-')), 'the reins never dyed');
  const glove = await loadRideHandsArt(palette, recorder().renderer, IRON, {
    fetchArt: async (f) => { if (f.includes('_Iron') && f.includes('steerOut')) throw new Error('missing'); return f; },
    decode: async () => canvasPic(),
  });
  assert.equal(glove.set, null, 'one fist missing: the leather glove\'s, whole');
  assert.equal(await loadRideHandsArt(palette, recorder().renderer, null, { fetchArt: async (f) => { if (f.includes('REIN_')) throw new Error('404'); return f; }, decode: async () => canvasPic() }), null, 'a rein missing: none');
  assert.equal(await loadRideHandsArt(palette, recorder().renderer, null, { fetchArt: async (f) => f, decode: async () => ({ width: 3, height: 3, data: new Uint8Array(36) }) }), null, 'not the canvas: none');
  assert.equal(await loadRideHandsArt(null, renderer, null), null);
  const asked = [];
  assert.equal(await loadRideHandsArt(palette, recorder().renderer, IRON, { fetchArt: async (f) => (asked.push(f), f), decode: async () => canvasPic(), on: () => false }), null, 'the Daggerfall Online art switch off: none');
  assert.deepEqual(asked, [], 'and nothing of the forge\'s fetched');
});

test('RIDE-HANDS the busy hands: a weapon takes the main hand, a light or a shield the other, a pair or a spell both', () => {
  assert.deepEqual(handsBusyOf({}), { right: false, left: false }, 'sheathed, nothing held: a rein in each');
  assert.deepEqual(handsBusyOf({ weapon: true }), { right: true, left: false });
  assert.deepEqual(handsBusyOf({ weapon: true, leftHanded: true }), { right: false, left: true });
  assert.deepEqual(handsBusyOf({ light: true }), { right: false, left: true });
  assert.deepEqual(handsBusyOf({ shield: true, weapon: true }), { right: true, left: true });
  assert.deepEqual(handsBusyOf({ weapon: true, pair: true }), { right: true, left: true });
  assert.deepEqual(handsBusyOf({ spell: true }), { right: true, left: true });
  assert.deepEqual(handsBusyOf({ arm: true }), BOTH_BUSY, 'the Morrowind arm\'s hands are its own');
  noteHandsBusy({ right: true, left: false });
  assert.deepEqual(handsBusy(), { right: true, left: false });
  noteHandsBusy(null);
  assert.deepEqual(handsBusy(), BOTH_BUSY);
});

test('RIDE-HANDS the draw: each free hand\'s rein and then its fist, on the ride\'s foot in its middle, the left turned back', async () => {
  const drawn = [];
  const renderer = { uploadTexture: (_k, name) => name, drawScreenQuad: (tex, rect, uv) => drawn.push({ tex, rect, uv }) };
  const reins = Object.fromEntries(rideShotKeys().flatMap((key) => RIDE_SIDES.map((side) => [`${key}_${side}`, `rein ${key} ${side}`])));
  const fists = Object.fromEntries(RIDE_SIDES.flatMap((side) => FIST_POSES.map((pose) => [`${pose}_${side}`, `fist ${pose} ${side}`])));
  const art = { forged: true, width: RIDE_HANDS_CANVAS.width, height: RIDE_HANDS_CANVAS.height, records: [], reins, fists };
  const hands = createRideHands({ renderer, palette, load: async () => art });
  const ride = { forged: true, width: 170, height: 130 };
  const rideRect = { x: 100, y: 300, w: 340, h: 520 };
  const walk = { strip: 'walk', k: 3, turn: '', key: 'walk-3' };
  assert.equal(hands.draw(rideRect, ride, walk, undefined), false, 'nothing until the frames are in');
  await new Promise((r) => setTimeout(r, 0));
  noteHandsBusy({ right: false, left: false });
  assert.equal(hands.draw(rideRect, ride, walk, undefined), true);
  assert.deepEqual(drawn.map((d) => [d.tex, d.uv]), [
    ['rein walk-3 R', undefined], ['fist walk-3 R', undefined],
    ['rein walk-3 L', MIRROR_UV], ['fist walk-0 L', MIRROR_UV],
  ], 'each hand its own beat, the left turned back');
  const rect = rideHandsRect(rideRect, ride);
  assert.deepEqual(drawn[0].rect, rect);
  assert.equal(rect.x + rect.w / 2, rideRect.x + rideRect.w / 2, 'in the ride\'s middle');
  assert.equal(rect.y + rect.h, rideRect.y + rideRect.h, 'on its foot');
  drawn.length = 0;
  hands.draw(rideRect, ride, { strip: 'gallop', k: 0, turn: 'L', key: 'gallop-0_tL' }, undefined);
  assert.deepEqual(drawn.filter((_, i) => i % 2).map((d) => d.tex), ['fist steerOut R', 'fist steerIn L'], 'a left turn: the left hand draws, the right gives');
  drawn.length = 0;
  noteHandsBusy(handsBusyOf({ weapon: true }));
  hands.draw(rideRect, ride, { strip: 'stand', k: 0, turn: '', key: 'stand-0' }, undefined);
  assert.deepEqual(drawn.map((d) => [d.tex, d.uv]), [['rein stand-0 L', MIRROR_UV], ['fist stand-0 L', MIRROR_UV]], 'a weapon out: the left hand alone');
  drawn.length = 0;
  noteHandsBusy({ right: false, left: false });
  assert.equal(hands.draw(rideRect, { width: 64, height: 64 }, walk, undefined), false, 'the classic picture has no hands');
  let asked = 0;
  const unforged = createRideHands({ renderer, palette, load: async () => (asked++, art) });
  for (let i = 0; i < 3; i++) {
    assert.equal(unforged.draw(rideRect, { width: 64, height: 64, records: ['ride:MRED00I0.CFA:1#over1.0'] }, walk, undefined), false);
    await new Promise((r) => setTimeout(r, 0));
  }
  assert.equal(asked, 0, 'over Daggerfall\'s picture, the player\'s or a mod\'s, the hands are never even loaded');
  assert.equal(hands.draw(rideRect, { ...ride, records: ['ride:art/ride/CART_stand-0.png'] }, { strip: 'stand', k: 0, turn: '', key: 'stand-0' }, undefined), true, 'the forged cart takes them as the ride does');
});

test('RIDE-HANDS the wiring: the weapon\'s rig says which hands it takes, and the mount draws the reins over its ride', () => {
  const rig = rd('src/combat/weapon/weaponRig.js').toString();
  assert.match(rig, /const handsBusyNow = \(\) => handsBusyOf\(\{\n\s*arm: fpArm\.active\(\) \|\| eotbHidesWeapon\(\)[^,\n]*,\n\s*weapon: shown\(\)/, 'the arm in both hands takes both reins');
  assert.match(rig, /bowArrowGuard\(\);\n\s*noteHandsBusy\(handsBusyNow\(\)\);/, 'said at the top of every draw, before any way out of it');
  const mount = rd('src/player/mountRig.js').toString();
  assert.match(mount, /motionStep\.frame = r\.frame;\n\s*motionStep\.standing = !!player\.standing;\n\s*motionStep\.walking = !!player\.rideWalking;\n\s*motionStep\.yaw = lookYaw\?\.\(\) \?\? null;\n\s*motionStep\.paused = ridePaused;\n\s*motion\.step\(dt, motionStep\);/, 'the animator\'s frame, its clock');
  assert.match(mount, /reins\.draw\(rect, art, motion\.now\(\), tint, armourNow\(\)\)/);
  assert.match(mount, /if \(wornChanged\(slots\?\.\[EQUIP_SLOTS\.Feet\] \?\? null, 3\) \|\| gloves \|\| !_armour\) _armour = fistArmourOf\(slots\);/, 'the gauntlets read off the slots, again when they change');
});
