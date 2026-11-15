// The Prop Forge: each piece Daggerfall's rooms stand is DFO Online's own model under the classic id, in the box the
// classic filled, on its floor, its faces outward, in the pictures it wore; a seat where the seat law looks for one.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PROP_ROLES, PROP_WOOD, PROP_SEAT_M, propModel, registerPropModels } from '../../../src/world/props/propForge.js';
import { PROP_TABLE } from '../../../src/world/props/propTable.js';
import { PIECES } from '../../../src/world/interior/fabricInteriorKit.js';
import { customModelFor } from '../../../src/world/customModels.js';
import { CHAIR_SEAT_MIN, CHAIR_SEAT_MAX } from '../../../src/world/chairSeat.js';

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
});

test('every piece stands in its box: on its floor, up to its top, its faces outward, in its own pictures, under a modest count', () => {
  for (const id of ids) {
    const m = propModel(id), box = PROP_TABLE[id];
    assert.ok(m, `${id}: a model`);
    const count = m.positions.length / 3;
    let lowest = Infinity, highest = -Infinity;
    for (let k = 0; k < count; k++) {
      const p = vertex(m, k);
      for (let axis = 0; axis < 3; axis++) assert.ok(p[axis] >= box.min[axis] - 0.011 && p[axis] <= box.max[axis] + 0.011, `${id}: vertex ${k} inside the box (${p})`);
      lowest = Math.min(lowest, p[1]);
      highest = Math.max(highest, p[1]);
    }
    assert.ok(Math.abs(lowest - box.min[1]) < 1e-5, `${id}: on its floor`);
    assert.ok(box.max[1] - highest < 0.05, `${id}: up to its top (${(box.max[1] - highest).toFixed(3)} short)`);
    for (let t = 0; t < m.indices.length; t += 3) {
      const [a, b, c] = [0, 1, 2].map((k) => vertex(m, m.indices[t + k]));
      const n = [m.normals[m.indices[t] * 3], m.normals[m.indices[t] * 3 + 1], m.normals[m.indices[t] * 3 + 2]];
      const u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]], v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
      const cross = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
      assert.ok(cross[0] * n[0] + cross[1] * n[1] + cross[2] * n[2] > 0, `${id}: triangle ${t / 3} faces its normal`);
    }
    const allowed = new Set([...box.looks, PROP_WOOD].map(([a, r]) => `${a}.${r}`));
    for (const sm of m.subMeshes) assert.ok(allowed.has(`${sm.textureArchive}.${sm.textureRecord}`), `${id}: wears ${sm.textureArchive}.${sm.textureRecord}, its own`);
    assert.ok(m.indices.length / 3 < 400, `${id}: ${m.indices.length / 3} triangles`);
    assert.deepEqual(m.doors, []);
  }
});

test('a piece wears its own pictures, its first among them, each laid at PROP_TEXELS_M by the face\'s own plane', async () => {
  const { PROP_TEXELS_M } = await import('../../../src/world/props/propForge.js');
  for (const id of ids) {
    const m = propModel(id), box = PROP_TABLE[id];
    const [first] = box.looks;
    assert.ok(m.subMeshes.some((sm) => sm.textureArchive === first[0] && sm.textureRecord === first[1]), `${id}: wears ${first[0]}.${first[1]}`);
    const sizeOf = new Map([...box.looks, PROP_WOOD].map(([a, r, w, h]) => [`${a}.${r}`, [w, h]]));
    for (const sm of m.subMeshes) {
      const [w, h] = sizeOf.get(`${sm.textureArchive}.${sm.textureRecord}`);
      for (let t = 0; t < sm.primitiveCount; t++) {
        const [i, j] = [m.indices[sm.startIndex + t * 3], m.indices[sm.startIndex + t * 3 + 1]];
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

test('the families\' own marks: a wide wardrobe four doors and a narrow one two; a long table six legs, a short one four; a canopy bed\'s posts to its top', () => {
  const partsAt = (id, test) => {
    const m = propModel(id);
    let n = 0;
    for (let t = 0; t < m.indices.length; t += 6) if (test([0, 1, 2].map((k) => vertex(m, m.indices[t + k])))) n++;
    return n;
  };
  const front = (id) => partsAt(id, (tri) => tri.every((p) => Math.abs(p[2] - PROP_TABLE[id].max[2] + 0.03 * 0.4) < 1e-6));
  assert.equal(front(41004), 2 * front(41003), 'the wide wardrobe twice the doors');
  const feet = (id) => partsAt(id, (tri) => tri.every((p) => Math.abs(p[1] - PROP_TABLE[id].min[1]) < 1e-6) === false && tri.some((p) => Math.abs(p[1] - PROP_TABLE[id].min[1]) < 1e-6));
  assert.ok(feet(41121) > feet(41108), 'the long table more legs');
  const tall = partsAt(41002, (tri) => tri.some((p) => Math.abs(p[1] - PROP_TABLE[41002].max[1]) < 1e-6));
  assert.ok(tall >= 4, 'the canopy\'s posts and frame reach its top');
});

test('registered on the custom-model door: each piece answered by its family\'s model, once', () => {
  registerPropModels();
  registerPropModels();
  for (const id of ids) assert.deepEqual(Array.from(customModelFor(id).positions), Array.from(propModel(id).positions), `${id}`);
  assert.equal(propModel(99999), null, 'an id the Prop Forge does not stand');
});
