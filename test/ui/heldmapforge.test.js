// The held map's forged pictures (tools/sprite-forge/fpheld.py, specs/HELDMAP.json): our own hands holding the sheet,
// rendered by the first-person forge on the painting's grid, so the paper and the thumbs stand where ui/heldMap.js
// measured them on the painting.
//
//   - the spec reads the painting at its own grid, down to its foot, in the held map's classes
//   - the sheet: the painting's size, edges hard, drawn in blocks of the grid, under all of PAPER, and no hand on it
//   - the hands: a strip of the hold's frames on the grid - its rest, then each hand's stir - each hard-edged, the
//     thumbs on the paper in THUMB_ZONES, the arms run to the foot, and a stir moving its hand, a little
//   - the loader: both pictures or neither, each handler set before its source
//   - the hold: at rest a while, then one hand's stir once at HOLD_FPS, then at rest again; each frame drawn at the
//     grid's size with its texels hard; the thumbs' boxes over every frame
//   - the tables: the sheet held square to the eye, each joint in bounds, the hands ours (never fitted here)
//
// The pictures the tests make are their own: no game data.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readPng } from '../../tools/pngIO.mjs';
import { heldClasses } from '../../tools/sprite-forge/heldClasses.mjs';
import {
  HELD_MAP_SHEET_URL, HELD_MAP_HANDS_URL, HELD_GRID, HAND_FRAME_W, HOLD_FPS, HOLD_CLIPS, HOLD_REST, loadForgedHeldMap,
  ForgedHands, heldMapForgeOn, heldMapHandsUrl, heldMapHandsLook, tellHeldMapHands, dyedPixels, dyedStrip,
} from '../../src/ui/heldMapForge.js';
import { RUN_SETS } from '../../src/combat/runForge.js';
import { fistRecordLook } from '../../src/combat/fistArmour.js';
import { snapForgeFrame } from '../../src/combat/forgeFrames.js';
import { frameToColor32 } from '../../src/combat/fpsWeapon.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';
import { setPref } from '../../src/systems/uiPrefs.js';
import { SPRITE, PAPER, THUMB_ZONES } from '../../src/ui/heldMap.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const specs = join(root, 'tools/sprite-forge/specs');
const json = (name) => JSON.parse(readFileSync(join(specs, name), 'utf8'));
const png = (name) => readPng(readFileSync(join(root, 'public/art', name)));
const spec = json('HELDMAP.json');
const rec = spec.records[0];
const fpheld = readFileSync(join(root, 'tools/sprite-forge/fpheld.py'), 'utf8');
const FORGE_FPS = Number(/\nHOLD_FPS = (\d+)/.exec(fpheld)[1]);
/** The forge's clips, [hand, frames] (fpheld.py HOLD_CLIPS), and so the strip's frames: the rest, then each clip's. */
const FORGE_CLIPS = [.../HOLD_CLIPS = \(([^\n]+)\)\n/.exec(fpheld)[1].matchAll(/\('(\w+)', (\d+)\)/g)].map((m) => [m[1], Number(m[2])]);
const HOLD_FRAMES = 1 + FORGE_CLIPS.reduce((n, [, k]) => n + k, 0);
const sheet = png('held-map-forge-sheet.png'), strip = png('held-map-forge-hands.png');
const ROWS = Math.floor(SPRITE.h / HELD_GRID);
const alpha = (p, x, y) => p.data[(y * p.width + x) * 4 + 3];
/** Is texel (x, y) of a frame drawn - the frame `k` of the strip read on the painting's pixels. */
const handAt = (k, x, y) => alpha(strip, k * HAND_FRAME_W + Math.floor(x / HELD_GRID), Math.floor(y / HELD_GRID)) > 0;
/** The hand's joints and their bounds (tools/sprite-forge/fphand.py JOINTS), and the arm's place's (fpheld.py PLACE). */
const bounds = (text, start) => Object.fromEntries(
  [...text.split(start)[1].split('\n)')[0].matchAll(/\('(\w+)', [\d.]+, \(([-\d.]+), ([-\d.]+)\)/g)]
    .map((m) => [m[1], [Number(m[2]), Number(m[3])]]));
const JOINTS = { ...bounds(fpheld, 'PLACE = ('), ...bounds(readFileSync(join(root, 'tools/sprite-forge/fphand.py'), 'utf8'), 'JOINTS = (') };
const box = (z) => [Math.floor(z.x0 * SPRITE.w), Math.floor(z.y0 * SPRITE.h), Math.ceil(z.x1 * SPRITE.w), Math.ceil(z.y1 * SPRITE.h)];

test('HELD0: the spec reads the painting at its own grid, down to its lowest drawn row, as the held map\'s classes; the game\'s grid and hold are the forge\'s', () => {
  assert.equal(rec.picture, 'public/art/held-map.png');
  assert.equal(rec.classes, 'held');
  assert.ok(rec.foot, 'the arms the painting cuts at its foot may run on past it');
  assert.equal(rec.grid, HELD_GRID);
  const painting = png('held-map.png');
  assert.deepEqual([painting.width, painting.height], [SPRITE.w, SPRITE.h]);
  let foot = 0;   // the native rows down to the painting's lowest drawn block
  for (let y = 0; y * HELD_GRID + (HELD_GRID >> 1) < painting.height; y++) {
    for (let x = 0; x * HELD_GRID + (HELD_GRID >> 1) < painting.width; x++) {
      if (alpha(painting, x * HELD_GRID + (HELD_GRID >> 1), y * HELD_GRID + (HELD_GRID >> 1)) >= 128) foot = y + 1;
    }
  }
  assert.deepEqual(rec.canvas, [HAND_FRAME_W, foot]);
  assert.equal(HAND_FRAME_W, Math.floor(SPRITE.w / HELD_GRID));
  assert.ok(rec.screen[1] + ROWS <= 200, 'the painting\'s whole height lies on the forge\'s screen');
  assert.equal(HOLD_FPS, FORGE_FPS, 'the game shows the hold as fast as the forge made it');
  let first = 1;   // the game's clips are the forge's, in its order, after the rest
  assert.deepEqual(HOLD_CLIPS, FORGE_CLIPS.map(([, n]) => { const c = [first, n]; first += n; return c; }));
  assert.deepEqual(FORGE_CLIPS.map(([hand]) => hand), ['left', 'right']);
  assert.ok(HOLD_REST[0] >= 4 && HOLD_REST[1] > HOLD_REST[0], 'the hands rest a while between stirs');
});

test('HELD1: the classes - a dark, dull piece reaching the foot is a glove; the burnt rim and a stain are parchment', () => {
  const w = 6, h = 6, img = { width: w, height: h, data: new Uint8Array(w * h * 4) };
  const set = (x, y, rgb) => img.data.set([...rgb, 255], (y * w + x) * 4);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) set(x, y, [206, 168, 115]);   // cream
  for (let y = 2; y < h; y++) set(0, y, [75, 59, 37]);   // an olive glove up from the foot
  set(4, 1, [150, 80, 20]);   // the rim: dark but saturated
  set(3, 3, [70, 60, 40]);    // a dull stain, alone on the sheet
  const c = heldClasses(img);
  assert.deepEqual([c[5 * w], c[2 * w], c[w + 4], c[3 * w + 3], c[0]], [6, 6, 7, 7, 7]);
});

