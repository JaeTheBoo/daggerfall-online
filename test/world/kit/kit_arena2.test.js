// The Room Kit on ARENA2: its table is the freeware's measure, and each piece's plan covers its classic faces - the
// rectangles and kept triangles of each picture adding up to the classic's own area, so no room gains or loses a face.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const ARENA2 = process.env.ARENA2_PATH;
const needsData = !ARENA2 || !existsSync(ARENA2) ? { skip: 'ARENA2_PATH not set or the path does not exist' } : {};

test('the Room Kit on ARENA2: the table measured again is the table; each piece\'s plan covers its classic faces, picture by picture', needsData, async () => {
  const { measureKitTable } = await import('../../../tools/kitPlans.mjs');
  const { KIT_TABLE } = await import('../../../src/world/kit/kitTable.js');
  const { Arch3dFile } = await import('../../../src/formats/arch3dFile.js');
  const { dfMeshToModel } = await import('../../../src/world/meshReader.js');
  assert.deepEqual(measureKitTable(ARENA2), JSON.parse(JSON.stringify(KIT_TABLE)), 'tools/kitPlans.mjs: the table, measured again');
  const arch = new Arch3dFile();
  arch.load(new Uint8Array(readFileSync(join(ARENA2, 'ARCH3D.BSA'))));
  const area = (p) => Math.hypot((p[1][1] - p[0][1]) * (p[2][2] - p[0][2]) - (p[1][2] - p[0][2]) * (p[2][1] - p[0][1]), (p[1][2] - p[0][2]) * (p[2][0] - p[0][0]) - (p[1][0] - p[0][0]) * (p[2][2] - p[0][2]), (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[1][1] - p[0][1]) * (p[2][0] - p[0][0])) / 2;
  for (const id of Object.keys(KIT_TABLE).map(Number)) {
    const k = KIT_TABLE[id];
    const m = dfMeshToModel(arch.getMesh(arch.getRecordIndex(id)), () => ({ width: 1, height: 1 }));
    const classic = new Map();
    for (const sm of m.subMeshes)
      for (let t = 0; t < sm.primitiveCount; t++) {
        const p = [0, 1, 2].map((j) => { const i = m.indices[sm.startIndex + t * 3 + j]; return [m.positions[i * 3], m.positions[i * 3 + 1], m.positions[i * 3 + 2]]; });
        const key = `${sm.textureArchive}.${sm.textureRecord}`;
        classic.set(key, (classic.get(key) ?? 0) + area(p));
      }
    const planned = new Map();
    const add = (pic, value) => { const [a, r] = k.pictures[pic]; planned.set(`${a}.${r}`, (planned.get(`${a}.${r}`) ?? 0) + value); };
    for (const [, , u0, v0, u1, v1, pic] of k.faces) add(pic, (u1 - u0) * (v1 - v0));
    for (const [pic, ...flat] of k.sloped ?? []) add(pic, area([flat.slice(0, 3), flat.slice(3, 6), flat.slice(6, 9)]));
    for (const [key, value] of classic) if (value > 1e-4) assert.ok(Math.abs((planned.get(key) ?? 0) - value) <= Math.max(1e-3, value * 0.002), `${id}: ${key} covers ${planned.get(key)} of ${value}`);
  }
});
