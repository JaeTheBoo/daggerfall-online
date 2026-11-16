// The Prop Forge on ARENA2: its table is the freeware's measure, and no piece is a copy of its classic model - past the
// corners of the box both fill and of the doors both keep, they share under a fifth of a piece's points.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const ARENA2 = process.env.ARENA2_PATH;
const needsData = !ARENA2 || !existsSync(ARENA2) ? { skip: 'ARENA2_PATH not set or the path does not exist' } : {};

test('the Prop Forge on ARENA2: the table measured again is the table; past its box and doors each piece shares under a fifth of its points with its classic model', needsData, async () => {
  const { measurePropTable } = await import('../../../tools/propBoxes.mjs');
  const { PROP_TABLE } = await import('../../../src/world/props/propTable.js');
  const { PROP_ROLES, propModel } = await import('../../../src/world/props/propForge.js');
  const { doorAxes } = await import('../../../src/world/props/propParts.js');
  const { Arch3dFile } = await import('../../../src/formats/arch3dFile.js');
  const { dfMeshToModel } = await import('../../../src/world/meshReader.js');
  assert.deepEqual(measurePropTable(ARENA2), JSON.parse(JSON.stringify(PROP_TABLE)), 'tools/propBoxes.mjs: the table, measured again');
  const arch = new Arch3dFile();
  arch.load(new Uint8Array(readFileSync(join(ARENA2, 'ARCH3D.BSA'))));
  const key = (p) => p.map((v) => Math.round(Math.fround(v) * 100)).join();
  const points = (model) => {
    const out = new Set();
    for (let k = 0; k < model.positions.length / 3; k++) out.add(key([0, 1, 2].map((i) => model.positions[k * 3 + i])));
    return out;
  };
  for (const id of Object.keys(PROP_ROLES).map(Number)) {
    const { min, max, doors = [] } = PROP_TABLE[id];
    // The box's corners and the doors' are the measure itself, which a piece may know; past them nothing is shared.
    const known = new Set([
      ...[0, 1].flatMap((i) => [0, 1].flatMap((j) => [0, 1].map((k) => key([i ? max[0] : min[0], j ? max[1] : min[1], k ? max[2] : min[2]])))),
      ...doors.flatMap((door) => [door.a, door.b, door.c, ...doorAxes(door).corners].map(key)),
    ]);
    const classic = points(dfMeshToModel(arch.getMesh(arch.getRecordIndex(id)), () => ({ width: 1, height: 1 })));
    const own = [...points(propModel(id))].filter((p) => !known.has(p));
    const shared = own.filter((p) => classic.has(p)).length;
    assert.ok(shared <= own.length * 0.2, `${id}: ${shared} of ${own.length} points the classic's`);
  }
});

test('the Prop Forge on ARENA2: every door keeps its classic index and wears the picture of the classic door\'s own submesh, never a wall\'s beside it', needsData, async () => {
  const { PROP_TABLE } = await import('../../../src/world/props/propTable.js');
  const { propModel } = await import('../../../src/world/props/propForge.js');
  const { Arch3dFile } = await import('../../../src/formats/arch3dFile.js');
  const { dfMeshToModel, subMeshDoorType, DOOR_TYPE } = await import('../../../src/world/meshReader.js');
  const arch = new Arch3dFile();
  arch.load(new Uint8Array(readFileSync(join(ARENA2, 'ARCH3D.BSA'))));
  let doors = 0;
  for (const id of Object.keys(PROP_TABLE).map(Number)) {
    const measure = PROP_TABLE[id];
    if (!measure.doors) continue;
    const classic = dfMeshToModel(arch.getMesh(arch.getRecordIndex(id)), () => ({ width: 1, height: 1 }));
    assert.deepEqual(propModel(id).doors.map((door) => door.index), classic.doors.map((door) => door.index), `${id}: the classic's door indices`);
    const pictures = classic.subMeshes.filter((sm) => subMeshDoorType(sm.textureArchive, sm.textureRecord) !== DOOR_TYPE.NONE).map((sm) => `${sm.textureArchive}.${sm.textureRecord}`);
    assert.ok(pictures.includes(`${measure.doorLook[0]}.${measure.doorLook[1]}`), `${id}: its door wears ${measure.doorLook.slice(0, 2).join('.')}, the classic's door is ${pictures.join(', ')}`);
    doors++;
  }
  assert.ok(doors >= 10, `${doors} with doors`);
});

test('the Prop Forge on ARENA2: every way past a rock at a walker\'s height (1.2 m over its floor) that the classic leaves open stays open', needsData, async () => {
  const { PROP_TABLE } = await import('../../../src/world/props/propTable.js');
  const { PROP_ROLES, propModel } = await import('../../../src/world/props/propForge.js');
  const { Arch3dFile } = await import('../../../src/formats/arch3dFile.js');
  const { dfMeshToModel } = await import('../../../src/world/meshReader.js');
  const arch = new Arch3dFile();
  arch.load(new Uint8Array(readFileSync(join(ARENA2, 'ARCH3D.BSA'))));
  const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  const meets = (m, from, dir, far) => {
    for (let t = 0; t < m.indices.length; t += 3) {
      const [a, b, c] = [0, 1, 2].map((k) => [0, 1, 2].map((i) => m.positions[m.indices[t + k] * 3 + i]));
      const e1 = b.map((v, i) => v - a[i]), e2 = c.map((v, i) => v - a[i]);
      const p = [dir[1] * e2[2] - dir[2] * e2[1], dir[2] * e2[0] - dir[0] * e2[2], dir[0] * e2[1] - dir[1] * e2[0]];
      const det = dot(e1, p);
      if (Math.abs(det) < 1e-12) continue;
      const s = from.map((v, i) => v - a[i]), u = dot(s, p) / det;
      if (u < 0 || u > 1) continue;
      const q = [s[1] * e1[2] - s[2] * e1[1], s[2] * e1[0] - s[0] * e1[2], s[0] * e1[1] - s[1] * e1[0]], v = dot(dir, q) / det;
      if (v < 0 || u + v > 1) continue;
      const along = dot(e2, q) / det;
      if (along > 0 && along < far) return true;
    }
    return false;
  };
  let ways = 0;
  for (const id of Object.keys(PROP_ROLES).map(Number).filter((id) => PROP_ROLES[id] === 'rock')) {
    const { min, max } = PROP_TABLE[id], y = min[1] + 1.2;
    if (y >= max[1]) continue;
    const classic = dfMeshToModel(arch.getMesh(arch.getRecordIndex(id)), () => ({ width: 1, height: 1 })), own = propModel(id);
    for (const axis of [0, 2])
      for (let across = min[2 - axis] + 0.25; across < max[2 - axis]; across += 0.5) {
        const clear = (m) => [1, -1].every((sign) => {
          const from = [0, y, 0], dir = [0, 0, 0];
          from[2 - axis] = across;
          from[axis] = sign > 0 ? min[axis] - 1 : max[axis] + 1;
          dir[axis] = sign;
          return !meets(m, from, dir, max[axis] - min[axis] + 2);
        });
        if (!clear(classic)) continue;
        ways++;
        assert.ok(clear(own), `${id}: the way along ${axis ? 'z' : 'x'} at ${across.toFixed(2)} shut`);
      }
  }
  assert.ok(ways >= 100, `${ways} ways`);
});
