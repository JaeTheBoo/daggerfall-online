// The rider's hands on the reins (src/systems/horse/rideHands.js, tools/sprite-forge/fpreins.py): the right fist round
// its rein to the Courser's bit in the ride's own frames, the left that fist mirrored.
//
//   - the frames: every set's the running hands wear, on the one canvas, the fist on the right half and the arm leaving
//     through the screen's foot; at a gallop the hands sit lower, and at a walk they move with the head
//   - the loader: the set's frames dyed as the fists' punch is, else the leather glove's, never a mix; all or nothing
//   - the busy hands: a weapon takes the main hand, a light or a shield the other, a pair or a spell both
//   - the draw: on the ride's foot in its middle at its scale, the right hand as drawn and the left mirrored, each only
//     while free, and nothing over the classic picture
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { readPng } from '../../../tools/pngIO.mjs';
import { RIDE_GAITS, RIDE_HANDS_CANVAS, RIDE_FORGE_DIR, rideHandsFile, rideHandsFiles } from '../../../src/systems/horse/rideForge.js';
import { BOTH_BUSY, createRideHands, handsBusy, handsBusyOf, loadRideHandsArt, noteHandsBusy, rideHandsRect } from '../../../src/systems/horse/rideHands.js';
import { RUN_SETS, RUN_FORGE_DIR } from '../../../src/combat/runForge.js';
import { MIRROR_UV } from '../../../src/combat/twoHands/handsLaw.js';
import { fistRecordLook } from '../../../src/combat/fistArmour.js';

const root = new URL('../../../', import.meta.url);
const rd = (p) => readFileSync(new URL(p, root));
const png = (file) => readPng(rd(`public/${file}`));
const rgbAt = (i) => [i, i, i];
const palette = { getRed: (i) => rgbAt(i)[0], getGreen: (i) => rgbAt(i)[1], getBlue: (i) => rgbAt(i)[2], get: (i) => ({ r: i, g: i, b: i }) };
const IRON = { hand: 'Iron', foot: null, handMaterial: 1, footMaterial: null };

/** Where a frame's drawn pixels sit: their share on the canvas's right half, their mean row, and whether any touches
 *  the foot. */
function measure(pic) {
  let n = 0, right = 0, rows = 0, foot = false;
  for (let y = 0; y < pic.height; y++)
    for (let x = 0; x < pic.width; x++) {
      if (!pic.data[(y * pic.width + x) * 4 + 3]) continue;
      n++;
      rows += y;
      if (x >= pic.width / 2) right++;
      if (y === pic.height - 1) foot = true;
    }
  return { n, right: right / n, row: rows / n, foot };
}
const frames = (set, gait) => Array.from({ length: RIDE_GAITS[gait] }, (_, k) => png(rideHandsFile(gait, k, set)));

test('RIDE-HANDS the frames: every set the running hands wear, the leather glove first, on the one canvas', () => {
  assert.equal(rideHandsFiles().length, 9 * (1 + RUN_SETS.length));
  assert.equal(rideHandsFile('walk', 2), `${RIDE_FORGE_DIR}RIDE_walk-2_hands.png`);
  assert.equal(rideHandsFile('gallop', 0, 'Daedric'), `${RIDE_FORGE_DIR}RIDE_gallop-0_hands_Daedric.png`);
  const run = new Set(readdirSync(new URL(`public/${RUN_FORGE_DIR}`, root)).filter((f) => f.startsWith('RUN_0-0_')).map((f) => f.slice(8, -4)));
  assert.deepEqual([...run].sort(), [...RUN_SETS].sort(), 'fpreins.py renders the sets the run folder holds');
  for (const file of rideHandsFiles()) {
    const pic = png(file);
    assert.deepEqual([pic.width, pic.height], [RIDE_HANDS_CANVAS.width, RIDE_HANDS_CANVAS.height], file);
    for (let o = 3; o < pic.data.length; o += 4) assert.ok(pic.data[o] === 0 || pic.data[o] === 255, `${file}: hard edges`);
    const m = measure(pic);
    assert.ok(m.n > 400, `${file}: a hand is drawn`);
    assert.ok(m.right > 0.95, `${file}: the right fist, on the right half (${m.right.toFixed(3)})`);
    assert.ok(m.foot, `${file}: the arm leaves through the screen's foot`);
  }
});

test('RIDE-HANDS the speed: still at a stand, moving with the head at a walk, lower and further on at a gallop', () => {
  for (const set of [null, 'Iron']) {
    const stand = measure(frames(set, 'stand')[0]);
    const walk = frames(set, 'walk').map(measure);
    const gallop = frames(set, 'gallop').map(measure);
    const spread = (ms) => Math.max(...ms.map((m) => m.row)) - Math.min(...ms.map((m) => m.row));
    assert.ok(spread(walk) > 0.3, `${set}: the walk's hands move (${spread(walk).toFixed(2)} rows)`);
    assert.ok(spread(gallop) > spread(walk), `${set}: the gallop's move more`);
    const mean = gallop.reduce((s, m) => s + m.row, 0) / gallop.length;
    assert.ok(mean > stand.row, `${set}: the gallop's hands sit lower (${mean.toFixed(1)} against ${stand.row.toFixed(1)})`);
  }
});

