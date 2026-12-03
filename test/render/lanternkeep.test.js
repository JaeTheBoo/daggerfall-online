// The street's lantern pool is refilled every frame from the built pixels. A lantern's entry is its pixel's place plus
// its own, and its light's name: none of it moves while the pixel, its lists and its translation stand, so a pixel
// handed as the pool holds it keeps its entries and only the ranges, which flicker, are written. These hold that the
// pool and the ranges are the same with the keeper and without it through every change the host makes - the origin
// moved, a pixel streamed in or out, a list changed in place, the day's lanterns hung and taken down, another light
// written over a pixel's old entries - and that a pixel held is not written.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fillLanternPool, LANTERN_POOL, lanternSlot } from '../../src/world/city/cityLights.js';
import { lightIdOf } from '../../src/render/lightId.js';

const lamp = (x, y, z) => [x, y, z];
const pixel = (px, py, n) => ({ px, py, lights: Array.from({ length: n }, (_, j) => lamp(px + j, 3, py - j)) });
/** One fill with the keeper `keep`, and what the pool then is: each live entry's place and name, and the ranges. */
function fill(keep, pixels, t, pool, ranges, anim, extra = null) {
  const was = LANTERN_POOL.keep;
  LANTERN_POOL.keep = keep;
  try {
    const out = fillLanternPool(pixels, typeof t === 'function' ? t : () => t, pool, ranges, anim, extra);
    return { out, seen: { n: out.n, at: pool.slice(0, out.n).map((e) => [e.x, e.y, e.z, lightIdOf(e)]), ranges: Array.from(out.ranges.subarray(0, out.n)) } };
  } finally { LANTERN_POOL.keep = was; }
}

test('the pool and its ranges are the same with the keeper and without it, through every change the host makes', () => {
  const A = pixel(10, 20, 3), B = pixel(11, 20, 2), C = pixel(12, 20, 4), D = pixel(13, 21, 0);
  const anim = new Float32Array(64);
  const flicker = (f) => { for (let i = 0; i < anim.length; i++) anim[i] = 18 + Math.sin(i * 1.7 + f); };
  const on = { pool: [], ranges: new Float32Array(2) }, off = { pool: [], ranges: new Float32Array(2) };
  const day = [lamp(1, 9, 1), lamp(2, 9, 2)], stage = (p) => (p === B ? day : null);
  const moveT = (p) => [p.px * 100, 0, p.py * 100];
  const wod = { x: -1, y: -1, z: -1 };   // another light of the frame, written after the lanterns (the host's own fills)
  const steps = [
    ['the first fill', [A, B, C, D], [5, 0, 5], null],
    ['again, the lamps flickering', [A, B, C, D], [5, 0, 5], null],
    ['again', [A, B, C, D], [5, 0, 5], null],
    ['the origin moved', [A, B, C, D], [-800, 0, 5], null],
    ['again', [A, B, C, D], [-800, 0, 5], null],
    ['the translation moved up alone', [A, B, C, D], [-800, 7, 5], null],
    ['and north alone', [A, B, C, D], [-800, 7, 6], null],
    ['a pixel streamed out', [A, C, D], [-800, 0, 5], null],
    ['and in again, ahead of the rest', [B, A, C, D], [-800, 0, 5], null],
    ['again', [B, A, C, D], [-800, 0, 5], null],
    ['each pixel its own translation', [B, A, C, D], moveT, null],
    ['again', [B, A, C, D], moveT, null],
    ['the day\'s lanterns hung', [B, A, C, D], moveT, stage],
    ['again', [B, A, C, D], moveT, stage],
    ['a lantern hung in place', [B, A, C, D], moveT, stage, () => day.push(lamp(3, 9, 3))],
    ['one taken down and another hung: the same count', [B, A, C, D], moveT, stage, () => { day.splice(0, 1); day.push(lamp(4, 9, 4)); }],
    ['a pixel\'s own list changed in place, the same count', [B, A, C, D], moveT, stage, () => { A.lights.splice(1, 1); A.lights.push(lamp(99, 3, 99)); }],
    ['one of its lanterns replaced where it stands', [B, A, C, D], moveT, stage, () => { C.lights[2] = lamp(50, 3, 50); }],
    ['a lantern off the end of the own list of the pixel the day lanterns hang on', [B, A, C, D], moveT, stage, () => { B.lights.pop(); }],
    ['the day\'s lanterns taken down', [B, A, C, D], moveT, null],
    ['a pixel lost its lanterns: the fill is shorter, and another light is written where its last pixel stood', [B, A, C, D], moveT, null, () => { C.keep = C.lights; C.lights = []; }],
    ['its lanterns back, the very list', [B, A, C, D], moveT, null, () => { C.lights = C.keep; }],
    ['again', [B, A, C, D], moveT, null],
  ];
  steps.forEach(([label, pixels, t, extra, change], f) => {
    change?.();
    flicker(f);
    const x = fill(true, pixels, t, on.pool, on.ranges, anim, extra), y = fill(false, pixels, t, off.pool, off.ranges, anim, extra);
    on.ranges = x.out.ranges; off.ranges = y.out.ranges;
    assert.deepEqual(x.seen, y.seen, `${f}: ${label}`);
    assert.ok(x.seen.n > 0);
    // the host's other fills write their lights from the lanterns' end, into the same pool
    for (const p of [on.pool, off.pool]) for (let i = x.seen.n; i < x.seen.n + 3; i++) { const e = (p[i] ??= { x: 0, y: 0, z: 0 }); e.x = wod.x; e.y = wod.y; e.z = wod.z; }
  });
});

