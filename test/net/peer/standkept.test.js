// A walker in an Eye Of The Beholder set is stood every frame: its sprite's offset and size asked, its batch and a
// dozen fields written. While it stands as the same answer on the same upload at the same grow and form, all of that
// is what it was the frame before, so only its place is written. These hold that the layer's figures are the same
// with the keeper and without it through standing, walking, a turn of the eye, a drawn weapon, a new look and a
// walker that left and came back, and for a rider, whose answer is new every frame.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createPeerWalkers, createPeerRiders, createEotbArt, STAND_KEPT } from '../../../src/net/peer/peerRiders.js';

function rig() {
  const renderer = { uploadTexture() {}, createBillboardBatch: (archive, record, size) => ({ archive, record, size, origin: null, bounds: [0, 0, 0, 1] }), destroyBillboardBatch() {} };
  return createEotbArt({ renderer, urlFor: (k) => `u:${k}`, decode: async () => ({ width: 50, height: 110, colors: new Uint32Array(50 * 110) }) });
}
const settle = () => new Promise((r) => setTimeout(r, 5));
const toScene = (p) => [p.x, p.y, p.z];
const pose = (o = {}) => ({ x: 4, y: 0, z: 9, yaw: 0, pitch: 0, mv: 0, wd: 0, an: 0, sr: 0, cn: 0, ar: 0, ...o });
/** What a layer stands: each batch's picture, size, place and bound, and each id's height. */
const see = (layer, ids) => ({
  batches: layer.batches().map((b) => ({ archive: b.archive, record: b.record, size: { ...b.size }, origin: [...b.origin], bound: b.bounds?.[3], noShadow: !!b.noShadow })),
  heights: ids.map((id) => layer.heightOf(id)),
});
async function both(make, steps, ids) {
  const on = make(), off = make();
  for (const [label, peers, opts] of steps) {
    for (const [layer, keep] of [[on, true], [off, false]]) {
      const was = STAND_KEPT.on;
      STAND_KEPT.on = keep;
      try { layer.sync(peers, toScene, opts); } finally { STAND_KEPT.on = was; }
    }
    await settle();
    assert.deepEqual(see(on, ids), see(off, ids), label);
  }
  return on;
}

test('walkers stand the same with the keeper and without it: standing, walking, the eye turned, a weapon drawn, a new look, gone and back', async () => {
  const A = { id: 'a', look: { eo: 0 } }, B = { id: 'b', look: { eo: 3 } }, C = { id: 'c', look: { eo: 1 } };
  const at = (p, o) => ({ ...p, shown: pose(o) });
  const eye = [4, 1, 20], aside = [30, 1, 9];
  const steps = [];
  for (let n = 0; n < 4; n++) steps.push([`standing ${n}`, [at(A), at(B, { x: 8 }), at(C, { x: -3 })], { eye, dt: 0.016 }]);
  for (let n = 0; n < 12; n++) steps.push([`walking ${n}`, [at(A, { mv: 1, x: 4 + 0.1 * n }), at(B, { x: 8 }), at(C, { x: -3, mv: 2, z: 9 + 0.2 * n })], { eye, dt: 0.05 }]);
  for (let n = 0; n < 3; n++) steps.push([`the eye aside ${n}`, [at(A), at(B, { x: 8 }), at(C, { x: -3 })], { eye: aside, dt: 0.016 }]);
  for (const [name, e2] of [['from its left', [-22, 1, 9]], ['from its right', [30, 1, 9]], ['from its left again', [-22, 1, 9]], ['from behind', [4, 1, -15]], ['from before', eye]]) steps.push([`seen ${name}`, [at(A), at(B, { x: 8 }), at(C, { x: -3 })], { eye: e2, dt: 0 }]);
  steps.push(['a weapon drawn', [at(A, { wd: 1 }), at(B, { x: 8 }), at(C, { x: -3 })], { eye, dt: 0.016 }]);
  steps.push(['a swing', [at(A, { wd: 1, an: 1 }), at(B, { x: 8 }), at(C, { x: -3 })], { eye, dt: 0.016 }]);
  for (let n = 0; n < 6; n++) steps.push([`the swing plays ${n}`, [at(A, { wd: 1, an: 1 }), at(B, { x: 8 }), at(C, { x: -3 })], { eye, dt: 0.06 }]);
  steps.push(['another set', [at({ id: 'a', look: { eo: 2 } }), at(B, { x: 8 }), at(C, { x: -3 })], { eye, dt: 0.016 }]);
  steps.push(['one gone', [at({ id: 'a', look: { eo: 2 } }), at(C, { x: -3 })], { eye, dt: 0.016 }]);
  for (let n = 0; n < 3; n++) steps.push([`and back ${n}`, [at({ id: 'a', look: { eo: 2 } }), at(B, { x: 8 }), at(C, { x: -3 })], { eye, dt: 0.016 }]);
  for (let n = 0; n < 2; n++) steps.push([`grown under the Overworld ${n}`, [at(A), at(B, { x: 8 }), at(C, { x: -3 })], { eye, dt: 0.016, grow: () => 3 }]);
  steps.push(['and its own size again', [at(A), at(B, { x: 8 }), at(C, { x: -3 })], { eye, dt: 0.016 }]);
  const layer = await both(() => createPeerWalkers({ art: rig(), layeredAll: () => false }), steps, ['a', 'b', 'c']);
  assert.equal(layer.batches().length, 3, 'three walkers stand');
  assert.ok(layer.batches().every((b) => b.origin && Number.isFinite(b.origin[0])));
});

test('a rider, whose answer is new every frame, stands the same either way', async () => {
  const R = (o) => ({ id: 'r', look: { eo: 0 }, shown: pose({ rd: 1, rv: 1, ...o }) });
  const steps = [];
  for (let n = 0; n < 8; n++) steps.push([`riding ${n}`, [R({ mv: n > 2 ? 1 : 0, x: 4 + 0.3 * n })], { eye: [4, 1, 20], dt: 0.07 }]);
  const layer = await both(() => createPeerRiders({ renderer: null, art: rig() }), steps, ['r']);
  assert.ok(layer.batches().length <= 1);
});
