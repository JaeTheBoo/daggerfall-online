// The intro's set is the game's own city: slices baked again from the game's laws match the file block for block and
// building for building; the buildings stand one by one exactly where the film's flight passes low; the ground and the
// trees are the laws' at sampled points; the arena stands where its block's record stands it. The whole file is
// re-baked and compared by `node tools/introSet.mjs --check` (the intro's workflow runs it).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';
import {
  unpackSet,
  decodeSet,
  encodeSet,
  encodeRle,
  decodeRle,
  setTreeAt,
  SET_DISTRICTS,
  BLOCK_NEAR,
  BLOCK_COURT,
  BLOCK_PARK,
  BLOCK_SQUARE,
} from '../../src/ui/intro/introSet.js';
import {
  setBlocks,
  nearPasses,
  isNear,
  arenaOrigin,
  blockGrid,
  groundCodeAt,
  treeAt,
  SET_GROUND_N,
  SET_GROUND_SPAN,
  SET_TREE_R,
  SET_TREE_TILE,
} from '../../tools/introSet.mjs';
import { IMPERIAL_SPAN, imperialSliceRect } from '../../src/world/imperialCity.js';
import { IMPERIAL_STYLES, fabricMasses } from '../../src/world/imperialFabric.js';

const PACKED = new Uint8Array(readFileSync(new URL('../../src/assets/intro/imperialSet.bin', import.meta.url)));
const SET = decodeSet(new Uint8Array(gunzipSync(PACKED)));
/** The arena's, Talos Plaza's, the Elven Gardens', the Arboretum's, the Waterfront's and the Temple District's slices. */
const SAMPLES = [318, 307, 156, 441, 562, 434];
const around = (s) => {
  const sx = s % IMPERIAL_SPAN,
    sy = Math.floor(s / IMPERIAL_SPAN),
    out = [];
  for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) out.push((sy + dy) * IMPERIAL_SPAN + sx + dx);
  return out;
};
const BAKED = setBlocks(nearPasses(), SAMPLES.flatMap(around));
const close = (a, b, eps = 0.126) => Math.abs(a - b) <= eps;

test('INTRO5: the set is the plan’s whole square - every slice, its ground and its trees’ tiles - and gzip or plain it reads the same', async () => {
  assert.equal(SET.sliceStart.length, IMPERIAL_SPAN * IMPERIAL_SPAN + 1);
  assert.equal(SET.sliceStart.at(-1), SET.blocks.count);
  for (let s = 1; s < SET.sliceStart.length; s++) assert.ok(SET.sliceStart[s] >= SET.sliceStart[s - 1]);
  assert.equal(SET.groundN, SET_GROUND_N);
  assert.equal(SET.groundSpan, SET_GROUND_SPAN);
  assert.equal(SET.treeR, SET_TREE_R);
  assert.ok(Math.abs(SET.treeTile - SET_TREE_TILE) < 1e-6);
  assert.deepEqual(SET_DISTRICTS, Object.keys(IMPERIAL_STYLES), 'the districts in the styles’ order');
  const plain = await unpackSet(new Uint8Array(gunzipSync(PACKED))),
    packed = await unpackSet(PACKED);
  assert.deepEqual(plain.blocks.corners, packed.blocks.corners);
  assert.deepEqual(plain.ground, packed.ground);
  assert.ok(PACKED.length < 1.4e6, `${PACKED.length} bytes at the front door`);
  // the ground's runs round-trip, a run never longer than a byte counts
  const codes = Uint8Array.from({ length: 700 }, (_, i) => (i < 300 ? 3 : i % 7 === 0 ? 1 : 2));
  assert.deepEqual(decodeRle(encodeRle(codes), codes.length), codes);
  assert.throws(() => decodeRle(encodeRle(codes), codes.length + 1));
});

