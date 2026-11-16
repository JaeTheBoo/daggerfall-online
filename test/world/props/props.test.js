// The Prop Forge: each piece Daggerfall's rooms and yards stand is Daggerfall Online's own model under the classic id, in the
// box the classic filled, on its floor, its faces outward, in the pictures it wore; a seat where the seat law looks for
// one; a door where the classic had one, its way in clear.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PROP_ROLES, PROP_WOOD, PROP_SEAT_M, PROP_FAMILIES, propModel, registerPropModels } from '../../../src/world/props/propForge.js';
import { propParts, boxFrame, towardDoor, doorAxes } from '../../../src/world/props/propParts.js';
import { passageOf, carve, DOOR_FRAME_M } from '../../../src/world/props/propDoors.js';
import { PROP_TABLE } from '../../../src/world/props/propTable.js';
import { PIECES } from '../../../src/world/interior/fabricInteriorKit.js';
import { customModelFor } from '../../../src/world/customModels.js';
import { CHAIR_SEAT_MIN, CHAIR_SEAT_MAX } from '../../../src/world/chairSeat.js';
import { subMeshDoorType, DOOR_TYPE } from '../../../src/world/meshReader.js';

const ids = Object.keys(PROP_ROLES).map(Number);
const vertex = (m, k) => [m.positions[k * 3], m.positions[k * 3 + 1], m.positions[k * 3 + 2]];

test('the roles are the kit\'s: every piece of a room\'s part is the family of that part (the chest its own model)', () => {
  const family = { bed: 'bed', wardrobe: 'wardrobe', cupboard: 'cupboard', dresser: 'dresser', cabinet: 'cabinet', crate: 'crate', table: 'table', bigTable: 'table', counter: 'counter', chair: 'chair', bench: 'bench', hearth: 'hearth', pedestal: 'pedestal' };
  for (const [part, pieces] of Object.entries(PIECES)) {
    if (part === 'chest') continue;
    for (const id of pieces) {
      const want = part === 'bedWealthy' ? (id === pieces[0] ? 'canopy' : 'bed') : family[part];
      assert.equal(PROP_ROLES[id], want, `${id}: the ${part}'s`);
    }
  }
  assert.ok(ids.every((id) => PROP_TABLE[id]), 'each measured');
  assert.ok(ids.every((id) => typeof PROP_FAMILIES[PROP_ROLES[id]] === 'function'), 'each a family that builds');
  assert.deepEqual(Object.keys(PROP_TABLE).map(Number).sort((a, b) => a - b), [...ids].sort((a, b) => a - b), 'the table measures the roles, no more');
});

test('every piece fills its box: inside it, on its floor and touching each face (a piece with a door may stand short of all but its floor), its faces outward, in its own pictures, under a modest count', () => {
  for (const id of ids) {
    const m = propModel(id), box = PROP_TABLE[id];
    assert.ok(m, `${id}: a model`);
    const count = m.positions.length / 3;
    const lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
    for (let k = 0; k < count; k++) {
      const p = vertex(m, k);
      for (let axis = 0; axis < 3; axis++) {
        assert.ok(p[axis] >= box.min[axis] - 0.011 && p[axis] <= box.max[axis] + 0.011, `${id}: vertex ${k} inside the box (${p})`);
        lo[axis] = Math.min(lo[axis], p[axis]);
        hi[axis] = Math.max(hi[axis], p[axis]);
      }
    }
    assert.ok(Math.abs(lo[1] - box.min[1]) < 0.011, `${id}: on its floor`);
    if (!box.doors)
      for (let axis = 0; axis < 3; axis++) {
        assert.ok(lo[axis] - box.min[axis] < 0.011, `${id}: touches its low face on axis ${axis} (${(lo[axis] - box.min[axis]).toFixed(3)} short)`);
        assert.ok(box.max[axis] - hi[axis] < 0.011, `${id}: touches its high face on axis ${axis} (${(box.max[axis] - hi[axis]).toFixed(3)} short)`);
      }
    for (let t = 0; t < m.indices.length; t += 3) {
      const [a, b, c] = [0, 1, 2].map((k) => vertex(m, m.indices[t + k]));
      const n = [m.normals[m.indices[t] * 3], m.normals[m.indices[t] * 3 + 1], m.normals[m.indices[t] * 3 + 2]];
      const u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]], v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
      const cross = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
      assert.ok(cross[0] * n[0] + cross[1] * n[1] + cross[2] * n[2] > 0, `${id}: triangle ${t / 3} faces its normal`);
    }
    const allowed = new Set([...box.looks, PROP_WOOD, ...(box.doorLook ? [box.doorLook] : []), ...(box.bedding ? [box.bedding] : [])].map(([a, r]) => `${a}.${r}`));
    for (const sm of m.subMeshes) assert.ok(allowed.has(`${sm.textureArchive}.${sm.textureRecord}`), `${id}: wears ${sm.textureArchive}.${sm.textureRecord}, its own`);
    assert.ok(m.indices.length / 3 < 400, `${id}: ${m.indices.length / 3} triangles`);
    const xyz = ([x, y, z]) => ({ x, y, z });
    const doors = (box.doors ?? []).map((d, place) => ({ index: d.index ?? place, type: d.type, vert0: xyz(d.a), vert1: xyz(d.b), vert2: xyz(d.c), normal: xyz(d.n) }));
    assert.deepEqual(m.doors ?? [], doors, `${id}: the doors as measured`);
  }
});

