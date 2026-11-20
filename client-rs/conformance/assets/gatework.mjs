// What is drawn with the Oblivion gate's face kit (src/world/gate/gateModel.js faces, spike), as the JS builds it: the
// broker's cage and its door (src/world/cageModel.js) and their collider walls, the summoning circle on a made-up
// slope (src/world/riteModel.js) and its layout, and the Deadlands' islands, shards and shard matrices
// (src/world/deadlandsLand.js). Procedural: no ARENA2 bytes are read. Recorded: the arena's plan the land reads (the
// Rust side's input), each model's array hashes and sub-meshes, and the layouts' numbers as f64 hashes;
// dfo_scene::gate matches them (crates/dfo-scene/tests/gatework.rs).
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const C = await import('../../../src/world/cageModel.js');
const R = await import('../../../src/world/riteModel.js');
const D = await import('../../../src/world/deadlandsLand.js');
const A = await import('../../../src/world/gate/gateArena.js');
const B = await import('../../../src/net/gate/gateBrain.js');

const model = (m) => ({
  positions: fnv(m.positions),
  normals: fnv(m.normals),
  uvs: fnv(m.uvs),
  indices: fnv(m.indices),
  subMeshes: m.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
});
const f64 = (v) => fnv(Float64Array.from(v));
const walls = (w) => ({ positions: fnv(w.positions), indices: fnv(w.indices) });
// the slope the circle is laid on; dfo-scene's test rides the same
const slope = (x, z) => 0.05 * x - 0.03 * z + (x > 3 ? Infinity : 0);

export default async function () {
  const rite = R.riteLayout(0.7);
  const shards = D.deadlandsShards();
  return {
    cage: model(C.buildCageModel()),
    cageLow: model(C.buildCageModel({ foot: C.CAGE_FOOT_UNDER })),
    door: model(C.buildCageDoor()),
    doorHigh: model(C.buildCageDoor({ sill: 5 })),
    walls: walls(C.CAGE_WALLS),
    doorWall: walls(C.CAGE_DOOR_WALL),
    rite: model(R.buildRiteModel(0.7, slope)),
    riteFlatStone: model(R.buildRiteModel(-2.1, undefined, { sigil: false })),
    riteLayout: f64([
      ...rite.braziers.flat(),
      rite.altar.x, rite.altar.z, rite.altar.yaw,
      rite.casket.x, rite.casket.z, rite.casket.yaw,
      ...rite.tents.flatMap((t) => [t.x, t.z, t.yaw]),
      ...rite.fire,
      ...rite.summoner,
      ...rite.ring(7).flat(),
    ]),
    arena: {
      centre: [...B.COURT_CENTRE],
      courts: B.COURTS.map((c) => [...c]),
      walks: B.WALKS.map(({ ax, az, ux, uz, len }) => ({ ax, az, ux, uz, len })),
      spires: Array.from({ length: B.COURTS_HIS }, (_, k) => A.courtSpireAxes(k).map((s) => ({ b: [...s.b], t: [...s.t] }))),
    },
    islands: f64(D.deadlandsIslands().flatMap((i) => [i.x, i.z, i.r, i.mound, ...i.spires.flatMap((s) => [...s.base, s.w, ...s.tip])])),
    land: model(D.buildDeadlandsLand()),
    shards: f64(shards.flatMap((s) => [s.x, s.y, s.z, s.size, s.tilt, s.bob, s.bobTurns, s.spinTurns, s.phase])),
    shard: model(D.buildShardModel()),
    matrices: fnv(Float32Array.from(shards.flatMap((s) => [...D.shardMatrix(s, 0), ...D.shardMatrix(s, 1234.5), ...D.shardMatrix(s, -77)]))),
  };
}