const canvasPic = () => ({ width: RIDE_HANDS_CANVAS.width, height: RIDE_HANDS_CANVAS.height, data: new Uint8Array(RIDE_HANDS_CANVAS.width * RIDE_HANDS_CANVAS.height * 4).fill(200) });
const recorder = () => {
  const up = [];
  return { up, renderer: { uploadTexture: (_kind, name) => { up.push(name); return name; } } };
};

test('RIDE-HANDS the loader: the set\'s frames dyed as the fists\' punch, else the leather glove\'s, never a mix; all or nothing', async () => {
  const fetched = [];
  const { up, renderer } = recorder();
  const art = await loadRideHandsArt(palette, renderer, IRON, { fetchArt: async (f) => (fetched.push(f), f), decode: async () => canvasPic() });
  assert.equal(art.set, 'Iron');
  assert.deepEqual(Object.fromEntries(Object.entries(art.gaits).map(([g, fs]) => [g, fs.length])), { ...RIDE_GAITS });
  assert.ok(fetched.every((f) => f.endsWith('_hands_Iron.png')), 'the set\'s own');
  const dye = fistRecordLook(IRON, 2).dye;
  assert.ok(up.every((name) => name.endsWith(`:${dye ?? '-'}`)), 'dyed as the punch');

  const glove = await loadRideHandsArt(palette, recorder().renderer, IRON, {
    fetchArt: async (f) => { if (f.includes('_Iron') && f.includes('gallop-3')) throw new Error('missing'); return f; },
    decode: async () => canvasPic(),
  });
  assert.equal(glove.set, null, 'one frame missing: the leather glove\'s, whole');
  assert.equal(await loadRideHandsArt(palette, recorder().renderer, null, { fetchArt: async (f) => f, decode: async () => ({ width: 3, height: 3, data: new Uint8Array(36) }) }), null, 'not the canvas: none');
  assert.equal(await loadRideHandsArt(null, renderer, null), null);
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

test('RIDE-HANDS the draw: on the ride\'s foot in its middle, the right as drawn and the left mirrored, each while free', async () => {
  const drawn = [];
  const renderer = { uploadTexture: (_k, name) => name, drawScreenQuad: (tex, rect, uv) => drawn.push({ tex, rect, uv }) };
  const art = { forged: true, width: RIDE_HANDS_CANVAS.width, height: RIDE_HANDS_CANVAS.height, records: [], gaits: { stand: ['s0'], walk: ['w0', 'w1', 'w2', 'w3'], gallop: ['g0', 'g1', 'g2', 'g3'] } };
  const hands = createRideHands({ renderer, palette, load: async () => art });
  const ride = { forged: true, width: 170, height: 130 };
  const rideRect = { x: 100, y: 300, w: 340, h: 520 };
  assert.equal(hands.draw(rideRect, ride, 0, {}, undefined), false, 'nothing until the frames are in');
  await new Promise((r) => setTimeout(r, 0));
  noteHandsBusy({ right: false, left: false });
  assert.equal(hands.draw(rideRect, ride, 2, { walking: true }, undefined), true);
  assert.deepEqual(drawn.map((d) => [d.tex, d.uv]), [['w2', undefined], ['w2', MIRROR_UV]]);
  const rect = rideHandsRect(rideRect, ride);
  assert.deepEqual(drawn[0].rect, rect);
  assert.equal(rect.x + rect.w / 2, rideRect.x + rideRect.w / 2, 'in the ride\'s middle');
  assert.equal(rect.y + rect.h, rideRect.y + rideRect.h, 'on its foot');
  assert.equal(rect.w / RIDE_HANDS_CANVAS.width, rideRect.w / ride.width, 'at its scale');
  drawn.length = 0;
  noteHandsBusy(handsBusyOf({ weapon: true }));
  hands.draw(rideRect, ride, 1, { standing: true }, undefined);
  assert.deepEqual(drawn.map((d) => [d.tex, d.uv]), [['s0', MIRROR_UV]], 'a weapon out: the left hand alone');
  drawn.length = 0;
  noteHandsBusy({ right: false, left: false });
  assert.equal(hands.draw(rideRect, { width: 64, height: 64 }, 0, {}, undefined), false, 'the classic picture has no hands');
  assert.equal(drawn.length, 0);
  assert.equal(hands.draw(rideRect, { forged: true, width: 170, height: 130, records: ['ride:art/ride/CART_stand-0.png'] }, 0, { standing: true }, undefined), true, 'the forged cart takes them as the ride does');
});

test('RIDE-HANDS the wiring: the weapon\'s rig says which hands it takes, and the mount draws the reins over its ride', () => {
  const rig = rd('src/combat/weapon/weaponRig.js').toString();
  assert.match(rig, /const handsBusyNow = \(\) => handsBusyOf\(\{\n\s*arm: fpArm\.active\(\) \|\| eotbHidesWeapon\(\) \|\| heldInstrument\(\) != null \|\| actTool\(\) != null \|\| toolClipHand\(\) != null,\n\s*weapon: shown\(\)/, 'an instrument or a tool in both hands takes both reins');
  assert.match(rig, /bowArrowGuard\(\);\n\s*noteHandsBusy\(handsBusyNow\(\)\);/, 'said at the top of every draw, before any way out of it');
  const mount = rd('src/player/mountRig.js').toString();
  assert.match(mount, /reins\.draw\(rect, art, r\.frame, gaitNow\(\), tint, fistArmourOf\(playerEntity\?\.equip\?\.slots\)\)/);
});