test('HELD2: the sheet is the painting\'s size, hard-edged, in blocks of the grid, under all of PAPER and with no hand on it', () => {
  assert.deepEqual([sheet.width, sheet.height], [SPRITE.w, SPRITE.h]);
  for (let i = 3; i < sheet.data.length; i += 4) assert.ok(sheet.data[i] === 0 || sheet.data[i] === 255, `alpha ${sheet.data[i]}`);
  for (let y = 0; y < sheet.height; y += 7) {
    for (let x = 0; x < HAND_FRAME_W * HELD_GRID; x += 5) {
      const i = (y * sheet.width + x) * 4, j = ((y - (y % HELD_GRID)) * sheet.width + (x - (x % HELD_GRID))) * 4;
      assert.deepEqual([...sheet.data.subarray(i, i + 4)], [...sheet.data.subarray(j, j + 4)], `${x},${y} is its block's`);
    }
  }
  const [px0, py0, px1, py1] = box(PAPER);
  for (let y = py0; y < py1; y++) for (let x = px0; x < px1; x++) assert.equal(alpha(sheet, x, y), 255, `the sheet at ${x},${y}`);
  let foot = 0;
  for (let x = 0; x < SPRITE.w; x++) if (alpha(sheet, x, SPRITE.h - 1)) foot++;
  assert.equal(foot, 0, 'no arm on the sheet: the hands are drawn over it');
});

