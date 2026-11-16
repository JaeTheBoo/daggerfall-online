// The forges lay every picture the right way round, as Daggerfall's own models do: seen from the side a face looks to,
// its picture's u runs left to right and its v up, never mirrored - through a family turned to its door, on a door, a
// roof's soffit and a sail's far side alike.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PROP_ROLES, propModel } from '../../../src/world/props/propForge.js';
import { BUILDING_TABLE } from '../../../src/world/buildings/buildingTable.js';
import { buildingModel } from '../../../src/world/buildings/buildingForge.js';
import { KIT_TABLE } from '../../../src/world/kit/kitTable.js';
import { roomKitModel } from '../../../src/world/kit/roomKit.js';
import { pictureAcross, doorAxes } from '../../../src/world/props/propParts.js';

/** A model's pictured area, and the share of it whose picture lies mirrored: where the triangle wound to its stored
 *  normal winds its UVs the other way round, as the GL samples a picture. */
function mirroredShare(model) {
  const { positions: P, normals: N, uvs: U, indices: I } = model;
  let mirrored = 0,
    total = 0;
  for (let t = 0; t < I.length; t += 3) {
    const [a, b, c] = [I[t], I[t + 1], I[t + 2]];
    const p = [a, b, c].map((i) => [P[i * 3], P[i * 3 + 1], P[i * 3 + 2]]);
    const uv = [a, b, c].map((i) => [U[i * 2], U[i * 2 + 1]]);
    const e1 = p[1].map((v, k) => v - p[0][k]), e2 = p[2].map((v, k) => v - p[0][k]);
    const n = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
    const area = Math.hypot(...n) / 2;
    const wound = (uv[1][0] - uv[0][0]) * (uv[2][1] - uv[0][1]) - (uv[2][0] - uv[0][0]) * (uv[1][1] - uv[0][1]);
    if (area < 1e-6 || Math.abs(wound) < 1e-12) continue;
    const facing = [0, 1, 2].reduce((sum, k) => sum + n[k] * N[a * 3 + k], 0);
    total += area;
    if (Math.sign(wound) === Math.sign(facing)) mirrored += area;
  }
  return { total, share: total ? mirrored / total : 0 };
}

test('every forged piece lays its pictures the right way round: no prop, building or room piece shows one mirrored', () => {
  const pieces = [
    ...Object.keys(PROP_ROLES).map((id) => [Number(id), propModel]),
    ...Object.keys(BUILDING_TABLE).map((id) => [Number(id), buildingModel]),
    ...Object.keys(KIT_TABLE).map((id) => [Number(id), roomKitModel]),
  ];
  assert.ok(pieces.length >= 1500, `${pieces.length} pieces`);
  for (const [id, make] of /** @type {[number, (id: number) => any][]} */ (pieces)) {
    const { total, share } = mirroredShare(make(id));
    // a sliver where a spire's top ring narrows to a point may turn; no face a player reads does
    assert.ok(total > 0 && share < 0.005, `${id}: ${(share * 100).toFixed(2)}% of its pictured faces mirrored`);
  }
});

test('a picture\'s way across a face is Daggerfall\'s: the normal crossed with up, -x on a level face; a door\'s across and up are its picture\'s', () => {
  assert.deepEqual(pictureAcross([0, 0, 1]).map((v) => v + 0), [-1, 0, 0]);
  assert.deepEqual(pictureAcross([1, 0, 0]).map((v) => v + 0), [0, 0, 1]);
  assert.deepEqual(pictureAcross([0, 1, 0]), [-1, 0, 0]);
  const { across, up } = doorAxes({ a: [-0.5, 2, 0], b: [0.5, 2, 0], c: [0.5, 0, 0], n: [0, 0, 1] });
  assert.deepEqual(across.map((v) => v + 0), [-1, 0, 0], 'left to right as one faces a door looking +z: toward -x');
  assert.deepEqual(up.map((v) => v + 0), [0, 1, 0], 'up a door');
});
