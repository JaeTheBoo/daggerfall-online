// The Building Forge: each town building is Daggerfall Online's own model under the classic id, in the box the classic filled,
// standing on its plan - solid where the classic stood solid, open beneath its covered ways and on its open ground -
// its faces outward, in the pictures it wore, its doors kept, clear and framed, its windows clear of them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { BUILDING_TABLE } from '../../../src/world/buildings/buildingTable.js';
import { buildingModel, registerBuildingModels } from '../../../src/world/buildings/buildingForge.js';
import { doorAxes } from '../../../src/world/props/propParts.js';
import { customModelFor } from '../../../src/world/customModels.js';
import { isExteriorWindow } from '../../../src/world/climateSwaps.js';
import { GATE_OPENING, WALL_MODELS } from '../../../src/world/townWalls.js';
import { subMeshDoorType, DOOR_TYPE, GLOBAL_SCALE } from '../../../src/world/meshReader.js';
import { modelMeasure } from '../../../src/world/forgedModels.js';

const ids = Object.keys(BUILDING_TABLE).map(Number);
const models = new Map(ids.map((id) => [id, buildingModel(id)]));
const vertex = (m, k) => [m.positions[k * 3], m.positions[k * 3 + 1], m.positions[k * 3 + 2]];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

/** The nearest of the model's triangles a ray from `from` along `dir` meets within `far`, or null. */
function hit(m, from, dir, far) {
  let best = null;
  for (let t = 0; t < m.indices.length; t += 3) {
    const [a, b, c] = [0, 1, 2].map((k) => vertex(m, m.indices[t + k]));
    const e1 = b.map((v, i) => v - a[i]), e2 = c.map((v, i) => v - a[i]);
    const p = [dir[1] * e2[2] - dir[2] * e2[1], dir[2] * e2[0] - dir[0] * e2[2], dir[0] * e2[1] - dir[1] * e2[0]];
    const det = dot(e1, p);
    if (Math.abs(det) < 1e-12) continue;
    const s = from.map((v, i) => v - a[i]);
    const u = dot(s, p) / det;
    if (u < 0 || u > 1) continue;
    const q = [s[1] * e1[2] - s[2] * e1[1], s[2] * e1[0] - s[0] * e1[2], s[0] * e1[1] - s[1] * e1[0]];
    const v = dot(dir, q) / det;
    if (v < 0 || u + v > 1) continue;
    const along = dot(e2, q) / det;
    if (along > 0 && along < far && (best === null || along < best)) best = along;
  }
  return best;
}

/** A plan's squares in metres. */
const squares = (b) => {
  const stepX = (b.max[0] - b.min[0]) / b.grid[0], stepZ = (b.max[2] - b.min[2]) / b.grid[1];
  return { stepX, stepZ, x: (column) => b.min[0] + column * stepX, z: (row) => b.min[2] + row * stepZ };
};

test('every town building a block places is measured: a plan inside its grid, each wing\'s eaves no higher than its ridge', () => {
  assert.ok(ids.length >= 380, `${ids.length} buildings`);
  for (const id of ids) {
    const b = BUILDING_TABLE[id];
    assert.ok(b.plan.length > 0, `${id}: a plan`);
    for (const wing of b.plan) {
      assert.ok(wing.eaves <= wing.ridge, `${id}: eaves under ridge`);
      for (const [c0, r0, c1, r1] of wing.rects) assert.ok(c0 >= 0 && r0 >= 0 && c1 <= b.grid[0] && r1 <= b.grid[1] && c0 < c1 && r0 < r1, `${id}: a rectangle in the grid`);
    }
  }
});

