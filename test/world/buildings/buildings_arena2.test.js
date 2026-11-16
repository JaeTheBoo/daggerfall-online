// The Building Forge on ARENA2: its table is the freeware's measure, and no building is a copy of its classic model -
// past the corners of its box, of its doors and of its plan (its grid and its roofs' outlines at its heights, each roof's
// slopes, each pane of glass), which are the measure, they share under a fifth of a building's points.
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
  const { roofPiecesOf, slopesOf } = await import('../../../src/world/buildings/buildingRoofs.js');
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
      ...roofPiecesOf(b).flatMap((piece) => slopesOf(piece).flatMap((slope) => slope.top.map(key))),
      ...(b.panes ?? []).flatMap(([side, plane, from, low, to, high]) =>
        [from, to].flatMap((along) => [low, high].map((y) => key(side < 2 ? [plane, y, along] : [along, y, plane])))),
    ]);
    // The plan's grid, and its roofs' outlines, at the plan's heights: where its masses' walls meet, measured.
    const cm = (v) => Math.round(Math.fround(v) * 100);
    const lines = (from, step, count, roofAxis) => new Set([...Array.from({ length: count + 1 }, (_, k) => cm(from + k * step)), ...(b.roofPlan ?? []).flatMap((piece) => piece.outline.filter((_, k) => k % 2 === roofAxis).map(cm))]);
    const [linesX, linesZ] = [lines(b.min[0], stepX, b.grid[0], 0), lines(b.min[2], stepZ, b.grid[1], 1)];
    const heights = new Set([b.min[1], ...b.plan.flatMap((wing) => [wing.low, wing.eaves, ...wing.rects.map((rect) => rect[4])])].filter((y) => y !== undefined).map(cm));
    const onPlan = (p) => { const [x, y, z] = p.split(',').map(Number); return linesX.has(x) && linesZ.has(z) && heights.has(y); };
    const classic = points(dfMeshToModel(arch.getMesh(arch.getRecordIndex(id)), () => ({ width: 1, height: 1 })));
    const own = [...points(buildingModel(id))].filter((p) => !known.has(p) && !onPlan(p));
    const shared = own.filter((p) => classic.has(p)).length;
    assert.ok(shared <= own.length * 0.2, `${id}: ${shared} of ${own.length} points the classic's`);
  }
});

/** The nearest face a ray from `from` along `dir` meets within `far`: its distance and whether it faces down, or null. */
function meet(m, from, dir, far) {
  const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  const at = (k) => [m.positions[k * 3], m.positions[k * 3 + 1], m.positions[k * 3 + 2]];
  let best = null;
  for (let t = 0; t < m.indices.length; t += 3) {
    const [a, b, c] = [0, 1, 2].map((k) => at(m.indices[t + k]));
    const e1 = b.map((v, i) => v - a[i]), e2 = c.map((v, i) => v - a[i]);
    const p = [dir[1] * e2[2] - dir[2] * e2[1], dir[2] * e2[0] - dir[0] * e2[2], dir[0] * e2[1] - dir[1] * e2[0]];
    const det = dot(e1, p);
    if (Math.abs(det) < 1e-12) continue;
    const s = from.map((v, i) => v - a[i]), u = dot(s, p) / det;
    if (u < 0 || u > 1) continue;
    const q = [s[1] * e1[2] - s[2] * e1[1], s[2] * e1[0] - s[0] * e1[2], s[0] * e1[1] - s[1] * e1[0]], v = dot(dir, q) / det;
    if (v < 0 || u + v > 1) continue;
    const along = dot(e2, q) / det;
    if (along > 0 && along < far && (best === null || along < best.along)) best = { along, down: m.normals[m.indices[t] * 3 + 1] < 0 };
  }
  return best;
}

