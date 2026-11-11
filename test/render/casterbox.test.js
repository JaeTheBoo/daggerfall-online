// The lanterns' walks ask an item of each lantern only when it stands in the box about them all. These hold that the
// box changes no answer: it never leaves out an item a lantern's own test keeps (random spheres, NaNs and infinities
// among them), and the walks answer the same with the box on and off over towns spread far past the lanterns.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ShadowPass, SHADOW_TUNING, pastCasterBox, CASTER_BOX_MARGIN, cubeKeeps, cubeSlack, cubeReach, spheresTouch, shadowFarFor } from '../../src/render/shadowPass.js';
import { placementGrid } from '../../src/render/bounds.js';

const rng = (seed) => { let s = seed >>> 0; return () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s / 4294967296; }; };

test('the box test: past it by more than the margin on an axis, and never for a NaN or a centre at infinity', () => {
  const box = [-10, -5, -10, 10, 5, 10];
  assert.equal(pastCasterBox(box, 0, 0, 0, 1), false, 'inside');
  assert.equal(pastCasterBox(box, 11.5, 0, 0, 1), true, 'past x by more than its reach');
  assert.equal(pastCasterBox(box, 11, 0, 0, 1), false, 'touching the box: kept');
  assert.equal(pastCasterBox(box, 11 + CASTER_BOX_MARGIN / 2, 0, 0, 1), false, 'inside the margin: kept');
  assert.equal(pastCasterBox(box, 0, -7, 0, 1), true); assert.equal(pastCasterBox(box, 0, 0, 12, 1), true);
  assert.equal(pastCasterBox(box, 100, 0, 0, 200), false, 'a sphere that reaches back');
  assert.equal(pastCasterBox(box, 100, 0, 0, -5), true, 'a reach below zero');
  for (const bad of [NaN, Infinity, -Infinity]) {
    assert.equal(pastCasterBox(box, bad, 0, 0, 1), false); assert.equal(pastCasterBox(box, 100, bad, 0, 1), false); assert.equal(pastCasterBox(box, 100, 0, bad, 1), false);
  }
  assert.equal(pastCasterBox(box, 100, 0, 0, NaN), false, 'a reach that is no number');
  assert.equal(pastCasterBox([NaN, NaN, NaN, NaN, NaN, NaN], 100, 0, 0, 1), false, 'a box that is no number leaves nothing out');
});

test('the box never leaves out a sphere a lantern\'s own test keeps: the cube\'s (cubeKeeps) and the far sphere\'s (spheresTouch), over random lanterns and spheres', () => {
  const rand = rng(7);
  let kept = 0, left = 0;
  for (let round = 0; round < 400; round++) {
    const nC = 1 + Math.floor(rand() * 12);
    const lim = new Float64Array(nC * 5), cp = new Float64Array(nC * 4);
    const cube = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity], ball = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
    const base = [rand() * 2e5 - 1e5, rand() * 200, rand() * 2e5 - 1e5];
    for (let k = 0; k < nC; k++) {
      const x = base[0] + rand() * 120 - 60, y = base[1] + rand() * 10, z = base[2] + rand() * 120 - 60, far = shadowFarFor(4 + rand() * 30);
      lim.set([x, y, z, far, cubeSlack(x, y, z, far)], k * 5); cp.set([x, y, z, far], k * 4);
      const e = far + lim[k * 5 + 4];
      [x, y, z].forEach((v, a) => { cube[a] = Math.min(cube[a], v - e); cube[3 + a] = Math.max(cube[3 + a], v + e); ball[a] = Math.min(ball[a], v - far); ball[3 + a] = Math.max(ball[3 + a], v + far); });
    }
    for (let i = 0; i < 60; i++) {
      // near the lanterns, at their edges, and pixels away; a few radii below zero, none, huge
      const spread = [80, 200, 3000][i % 3];
      const x = base[0] + rand() * spread * 2 - spread, y = base[1] + rand() * 40 - 20, z = base[2] + rand() * spread * 2 - spread;
      const r = i % 11 === 0 ? -rand() * 3 : i % 13 === 0 ? 0 : i % 17 === 0 ? 400 : rand() * 30;
      let cubeTakes = false, ballTakes = false;
      for (let k = 0; k < nC; k++) { cubeTakes ||= cubeKeeps(lim, k, x, y, z, r); ballTakes ||= spheresTouch(x, y, z, r, cp[k * 4], cp[k * 4 + 1], cp[k * 4 + 2], cp[k * 4 + 3]); }
      const pastCube = pastCasterBox(cube, x, y, z, cubeReach(r)), pastBall = r >= 0 && pastCasterBox(ball, x, y, z, r);
      assert.ok(!(cubeTakes && pastCube), `round ${round} sphere ${i}: a cube keeps it and the box leaves it out`);
      assert.ok(!(ballTakes && pastBall), `round ${round} sphere ${i}: a far sphere touches it and the box leaves it out`);
      if (pastCube) left++; else kept++;
    }
  }
  assert.ok(left > 5000 && kept > 5000, `the box leaves out ${left} and keeps ${kept}`);
});