const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const doorIds = ids.filter((id) => PROP_TABLE[id].doors);

/** Where a ray from `from` along `dir` first meets one of the model's triangles, if within `far`. */
function hit(m, from, dir, far) {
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
    if (along > 0 && along < far) return along;
  }
  return null;
}

test('a piece with a door keeps its way in clear: nothing of it stands before the door, seen from nine points across it', () => {
  assert.ok(doorIds.length >= 10, 'the huts, temples, tents, caves, boats and the great tree');
  for (const id of doorIds) {
    const m = propModel(id);
    for (const door of PROP_TABLE[id].doors) {
      const [corner, right, , down] = doorAxes(door).corners;
      for (const s of [0.25, 0.5, 0.75])
        for (const t of [0.25, 0.5, 0.75]) {
          const at = corner.map((v, i) => v + (right[i] - v) * s + (down[i] - v) * t + door.n[i] * 0.01);
          const blocked = hit(m, at, door.n, 2);
          assert.equal(blocked, null, `${id}: before its door at ${s},${t}, a face ${blocked?.toFixed(2)} m out`);
        }
    }
  }
});

test('a door wears its picture on its face, over its middle, and a frame round it', () => {
  for (const id of doorIds) {
    const m = propModel(id), box = PROP_TABLE[id];
    const look = box.doorLook;
    assert.notEqual(subMeshDoorType(look[0], look[1]), DOOR_TYPE.NONE, `${id}: its door wears a door's picture, not a wall's (${look})`);
    for (const door of box.doors) {
      const { centre, n } = doorAxes(door);
      const sm = m.subMeshes.find((x) => x.textureArchive === look[0] && x.textureRecord === look[1]);
      let over = false;
      for (let t = 0; sm && t < sm.primitiveCount; t++) {
        const tri = [0, 1, 2].map((k) => vertex(m, m.indices[sm.startIndex + t * 3 + k]));
        if (tri.some((p) => Math.abs(dot(p, n) - dot(centre, n) - 0.004) > 1e-4)) continue;
        if (hit({ positions: Float32Array.from(tri.flat()), indices: [0, 1, 2] }, centre.map((v, i) => v + n[i]), n.map((v) => -v), 2)) over = true;
      }
      assert.ok(over, `${id}: the door's picture over its middle`);
      const near = hit(m, centre.map((v, i) => v + n[i] * 0.01), [0, 1, 0], 3);
      assert.ok(near === null || near > 0, `${id}: a way up from the door's middle`);
    }
  }
  const frameAt = (id) => {
    const { centre, n, across, width } = doorAxes(PROP_TABLE[id].doors[0]);
    return hit(propModel(id), centre.map((v, i) => v - across[i] * (width / 2 + DOOR_FRAME_M / 2) + n[i] * 0.5), n.map((v) => -v), 1);
  };
  assert.ok(frameAt(41619) !== null && frameAt(41619) < 0.5, 'a hut\'s door framed: its jamb stands proud of the wall');
});

test('a door\'s passage cuts a face clean: what is kept and what is cut make the face, and nothing kept lies within', () => {
  const door = { a: [-0.5, 2, 0], b: [0.5, 2, 0], c: [0.5, 0, 0], n: [0, 0, 1] };
  const passage = passageOf(door);
  const v = (p) => ({ p, n: [0, 0, 1], uv: [p[0], p[1]] });
  const wall = [v([-3, 0, 1]), v([3, 0, 1]), v([3, 3, 1]), v([-3, 3, 1])];
  const area = (poly) => {
    let sum = 0;
    for (let k = 1; k < poly.length - 1; k++) {
      const [a, b, c] = [poly[0].p, poly[k].p, poly[k + 1].p];
      sum += Math.abs((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])) / 2;
    }
    return sum;
  };
  const { kept, cut } = carve(wall, passage);
  assert.ok(cut, 'a wall a metre before the door is cut');
  assert.ok(Math.abs(kept.reduce((sum, poly) => sum + area(poly), 0) + area(cut) - 18) < 1e-9, 'kept and cut make the wall');
  assert.ok(Math.abs(area(cut) - (1 + 0.12) * (2 + 0.06 - 0.005)) < 1e-9, 'the cut is the door a hand wider, from just over its sill');
  for (const poly of kept) for (const x of poly) assert.ok(x.uv[0] === x.p[0] || Math.abs(x.uv[0] - x.p[0]) < 1e-12, 'a new corner\'s picture place follows it');
  const behind = [v([-3, 0, -1]), v([3, 0, -1]), v([3, 3, -1])];
  assert.deepEqual(carve(behind, passage), { kept: [behind], cut: null }, 'a face behind the door is whole');
});