test('every building stands in its box, its faces outward, in its own pictures, its doors as measured', () => {
  for (const id of ids) {
    const m = models.get(id), b = BUILDING_TABLE[id];
    let lowest = Infinity;
    for (let k = 0; k < m.positions.length / 3; k++) {
      const p = vertex(m, k);
      for (let axis = 0; axis < 3; axis++) assert.ok(p[axis] >= b.min[axis] - 0.011 && p[axis] <= b.max[axis] + 0.011, `${id}: vertex ${k} inside the box (${p})`);
      lowest = Math.min(lowest, p[1]);
    }
    if (b.plan.some((wing) => wing.low === undefined)) assert.ok(lowest - b.min[1] < 0.011, `${id}: on its floor`);
    for (let t = 0; t < m.indices.length; t += 3) {
      const [a, bb, c] = [0, 1, 2].map((k) => vertex(m, m.indices[t + k]));
      const n = [m.normals[m.indices[t] * 3], m.normals[m.indices[t] * 3 + 1], m.normals[m.indices[t] * 3 + 2]];
      const u = bb.map((v, i) => v - a[i]), v = c.map((x, i) => x - a[i]);
      const cross = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
      assert.ok(dot(cross, n) > 0, `${id}: triangle ${t / 3} faces its normal`);
    }
    const allowed = new Set([...b.walls, ...b.roofs, ...b.looks, ...(b.glass ? [b.glass] : []), ...(b.doorLook ? [b.doorLook] : [])].map(([x, r]) => `${x}.${r}`));
    for (const sm of m.subMeshes) assert.ok(allowed.has(`${sm.textureArchive}.${sm.textureRecord}`), `${id}: wears ${sm.textureArchive}.${sm.textureRecord}, its own`);
    const xyz = ([x, y, z]) => ({ x, y, z });
    const doors = (b.doors ?? []).map((d, place) => ({ index: d.index ?? place, type: d.type, vert0: xyz(d.a), vert1: xyz(d.b), vert2: xyz(d.c), normal: xyz(d.n) }));
    assert.deepEqual(m.doors ?? [], doors, `${id}: the doors as measured`);
  }
  // Daggerfall Unity counts each door submesh's doors from 0, and saves and anchors match a door on that index.
  for (const [id, indices] of [[444, [0, 1, 2, 0]], [521, [0, 1, 2, 3, 0, 1, 2, 3, 4, 5]], [522, [0, 0]]])
    assert.deepEqual(models.get(id).doors.map((door) => door.index), indices, `${id}: the classic's door indices`);
});

test('a building stands on its plan: solid to its eaves, open beneath its covered ways, its open ground clear to walk', () => {
  for (const id of ids) {
    const m = models.get(id), b = BUILDING_TABLE[id];
    const { stepX, stepZ, x, z } = squares(b);
    const owned = new Set();
    // A wing's middle in a door's way (four metres out, over its sill) is the door's: cut clear, not stood.
    const inWay = (point, top) => (b.doors ?? []).some((door) => {
      const { centre, n, across, width } = doorAxes(door);
      const out = dot(point.map((v, i) => v - centre[i]), n), side = Math.abs(dot(point.map((v, i) => v - centre[i]), across));
      return out > 0 && out < 4 && side < width / 2 + 0.1 && top > Math.min(door.a[1], door.b[1], door.c[1]) + 0.5;
    });
    for (const wing of b.plan)
      for (const [c0, r0, c1, r1, stepTop] of wing.rects) {
        for (let row = r0; row < r1; row++) for (let column = c0; column < c1; column++) owned.add(row * b.grid[0] + column);
        // The middle square's middle: a wing's eaves are its squares' lowest top, and a valley may run on a square's edge.
        const centre = [x(Math.floor((c0 + c1) / 2)) + stepX / 2, 0, z(Math.floor((r0 + r1) / 2)) + stepZ / 2];
        if (inWay(centre, stepTop ?? wing.eaves)) continue;
        const down = hit(m, [centre[0] + 1e-3, b.max[1] + 1, centre[2] + 2e-3], [0, -1, 0], b.max[1] - b.min[1] + 2);
        assert.ok(down !== null, `${id}: something over the wing's middle`);
        const top = b.max[1] + 1 - down;
        // A measured roof's slope is one plane over faces a few centimetres from flat: a hand's grace under the eaves.
        assert.ok(top >= (stepTop ?? wing.eaves) - 0.05, `${id}: the wing's middle stands to its top (${top.toFixed(2)} for ${stepTop ?? wing.eaves})`);
        if (wing.low !== undefined) {
          const up = hit(m, [centre[0] + 1e-3, b.min[1] + 0.05, centre[2] + 2e-3], [0, 1, 0], b.max[1] - b.min[1]);
          assert.ok(up !== null && b.min[1] + 0.05 + up >= wing.low - 0.02, `${id}: open beneath the covered way to its low (${up === null ? 'nothing over' : (b.min[1] + 0.05 + up).toFixed(2)} for ${wing.low}, rect ${[c0, r0, c1, r1]})`);
        }
      }
    // Open ground a square clear of every wing: nothing over it to a walker's height.
    let checked = 0;
    for (let row = 1; row < b.grid[1] - 1 && checked < 40; row += 2)
      for (let column = 1; column < b.grid[0] - 1 && checked < 40; column += 2) {
        const around = [-1, 0, 1].every((dr) => [-1, 0, 1].every((dc) => !owned.has((row + dr) * b.grid[0] + column + dc)));
        if (!around) continue;
        checked++;
        const centre = [x(column) + stepX / 2, b.min[1] + 0.05, z(row) + stepZ / 2];
        assert.equal(hit(m, centre, [0, 1, 0], 1.8), null, `${id}: open ground at ${column},${row} clear to walk`);
      }
  }
});