/** A pass with nothing of GL behind it, and records of a town spread far past its lanterns. */
function passOf() {
  const gl = new Proxy({}, { get: (_, k) => (typeof k === 'string' && k.toUpperCase() === k ? 1 : k === 'getExtension' ? () => null : k.startsWith?.('create') ? () => ({}) : () => {}) });
  return new ShadowPass(gl, { build: () => ({ p: {}, proj: 'p', view: 'v' }), vs: { mesh: '', bb: '', terrain: '', char: '', charSkin: '' } });
}
const flat = (i, x, z, n, rand) => {
  const centers = Array.from({ length: n }, () => [rand() * 60 - 30, 0, rand() * 60 - 30]);
  const s = centers.reduce((a, c) => [a[0] + c[0] / n, 0, a[2] + c[2] / n], [0, 0, 0]);
  return { vao: { id: `f${i}` }, archive: 504, record: i % 9, size: { w: 2, h: 3 }, origin: [x, 0, z], bounds: n > 1 ? new Float32Array([s[0], 0, s[2], 45]) : new Float32Array([0, 0, 0, 1.8]), _place: n > 1 ? placementGrid(centers) : null, _quads: n, count: n };
};

test('the lanterns\' walks answer the same with the box on and off: every signature and every candidate list, over towns spread pixels past the lanterns', () => {
  const rand = rng(21);
  const sp = passOf();
  const RIGHT = new Float32Array([1, 0, 0]), UP = new Float32Array([0, 1, 0]), I = new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
  const flats = [];
  for (let i = 0; i < 240; i++) { const far = i % 2 === 0; flats.push(flat(i, far ? rand() * 6000 - 3000 : rand() * 120 - 60, far ? rand() * 6000 - 3000 : rand() * 120 - 60, i % 6 === 0 ? 24 : 1, rand)); }
  const meshes = Array.from({ length: 60 }, (_, i) => { const at = I.slice(); const far = i % 2 === 0; at[12] = far ? rand() * 6000 - 3000 : rand() * 120 - 60; at[14] = far ? rand() * 6000 - 3000 : rand() * 120 - 60; return { m: { vao: { id: `m${i}` }, bounds: new Float32Array([0, 0, 0, i % 7 === 0 ? 0 : 2 + rand() * 30]), subMeshes: [] }, at }; });
  const was = { box: SHADOW_TUNING.casterBox, pre: SHADOW_TUNING.facePrepass };
  let sigs = 0, cands = 0, dropped = 0;
  try {
    for (let frame = 0; frame < 60; frame++) {
      sp.discard(); sp.frameNo++;
      const lists = [[], [], [], []];
      for (const b of flats) if (rand() < 0.85) lists[Math.floor(rand() * 4)].push(b);
      for (const L of lists) sp.recordBillboards(L, null, RIGHT, UP);
      for (const { m, at } of meshes) if (rand() < 0.8) sp.recordMesh(m, at, null);
      const nC = 1 + Math.floor(rand() * 12);
      const L = new Float32Array(nC * 4), casters = [], farOf = new Float64Array(nC), cp = new Float64Array(nC * 4);
      for (let k = 0; k < nC; k++) { L.set([rand() * 100 - 50, 1 + rand() * 4, rand() * 100 - 50, 6 + rand() * 20], k * 4); casters.push(k); farOf[k] = shadowFarFor(L[k * 4 + 3]); cp.set([L[k * 4], L[k * 4 + 1], L[k * 4 + 2], farOf[k]], k * 4); }
      const read = () => {
        const out = new Int32Array(nC * 2);
        sp._staticSignatures(cp, nC, out, true);
        const lists = sp._casterCandidates(L, casters, farOf).slice(0, nC).map((c) => (c ? Array.from({ length: c.n }, (_, j) => [c.rec[j], ...(c.bb[j] ?? []).slice(0, c.bn[j]).map((b) => b.vao.id)]) : null));
        return { out: [...out], lists };
      };
      SHADOW_TUNING.casterBox = false;
      const plain = read();
      SHADOW_TUNING.casterBox = true;
      const boxed = read();
      assert.deepEqual(boxed.out, plain.out, `frame ${frame}: the signatures`);
      assert.deepEqual(boxed.lists, plain.lists, `frame ${frame}: the candidates, in their order`);
      sigs += nC; cands += plain.lists.reduce((n, c) => n + (c?.length ?? 0), 0);
      dropped += sp.count * nC - plain.lists.reduce((n, c) => n + (c?.length ?? 0), 0);
    }
  } finally { SHADOW_TUNING.casterBox = was.box; SHADOW_TUNING.facePrepass = was.pre; sp.discard(); }
  assert.ok(sigs > 200 && cands > 1000 && dropped > cands, `${sigs} signatures and ${cands} candidates compared, ${dropped} left out`);
});