test('HELD3: the hands - a strip of the hold\'s frames on the grid; in each the thumbs lie on the paper in their zones and the arms run to the foot; a stir moves its hand, a little', () => {
  assert.deepEqual([strip.width, strip.height], [HAND_FRAME_W * HOLD_FRAMES, ROWS]);
  for (let i = 3; i < strip.data.length; i += 4) assert.ok(strip.data[i] === 0 || strip.data[i] === 255, `alpha ${strip.data[i]}`);
  const [px0, py0, px1, py1] = box(PAPER);
  for (let k = 0; k < HOLD_FRAMES; k++) {
    for (const z of THUMB_ZONES) {
      const [x0, y0, x1, y1] = box(z);
      let thumb = 0;
      for (let y = Math.max(y0, py0); y < Math.min(y1, py1); y += HELD_GRID) {
        for (let x = Math.max(x0, px0); x < Math.min(x1, px1); x += HELD_GRID) if (handAt(k, x, y)) thumb++;
      }
      assert.ok(thumb > 5, `frame ${k}: the ${z.side} thumb on the paper in its zone (${thumb} texels)`);
    }
    for (const half of [0, 1]) {
      let foot = 0;
      for (let x = half * (HAND_FRAME_W >> 1); x < (half + 1) * (HAND_FRAME_W >> 1); x++) if (alpha(strip, k * HAND_FRAME_W + x, ROWS - 1)) foot++;
      assert.ok(foot > 3, `frame ${k}: an arm runs off the foot (${foot})`);
    }
  }
  const differs = (a, b) => {
    let n = 0;
    for (let y = 0; y < ROWS; y++) {
      for (let x = 0; x < HAND_FRAME_W; x++) {
        const i = (y * strip.width + a * HAND_FRAME_W + x) * 4, j = (y * strip.width + b * HAND_FRAME_W + x) * 4;
        if (strip.data[i + 3] !== strip.data[j + 3]) n++;
      }
    }
    return n;
  };
  for (const [first, n] of HOLD_CLIPS) {
    const most = Math.max(...Array.from({ length: n }, (_, i) => differs(0, first + i)));
    assert.ok(most > 3 && most < 400, `a stir moves its hand, a little (${most} texels at its farthest from the rest)`);
  }
});

test('HELD4: the loader wears both pictures once both land, never one that failed; each handler before its source', () => {
  const made = [];
  const make = () => {
    const p = { order: [] };
    for (const k of ['onload', 'onerror', 'src']) {
      let v;
      Object.defineProperty(p, k, { get: () => v, set: (x) => { v = x; p.order.push(k); } });
    }
    made.push(p);
    return p;
  };
  const worn = [];
  const [a, b] = loadForgedHeldMap((...pics) => worn.push(pics), make);
  assert.deepEqual([a.src, b.src], [HELD_MAP_SHEET_URL, HELD_MAP_HANDS_URL]);
  for (const p of made) assert.deepEqual(p.order, ['onload', 'onerror', 'src']);
  b.onload();
  assert.equal(worn.length, 0, 'one landed');
  a.onload();
  assert.deepEqual(worn, [[a, b]], 'both landed: worn, the sheet first');
  const failed = [];
  const [c, d] = loadForgedHeldMap((...pics) => failed.push(pics), make);
  c.onerror();
  c.onload?.();
  d.onload();
  assert.equal(failed.length, 0, 'one failed: never worn');
  assert.deepEqual(loadForgedHeldMap(() => assert.fail('no loaders'), () => null), [null, null]);
});

