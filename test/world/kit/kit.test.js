// The Room Kit: each piece of the rooms' kit is Daggerfall Online's own model under the classic id, its faces on its plan in
// their pictures, inside its box, faced into its room; a skirting where a wall meets a floor and a cornice where it meets
// a ceiling; its doors kept and framed. A piece a forge stands is the forge's wherever a host asks for the classic one.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { KIT_TABLE } from '../../../src/world/kit/kitTable.js';
import { roomKitModel, registerKitModels, SKIRTING_M } from '../../../src/world/kit/roomKit.js';
import { forgedModel, isForgedId } from '../../../src/world/forgedModels.js';
import { registerPropModels } from '../../../src/world/props/propForge.js';
import { registerBuildingModels } from '../../../src/world/buildings/buildingForge.js';
import { customModelFor } from '../../../src/world/customModels.js';
import { boxFrame, doorAxes } from '../../../src/world/props/propParts.js';
import { DOOR_FRAME_M } from '../../../src/world/props/propDoors.js';

const ids = Object.keys(KIT_TABLE).map(Number);
const models = new Map(ids.map((id) => [id, roomKitModel(id)]));
const vertex = (m, k) => [m.positions[k * 3], m.positions[k * 3 + 1], m.positions[k * 3 + 2]];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const NORMALS = [[-1, 0, 0], [1, 0, 0], [0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1]];

function hit(m, from, dir, far, all = null) {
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
    if (along > 0 && along < far) {
      all?.push(along);
      if (best === null || along < best) best = along;
    }
  }
  return best;
}

test('every piece of the rooms\' kit a town\'s interiors place is measured, its plan inside its box', () => {
  assert.ok(ids.length >= 740, `${ids.length} pieces`);
  for (const id of ids) {
    const k = KIT_TABLE[id];
    assert.ok(k.faces.length + (k.sloped?.length ?? 0) > 0, `${id}: a face`);
    for (const [side, plane, u0, v0, u1, v1] of k.faces) {
      const axis = side >> 1;
      const [u, v] = [0, 1, 2].filter((other) => other !== axis);
      assert.ok(plane >= k.min[axis] - 1e-3 && plane <= k.max[axis] + 1e-3 && u0 >= k.min[u] - 1e-3 && u1 <= k.max[u] + 1e-3 && v0 >= k.min[v] - 1e-3 && v1 <= k.max[v] + 1e-3 && u0 < u1 && v0 < v1, `${id}: a face in its box`);
    }
  }
});

test('every piece stands in its box, its faces wound to their normals, in its own pictures, its doors as measured', () => {
  for (const id of ids) {
    const m = models.get(id), k = KIT_TABLE[id];
    for (let i = 0; i < m.positions.length / 3; i++) {
      const p = vertex(m, i);
      for (let axis = 0; axis < 3; axis++) assert.ok(p[axis] >= k.min[axis] - 0.011 && p[axis] <= k.max[axis] + 0.011, `${id}: vertex ${i} inside the box`);
    }
    for (let t = 0; t < m.indices.length; t += 3) {
      const [a, b, c] = [0, 1, 2].map((j) => vertex(m, m.indices[t + j]));
      const n = [m.normals[m.indices[t] * 3], m.normals[m.indices[t] * 3 + 1], m.normals[m.indices[t] * 3 + 2]];
      const u = b.map((v, i) => v - a[i]), v = c.map((x, i) => x - a[i]);
      assert.ok(dot([u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]], n) > 0, `${id}: triangle ${t / 3} faces its normal`);
    }
    const own = new Set(k.pictures.map(([a, r]) => `${a}.${r}`));
    for (const sm of m.subMeshes) assert.ok(own.has(`${sm.textureArchive}.${sm.textureRecord}`), `${id}: wears ${sm.textureArchive}.${sm.textureRecord}, its own`);
    const xyz = ([x, y, z]) => ({ x, y, z });
    assert.deepEqual(m.doors ?? [], (k.doors ?? []).map((d, place) => ({ index: d.index ?? place, type: d.type, vert0: xyz(d.a), vert1: xyz(d.b), vert2: xyz(d.c), normal: xyz(d.n) })), `${id}: the doors as measured`);
  }
});