test('INTRO5: baked again from the game’s laws, sample slices match the file block for block and building for building', () => {
  for (const s of SAMPLES) {
    const a0 = BAKED.sliceStart[s],
      a1 = BAKED.sliceStart[s + 1],
      b0 = SET.sliceStart[s];
    assert.equal(a1 - a0, SET.sliceStart[s + 1] - b0, `slice ${s}'s blocks`);
    assert.ok(a1 > a0, `slice ${s} holds streets`);
    for (let i = a0, j = b0; i < a1; i++, j++) {
      const b = BAKED.blocks[i],
        B = SET.blocks;
      assert.equal(B.flags[j], b.flags, `slice ${s} block ${i - a0}'s flags`);
      assert.deepEqual([B.district[j], B.wall[j], B.roof[j]], [b.district, b.wall, b.roof]);
      assert.ok(close(B.h[j], b.h, 0.051));
      b.corners.forEach((c, k) => assert.ok(close(B.corners[j * 8 + k * 2], c[0]) && close(B.corners[j * 8 + k * 2 + 1], c[1])));
      if (b.court) b.court.forEach((c, k) => assert.ok(close(B.court[j * 8 + k * 2], c[0]) && close(B.court[j * 8 + k * 2 + 1], c[1])));
      if (!(b.flags & BLOCK_NEAR)) {
        assert.equal(B.plots[j], 0);
        continue;
      }
      assert.equal(B.plots[j], b.plots.length);
      b.plots.forEach((p, n) => {
        const o = B.plotStart[j] + n,
          P = SET.plots;
        p.q.forEach((c, k) => assert.ok(close(P.corners[o * 8 + k * 2], c[0]) && close(P.corners[o * 8 + k * 2 + 1], c[1])));
        assert.ok(close(P.eave[o], p.eave, 0.051) && close(P.rise[o], Math.min(25.5, p.rise), 0.051));
        assert.deepEqual([P.roof[o], P.wall[o], P.roofTex[o], P.tower[o]], [p.roof, p.wall, p.roofTex, p.tower ? 1 : 0]);
      });
    }
  }
  // the masses the film stands for a far block are the far view's own (fabricMasses), from the same blocks
  for (const s of [156, 434]) {
    const masses = fabricMasses(imperialSliceRect(s));
    const blocks = BAKED.blocks.slice(BAKED.sliceStart[s], BAKED.sliceStart[s + 1]).filter((b) => b.h > 0);
    assert.equal(masses.length, blocks.reduce((n, b) => n + (b.flags & BLOCK_COURT ? 4 : 1), 0));
    let k = 0;
    for (const b of blocks)
      for (let e = 0; e < (b.flags & BLOCK_COURT ? 4 : 1); e++, k++) {
        assert.equal(masses[k].h, b.h);
        assert.deepEqual(masses[k].q[0], b.corners[e]);
      }
  }
});

test('INTRO5: the buildings stand one by one exactly where the film’s flight passes low, and as masses everywhere else', () => {
  const passes = nearPasses(),
    B = SET.blocks;
  let near = 0;
  for (let i = 0; i < B.count; i++) {
    const c = B.corners.subarray(i * 8, i * 8 + 8),
      m = [(c[0] + c[2] + c[4] + c[6]) / 4, (c[1] + c[3] + c[5] + c[7]) / 4];
    const want = B.h[i] > 0 && !(B.flags[i] & (BLOCK_PARK | BLOCK_SQUARE)) && isNear(m, passes);
    if (!!(B.flags[i] & BLOCK_NEAR) !== want) {
      // a block whose middle the quantised corners move across a pass's edge
      const edge = passes.some(([x, z, r]) => Math.abs(Math.hypot(m[0] - x, m[1] - z) - r) < 0.2);
      assert.ok(edge, `block ${i}: the flight is not the set's - run node tools/introSet.mjs`);
    }
    if (B.flags[i] & BLOCK_NEAR) near++;
  }
  assert.ok(near > 1000 && near < B.count / 4, `${near} blocks building by building`);
});

