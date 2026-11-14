// The running arms' forged frames (src/combat/runForge.js): the stride against its spec (tools/sprite-forge/specs/
// RUN.json, the fists' own arm), every look's frames, a hand's frame and box in the stride, the loader taking a set's
// frames or the leather glove's whole, and the running hands drawing them - the right as painted, the left mirrored half
// a stride behind, the fists' jab frame while the stride is not in.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { readPng } from '../../tools/pngIO.mjs';
import {
  RUN_CANVAS, RUN_FORGE_DIR, RUN_FRAMES, RUN_LOOK_RECORD, RUN_SETS, attachRunArt, loadRunForgeArt, runFrameAt, runFrameFile,
  runFrameRect, runForgeFiles,
} from '../../src/combat/runForge.js';
import { fistRecordLook } from '../../src/combat/fistArmour.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';
import { createTwoHands } from '../../src/combat/twoHands/twoHands.js';
import { HANDS_MODE, MIRROR_UV, mirrorRect } from '../../src/combat/twoHands/handsLaw.js';
import { WEAPON_TYPES, getWeaponAnims } from '../../src/combat/fpsWeapon.js';

const root = new URL('../../', import.meta.url);
const rd = (p) => readFileSync(new URL(p, root));
const json = (p) => JSON.parse(rd(p).toString());
const spec = json('tools/sprite-forge/specs/RUN.json');
const SETS = RUN_SETS;
const png = (k, set = null) => readPng(rd(`public/${runFrameFile(k, set)}`));
const rgbAt = (i) => (i < 64 ? [i * 3, i * 2, i] : [i, i, i]);
const palette = { getRed: (i) => rgbAt(i)[0], getGreen: (i) => rgbAt(i)[1], getBlue: (i) => rgbAt(i)[2], get: (i) => ({ r: rgbAt(i)[0], g: rgbAt(i)[1], b: rgbAt(i)[2] }) };
const without = (t, key) => Object.fromEntries(Object.entries(t).filter(([k]) => k !== key));

test('RUN-FORGE the catalogue is the spec, and the running arm is the fists\' own: their shape, light and grade', () => {
  assert.equal(spec.weapon, 'fists');
  assert.equal(spec.records.length, 1);
  const [rec] = spec.records;
  assert.equal(rec.part, 'fist');
  assert.equal(rec.frames, RUN_FRAMES);
  assert.deepEqual(rec.canvas, [RUN_CANVAS.width, RUN_CANVAS.height]);
  assert.deepEqual(rec.screen, [RUN_CANVAS.x, RUN_CANVAS.y]);
  assert.equal(RUN_CANVAS.y + RUN_CANVAS.height, 200, 'its foot on the view\'s bottom edge');
  for (const t of ['shape', 'light', 'grade'])
    assert.deepEqual(json(`tools/sprite-forge/specs/RUN-${t}.json`), without(json(`tools/sprite-forge/specs/WEAPON10-${t}.json`), 'records'), t);
  const fit = json('tools/sprite-forge/specs/RUN-fit.json');
  assert.deepEqual(Object.keys(fit), Array.from({ length: RUN_FRAMES }, (_, k) => `0:${k}`));
  const fist = ({ knuckle, fold, spread, thumb_in, thumb_bend }) => ({ knuckle, fold, spread, thumb_in, thumb_bend });
  for (const p of Object.values(fit)) assert.deepEqual(fist(p), fist(fit['0:0']), 'one fist the stride through');
  assert.ok(fit['0:2'].tip[1] < fit['0:6'].tip[1], 'the knuckles highest at frame 2, the stroke\'s top');
  assert.equal(runFrameFile(3), `${RUN_FORGE_DIR}RUN_0-3.png`);
  assert.equal(runFrameFile(3, 'Daedric'), `${RUN_FORGE_DIR}RUN_0-3_Daedric.png`);
  assert.equal(runForgeFiles().length, RUN_FRAMES * (1 + RUN_SETS.length), 'the leather glove\'s and every set\'s');
  assert.deepEqual(readdirSync(new URL(`public/${RUN_FORGE_DIR}`, root)).sort(), runForgeFiles().map((f) => f.slice(RUN_FORGE_DIR.length)).sort(), 'the folder is the catalogue');
});

