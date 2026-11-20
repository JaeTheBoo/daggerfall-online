// The wagons as the JS makes them: every picture src/world/wagonArt.js paints (the built set and each paint's), and
// each of Mac's three wagons built by src/world/wagonModels.js from its bake (src/assets/wagons/*.json) - its statics,
// wheels, bogie, box and icon model - plus src/world/shipKit.js's matrix helpers, each as FNV hashes of its buffers.
import './_worldpins.mjs';
import { readFileSync } from 'node:fs';
import { fnv } from './_util.mjs';

const art = await import('../../../src/world/wagonArt.js');
const wm = await import('../../../src/world/wagonModels.js');
const kit = await import('../../../src/world/shipKit.js');

const f64 = (a) => fnv(Float64Array.from(a));
const pic = ([rec, p]) => [rec, p.width, p.height, fnv(p.data)];
const geo = (g) =>
  g && {
    positions: fnv(Float32Array.from(g.positions)),
    normals: fnv(Float32Array.from(g.normals)),
    uvs: fnv(Float32Array.from(g.uvs)),
    indices: fnv(Uint32Array.from(g.indices)),
    subMeshes: g.subMeshes.map((s, k) => [g.slots ? g.slots[k].record : s.textureRecord, s.startIndex, s.primitiveCount]),
    box: g.aabb ? f64([...g.aabb.center, ...g.aabb.extent]) : null,
  };

/** Each list's choices: every name the painters branch on, and one they do not know. */
export const LOOKS = {
  cart: ['red', 'blue', 'green', 'black', 'white', 'ochre', 'oxblood', 'whitewash', 'oak'],
  openWagon: ['red', 'blue', 'green', 'ochre', 'black', 'cream'],
  caravan: ['red', 'blue', 'green', 'black', 'white', 'ochre', 'oxblood', 'whitewash', 'nope'],
  walls: ['green', 'oak', 'oxblood', 'ochre', 'blue', 'white'],
  floor: ['pine', 'oak', 'dark', 'redRug', 'blueRug', 'checker'],
  ceiling: ['boards', 'oak', 'night', 'whitewash', 'red', 'nope'],
};

export default async function () {
  const looks = {};
  for (const [list, names] of Object.entries(LOOKS))
    looks[list] = names.map((name, i) => art.wagonLookArt(list, i + 1, name).map(pic));
  const wagons = {};
  for (const kind of ['cart', 'openWagon', 'caravan']) {
    const bake = JSON.parse(readFileSync(new URL(`../../../src/assets/wagons/${kind}.json`, import.meta.url), 'utf8'));
    const g = wm.wagonGeometry(bake);
    const parts = wm.buildBakedWagonParts(g, (x) => x);
    wagons[kind] = {
      statics: geo(g.statics),
      wheels: g.wheels.map((w) => ({ role: w.role, geometry: geo(w.geometry), at: f64([...w.pivot, w.radius]) })),
      wheelRadius: f64([g.wheelRadius]),
      bogie: g.bogie && {
        geometry: geo(g.bogie.geometry),
        at: f64([...g.bogie.kingpin, g.bogie.wheelbase, g.bogie.steerLimit]),
        reach: f64([...g.bogie.reach.min, ...g.bogie.reach.max]),
      },
      shell: g.shell && f64([...g.shell.min, ...g.shell.max]),
      bounds: f64([...parts.bounds.min, ...parts.bounds.max]),
      axlePivot: f64(parts.axlePivot),
      hitchPitch: f64([parts.hitchPitch]),
      icon: geo(wm.wagonIconModel(g)),
    };
  }
  const m = Float32Array.from([0.36, 0.48, -0.8, 0, -0.8, 0.6, 0, 0, 0.48, 0.64, 0.6, 0, 3, -2, 7.5, 1]);
  return {
    built: art.wagonArt().map(pic),
    looks,
    wagons,
    kit: {
      yaw: f64([...kit.yaw(37), ...kit.yaw(-200)]),
      invertRigid: fnv(kit.invertRigid(m)),
      cartRestPitch: f64([wm.CART_REST_PITCH_DEG]),
      caravanSideU: f64([wm.caravanSideU([1.36, 2, 1.7], [1, 0, 0]), wm.caravanSideU([-1.36, 2, 4.4], [-1, 0, 0])]),
      cartLevel: f64(wm.cartLevel([0.3, 1.2, 2.0])),
    },
  };
}
