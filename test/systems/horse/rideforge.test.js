// The ride's forged frames (src/systems/horse/rideForge.js, tools/sprite-forge/fpride.py): the Courser, the Morrowind
// lane's horse, from its rider's eye, in place of Daggerfall's riding picture (MRED00I0.CFA).
//
//   - the catalogue: each gait's frames as the forge renders them and the animator steps them, the folder holding
//     exactly them, every frame on the one canvas, hard-edged, the neck leaving it through its foot
//   - the loader: every frame snapped and dyed in the horse's look under its own record; all or nothing
//   - the riding art: a horse takes the forged ride, the cart its own picture, a horse whose frames fail the classic one
//   - the frame: still the stand, walking the walk's, else the gallop's, at the animator's frame; the classic four as before
//   - the law: drawn as the classic picture is, on the screen's foot in its middle, 0.8 as wide
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { readPng } from '../../../tools/pngIO.mjs';
import { RIDE_CANVAS, RIDE_FORGE_DIR, RIDE_GAITS, loadRideForgeArt, rideForgeFiles, rideFrameFile, ridingFrame } from '../../../src/systems/horse/rideForge.js';
import { HORSE_TEXTURE, CART_TEXTURE, RidingAnimator, SCALE_FACTOR_X, loadRidingArt, ridingRect } from '../../../src/systems/riding.js';
import { TRANSPORT_MODES } from '../../../src/systems/transport.js';
import { horseLookCode, horseLookOfCode } from '../../../src/systems/horse/horseCoats.js';

const root = new URL('../../../', import.meta.url);
const rd = (p) => readFileSync(new URL(p, root));
const png = (file) => readPng(rd(`public/${file}`));
const rgbAt = (i) => (i < 64 ? [i * 3, i * 2, i] : [i, i, i]);
const palette = { getRed: (i) => rgbAt(i)[0], getGreen: (i) => rgbAt(i)[1], getBlue: (i) => rgbAt(i)[2], get: (i) => ({ r: rgbAt(i)[0], g: rgbAt(i)[1], b: rgbAt(i)[2] }) };
const BLACK = horseLookCode(horseLookOfCode(2));

/** A canvas-sized picture: a warm hide over its lower half, clear above. */
const hide = (width = RIDE_CANVAS.width, height = RIDE_CANVAS.height) => {
  const data = new Uint8Array(width * height * 4);
  for (let y = height >> 1; y < height; y++) for (let x = 0; x < width; x++) data.set([120, 70, 36, 255], (y * width + x) * 4);
  return { width, height, data };
};
const recorder = () => {
  const up = [];
  return { up, renderer: { uploadTexture: (_kind, name, pic) => { up.push({ name, pic }); return name; } } };
};
const doors = (decode = async () => hide()) => ({ fetchArt: async (file) => file, decode });

test('RIDE-FORGE the catalogue: each gait\'s frames as the forge renders them and the animator steps them, and the folder holds exactly them', () => {
  const forge = rd('tools/sprite-forge/fpride.py').toString();
  const gaits = [...forge.match(/^GAITS = \{([^}]*)\}/m)[1].matchAll(/'(\w+)': \('\w+', (\d+)\)/g)].map((m) => [m[1], Number(m[2])]);
  assert.deepEqual(gaits, Object.entries(RIDE_GAITS), 'the forge\'s gaits');
  const animator = new RidingAnimator();
  animator.mount(TRANSPORT_MODES.Horse, { rolls: () => 0 });
  const seen = new Set();
  for (let i = 0; i < 200; i++) seen.add(animator.update(0.05, { mode: TRANSPORT_MODES.Horse, rolls: () => 0 }).frame);
  assert.deepEqual([...seen].sort(), [0, 1, 2, 3], 'the animator steps four frames');
  assert.equal(RIDE_GAITS.walk, seen.size);
  assert.equal(RIDE_GAITS.gallop, seen.size);
  assert.equal(rideFrameFile('gallop', 3), `${RIDE_FORGE_DIR}RIDE_gallop-3.png`);
  assert.equal(rideForgeFiles().length, 9);
  assert.deepEqual(readdirSync(new URL(`public/${RIDE_FORGE_DIR}`, root)).sort(), rideForgeFiles().map((f) => f.slice(RIDE_FORGE_DIR.length)).sort());
});

test('RIDE-FORGE every frame: the canvas\'s size, edges hard, the neck leaving through the foot; together they fill the canvas', () => {
  const { width, height } = RIDE_CANVAS;
  let top = height, left = width, right = -1;
  for (const file of rideForgeFiles()) {
    const p = png(file);
    assert.deepEqual([p.width, p.height], [width, height], file);
    let drawn = 0, foot = 0;
    for (let y = 0; y < height; y++) {
      for (let x = 0; x < width; x++) {
        const a = p.data[(y * width + x) * 4 + 3];
        assert.ok(a === 0 || a === 255, `${file}: alpha ${a}`);
        if (!a) continue;
        drawn++;
        if (y === height - 1) foot++;
        top = Math.min(top, y);
        left = Math.min(left, x);
        right = Math.max(right, x);
      }
    }
    assert.ok(drawn > 2000, `${file}: the head and neck drawn (${drawn})`);
    assert.ok(foot > 10, `${file}: the neck runs off the screen's foot (${foot})`);
  }
  assert.equal(top, 0, 'the highest reach on the canvas\'s top row');
  // the canvas's middle is the screen's, so the widest reach (the mane, to the left) touches one side
  assert.ok(left === 0 || right === width - 1, `the widest reach on a side (${left}..${right})`);
});