test('a piece with a door is built turned to face it, whichever way it faces', () => {
  const fit = boxFrame({ min: [-2, 0, -3], max: [2, 2, 3] });
  for (const n of [[0, 0, 1], [0, 0, -1], [1, 0, 0], [-1, 0, 0]]) {
    const door = { a: [0, 1, 0], b: [0, 1, 0], c: [0, 0, 0], n };
    const parts = propParts();
    const view = towardDoor(parts, fit, [door]);
    assert.ok(view.doors[0].n[2] > 0.99, `${n}: the door faces +z in the family's frame`);
    view.add.box([0, 0, 1, 1], [view.fit.x0, view.fit.x1], [0, 1], [view.fit.z1 - 0.1, view.fit.z1]);
    const m = parts.model();
    const along = (k) => dot([m.positions[k * 3], m.positions[k * 3 + 1], m.positions[k * 3 + 2]], n);
    const reach = Math.max(...Array.from({ length: m.positions.length / 3 }, (_, k) => along(k)));
    assert.ok(Math.abs(reach - Math.max(...[0, 2].map((axis) => Math.abs(n[axis]) * (n[axis] > 0 ? [2, 0, 3][axis] : [2, 0, 3][axis])))) < 1e-9, `${n}: the family's front stands on the door's side`);
  }
});

test('a round piece fills its box: a filled ring touches all four sides whatever its count', () => {
  for (const sides of [5, 6, 8, 9, 12]) {
    const parts = propParts();
    parts.prism([0, 0, 1, 1], 1, -2, 3, 1.5, 0, 1, sides, { fill: true });
    const m = parts.model();
    const xs = [], zs = [];
    for (let k = 0; k < m.positions.length / 3; k++) {
      xs.push(m.positions[k * 3]);
      zs.push(m.positions[k * 3 + 2]);
    }
    assert.ok(Math.abs(Math.min(...xs) + 2) < 1e-5 && Math.abs(Math.max(...xs) - 4) < 1e-5, `${sides} sides: across x`);
    assert.ok(Math.abs(Math.min(...zs) + 3.5) < 1e-5 && Math.abs(Math.max(...zs) + 0.5) < 1e-5, `${sides} sides: across z`);
  }
});

test('a piece wears its own pictures, its first among them, each laid at PROP_TEXELS_M by the face\'s own plane', async () => {
  const { PROP_TEXELS_M } = await import('../../../src/world/props/propForge.js');
  for (const id of ids) {
    const m = propModel(id), box = PROP_TABLE[id];
    const [first] = box.looks;
    assert.ok(m.subMeshes.some((sm) => sm.textureArchive === first[0] && sm.textureRecord === first[1]), `${id}: wears ${first[0]}.${first[1]}`);
    const sizeOf = new Map([...box.looks, PROP_WOOD, ...(box.doorLook ? [box.doorLook] : []), ...(box.bedding ? [box.bedding] : [])].map(([a, r, w, h]) => [`${a}.${r}`, [w, h]]));
    // A door's picture is laid once over the door, not by the metre.
    const onDoor = (i) => (box.doors ?? []).some((door) => {
      const { n, centre } = doorAxes(door);
      return Math.abs(dot(vertex(m, i), n) - dot(centre, n) - 0.004) < 1e-4 && dot([m.normals[i * 3], m.normals[i * 3 + 1], m.normals[i * 3 + 2]], n) > 0.999;
    });
    for (const sm of m.subMeshes) {
      const [w, h] = sizeOf.get(`${sm.textureArchive}.${sm.textureRecord}`);
      for (let t = 0; t < sm.primitiveCount; t++) {
        const [i, j] = [m.indices[sm.startIndex + t * 3], m.indices[sm.startIndex + t * 3 + 1]];
        if (onDoor(i) && onDoor(j)) continue;
        // A picture laid once over its face (a sign's board, an inscription, a pair of doors) keeps within the picture.
        const tri = [0, 1, 2].map((k) => m.indices[sm.startIndex + t * 3 + k]);
        if (tri.every((v) => [m.uvs[v * 2], m.uvs[v * 2 + 1]].every((x) => x >= -1e-6 && x <= 1 + 1e-6)) && tri.some((v) => [m.uvs[v * 2], m.uvs[v * 2 + 1]].some((x) => x === 0 || x === 1))) continue;
        const n = [0, 1, 2].map((k) => Math.abs(m.normals[i * 3 + k]));
        const [ua, va] = n[0] >= n[1] && n[0] >= n[2] ? [2, 1] : n[1] >= n[2] ? [0, 2] : [0, 1];
        const du = m.positions[j * 3 + ua] - m.positions[i * 3 + ua], dv = m.positions[j * 3 + va] - m.positions[i * 3 + va];
        assert.ok(Math.abs(Math.abs(m.uvs[j * 2] - m.uvs[i * 2]) - (Math.abs(du) * PROP_TEXELS_M) / w) < 1e-4, `${id}: u at ${PROP_TEXELS_M} texels a metre`);
        assert.ok(Math.abs(Math.abs(m.uvs[j * 2 + 1] - m.uvs[i * 2 + 1]) - (Math.abs(dv) * PROP_TEXELS_M) / h) < 1e-4, `${id}: v at ${PROP_TEXELS_M} texels a metre`);
      }
    }
  }
});