test('the Building Forge on ARENA2: every way through a building at its floor that the classic leaves open (a gate, an arch, a passage) stays open', needsData, async () => {
  const { BUILDING_TABLE } = await import('../../../src/world/buildings/buildingTable.js');
  const { buildingModel } = await import('../../../src/world/buildings/buildingForge.js');
  const { Arch3dFile } = await import('../../../src/formats/arch3dFile.js');
  const { dfMeshToModel } = await import('../../../src/world/meshReader.js');
  const arch = new Arch3dFile();
  arch.load(new Uint8Array(readFileSync(join(ARENA2, 'ARCH3D.BSA'))));
  let ways = 0;
  for (const id of Object.keys(BUILDING_TABLE).map(Number)) {
    const b = BUILDING_TABLE[id];
    const classic = dfMeshToModel(arch.getMesh(arch.getRecordIndex(id)), () => ({ width: 1, height: 1 })), own = buildingModel(id);
    for (const axis of [0, 2]) {
      const other = 2 - axis, squares = axis === 0 ? b.grid[1] : b.grid[0], length = b.max[axis] - b.min[axis] + 2;
      // A line along `axis` through every other square's middle, clear at a walker's knee and chest both ways.
      for (let k = 0; k * 2 < squares; k++) {
        const across = b.min[other] + ((k * 2 + 0.5) * (b.max[other] - b.min[other])) / squares + 1e-3;
        const point = (along, y) => { const p = [0, y, 0]; p[axis] = along; p[other] = across; return p; };
        const clear = (m) => [0.5, 1.5].every((h) => [1, -1].every((sign) => {
          const dir = [0, 0, 0];
          dir[axis] = sign;
          return meet(m, point(sign > 0 ? b.min[axis] - 1 : b.max[axis] + 1, b.min[1] + h), dir, length) === null;
        }));
        if (!clear(classic)) continue;
        // A way, not a mass's hollow: over each point nothing or an underside; under it the ground, or a floor.
        let way = true;
        for (let along = b.min[axis] + 0.2; way && along < b.max[axis]; along += 0.4) {
          const over = meet(classic, point(along, b.min[1] + 0.05), [0, 1, 0], 100);
          const floor = b.min[1] > 0.01 ? meet(classic, point(along, b.min[1] + 0.5), [0, -1, 0], 0.6) : { down: false };
          way = (!over || over.down) && floor !== null && !floor.down;
        }
        if (!way) continue;
        ways++;
        assert.ok(clear(own), `${id}: the way along ${axis ? 'z' : 'x'} at ${across.toFixed(2)} shut`);
      }
    }
  }
  assert.ok(ways >= 800, `${ways} ways`);
});

test('the Building Forge on ARENA2: every door keeps its classic index and wears the picture of the classic door\'s own submesh, never a wall\'s beside it', needsData, async () => {
  const { BUILDING_TABLE } = await import('../../../src/world/buildings/buildingTable.js');
  const { buildingModel } = await import('../../../src/world/buildings/buildingForge.js');
  const { Arch3dFile } = await import('../../../src/formats/arch3dFile.js');
  const { dfMeshToModel, subMeshDoorType, DOOR_TYPE } = await import('../../../src/world/meshReader.js');
  const arch = new Arch3dFile();
  arch.load(new Uint8Array(readFileSync(join(ARENA2, 'ARCH3D.BSA'))));
  let doors = 0;
  for (const id of Object.keys(BUILDING_TABLE).map(Number)) {
    const measure = BUILDING_TABLE[id];
    if (!measure.doors) continue;
    const classic = dfMeshToModel(arch.getMesh(arch.getRecordIndex(id)), () => ({ width: 1, height: 1 }));
    assert.deepEqual(buildingModel(id).doors.map((door) => door.index), classic.doors.map((door) => door.index), `${id}: the classic's door indices`);
    const pictures = classic.subMeshes.filter((sm) => subMeshDoorType(sm.textureArchive, sm.textureRecord) !== DOOR_TYPE.NONE).map((sm) => `${sm.textureArchive}.${sm.textureRecord}`);
    assert.ok(pictures.includes(`${measure.doorLook[0]}.${measure.doorLook[1]}`), `${id}: its door wears ${measure.doorLook.slice(0, 2).join('.')}, the classic's door is ${pictures.join(', ')}`);
    doors++;
  }
  assert.ok(doors >= 350, `${doors} with doors`);
});
