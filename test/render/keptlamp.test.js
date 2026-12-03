// A lit room's lamp through its window is one light of the near block, and all of its record but its colour and its
// mask's layer is the tile's own: the glass, the lamp behind it, the box of its reach. The record is kept with the
// tile's cell and written again as it stood, the colour by the frame's lamp and fade. These hold that the frame is the
// same with the keeper and without it, byte for byte - walking, the lamp flickering, a mask replaced, a mask moved to
// another layer, the origin moved - and that the keeper does write kept records.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WindowLightPass, WL_MAX_LIGHTS } from '../../src/render/windowLight.js';
import { perspective, lookAt } from '../../src/world/mat4.js';
import { fakeGl, crossMask, highAt, frontMesh, place, town, rng } from '../lightReachRig.mjs';

const PROJ = perspective(1.1, 16 / 9, 0.1, 500);
const viewAt = (eye, dir) => lookAt(eye, [eye[0] + dir[0], eye[1] + dir[1], eye[2] + dir[2]], [0, 1, 0]);
const stage = (keep) => {
  const pass = new WindowLightPass(fakeGl(), { activeTexture: () => {} });
  pass.addMask('m', crossMask());
  pass.addMask('f', crossMask(64, highAt));
  pass.keepNear = keep;
  return pass;
};
/** One street frame of `T`, and everything it made. */
function frame(pass, T, eye, dir, now, lamp = [1, 0.8, 0.5]) {
  for (const { mesh, m } of T) pass.note(mesh, m, null, 'street', now);
  pass.frame({ kind: 'street', eye, view: viewAt(eye, dir), proj: PROJ, now, lamp, glass: () => 'window' });
  return {
    near: Array.from(pass.data.subarray(0, pass.count * 28)), boxes: Array.from(pass.boxes.subarray(0, pass.count * 12)), count: pass.count,
    far: Array.from(pass.farData), farCount: pass.farCount, cuts: [pass._cuts.street, pass._cutFar], cells: pass.space.total,
  };
}
/** A town under two pictures, some fronts under the high glass. */
const mixed = () => town(5, 14).map((x, i) => (i % 3 ? x : { mesh: MESH_F, m: x.m }));
const MESH_F = frontMesh(8, 2, 2.5, 2.5, 'f');

test('walking a town with a flickering lamp, the frame is the same with the keeper and without it, and the keeper writes kept records', () => {
  const T = mixed(), on = stage(true), off = stage(false), R = rng(5);
  let kept = 0, lights = 0;
  for (let f = 0; f < 80; f++) {
    const eye = f < 30 ? [2, 1.7, 120 - 3 * f] : f < 55 ? [2 + 2 * (f - 30), 1.7, 30] : [52, 1.7, 30];   // down a street, across, then still
    const a = 0.17 * f, lamp = [0.9 + 0.1 * R(), 0.7 + 0.1 * R(), 0.5];
    const x = frame(on, T, eye, [Math.sin(a), 0, -Math.cos(a)], 1000 + 16 * f, lamp), y = frame(off, T, eye, [Math.sin(a), 0, -Math.cos(a)], 1000 + 16 * f, lamp);
    assert.deepEqual(x, y, `frame ${f}`);
    assert.equal(off.stats.kept, 0, 'without the keeper every record is made');
    kept += on.stats.kept; lights += on.count;
    if (f >= 60) assert.ok(on.count - on.stats.kept <= 3, `frame ${f}: standing, the lights written are kept ones but for a tile the easing cut has just reached (${on.stats.kept} of ${on.count})`);
  }
  assert.ok(lights > 40 * 64 && kept > 0.8 * lights, `most lights are kept ones (${kept} of ${lights})`);
});

test('a mask replaced, a mask moved to another layer and the origin moved: the kept records follow, the frames stay the same', () => {
  const T = mixed(), on = stage(true), off = stage(false);
  let eye = [2, 1.7, 40];
  const both = (f, label, list = T) => {
    const x = frame(on, list, eye, [0, 0, -1], 1000 + 16 * f), y = frame(off, list, eye, [0, 0, -1], 1000 + 16 * f);
    assert.deepEqual(x, y, `${label}, frame ${f}`);
    assert.ok(x.count > 0, 'lights stand');
    return x;
  };
  for (let f = 0; f < 6; f++) both(f, 'before');
  assert.ok(on.stats.kept > 0);
  // the picture's glass changes: another mask under the same key
  const before = both(6, 'before').near;
  for (const p of [on, off]) { p.dropMask('m'); p.addMask('m', crossMask(64, highAt)); }
  const swapped = both(7, 'a mask replaced');
  assert.notDeepEqual(swapped.near, before, 'the new glass makes other lights');
  assert.ok(on.stats.kept < on.count, 'its tiles are made again, not written as kept');
  for (let f = 8; f < 11; f++) both(f, 'a mask replaced');
  assert.ok(on.stats.kept > 0 && on.count - on.stats.kept <= 3, 'and kept again');
  // a mask loses its layer and takes another: the kept records carry the layer it is on now
  for (const p of [on, off]) { const k = p.masks.get('f'); p._holder[k.layer] = null; k.layer = -1; p._layers += 3; }
  const moved = both(11, 'a mask on another layer');
  assert.ok(moved.near.some((v, i) => i % 28 === 23 && v >= 5), 'the layer word follows the mask');
  assert.ok(on.count - on.stats.kept <= 3, 'with the records still kept ones');
  // the origin moves
  const by = [-2048, 0, 1024];
  on.shift(by); off.shift(by);
  const list = T.map(({ mesh, m }) => { const k = Float32Array.from(m); k[12] += by[0]; k[13] += by[1]; k[14] += by[2]; return { mesh, m: k }; });
  eye = [eye[0] + by[0], eye[1] + by[1], eye[2] + by[2]];
  both(12, 'the origin moved', list);
  assert.equal(on.stats.kept, 0, 'no record made before the move is written after it');
  for (let f = 13; f < 16; f++) both(f, 'the origin moved', list);
  assert.ok(on.stats.kept > 0 && on.count - on.stats.kept <= 3, 'and kept again');
});

test('a tile with no glass on its share is known as one: it is asked once, and lights nothing with the keeper or without', () => {
  // a front whose first and last tiles the mesh covers in part, under the high glass: some shares hold no glass
  const T = [];
  for (let i = 0; i < 40; i++) T.push({ mesh: MESH_F, m: place(-60 + 3 * i, 0, -20 - (i % 5), 0.3 * (i % 7)) });
  const on = stage(true), off = stage(false);
  let asked = 0;
  const ap = on._aperture.bind(on);
  on._aperture = (c, clip, o) => { asked++; return ap(c, clip, o); };
  for (let f = 0; f < 8; f++) {
    asked = 0;
    assert.deepEqual(frame(on, T, [0, 1.7, 10], [0, 0, -1], 1000 + 16 * f), frame(off, T, [0, 1.7, 10], [0, 0, -1], 1000 + 16 * f), `frame ${f}`);
  }
  assert.equal(asked, 0, 'a still frame asks no tile for its glass again');
  assert.ok(on.count > 0 && on.count <= WL_MAX_LIGHTS);
});