test('a chair\'s and a bench\'s seat stands where the seat law probes: an upward face over the box\'s middle, its height in the law\'s band - a chair\'s at the law\'s own', () => {
  for (const id of ids.filter((k) => PROP_ROLES[k] === 'chair' || PROP_ROLES[k] === 'bench')) {
    const m = propModel(id), box = PROP_TABLE[id];
    const mx = (box.min[0] + box.max[0]) / 2, mz = (box.min[2] + box.max[2]) / 2;
    let seat = -Infinity;
    for (let t = 0; t < m.indices.length; t += 3) {
      const tri = [0, 1, 2].map((k) => vertex(m, m.indices[t + k]));
      if (m.normals[m.indices[t] * 3 + 1] < 0.99) continue;
      const xs = tri.map((p) => p[0]), zs = tri.map((p) => p[2]);
      if (mx < Math.min(...xs) || mx > Math.max(...xs) || mz < Math.min(...zs) || mz > Math.max(...zs)) continue;
      const y = tri[0][1] - box.min[1];
      if (y >= CHAIR_SEAT_MIN && y <= CHAIR_SEAT_MAX) seat = Math.max(seat, y);
    }
    assert.ok(seat >= CHAIR_SEAT_MIN, `${id}: a seat over its middle`);
    if (PROP_ROLES[id] === 'chair') assert.ok(Math.abs(seat - PROP_SEAT_M) < 1e-5, `${id}: at the law's own height (${seat})`);
  }
});

test('the families\' own marks: a wide wardrobe four doors and a narrow one two; a table on its four legs, long or short, as Daggerfall\'s; a canopy bed\'s posts to its top', () => {
  const partsAt = (id, test) => {
    const m = propModel(id);
    let n = 0;
    for (let t = 0; t < m.indices.length; t += 6) if (test([0, 1, 2].map((k) => vertex(m, m.indices[t + k])))) n++;
    return n;
  };
  const front = (id) => partsAt(id, (tri) => tri.every((p) => Math.abs(p[2] - PROP_TABLE[id].max[2] + 0.03 * 0.4) < 1e-6));
  assert.equal(front(41004), 2 * front(41003), 'the wide wardrobe twice the doors');
  const legs = (id) => {
    const m = propModel(id), floor = PROP_TABLE[id].min[1], feet = [];
    for (let t = 0; t < m.indices.length; t += 3) {
      const tri = [0, 1, 2].map((k) => vertex(m, m.indices[t + k]));
      if (!tri.some((p) => Math.abs(p[1] - floor) < 1e-6)) continue;
      const [x, z] = [0, 2].map((axis) => tri.reduce((sum, p) => sum + p[axis], 0) / 3);
      if (!feet.some(([fx, fz]) => Math.hypot(fx - x, fz - z) < 0.3)) feet.push([x, z]);
    }
    return feet.length;
  };
  assert.equal(legs(41121), 4, 'the long table on four legs');
  assert.equal(legs(41108), 4, 'the short table on four legs');
  const tall = partsAt(41002, (tri) => tri.some((p) => Math.abs(p[1] - PROP_TABLE[41002].max[1]) < 1e-6));
  assert.ok(tall >= 4, 'the canopy\'s posts and frame reach its top');
});

test('registered on the custom-model door: each piece answered by its family\'s model, once', () => {
  registerPropModels();
  registerPropModels();
  for (const id of ids) assert.deepEqual(Array.from(customModelFor(id).positions), Array.from(propModel(id).positions), `${id}`);
  assert.equal(propModel(99999), null, 'an id the Prop Forge does not stand');
});
