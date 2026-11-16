// The Building Forge on ARENA2: its table is the freeware's measure, and no building is a copy of its classic model -
// past the corners of its box, of its doors and of its plan (each wing's rectangles at its heights), which are the
// measure, they share under a fifth of a building's points.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const ARENA2 = process.env.ARENA2_PATH;
const needsData = !ARENA2 || !existsSync(ARENA2) ? { skip: 'ARENA2_PATH not set or the path does not exist' } : {};

test('the Building Forge on ARENA2: the table measured again is the table; past its box, doors and plan each building shares under a fifth of its points with its classic model', needsData, async () => {
  const { measureBuildingTable } = await import('../../../tools/buildingPlans.mjs');
  const { BUILDING_TABLE } = await import('../../../src/world/buildings/buildingTable.js');
  const { buildingModel } = await import('../../../src/world/buildings/buildingForge.js');
  const { doorAxes } = await import('../../../src/world/props/propParts.js');
  const { Arch3dFile } = await import('../../../src/formats/arch3dFile.js');
  const { dfMeshToModel } = await import('../../../src/world/meshReader.js');
  assert.deepEqual(measureBuildingTable(ARENA2), JSON.parse(JSON.stringify(BUILDING_TABLE)), 'tools/buildingPlans.mjs: the table, measured again');
  const arch = new Arch3dFile();
  arch.load(new Uint8Array(readFileSync(join(ARENA2, 'ARCH3D.BSA'))));
  const key = (p) => p.map((v) => Math.round(Math.fround(v) * 100)).join();
  const points = (model) => {
    const out = new Set();
    for (let k = 0; k < model.positions.length / 3; k++) out.add(key([0, 1, 2].map((i) => model.positions[k * 3 + i])));
    return out;
  };
  for (const id of Object.keys(BUILDING_TABLE).map(Number)) {
    const b = BUILDING_TABLE[id];
    const stepX = (b.max[0] - b.min[0]) / b.grid[0], stepZ = (b.max[2] - b.min[2]) / b.grid[1];
    const known = new Set([
      ...[0, 1].flatMap((i) => [0, 1].flatMap((j) => [0, 1].map((k) => key([i ? b.max[0] : b.min[0], j ? b.max[1] : b.min[1], k ? b.max[2] : b.min[2]])))),
      ...(b.doors ?? []).flatMap((door) => [door.a, door.b, door.c, ...doorAxes(door).corners].map(key)),
      ...b.plan.flatMap((wing) =>
        wing.rects.flatMap(([c0, r0, c1, r1, stepTop]) =>
          [c0, c1].flatMap((column) => [r0, r1].flatMap((row) => [b.min[1], wing.low, wing.eaves, stepTop].filter((y) => y !== undefined).map((y) => key([b.min[0] + column * stepX, y, b.min[2] + row * stepZ])))),
        ),
      ),
    ]);
    const classic = points(dfMeshToModel(arch.getMesh(arch.getRecordIndex(id)), () => ({ width: 1, height: 1 })));
    const own = [...points(buildingModel(id))].filter((p) => !known.has(p));
    const shared = own.filter((p) => classic.has(p)).length;
    assert.ok(shared <= own.length * 0.2, `${id}: ${shared} of ${own.length} points the classic's`);
  }
});