test('RUN-FORGE every look\'s frames: the canvas\'s size, edges hard, the arm leaving only through the foot; up at the top, gone at the bottom', () => {
  for (const set of [null, ...SETS]) {
    const drawn = [];
    for (let k = 0; k < RUN_FRAMES; k++) {
      const p = png(k, set);
      const name = runFrameFile(k, set);
      assert.deepEqual([p.width, p.height], [RUN_CANVAS.width, RUN_CANVAS.height], name);
      let n = 0;
      for (let i = 0; i < p.width * p.height; i++) {
        const a = p.data[i * 4 + 3];
        assert.ok(a === 0 || a === 255, `${name}: texel ${i} half clear`);
        if (!a) continue;
        n++;
        const x = i % p.width, y = (i - x) / p.width;
        assert.ok(x > 0 && x < p.width - 1 && y > 0, `${name}: drawn on the canvas's side or top (${x}, ${y}) - cut flat on the screen`);
      }
      drawn.push(n);
    }
    const look = set ?? 'the leather glove';
    for (const k of [1, 2, 3]) assert.ok(drawn[k] > 1500, `${look}: the arm up at the stroke's top (${k}: ${drawn[k]})`);
    assert.equal(drawn[6], 0, `${look}: the hand passing the hip, under the view`);
    assert.ok(drawn[2] > drawn[0] && drawn[0] > drawn[5], `${look}: rising into the view and sinking out of it`);
  }
});

test('RUN-FORGE a hand\'s frame is its place in the stride, the left half a stride behind; its box is FPSWeapon\'s, mirrored on the left', () => {
  assert.equal(runFrameAt(Math.PI / 2, 'R'), 2, 'the right arm at the top of its stroke');
  assert.equal(runFrameAt(Math.PI / 2, 'L'), 6, 'the left at the bottom of its');
  assert.equal(runFrameAt(0, 'R'), 0);
  assert.equal(runFrameAt(2 * Math.PI - 0.01, 'R'), 0, 'round the stride, back to its first');
  assert.equal(runFrameAt(-Math.PI / 4, 'R'), 7, 'a phase behind its start');
  assert.equal(runFrameAt(NaN, 'R'), 0);
  const canvas = { width: 640, height: 400 };
  const right = runFrameRect(canvas);
  assert.deepEqual(right, { x: 354, y: 200, w: 210, h: 200 }, 'twice the classic view: 177, 100, 105 x 100 doubled');
  assert.deepEqual(runFrameRect(canvas, { left: true }), mirrorRect(right, 640));
  assert.equal(runFrameRect(canvas, { offsetHeight: 30 }).y, 170, 'its foot over the HUD\'s offset');
});

/** The loader's doors: each served frame's picture, or a missing one. */
const doors = (missing = () => false) => {
  const uploads = [];
  return {
    uploads,
    renderer: { uploadTexture: (kind, key) => (uploads.push(key), { key }) },
    fetchArt: async (file) => { if (missing(file)) throw new Error('404'); return file; },
    decode: async (file) => readPng(rd(`public/${file}`)),
  };
};

test('RUN-FORGE the loader takes the gauntlets\' set whole, else the leather glove\'s whole, else nothing', async () => {
  const iron = { hand: 'Iron', foot: null, handMaterial: ARMOR_MATERIAL.Iron, footMaterial: null };
  const d = doors();
  const art = await loadRunForgeArt(palette, d.renderer, iron, d);
  assert.equal(art.forged, true);
  assert.equal(art.set, 'Iron');
  assert.deepEqual([art.width, art.height, art.frames.length], [RUN_CANVAS.width, RUN_CANVAS.height, RUN_FRAMES]);
  const dye = fistRecordLook(iron, RUN_LOOK_RECORD).dye;
  assert.deepEqual(d.uploads, Array.from({ length: RUN_FRAMES }, (_, k) => `fprun:${runFrameFile(k, 'Iron')}:${dye}`), 'dyed as the punch wears it');
  const gap = doors((f) => f === runFrameFile(5, 'Iron'));
  const plain = await loadRunForgeArt(palette, gap.renderer, iron, gap);
  assert.equal(plain.set, null, 'one of the set\'s frames missing: the leather glove\'s, every frame');
  assert.ok(gap.uploads.every((key) => !key.includes('_Iron')), 'never a mix');
  const bare = doors();
  assert.equal((await loadRunForgeArt(palette, bare.renderer, null, bare)).set, null, 'no gauntlets: the leather glove');
  const warn = console.warn;
  console.warn = () => {};
  try {
    const none = doors((f) => f === runFrameFile(2));
    assert.equal(await loadRunForgeArt(palette, none.renderer, null, none), null, 'a frame missing: the fists stand in');
    const wrong = doors();
    wrong.decode = async () => ({ width: 3, height: 3, data: new Uint8Array(36) });
    assert.equal(await loadRunForgeArt(palette, wrong.renderer, iron, wrong), null, 'a frame not the canvas\'s size is no frame');
  } finally {
    console.warn = warn;
  }
  const fists = { records: [] };
  const a = doors();
  assert.equal(await attachRunArt(fists, palette, a.renderer, null, a), fists);
  assert.equal(fists.run.forged, true, 'laid on the fists\' art');
});