test('a town gate (446) is open: rays through its passage, a post\'s width in from each side, meet nothing; a covered way stays open under its ceiling', () => {
  const m = models.get(WALL_MODELS.gate), b = BUILDING_TABLE[WALL_MODELS.gate];
  const { along, half } = GATE_OPENING;
  for (let x = along - half + 0.9; x <= along + half - 0.9; x += 0.5)
    for (const y of [0.5, 1.5, 3])
      for (const sign of [1, -1]) {
        const from = [x, y, sign > 0 ? b.min[2] - 1 : b.max[2] + 1];
        assert.equal(hit(m, from, [0, 0, sign], b.max[2] - b.min[2] + 2), null, `the gate shut at x ${x.toFixed(2)}, y ${y}`);
      }
  const over = hit(m, [along, 0.05, 0.1], [0, 1, 0], b.max[1]);
  assert.ok(over !== null && over > 4.5, `the passage roofed over its way: ${over?.toFixed(2)}`);
});

test('a gatehouse\'s vault (446) opens over its wall walk as the classic\'s arches do: rays along the walk through each arch meet nothing, and its ceiling stands over them', () => {
  const m = models.get(WALL_MODELS.gate), b = BUILDING_TABLE[WALL_MODELS.gate];
  assert.ok(b.vaults?.length, 'the gatehouse keeps its vault');
  for (const z of [-2.2, 2.2]) {
    for (const y of [7.2, 8.4])
      assert.equal(hit(m, [b.max[0] + 1, y, z], [-1, 0, 0], 7.2), null, `the vault shut at z ${z}, y ${y}`);
    const over = hit(m, [9.6 + 1.6 * Math.sign(z), 7, z], [0, 1, 0], 5);
    assert.ok(over !== null && 7 + over < 10.6, `the arch's ceiling over the walk at z ${z}: ${over === null ? 'nothing' : (7 + over).toFixed(2)}`);
  }
});

test('a tower\'s crown (852) stands octagonal over its corbel, as the classic\'s does: its corners cut on the diagonal', () => {
  const m = models.get(852);
  for (const [sx, sz] of [[1, 1], [1, -1], [-1, 1], [-1, -1]]) {
    const from = [sx * 7.4, 12, sz * 7.4], way = [-sx / Math.SQRT2, 0, -sz / Math.SQRT2];
    const ahead = hit(m, from, way, 10);
    // the box's corner stands 1.41 m along the ray; the classic's diagonal face about 2 m further in
    assert.ok(ahead !== null && ahead - Math.SQRT2 > 1.2, `the crown's corner ${sx},${sz}: met ${ahead === null ? 'never' : (ahead - Math.SQRT2).toFixed(2)} m in from the box's corner`);
  }
});

test('a dormer stands closed: its gable is walled from the roof it stands on up to its own roof (900)', () => {
  const m = models.get(900);
  for (const x of [-4.8, 4.8]) {
    const ahead = hit(m, [x, 17, -3], [0, 0, 1], 4);
    assert.ok(ahead !== null && ahead < 2.2, `the dormer at x ${x}: its gable ${ahead === null ? 'open' : (ahead - 2).toFixed(2)} m from its edge`);
  }
});