test('HELD4b: the forged pictures only with the forge\'s art on, and never over the player\'s own painting of the held map (mutants: the switch unread; the forge over the player\'s painting)', () => {
  assert.equal(heldMapForgeOn({ on: () => true, own: () => false }), true);
  assert.equal(heldMapForgeOn({ on: () => false, own: () => false }), false, 'the forge\'s art off: the painting');
  assert.equal(heldMapForgeOn({ on: () => true, own: () => true }), false, 'the player\'s own painting');
  assert.equal(heldMapForgeOn(), true, 'by default: on, with no painting of the player\'s');
  setPref('forgeArt', false);
  try {
    assert.equal(heldMapForgeOn(), false, 'the switch read');
  } finally {
    setPref('forgeArt', true);
  }
  const map = readFileSync(join(root, 'src/ui/heldMap.js'), 'utf8');
  assert.match(map, /const forged = heldMapForgeOn\(\) \? loadForgedHeldMap\(/, 'the window asks before it loads them');
});

test('HELD5: the hold - at rest a while, then one hand\'s stir once at HOLD_FPS, then at rest; drawn at the grid\'s size with its texels hard; the thumbs\' boxes over every frame', () => {
  const calls = [];
  const ctx = {
    set imageSmoothingEnabled(v) { calls.push(['smooth', v]); },
    clearRect: (...a) => calls.push(['clear', ...a]),
    drawImage: (...a) => calls.push(['draw', ...a.slice(1)]),
  };
  const frames = 1 + HOLD_CLIPS.reduce((n, [, k]) => n + k, 0);
  const img = { naturalWidth: HAND_FRAME_W * frames, naturalHeight: ROWS };
  const canvas = { getContext: () => ctx };
  const rolls = [0, 0.99, 0.5, 0];   // the first rest at its shortest, the right hand's stir, a middling rest...
  const hands = new ForgedHands(img, canvas, SPRITE.w, SPRITE.h, () => rolls.shift() ?? 0);
  assert.deepEqual([canvas.width, canvas.height, hands.frames, hands.frame], [SPRITE.w, SPRITE.h, frames, 0]);
  assert.deepEqual(calls.slice(-3), [['clear', 0, 0, SPRITE.w, SPRITE.h], ['smooth', false],
    ['draw', 0, 0, HAND_FRAME_W, ROWS, 0, 0, HAND_FRAME_W * HELD_GRID, ROWS * HELD_GRID]]);
  calls.length = 0;
  while (hands.t + 0.25 < HOLD_REST[0]) assert.equal(hands.tick(0.25), 0, 'at rest');
  assert.equal(calls.length, 0, 'at rest: nothing drawn again');
  const [first, n] = HOLD_CLIPS[1];
  hands.tick(0.5);
  assert.equal(hands.frame, first, 'its time come: the right hand stirs');
  assert.deepEqual(calls.at(-1), ['draw', first * HAND_FRAME_W, 0, HAND_FRAME_W, ROWS, 0, 0, HAND_FRAME_W * HELD_GRID, ROWS * HELD_GRID]);
  const seen = [hands.frame];
  for (let i = 0; i < n + 2; i++) seen.push(hands.tick(1 / HOLD_FPS));
  assert.deepEqual(seen.slice(0, n), Array.from({ length: n }, (_, i) => first + i), 'its frames once, in order');
  assert.equal(seen.at(-1), 0, 'and at rest again');
  const restUntil = hands.next - hands.t;
  assert.ok(restUntil >= HOLD_REST[0] && restUntil <= HOLD_REST[1], `a rest before the next stir (${restUntil.toFixed(1)} s)`);
  // the boxes: every frame drawn onto one canvas, then each zone read off it
  const drawn = [], read = [];
  const off = { getContext: () => ({ ...ctx, clearRect: () => {}, drawImage: (s, sx) => drawn.push(sx), getImageData: (x, y, w, h) => { read.push([x, y, w, h]); return { data: new Uint8Array(w * h * 4) }; } }) };
  const got = hands.boxes(THUMB_ZONES, (data, zw, zh, x0, y0, sw, sh) => ({ zw, zh, x0, y0, sw, sh }), () => off);
  assert.deepEqual(drawn, Array.from({ length: frames }, (_, k) => k * HAND_FRAME_W), 'every frame of the hold');
  assert.equal(got.length, THUMB_ZONES.length);
  assert.deepEqual(read[0].slice(0, 2), [Math.floor(THUMB_ZONES[0].x0 * SPRITE.w), Math.floor(THUMB_ZONES[0].y0 * SPRITE.h)]);
  assert.equal(hands.frame, 0, 'the frame shown is kept');
  assert.equal(hands.boxes(THUMB_ZONES, () => assert.fail('no canvas'), () => null), null);
  assert.equal(new ForgedHands(img, {}, SPRITE.w, SPRITE.h).draw(0), false, 'no 2D context: nothing drawn');
});

test('HELD6: the tables - the sheet held square to the eye, each joint in bounds; the hands are ours, their size and colours never fitted here', () => {
  const fit = json('HELDMAP-fit.json'), key = json('HELDMAP-keys.json');
  assert.deepEqual(Object.keys(fit), ['0:0']);
  const p = fit['0:0'];
  assert.deepEqual(Object.keys(p).sort(), ['base', 'depth', 'roll', 'tip', ...Object.keys(JOINTS)].sort());
  for (const [n, [lo, hi]] of Object.entries(JOINTS)) assert.ok(p[n] >= lo && p[n] <= hi, `${n} ${p[n]}`);
  assert.equal(p.roll, key['0:0'].roll, 'the key holds its turn');
  assert.ok(key['0:0'].hold.includes('roll'));
  const shape = json('HELDMAP-shape.json');
  for (const k of ['hand', 'arm_r', 'cuff', 'thumb', 'fingers']) assert.ok(!(k in shape), `the hands' ${k} is the climbing hands'`);
  const grade = json('HELDMAP-grade.json');
  assert.ok(grade.parchment && !grade.linen && !grade.gauntlet, 'the parchment graded onto the painting, the hands in their own colours');
});

// ---- the hands in the gauntlets worn (tools/sprite-forge/fpheld.py --sets)

const iron = { hand: 'Iron', foot: null, handMaterial: ARMOR_MATERIAL.Iron, footMaterial: null };
const rgbAt = (i) => (i < 64 ? [i * 3, i * 2, i] : [i, i, i]);
const palette = { getRed: (i) => rgbAt(i)[0], getGreen: (i) => rgbAt(i)[1], getBlue: (i) => rgbAt(i)[2], get: (i) => ({ r: rgbAt(i)[0], g: rgbAt(i)[1], b: rgbAt(i)[2] }) };

test('HELD-SETS every set the fists wear holds the sheet: its hold the bare one\'s size, its texels hard, each frame\'s thumbs on the paper', () => {
  assert.equal(heldMapHandsUrl(null), HELD_MAP_HANDS_URL);
  assert.ok(heldMapHandsUrl('Iron').endsWith('art/held-map-forge-hands-Iron.png'));
  const [px0, py0, px1, py1] = box(PAPER);
  for (const set of RUN_SETS) {
    const worn = png(`held-map-forge-hands-${set}.png`);
    assert.deepEqual([worn.width, worn.height], [strip.width, strip.height], set);
    for (let i = 3; i < worn.data.length; i += 4) assert.ok(worn.data[i] === 0 || worn.data[i] === 255, `${set}: alpha ${worn.data[i]}`);
    for (let k = 0; k < HOLD_FRAMES; k++) {
      for (const z of THUMB_ZONES) {
        const [x0, y0, x1, y1] = box(z);
        let thumb = 0;
        for (let y = Math.max(y0, py0); y < Math.min(y1, py1); y += HELD_GRID) {
          for (let x = Math.max(x0, px0); x < Math.min(x1, px1); x += HELD_GRID) {
            thumb += alpha(worn, k * HAND_FRAME_W + Math.floor(x / HELD_GRID), Math.floor(y / HELD_GRID)) ? 1 : 0;
          }
        }
        assert.ok(thumb > 5, `${set} frame ${k}: the ${z.side} thumb on the paper in its zone (${thumb} texels)`);
      }
    }
  }
});

test('HELD-SETS the hands\' look: the gauntlets the rig told, with a palette to dye them in; else nothing to wear', () => {
  const look = fistRecordLook(iron, 0);
  assert.deepEqual(heldMapHandsLook({ armour: iron, palette }), { look, palette });
  assert.deepEqual(heldMapHandsLook({ armour: iron, palette: null }), {}, 'no palette: the bare hold');
  assert.deepEqual(heldMapHandsLook({ armour: { hand: null, foot: 'Iron', handMaterial: null, footMaterial: ARMOR_MATERIAL.Iron }, palette }), {}, 'boots alone');
  tellHeldMapHands({ armour: iron, palette });
  try {
    assert.deepEqual(heldMapHandsLook(), { look, palette }, 'as the rig last told');
  } finally {
    tellHeldMapHands();
  }
  assert.deepEqual(heldMapHandsLook(), {}, 'told nothing worn');
  const map = readFileSync(join(root, 'src/ui/heldMap.js'), 'utf8');
  assert.match(map, /const worn = heldMapHandsLook\(this\.deps\.hands\?\.\(\)\);/, 'the window reads them as it builds');
  assert.match(map, /this\._inkAgain\(\);\n\s*\}, undefined, worn\) : null;/, 'and hands them to the loader');
  const rig = readFileSync(join(root, 'src/combat/weapon/weaponRig.js'), 'utf8');
  assert.match(rig, /tellHeldMapHands\(\{ armour: fistArmourOf\(entity\?\.equip\?\.slots\), palette \}\);/, 'the rig tells them once a frame');
});