test('RUN-FORGE none laid with the forge\'s art off, nor on fists the player\'s own frames or a mod\'s draw: their jab runs (mutants: the switch unread; the own fists overlaid)', async () => {
  for (const [fists, on, why] of [[{ records: [] }, false, 'the forge\'s art off'], [{ records: [], own: true }, true, 'the player\'s or a mod\'s fists']]) {
    let asked = 0;
    const d = doors();
    const fetchArt = (file) => { asked++; return d.fetchArt(file); };
    assert.equal(await attachRunArt(fists, palette, d.renderer, null, { ...d, fetchArt, on }), fists);
    assert.equal(fists.run, undefined, why);
    assert.equal(asked, 0, `${why}: never loaded`);
  }
  const fists = { records: [], own: false };
  const d = doors();
  await attachRunArt(fists, palette, d.renderer, null, { ...d, on: true });
  assert.equal(fists.run?.forged, true, 'the game\'s own fists, the forge\'s art on: laid');
});

/** The fists' art as the running hands read it: each record's frames named, and the stride laid on it or not. */
const fistArt = (run) => ({
  weaponType: WEAPON_TYPES.Melee,
  anims: getWeaponAnims(WEAPON_TYPES.Melee),
  records: Array.from({ length: 7 }, (_, r) => ({ width: 100, height: 80, frames: [0, 1, 2, 3, 4].map((f) => `r${r}f${f}`) })),
  ...(run ? { run } : {}),
});
const stride = { forged: true, set: null, width: RUN_CANVAS.width, height: RUN_CANVAS.height, frames: Array.from({ length: RUN_FRAMES }, (_, k) => `run${k}`) };
/** Two hands run to their full weight, the stride held where the head bob puts the right arm's top. */
const running = (leftHanded = false) => {
  const th = createTwoHands({});
  const machine = { state: 'Idle', frame: 0, isBow: false, isUnarmed: true, now: 0 };
  for (let i = 0; i < 200; i++) th.step(0.016, { mode: HANDS_MODE.Fists, machine, leftHanded, run: { wanted: true, speed: 0, bob: Math.PI } });
  return th;
};

test('RUN-FORGE the running hands draw the stride: the right arm as painted, the left mirrored half a stride behind, the back stroke first', () => {
  const canvas = { width: 640, height: 400 };
  const calls = [];
  const renderer = { drawScreenQuad: (tex, rect, uv) => calls.push({ tex, rect, uv }) };
  assert.equal(running().drawRun(renderer, canvas, fistArt(stride)), true);
  assert.deepEqual(calls.map((c) => c.tex), ['run6', 'run2'], 'the left at its bottom under the right at its top');
  const near = (a, b) => ['x', 'y', 'w', 'h'].every((k) => Math.abs(a[k] - b[k]) < 1e-3);
  assert.ok(near(calls[1].rect, runFrameRect(canvas)) && calls[1].uv === undefined, 'the right: its own place, as painted');
  assert.ok(near(calls[0].rect, runFrameRect(canvas, { left: true })) && calls[0].uv === MIRROR_UV, 'the left: mirrored');
  calls.length = 0;
  running(true).drawRun(renderer, canvas, fistArt(stride));
  const [low, high] = calls;
  assert.ok(near(high.rect, runFrameRect(canvas, { left: true })) && high.uv === MIRROR_UV, 'left-handed: the right hand on the left, mirrored');
  assert.ok(near(low.rect, runFrameRect(canvas)) && low.uv === undefined, 'and the left on the right, as painted');
  calls.length = 0;
  running().drawRun(renderer, canvas, fistArt(null));
  assert.deepEqual(calls.map((c) => c.tex), ['r2f1', 'r2f1'], 'no stride: the fists\' jab frame, both hands');
});