test('INTRO5: the ground’s and the trees’ tiles are the laws’ at sampled points', () => {
  const blockAt = blockGrid(BAKED.blocks.filter(Boolean)),
    m = SET.groundSpan / SET.groundN;
  let grounds = 0,
    trees = 0,
    stood = 0;
  for (const s of SAMPLES) {
    const [x0, z0, x1, z1] = imperialSliceRect(s);
    for (let k = 0; k < 160; k++) {
      // a ground texel's centre and a tree tile's centre in the slice, off a fixed walk
      const fx = ((k * 37) % 160) / 160,
        fz = ((k * 101) % 160) / 160;
      const gx = Math.floor((x0 + fx * (x1 - x0) + SET.groundSpan / 2) / m),
        gz = Math.floor((z0 + fz * (z1 - z0) + SET.groundSpan / 2) / m);
      const wx = (gx + 0.5) * m - SET.groundSpan / 2,
        wz = (gz + 0.5) * m - SET.groundSpan / 2;
      assert.equal(SET.ground[gz * SET.groundN + gx], groundCodeAt(wx, wz, blockAt), `ground at ${wx}, ${wz}`);
      grounds++;
      // the bake's own tile (the file keeps it as a float32, a hair over 6.4, which moves a hash's floor)
      const ti = Math.floor((x0 + fx * (x1 - x0)) / SET_TREE_TILE),
        tj = Math.floor((z0 + fz * (z1 - z0)) / SET_TREE_TILE);
      const want = treeAt((ti + 0.5) * SET_TREE_TILE, (tj + 0.5) * SET_TREE_TILE, blockAt);
      if (Math.abs(ti) < SET.treeR && Math.abs(tj) < SET.treeR) {
        assert.equal(setTreeAt(SET, ti, tj), want ? 1 : 0, `tree tile ${ti}, ${tj}`);
        trees++;
        if (want) stood++;
      }
    }
  }
  assert.ok(grounds === 960 && trees > 800 && stood > 0, `${grounds} ground tiles, ${trees} tree tiles, ${stood} trees`);
});

test('INTRO5: the arena stands where its block’s record stands it, and the set’s encoding round-trips', () => {
  assert.deepEqual(SET.arena.map((v) => Math.fround(v)), arenaOrigin().map((v) => Math.fround(v)));
  const small = {
    sliceStart: [0, 1],
    blocks: [
      {
        corners: [[0, 0], [40, 0], [40, 30], [0, 30]],
        court: [[10, 10], [30, 10], [30, 20], [10, 20]],
        flags: BLOCK_NEAR | BLOCK_COURT,
        district: 1,
        wall: 2,
        roof: 0,
        h: 9.6,
        plots: [{ q: [[0, 0], [12.25, 0], [12.25, 10], [0, 10]], eave: 11.2, rise: 3.4, roof: 1, wall: 4, roofTex: 2, tower: true }],
      },
    ],
    groundN: 2,
    groundSpan: 20,
    ground: Uint8Array.from([0, 3, 3, 5]),
    treeR: 1,
    treeTile: 6.4,
    trees: Uint8Array.from([0b1001]),
    arena: [1, 2, 3],
  };
  const back = decodeSet(encodeSet(small));
  assert.deepEqual(Array.from(back.blocks.court), [10, 10, 30, 10, 30, 20, 10, 20]);
  assert.deepEqual(Array.from(back.plots.corners), [0, 0, 12.25, 0, 12.25, 10, 0, 10]);
  assert.deepEqual([back.plots.eave[0], back.plots.rise[0], back.plots.roof[0], back.plots.wall[0], back.plots.roofTex[0], back.plots.tower[0]].map((v) => Math.round(v * 10) / 10), [11.2, 3.4, 1, 4, 2, 1]);
  assert.deepEqual(Array.from(back.ground), [0, 3, 3, 5]);
  assert.deepEqual([setTreeAt(back, -1, -1), setTreeAt(back, 0, -1), setTreeAt(back, -1, 0), setTreeAt(back, 0, 0)], [1, 0, 0, 1]);
});