test('a pixel held is not written: its entries stand, the ranges alone are the frame\'s; a pool of its own keeps its own', () => {
  const A = pixel(1, 1, 3), B = pixel(2, 1, 2), anim = new Float32Array(8).fill(18), pool = [];
  let { out } = fill(true, [A, B], [0, 0, 0], pool, new Float32Array(8), anim);
  const entries = pool.slice(0, 5);
  for (const e of entries) e.x = 12345;   // a mark no fill writes: an entry written again loses it
  anim.fill(22);
  ({ out } = fill(true, [A, B], [0, 0, 0], pool, out.ranges, anim));
  assert.ok(entries.every((e, i) => pool[i] === e && e.x === 12345), 'held: no entry written');
  assert.deepEqual(Array.from(out.ranges.subarray(0, 5)), [22, 22, 22, 22, 22], 'the ranges are this fill\'s');
  ({ out } = fill(false, [A, B], [0, 0, 0], pool, out.ranges, anim));
  assert.ok(pool.slice(0, 5).every((e) => e.x !== 12345), 'without the keeper every entry is written');
  for (const e of entries) e.x = 12345;
  ({ out } = fill(true, [A, B], [0, 0, 1], pool, out.ranges, anim));
  assert.ok(pool.slice(0, 5).every((e) => e.x !== 12345), 'the translation moved: written');
  // another pool is another record: what this pool holds says nothing of it
  const other = [];
  const first = fill(true, [A, B], [0, 0, 1], other, new Float32Array(8), anim);
  assert.equal(first.seen.n, 5);
  assert.deepEqual(first.seen.at.map((r) => r.slice(0, 3)), [...A.lights, ...B.lights].map((l) => [l[0], l[1], l[2] + 1]), 'a new pool is filled whole');
  // each lantern its own flicker slot, held or not
  const slots = new Float32Array(64).map((_, i) => i);
  const a = fill(true, [A, B], [0, 0, 1], pool, out.ranges, slots), b = fill(true, [A, B], [0, 0, 1], pool, a.out.ranges, slots);
  const want = [...A.lights.map((_, j) => (lanternSlot(1, 1) + j) % 64), ...B.lights.map((_, j) => (lanternSlot(2, 1) + j) % 64)];
  assert.deepEqual([a.seen.ranges, b.seen.ranges], [want, want]);
});
