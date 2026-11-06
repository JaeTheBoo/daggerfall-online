// The held map's forged pictures (tools/sprite-forge/fpheld.py, specs/HELDMAP.json): our own hands holding the sheet,
// rendered by the first-person forge on the painting's grid and at its size, so the paper and the thumbs stand where
// ui/heldMap.js measured them on the painting.
//
//   - the spec reads the painting at its own grid, down to its foot, in the held map's classes
//   - each picture: the painting's size, edges hard, drawn in blocks of the grid
//   - the hands' layer: the hands alone, the whole picture's own pixels where it draws
//   - the paper: the sheet under all of PAPER, the thumbs reaching onto it in THUMB_ZONES; the arms run to the foot
//   - the loader: both pictures or neither, each handler set before its source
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
import { HELD_MAP_FORGE_URL, HELD_MAP_HANDS_URL, loadForgedHeldMap } from '../../src/ui/heldMapForge.js';
import { SPRITE, PAPER, THUMB_ZONES } from '../../src/ui/heldMap.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const specs = join(root, 'tools/sprite-forge/specs');
const json = (name) => JSON.parse(readFileSync(join(specs, name), 'utf8'));
const png = (name) => readPng(readFileSync(join(root, 'public/art', name)));
const spec = json('HELDMAP.json');
const rec = spec.records[0];
const GRID = rec.grid;
const whole = png('held-map-forge.png'), hands = png('held-map-forge-hands.png');
const alpha = (p, x, y) => p.data[(y * p.width + x) * 4 + 3];
/** The hand's joints and their bounds (tools/sprite-forge/fphand.py JOINTS), and the arm's place's (fpheld.py PLACE). */
const bounds = (file, start) => Object.fromEntries(
  [...readFileSync(join(root, 'tools/sprite-forge', file), 'utf8').split(start)[1].split('\n)')[0]
    .matchAll(/\('(\w+)', [\d.]+, \(([-\d.]+), ([-\d.]+)\)/g)].map((m) => [m[1], [Number(m[2]), Number(m[3])]]));
const JOINTS = { ...bounds('fpheld.py', 'PLACE = ('), ...bounds('fphand.py', 'JOINTS = (') };

test('HELD0: the spec reads the painting at its own grid, down to its lowest drawn row, as the held map\'s classes', () => {
  assert.equal(rec.picture, 'public/art/held-map.png');
  assert.equal(rec.classes, 'held');
  assert.ok(rec.foot, 'the arms the painting cuts at its foot may run on past it');
  const painting = png('held-map.png');
  assert.deepEqual([painting.width, painting.height], [SPRITE.w, SPRITE.h]);
  let foot = 0;   // the native rows down to the painting's lowest drawn block
  for (let y = 0; y * GRID + (GRID >> 1) < painting.height; y++) {
    for (let x = 0; x * GRID + (GRID >> 1) < painting.width; x++) {
      if (alpha(painting, x * GRID + (GRID >> 1), y * GRID + (GRID >> 1)) >= 128) foot = y + 1;
    }
  }
  assert.deepEqual(rec.canvas, [Math.floor(SPRITE.w / GRID), foot]);
  assert.ok(rec.screen[1] + Math.floor(SPRITE.h / GRID) <= 200, 'the painting\'s whole height lies on the forge\'s screen');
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

test('HELD2: each picture is the painting\'s size, edges hard, drawn in blocks of its grid; the hands are the whole picture\'s own pixels', () => {
  for (const p of [whole, hands]) {
    assert.deepEqual([p.width, p.height], [SPRITE.w, SPRITE.h]);
    for (let i = 3; i < p.data.length; i += 4) assert.ok(p.data[i] === 0 || p.data[i] === 255, `alpha ${p.data[i]}`);
    for (let y = 0; y < p.height; y += 7) {
      for (let x = 0; x < p.width - GRID; x += 5) {
        const i = (y * p.width + x) * 4, j = ((y - (y % GRID)) * p.width + (x - (x % GRID))) * 4;
        assert.deepEqual([...p.data.subarray(i, i + 4)], [...p.data.subarray(j, j + 4)], `${x},${y} is its block's`);
      }
    }
  }
  let drawn = 0;
  for (let i = 0; i < hands.data.length; i += 4) {
    if (!hands.data[i + 3]) continue;
    drawn++;
    assert.deepEqual([...hands.data.subarray(i, i + 4)], [...whole.data.subarray(i, i + 4)], `texel ${i / 4}`);
  }
  assert.ok(drawn > 50000, `the hands draw (${drawn})`);
});

test('HELD3: the sheet lies under all of PAPER, the thumbs reach onto it in each zone, and the arms run to the foot', () => {
  const box = (z) => [Math.floor(z.x0 * SPRITE.w), Math.floor(z.y0 * SPRITE.h), Math.ceil(z.x1 * SPRITE.w), Math.ceil(z.y1 * SPRITE.h)];
  const [px0, py0, px1, py1] = box(PAPER);
  let over = 0, n = 0;
  for (let y = py0; y < py1; y++) {
    for (let x = px0; x < px1; x++) {
      assert.equal(alpha(whole, x, y), 255, `the sheet at ${x},${y}`);
      n++;
      if (alpha(hands, x, y)) over++;
    }
  }
  assert.ok(over > 0 && over < 0.05 * n, `the thumbs, and only they, lie on the paper (${over} of ${n})`);
  for (const z of THUMB_ZONES) {
    const [x0, y0, x1, y1] = box(z);
    let thumb = 0;
    for (let y = Math.max(y0, py0); y < Math.min(y1, py1); y++) {
      for (let x = Math.max(x0, px0); x < Math.min(x1, px1); x++) if (alpha(hands, x, y)) thumb++;
    }
    assert.ok(thumb > 200, `the ${z.side} thumb on the paper in its zone (${thumb})`);
  }
  for (const [from, to] of [[0, SPRITE.w / 2], [SPRITE.w / 2, SPRITE.w]]) {
    let foot = 0;
    for (let x = from; x < to; x++) if (alpha(whole, x, SPRITE.h - 1)) foot++;
    assert.ok(foot > 20, `an arm runs off the foot (${foot})`);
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
  assert.deepEqual([a.src, b.src], [HELD_MAP_FORGE_URL, HELD_MAP_HANDS_URL]);
  for (const p of made) assert.deepEqual(p.order, ['onload', 'onerror', 'src']);
  b.onload();
  assert.equal(worn.length, 0, 'one landed');
  a.onload();
  assert.deepEqual(worn, [[a, b]], 'both landed: worn, the whole picture first');
  const failed = [];
  const [c, d] = loadForgedHeldMap((...pics) => failed.push(pics), make);
  c.onerror();
  c.onload?.();
  d.onload();
  assert.equal(failed.length, 0, 'one failed: never worn');
  assert.deepEqual(loadForgedHeldMap(() => assert.fail('no loaders'), () => null), [null, null]);
});

test('HELD5: the tables - the sheet held square to the eye, each joint in bounds; the hands are ours, their size and colours never fitted here', () => {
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