test('a building\'s way in is clear: nothing of it stands within two metres before a door, seen from nine points across it; each door pictured', () => {
  const withDoors = ids.filter((id) => BUILDING_TABLE[id].doors);
  assert.ok(withDoors.length >= 350, `${withDoors.length} buildings with doors`);
  for (const id of withDoors) {
    const m = models.get(id), b = BUILDING_TABLE[id];
    for (const door of b.doors) {
      const { corners, n, centre } = doorAxes(door);
      const [corner, right, , down] = corners;
      for (const s of [0.25, 0.5, 0.75])
        for (const t of [0.25, 0.5, 0.75]) {
          const at = corner.map((v, i) => v + (right[i] - v) * s + (down[i] - v) * t + n[i] * 0.01);
          const blocked = hit(m, at, n, 1.9);
          assert.equal(blocked, null, `${id}: before its door at ${s},${t}, a face ${blocked?.toFixed(2)} m out`);
        }
      const look = b.doorLook;
      assert.notEqual(subMeshDoorType(look[0], look[1]), DOOR_TYPE.NONE, `${id}: its door wears a door's picture, not a wall's (${look})`);
      const pictured = m.subMeshes
        .filter((sm) => sm.textureArchive === look[0] && sm.textureRecord === look[1])
        .some((sm) => hit({ positions: m.positions, indices: m.indices.slice(sm.startIndex, sm.startIndex + sm.primitiveCount * 3) }, centre.map((v, i) => v + n[i]), n.map((v) => -v), 1.01) !== null);
      assert.ok(pictured, `${id}: its door's picture over the door's middle`);
    }
  }
});

test('windows: a building with glass wears it on its walls where the classic\'s panes stood, never over a door; one without wears none', () => {
  let walls = 0;
  for (const id of ids) {
    const m = models.get(id), b = BUILDING_TABLE[id];
    const glass = m.subMeshes.filter((sm) => isExteriorWindow(sm.textureArchive, sm.textureRecord));
    if (!b.glass) {
      assert.equal(glass.length, 0, `${id}: no glass of its own, none worn`);
      continue;
    }
    for (const sm of glass)
      for (let t = 0; t < sm.primitiveCount; t++) {
        const tri = [0, 1, 2].map((k) => vertex(m, m.indices[sm.startIndex + t * 3 + k]));
        assert.ok(Math.abs(m.normals[m.indices[sm.startIndex + t * 3] * 3 + 1]) < 1e-6, `${id}: glass on an upright wall`);
        for (const door of b.doors ?? []) {
          const { corners } = doorAxes(door);
          const overlap = [0, 1, 2].every((axis) => Math.min(...tri.map((p) => p[axis])) < Math.max(...corners.map((p) => p[axis])) + 0.25 && Math.max(...tri.map((p) => p[axis])) > Math.min(...corners.map((p) => p[axis])) - 0.25);
          assert.ok(!overlap, `${id}: a window over a door`);
        }
      }
    if (glass.length) walls++;
  }
  assert.ok(walls >= 250, `${walls} buildings with windows`);
});

test('registered on the custom-model door: each building answered by its own model, once', () => {
  registerBuildingModels();
  registerBuildingModels();
  for (const id of ids.slice(0, 60)) assert.deepEqual(Array.from(customModelFor(id).positions), Array.from(models.get(id).positions), `${id}`);
  assert.equal(buildingModel(99999), null, 'an id the Building Forge does not stand');
});

test('a forged building is measured as it stands: modelMeasure reads its own extent and reach, never the classic box; an id no forge stands reads ARCH3D', () => {
  registerBuildingModels();
  const arch = { getRecordIndex: (id) => (id === 99999 ? 0 : 109), getMesh: () => ({ size: { x: 1, y: 2, z: 3 }, radius: 4 }) };
  for (const id of [109, 444, 909]) {
    const m = models.get(id), lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
    let far = 0;
    for (let k = 0; k < m.positions.length / 3; k++) {
      const p = vertex(m, k);
      p.forEach((v, axis) => { lo[axis] = Math.min(lo[axis], v); hi[axis] = Math.max(hi[axis], v); });
      far = Math.max(far, Math.hypot(...p));
    }
    const { size, radius } = modelMeasure(arch, id);
    assert.deepEqual([size.x, size.y, size.z].map((v) => Math.round(v * GLOBAL_SCALE * 1000)), hi.map((v, axis) => Math.round((v - lo[axis]) * 1000)), `${id}: its own extent`);
    assert.ok(Math.abs(radius * GLOBAL_SCALE - far) < 1e-3, `${id}: its own reach`);
  }
  assert.deepEqual(modelMeasure(arch, 99999), { size: { x: 1, y: 2, z: 3 }, radius: 4 }, 'ARCH3D\'s record');
});