test('each face of a piece\'s plan is laid where the plan stands it, each kept triangle where it stood', () => {
  for (const id of ids) {
    const m = models.get(id);
    for (const [side, plane, u0, v0, u1, v1] of KIT_TABLE[id].faces) {
      const axis = side >> 1, normal = NORMALS[side];
      const [u, v] = [0, 1, 2].filter((other) => other !== axis);
      const middle = [0, 0, 0];
      middle[axis] = plane;
      middle[u] = (u0 + u1) / 2 + 1e-3;
      middle[v] = (v0 + v1) / 2 + 2e-3;
      const from = middle.map((value, i) => value + normal[i] * 0.2);
      const met = [];
      hit(m, from, normal.map((value) => -value), 0.25, met);
      assert.ok(met.some((value) => Math.abs(value - 0.2) < 0.005), `${id}: the face on side ${side} at ${plane} laid (${met})`);
    }
    for (const [, ...flat] of KIT_TABLE[id].sloped ?? []) {
      const corners = [flat.slice(0, 3), flat.slice(3, 6), flat.slice(6, 9)];
      const e1 = corners[1].map((v, i) => v - corners[0][i]), e2 = corners[2].map((v, i) => v - corners[0][i]);
      const cross = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
      const length = Math.hypot(...cross);
      if (length < 1e-6) continue;
      const normal = cross.map((v) => v / length);
      const middle = [0, 1, 2].map((i) => (corners[0][i] + corners[1][i] + corners[2][i]) / 3);
      const met = [];
      hit(m, middle.map((v, i) => v + normal[i] * 0.2), normal.map((v) => -v), 0.25, met);
      assert.ok(met.some((value) => Math.abs(value - 0.2) < 0.005), `${id}: a kept triangle laid`);
    }
  }
});

test('a wall meeting a floor takes a skirting off it, a wall under a ceiling a cornice; a door a frame', () => {
  const lips = (m, y) => {
    let n = 0;
    for (let t = 0; t < m.indices.length; t += 3) {
      const ys = [0, 1, 2].map((j) => vertex(m, m.indices[t + j])[1]);
      if (m.normals[m.indices[t] * 3 + 1] > 0.99 && ys.every((value) => Math.abs(value - y) < 1e-4)) n++;
    }
    return n;
  };
  const room = KIT_TABLE[31006];
  const floor = room.faces.find((face) => face[0] === 3)[1];
  assert.ok(lips(models.get(31006), floor + SKIRTING_M[0]) >= 4, 'a room cell\'s walls each take a skirting\'s lip');
  const withDoors = ids.filter((id) => KIT_TABLE[id].doors);
  assert.ok(withDoors.length >= 80, `${withDoors.length} pieces with doors`);
  // A frame's own triangles: off the door's plane, inside its frame's square and its depth. A door with room behind it
  // in the box takes its jambs at least (two blocks); a flat panel's box has none, and a frame there would leave it.
  let framed = 0;
  for (const id of withDoors) {
    const m = models.get(id), k = KIT_TABLE[id], fit = boxFrame(k);
    for (const door of k.doors) {
      const { corners, centre, n, across, up } = doorAxes(door);
      const plane = dot(n, centre), wide = corners.map((p) => dot(p, across)), tall = corners.map((p) => dot(p, up));
      const within = (p) => dot(p, across) >= Math.min(...wide) - DOOR_FRAME_M - 1e-3 && dot(p, across) <= Math.max(...wide) + DOOR_FRAME_M + 1e-3 && dot(p, up) >= Math.min(...tall) - DOOR_FRAME_M - 1e-3 && dot(p, up) <= Math.max(...tall) + DOOR_FRAME_M + 1e-3 && dot(p, n) - plane >= -0.501 && dot(p, n) - plane <= 0.05;
      let own = 0;
      for (let t = 0; t < m.indices.length; t += 3) {
        const tri = [0, 1, 2].map((j) => vertex(m, m.indices[t + j]));
        if (tri.every(within) && tri.some((p) => Math.abs(dot(p, n) - plane) > 1e-4)) own++;
      }
      const behind = [[fit.x0, fit.x1], [fit.y0, fit.y1], [fit.z0, fit.z1]].reduce((least, [lo, hi], axis) => Math.min(least, n[axis] > 0.9 ? centre[axis] - lo : n[axis] < -0.9 ? hi - centre[axis] : Infinity), Infinity);
      if (behind > 0.03) {
        assert.ok(own >= 24, `${id}: its door framed, ${own} triangles of its frame`);
        framed++;
      } else assert.equal(own, 0, `${id}: a flat panel's door, no frame out of its box`);
    }
  }
  assert.ok(framed >= 1, `${framed} doors framed`);
});

test('a forge\'s piece is the forge\'s wherever a host asks for the classic one; registered once', () => {
  registerPropModels();
  registerBuildingModels();
  registerKitModels();
  registerKitModels();
  for (const id of [31006, 41000, 444, 446, 41206]) {
    assert.ok(isForgedId(id), `${id}: forged`);
    assert.equal(forgedModel(id), customModelFor(id), `${id}: the forge's own model`);
  }
  assert.equal(forgedModel(99999), null, 'an id no forge stands');
  for (const id of ids.slice(0, 40)) assert.deepEqual(Array.from(customModelFor(id).positions), Array.from(models.get(id).positions), `${id}`);
  assert.equal(roomKitModel(99999), null);
});
