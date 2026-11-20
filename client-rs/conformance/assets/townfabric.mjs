// A town's fabric model (dfo_scene::makers::town_fabric) against src/world/urban/townFabricModel.js over a made plan
// (its kinds, fences, gates, dead-end walls and woodpiles from a seeded roll) in four styles, with and without
// Daggerfall's pieces (made boxes stand in) and a lift by block. Procedural: reads no ARENA2 bytes; the plan is in the
// fixture. Matched by crates/dfo-scene/tests/townfabric.rs.
import './_worldpins.mjs';
import { model } from './_mesh.mjs';

const mulberry = (seed) => () => {
  seed = (seed + 0x6d2b79f5) >>> 0;
  let t = seed;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const STEPS = [[1, 0], [-1, 0], [0, 1], [0, -1]];

/** A made plan W x H: streets in bands, yards and houses between, a few alleys. */
export function madePlan(W = 100, H = 80) {
  const r = mulberry(0xfab1), n = W * H;
  const kind = new Array(n), under = new Array(n).fill(0);
  for (let z = 0; z < H; z++) for (let x = 0; x < W; x++) {
    const i = z * W + x;
    const k = x % 20 < 3 || z % 16 < 2 ? 2 : x % 20 === 3 || z % 16 === 2 ? 3 : z % 16 === 9 ? 4 : r() < 0.55 ? 1 : r() < 0.7 ? 6 : r() < 0.5 ? 5 : 7;
    kind[i] = k;
    if (k === 1 && r() < 0.2) under[i] = [3, 4, 6][Math.floor(r() * 3)];
  }
  const fences = [], gates = [], walls = [], props = [];
  for (let i = 0; i < n; i++) {
    const x = i % W, z = (i - x) / W;
    STEPS.forEach(([dx, dz], dir) => {
      const nx = x + dx, nz = z + dz, j = nz * W + nx, inside = nx >= 0 && nz >= 0 && nx < W && nz < H;
      if (kind[i] === 6 && (!inside || kind[j] !== 6)) (r() < 0.15 ? gates : fences).push({ inner: i, outer: j, dir });
      if (kind[i] === 5 && inside && kind[j] === 1 && r() < 0.5) walls.push({ inner: i, outer: j, dir });
    });
    if (kind[i] === 6 && r() < 0.05) props.push({ cell: i, dir: Math.floor(r() * 4) });
  }
  return { W, H, kind, under, fences, gates, walls, props };
}
export const CASES = [['imperial', true, false, false], ['granite', true, true, true], ['planks', false, true, false], ['sandstone', false, true, true]];

export default async function () {
  const { townFabricModel } = await import('../../../src/world/urban/townFabricModel.js');
  const { MeshBuilder } = await import('../../../src/world/detStandIns.js');
  const box = (tex, c, s) => { const mb = new MeshBuilder(); mb.box(tex, c, s); return mb.build(); };
  const pieces = { 41206: box([67, 1], [0, 0.6, 0], [3, 1.2, 0.2]), 41818: box([67, 2], [0, 0.3, 0], [0.6, 0.6, 0.6]) };
  const plan = madePlan();
  const p = { ...plan, kind: Uint8Array.from(plan.kind), under: Uint8Array.from(plan.under) };
  return {
    plan,
    models: CASES.map(([style, cobbles, classic, lift]) =>
      model(townFabricModel(p, style, { cobbles, classicModel: classic ? (id) => pieces[id] ?? null : () => null, lift: lift ? (bx, by) => bx * 0.5 + by * 0.25 : null })),
    ),
  };
}
