// The rider's fists on the Dwarven Dragon's saddle (src/player/dragonFists.js, tools/sprite-forge/fpreins.py --dragon):
//   - the files: every pose of each hand in the leather glove and each set the running hands wear, served from the ride's
//     folder at the one canvas the forge cut them on, and listed with the ride's art
//   - the box: the canvas's texels laid over the saddle's picture, wherever and however big it is drawn
//   - the draw: nothing until loaded; each free hand's fist, the left turned back about the screen's middle, the volley's
//     pose while the cannons fire; a busy hand lets its post go
//   - the saddle draws the wired fists over itself
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { readPng } from '../../tools/pngIO.mjs';
import {
  DRAGON_FISTS_CANVAS,
  DRAGON_FIST_POSES,
  RIDE_SIDES,
  dragonFistFile,
  dragonFistFiles,
  rideForgeFiles,
} from '../../src/systems/horse/rideForge.js';
import { RUN_SETS } from '../../src/combat/runForge.js';
import { MIRROR_UV } from '../../src/combat/twoHands/handsLaw.js';
import { noteHandsBusy } from '../../src/systems/horse/rideHands.js';
import { createDragonFists, dragonFistsRect, wireDragonFists, drawDragonFists } from '../../src/player/dragonFists.js';

const root = new URL('../../', import.meta.url);
const src = (p) => readFileSync(new URL(p, root), 'utf8');

test('DF1: every dragon fist is served from the ride folder at the forge\'s canvas, and listed with the ride\'s art', () => {
  assert.deepEqual([...DRAGON_FIST_POSES], ['rest', 'fire']);
  const files = dragonFistFiles();
  assert.equal(files.length, (1 + RUN_SETS.length) * RIDE_SIDES.length * DRAGON_FIST_POSES.length);
  assert.equal(dragonFistFile('fire', 'L', 'Iron'), 'art/ride/DRAGONFIST_fire_L_Iron.png');
  assert.equal(dragonFistFile('rest', 'R'), 'art/ride/DRAGONFIST_rest_R.png');
  for (const f of files) assert.ok(rideForgeFiles().includes(f), `${f} listed with the ride's art`);
  for (const f of files) {
    const path = new URL(`public/${f}`, root);
    assert.ok(existsSync(path), f);
    const png = readPng(readFileSync(path));
    assert.deepEqual([png.width, png.height], [DRAGON_FISTS_CANVAS.width, DRAGON_FISTS_CANVAS.height], f);
  }
  // the canvas is centred on the ride eye's 400 texels, so a right fist turned back over it is the left's
  assert.equal(DRAGON_FISTS_CANVAS.x * 2 + DRAGON_FISTS_CANVAS.width, 400);
  assert.equal(DRAGON_FISTS_CANVAS.y + DRAGON_FISTS_CANVAS.height, 200, 'its foot on the screen\'s');
  // the forge's poses are the game's
  assert.match(src('tools/sprite-forge/fpreins.py'), /^DRAGON_POSES = \('rest', 'fire'\)/m);
});

test('DF2: the fists\' box is the canvas laid over the saddle as the saddle is drawn', () => {
  const saddle = { height: 97 };
  const at = dragonFistsRect({ x: 0, y: 103, w: 320, h: 97 }, saddle);
  assert.deepEqual(at, { x: 89 * 0.8, y: 167, w: 222 * 0.8, h: 33 });
  const big = dragonFistsRect({ x: 10, y: 400, w: 1280, h: 388 }, saddle);
  assert.deepEqual(big, { x: 10 + 89 * 3.2, y: 400 + 64 * 4, w: 222 * 3.2, h: 33 * 4 });
});

/** A renderer that records its quads, and a loader that answers a fist texture a name. */
function harness() {
  const quads = [];
  const renderer = { drawScreenQuad: (tex, rect, uv) => quads.push({ tex, rect, uv }), deleteTexture() {} };
  let asked = null;
  const load = async (_palette, _renderer, armour, opts) => {
    asked = { armour, opts };
    const fists = Object.fromEntries(opts.fists(null).map(([name]) => [name, `tex:${name}`]));
    return { forged: true, set: null, reins: {}, fists, records: [] };
  };
  return { quads, renderer, load, asked: () => asked };
}
const settle = () => new Promise((r) => setTimeout(r, 0));

test('DF3: nothing is drawn until the fists load; then each free hand, the left turned back, the volley\'s pose while firing', async () => {
  noteHandsBusy({ right: false, left: false });
  const h = harness();
  const fists = createDragonFists({ renderer: h.renderer, palette: {}, load: h.load });
  const rect = { x: 0, y: 103, w: 320, h: 97 }, saddle = { height: 97 };
  assert.equal(fists.draw(rect, saddle), false, 'not loaded yet');
  await settle();
  assert.deepEqual(h.asked().opts.reins, [], 'no rein on a dragon');
  assert.deepEqual(h.asked().opts.fistCanvas, DRAGON_FISTS_CANVAS);
  assert.equal(fists.draw(rect, saddle), true);
  assert.deepEqual(h.quads.map((q) => q.tex), ['tex:rest_R', 'tex:rest_L']);
  assert.equal(h.quads[0].uv, undefined);
  assert.equal(h.quads[1].uv, MIRROR_UV, 'the left is a right hand turned back');
  assert.deepEqual(h.quads[0].rect, h.quads[1].rect, 'one box, centred');
  h.quads.length = 0;
  fists.draw(rect, saddle, true);
  assert.deepEqual(h.quads.map((q) => q.tex), ['tex:fire_R', 'tex:fire_L']);
  h.quads.length = 0;
  noteHandsBusy({ right: true, left: false });
  fists.draw(rect, saddle);
  assert.deepEqual(h.quads.map((q) => q.tex), ['tex:rest_L'], 'a busy hand lets its post go');
  noteHandsBusy({ right: false, left: false });
});

test('DF4: the saddle draws the wired fists over itself, and none before the mount\'s rig wires them', async () => {
  const h = harness();
  wireDragonFists(null);
  assert.equal(drawDragonFists({ x: 0, y: 0, w: 320, h: 97 }, { height: 97 }), false);
  wireDragonFists({ renderer: h.renderer, palette: {}, load: h.load });
  drawDragonFists({ x: 0, y: 0, w: 320, h: 97 }, { height: 97 });
  await settle();
  assert.equal(drawDragonFists({ x: 0, y: 0, w: 320, h: 97 }, { height: 97 }), true);
  wireDragonFists(null);
  assert.match(src('src/player/dragonSaddle.js'), /drawDragonFists\(at, a, firing\)/, 'the saddle draws them');
  assert.match(src('src/player/mountRig.js'), /wireDragonFists\(\{ renderer, palette, armour: armourNow \}\)/, 'the rig wires them');
});