test('RIDE-FORGE the loader: every frame snapped and dyed in the horse\'s look under its own record; all or nothing', async () => {
  const bay = recorder();
  const art = await loadRideForgeArt(palette, bay.renderer, 0, doors());
  assert.equal(art?.forged, true);
  assert.deepEqual([art.width, art.height], [RIDE_CANVAS.width, RIDE_CANVAS.height]);
  assert.deepEqual(Object.fromEntries(Object.entries(art.gaits).map(([g, fs]) => [g, fs.length])), RIDE_GAITS);
  assert.deepEqual(art.records, rideForgeFiles().map((f) => `ride:${f}`), 'the bay as drawn keeps the plain records');
  const black = recorder();
  const dyed = await loadRideForgeArt(palette, black.renderer, BLACK, doors());
  assert.ok(BLACK > 0);
  assert.deepEqual(dyed.records, rideForgeFiles().map((f) => `ride:${f}~${BLACK}`), 'a look\'s frames under its own records');
  const at = ((RIDE_CANVAS.height - 2) * RIDE_CANVAS.width + 10) * 4;
  const hideOf = (r) => [...new Uint8Array(r.up[0].pic.colors.buffer).subarray(at, at + 3)];
  assert.notDeepEqual(hideOf(black), hideOf(bay), 'the hide dyed');
  assert.equal(await loadRideForgeArt(palette, recorder().renderer, 0, { fetchArt: async () => { throw new Error('404'); } }), null, 'a missing frame: none');
  assert.equal(await loadRideForgeArt(palette, recorder().renderer, 0, doors(async () => hide(106, 105))), null, 'a frame off the canvas: none');
  assert.equal(await loadRideForgeArt(null, recorder().renderer, 0, doors()), null, 'no palette: none');
});

test('RIDE-FORGE the riding art: a horse takes the forged ride, the cart its own picture, a horse whose frames fail Daggerfall\'s', async () => {
  const asked = [];
  const getBytes = async (name) => { asked.push(name); throw new Error(`classic ${name}`); };
  const art = await loadRidingArt(getBytes, palette, recorder().renderer, TRANSPORT_MODES.Horse, 0, doors());
  assert.equal(art.forged, true);
  assert.deepEqual(asked, [], 'no classic picture asked');
  let fetched = 0;
  const counting = { fetchArt: async (f) => { fetched++; return f; }, decode: async () => hide() };
  await assert.rejects(loadRidingArt(getBytes, palette, recorder().renderer, TRANSPORT_MODES.Cart, 0, counting), /classic MRED01I0/);
  assert.equal(fetched, 0, 'the cart never asks for the forged ride');
  await assert.rejects(loadRidingArt(getBytes, palette, recorder().renderer, TRANSPORT_MODES.Horse, 0, { fetchArt: async () => { throw new Error('404'); } }), /classic MRED00I0/);
  assert.deepEqual(asked, [CART_TEXTURE, HORSE_TEXTURE]);
});

test('RIDE-FORGE the frame: still the stand, walking the walk\'s, else the gallop\'s, at the animator\'s frame; the classic four as before', () => {
  const art = { gaits: { stand: ['s0'], walk: ['w0', 'w1', 'w2', 'w3'], gallop: ['g0', 'g1', 'g2', 'g3'] } };
  assert.equal(ridingFrame(art, 2, { standing: true }), 's0');
  assert.equal(ridingFrame(art, 2, { walking: true }), 'w2');
  assert.equal(ridingFrame(art, 3), 'g3');
  assert.equal(ridingFrame(art, 1, { standing: true, walking: true }), 's0', 'still is still, walking or not');
  assert.equal(ridingFrame({ frames: ['c0', 'c1', 'c2', 'c3'] }, 2, { walking: true }), 'c2', 'the classic picture by the frame alone');
});

test('RIDE-FORGE the shading: the coat and the mane graded onto the riding picture, channel for channel at the grade\'s shares', () => {
  const grade = JSON.parse(rd('tools/sprite-forge/specs/RIDE-grade.json').toString());
  assert.deepEqual(Object.keys(grade).sort(), ['horse', 'mane']);
  for (const [part, { rgb }] of Object.entries(grade)) {
    assert.equal(rgb.length, 3, part);
    for (const [mine, theirs] of rgb) {
      assert.ok(mine.length === 7 && mine.every((v, i) => i === 0 || v > mine[i - 1]), `${part}: seven shares, strictly rising`);
      assert.ok(theirs.length === 7 && theirs.every((v) => v >= 0 && v <= 255), `${part}: the reference's a colour`);
    }
  }
  const [r] = grade.mane.rgb;
  assert.ok(r[1][3] < 40 && r[1][6] > 80, 'a black mane, its brightest few texels glinting');
});

test('RIDE-FORGE the law: drawn as the classic picture is, on the screen\'s foot in its middle, 0.8 as wide', () => {
  const canvas = { width: 1280, height: 800 };
  const r = ridingRect(canvas, { width: RIDE_CANVAS.width, height: RIDE_CANVAS.height });
  const scale = canvas.height / 200;
  assert.deepEqual(r, { x: (canvas.width - RIDE_CANVAS.width * scale * SCALE_FACTOR_X) / 2, y: canvas.height - RIDE_CANVAS.height * scale, w: RIDE_CANVAS.width * scale * SCALE_FACTOR_X, h: RIDE_CANVAS.height * scale });
  const forge = rd('tools/sprite-forge/fpride.py').toString();
  assert.equal(Number(/^TEXEL_X = ([\d.]+)/m.exec(forge)[1]), SCALE_FACTOR_X, 'rendered at the texels the law draws');
});