/** Image loaders that record what they were asked, and the frames a test lands or fails by hand. */
const loaders = () => {
  const made = [];
  const make = () => {
    const p = { asked: [], width: 3, height: 1 };
    let src;
    Object.defineProperty(p, 'src', { get: () => src, set: (x) => { src = x; p.asked.push(x); } });
    made.push(p);
    return p;
  };
  return { made, make };
};

test('HELD-SETS the loader wears the set\'s hold dyed, else the bare hold whole: a set that will not load or cannot be dyed, or no palette', () => {
  const look = fistRecordLook(iron, 0);
  const painted = [];
  const paint = (img, pal, dye) => { painted.push([img, pal, dye]); return { canvas: true, img }; };
  let { make } = loaders();
  const worn = [];
  const [a, b] = loadForgedHeldMap((...pics) => worn.push(pics), make, { look, palette, paint });
  assert.equal(b.src, heldMapHandsUrl('Iron'), 'the set\'s hold asked');
  b.onload();
  a.onload();
  assert.deepEqual(painted, [[b, palette, look.dye]], 'dyed by the gauntlets');
  assert.deepEqual(worn, [[a, { canvas: true, img: b }]], 'the dyed hold worn');
  ({ make } = loaders());
  const gone = [];
  const [c, d] = loadForgedHeldMap((...pics) => gone.push(pics), make, { look, palette, paint });
  d.onerror();
  assert.deepEqual(d.asked, [heldMapHandsUrl('Iron'), HELD_MAP_HANDS_URL], 'the set\'s will not load: the bare hold asked');
  d.onload();
  c.onload();
  assert.deepEqual(gone, [[c, d]], 'the bare hold worn as it is, never dyed');
  ({ make } = loaders());
  const blind = [];
  const [e, f] = loadForgedHeldMap((...pics) => blind.push(pics), make, { look, palette, paint: () => null });
  f.onload();
  assert.equal(f.src, HELD_MAP_HANDS_URL, 'no 2D context to dye in: the bare hold');
  f.onload();
  e.onload();
  assert.deepEqual(blind, [[e, f]]);
  ({ make } = loaders());
  const [, h] = loadForgedHeldMap(() => {}, make, { look, palette: null, paint });
  assert.equal(h.src, HELD_MAP_HANDS_URL, 'no palette: the bare hold from the first');
  ({ make } = loaders());
  const [, j] = loadForgedHeldMap(() => {}, make);
  assert.equal(j.src, HELD_MAP_HANDS_URL, 'no gauntlets: the bare hold');
});

