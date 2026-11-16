// The forges lay a picture the way Daggerfall's own models lay it, on ARENA2: on each face direction its u runs as the
// classic piece's does, so a shop sign's ankh, a door's latch and a window's broken shutter stand on the same side.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const ARENA2 = process.env.ARENA2_PATH;
const needsData = !ARENA2 || !existsSync(ARENA2) ? { skip: 'ARENA2_PATH not set or the path does not exist' } : {};

/** Pieces whose pictures read one way only, and what reads: a mirrored picture shows on them at once. */
const SAMPLE = {
  43737: 'a shop sign, its ankh left of its ring (333.0)',
  43705: 'a smith\'s sign, its ankh left of its anvil (333.5)',
  41003: 'a wardrobe, a handle on each door (90.8)',
  107: 'a house, its door\'s latch on one side (74.0) and one shutter of each window broken (112.3)',
  802: 'a house, its shuttered windows (312.3) and its door (374.0)',
  3002: 'a room\'s wall, its door\'s latch on one side (74.1)',
  41619: 'a hut, its door (56.3)',
};

/** Per picture and face direction (an axis the face looks along), the area whose u runs along Daggerfall's way across
 *  (the normal crossed with up; -x on a level face) and the area it runs back. */
function uWays(model) {
  const ways = new Map();
  const { positions: P, uvs: U, indices: I } = model;
  for (const sm of model.subMeshes)
    for (let t = sm.startIndex; t < sm.startIndex + sm.primitiveCount * 3; t += 3) {
      const p = [0, 1, 2].map((k) => [0, 1, 2].map((i) => P[I[t + k] * 3 + i]));
      const u = [0, 1, 2].map((k) => U[I[t + k] * 2]);
      const e1 = p[1].map((v, k) => v - p[0][k]), e2 = p[2].map((v, k) => v - p[0][k]);
      const n = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
      const area = Math.hypot(...n) / 2;
      if (area < 1e-4) continue;
      const axis = [0, 1, 2].reduce((best, i) => (Math.abs(n[i]) > Math.abs(n[best]) ? i : best), 0);
      if (Math.abs(n[axis]) < 0.9 * 2 * area) continue;
      const sign = Math.sign(n[axis]);
      const across = axis === 1 ? [-1, 0, 0] : axis === 0 ? [0, 0, sign] : [-sign, 0, 0];
      // u's gradient over the triangle's plane, along `across`
      const [d11, d22, d12] = [[e1, e1], [e2, e2], [e1, e2]].map(([a, b]) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2]);
      const det = d11 * d22 - d12 * d12;
      const [q1, q2] = [u[1] - u[0], u[2] - u[0]];
      const [a, b] = [(q1 * d22 - q2 * d12) / det, (q2 * d11 - q1 * d12) / det];
      const along = [0, 1, 2].reduce((sum, i) => sum + (a * e1[i] + b * e2[i]) * across[i], 0);
      if (Math.abs(along) < 1e-6) continue;
      const key = `${sm.textureArchive}.${sm.textureRecord} ${sign > 0 ? '+' : '-'}${'xyz'[axis]}`;
      const slot = ways.get(key) ?? [0, 0];
      slot[along > 0 ? 0 : 1] += area;
      ways.set(key, slot);
    }
  return ways;
}

test('the forges on ARENA2: a picture\'s u runs on each face as the classic piece\'s does - a sign\'s ankh, a door\'s latch and a broken shutter on the same side', needsData, async () => {
  const { propModel } = await import('../../../src/world/props/propForge.js');
  const { buildingModel } = await import('../../../src/world/buildings/buildingForge.js');
  const { roomKitModel } = await import('../../../src/world/kit/roomKit.js');
  const { Arch3dFile } = await import('../../../src/formats/arch3dFile.js');
  const { dfMeshToModel } = await import('../../../src/world/meshReader.js');
  const arch = new Arch3dFile();
  arch.load(new Uint8Array(readFileSync(join(ARENA2, 'ARCH3D.BSA'))));
  for (const [id, what] of Object.entries(SAMPLE).map(([key, text]) => [Number(key), text])) {
    const classic = uWays(dfMeshToModel(arch.getMesh(arch.getRecordIndex(id)), () => ({ width: 1, height: 1 })));
    const own = uWays(propModel(id) ?? buildingModel(id) ?? roomKitModel(id));
    let checked = 0;
    for (const [key, [along, back]] of classic) {
      const share = along / (along + back);
      // Where the classic lays a picture one way over a face direction, the forge lays it that way there too.
      if (along + back < 0.3 || (share > 0.1 && share < 0.9) || !own.has(key)) continue;
      const [ownAlong, ownBack] = /** @type {number[]} */ (own.get(key));
      if (ownAlong + ownBack < 0.1) continue;
      const ownShare = ownAlong / (ownAlong + ownBack);
      assert.ok(share >= 0.9 ? ownShare >= 0.9 : ownShare <= 0.1, `${id} (${what}): ${key} runs ${share >= 0.9 ? 'along' : 'back'} on the classic, ${ownShare.toFixed(2)} along on ours`);
      checked++;
    }
    assert.ok(checked >= 2, `${id} (${what}): ${checked} pictures and directions compared`);
  }
});
