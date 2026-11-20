// The ships' parts as the JS builds them on the mesh bench (src/world/ships/galleonMesh.js): the bench's own
// primitives and collider, the galleon's parts (galleonModel.js) and the carrack's (carrackModel.js) that need no
// Come Sail Away bake, and the galleon's still rig (galleonRig.js). Each geometry as FNV hashes of its vertex and index buffers, its sub-meshes and its box.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const mesh = await import('../../../src/world/ships/galleonMesh.js');
const gal = await import('../../../src/world/ships/galleonModel.js');
const car = await import('../../../src/world/ships/carrackModel.js');
const rig = await import('../../../src/world/ships/galleonRig.js');

/** A geometry's buffers and layout as hashes, or null. */
export function geo(g) {
  if (!g) return null;
  return {
    vertexCount: g.positions.length / 3,
    positions: fnv(g.positions),
    normals: fnv(g.normals),
    uvs: fnv(g.uvs),
    indices: fnv(g.indices),
    subMeshes: g.subMeshes.map((s, i) => [s.startIndex, s.primitiveCount, ...(g.slots ? [g.slots[i].archive, g.slots[i].record] : [])]),
    aabb: fnv(Float64Array.from([...g.aabb.center, ...g.aabb.extent])),
  };
}
const f64 = (...v) => fnv(Float64Array.from(v));

function benchCases() {
  const out = {};
  const one = (name, f) => {
    const b = new mesh.MeshBench(7);
    f(b);
    out[name] = geo(b.finish());
  };
  one('box', (b) => mesh.box(b, 3, [0.5, -1.25, 2], [1.5, 0.25, 0.75], { tile: [2, 1.5] }));
  one('boxSkipAxes', (b) =>
    mesh.box(b, 4, [0, 1, 0], [0.4, 0.3, 0.2], {
      axes: [mesh.norm([1, 0, 1]), [0, 1, 0], mesh.norm([-1, 0, 1])],
      tile: [0, 1],
      skip: [2, 5],
    }),
  );
  one('prismFlat', (b) => mesh.prism(b, 2, [0, 0, 0], [0.3, 2, -0.4], 0.2, 0.1, 6, { capRec: 9, uRound: 3, tileV: 0.7, twist: 0.4 }));
  one('prismSmoothY', (b) => mesh.prism(b, 2, [1, 0, 1], [1, 3, 1], 0.25, 0, 8, { smooth: true }));
  one('rope', (b) => mesh.rope(b, 10, mesh.sagging([0, 5, 0], [4, 6, 3], 0.4), 0.03));
  one('empty', () => {});
  return out;
}

export default async function () {
  const M = gal.MEASURED;
  const lids = [];
  for (let i = 0; i < gal.LID_FIT.length; i++)
    for (const s of [1, -1]) {
      const l = gal.lidGeometry(s, gal.LID_FIT[i]);
      lids.push({ port: i, s, xh: f64(l.xh), geometry: geo(l.geometry), collider: geo(l.collider) });
    }
  const cover = { half: [1.071, 0.08, 1.4] };
  const shut = gal.hatchCoverGeometry(cover);
  const drop = gal.hatchHingeDrop(shut, 0.12);
  const companion = (c) => ({ geometry: geo(c.geometry), numbers: f64(c.bottomZ, c.steps, c.rise, c.run) });
  const gun = gal.gunGeometry();
  const door = gal.doorLeafGeometry(1.5, 2.5);
  return {
    bench: benchCases(),
    newell: f64(...mesh.newell([[0, 0, 0], [1, 0.2, 0], [1.3, 1, 0.5], [0, 1, 0.1]])),
    galleon: {
      hatchCover: geo(shut),
      hatchDrop: f64(drop),
      hatchCoverDropped: geo(gal.hatchCoverGeometry(cover, drop)),
      doorLeaf: geo(door),
      doorLeafThin: geo(gal.doorLeafGeometry(1.2, 2.2, 0.05)),
      lids,
      gun: geo(gun),
      gunCollider: geo(mesh.colliderOf(gun)),
      chaser: geo(gal.chaserGeometry(gal.GUN.chaserY - M.mainDeckY)),
      wheel: geo(gal.wheelGeometry()),
      helmPedestal: geo(gal.helmPedestalGeometry()),
      stoveFlue: geo(gal.stoveFlueGeometry([0.1, 2.5, -8], 1.3)),
      companionAft: companion(gal.companionGeometry(M.hatchAft.z1, -1)),
      companionFore: companion(gal.companionGeometry(M.hatchFore.z1, -1)),
      companionSteep: companion(gal.companionGeometry(2, 1, 0.6, 60, 0.9)),
      ladderStarboard: geo(gal.ropeLadderGeometry(1)),
      ladderPort: geo(gal.ropeLadderGeometry(-1)),
    },
    rig: (() => {
      const R = rig.RIG;
      const st = rig.standingRiggingGeometry();
      const gaff = rig.SAILS.find((x) => x.kind === 'gaff');
      return {
        yards: rig.SAILS.filter((x) => x.kind === 'square').map((s) => geo(rig.yardGeometry(s.yardSpan, rig.yardOffset(s), rig.liftHead(s)))),
        boatYard: geo(rig.yardGeometry(6, 0.4, [0, 2, 0], { r: [0.09, 0.05], footropes: false })),
        gaff: geo(rig.gaffSparsGeometry(gaff, R.mainR)),
        mainShrouds: geo(st.mainShrouds),
        foreShrouds: geo(st.foreShrouds),
        stays: geo(st.stays),
        backstays: geo(st.backstays),
        flagstaff: geo(st.flagstaff),
        ratlines: rig.ratlineLines().length,
      };
    })(),
    carrack: {
      platforms: car.MEASURED.portZ.flatMap((z) => [1, -1].map((s) => geo(car.platformGeometry(s, z)))),
      ladderStarboard: geo(car.ropeLadderGeometry(1)),
      ladderPort: geo(car.ropeLadderGeometry(-1)),
      doorMirrored: geo(car.mirroredX(door)),
    },
  };
}