test('HELD-SETS only the set\'s hold is snapped and dyed, as the fists\' gauntlets are', () => {
  const look = fistRecordLook(iron, 0);
  const worn = png('held-map-forge-hands-Iron.png');
  const pic = { width: HAND_FRAME_W, height: worn.height, data: new Uint8ClampedArray(HAND_FRAME_W * worn.height * 4) };
  for (let y = 0; y < worn.height; y++) pic.data.set(worn.data.subarray(y * worn.width * 4, (y * worn.width + HAND_FRAME_W) * 4), y * HAND_FRAME_W * 4);
  const want = new Uint8ClampedArray(frameToColor32(snapForgeFrame(pic, palette), palette, look.dye).colors.buffer);
  assert.deepEqual(dyedPixels(pic, palette, look.dye), want, 'the gauntlets\' dye');
  assert.notDeepEqual(dyedPixels(pic, palette, look.dye), dyedPixels(pic, palette, null), 'and the dye shows');
  // the canvas round trip: drawn, read, dyed and written back
  const ctx = { data: null, drawImage: (img) => { ctx.data = new Uint8ClampedArray(img.data); },
    getImageData: () => ({ data: ctx.data }), putImageData: (px) => { ctx.out = px.data; } };
  const canvas = dyedStrip(pic, palette, look.dye, () => ({ getContext: () => ctx }));
  assert.deepEqual([canvas.width, canvas.height], [pic.width, pic.height]);
  assert.deepEqual(ctx.out, want);
  assert.equal(dyedStrip(pic, palette, look.dye, () => ({ getContext: () => null })), null, 'no 2D context: none');
  const tainted = { ...ctx, getImageData: () => { throw new Error('tainted'); } };
  assert.equal(dyedStrip(pic, palette, look.dye, () => ({ getContext: () => tainted })), null, 'a picture it may not read: none');
});
