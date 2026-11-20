// The colosseum (src/world/arena): arenaModel.js's decode of Kamer's half (vendor/daggerfall-arena, not game data),
// each classic piece out of ARCH3D (texture sizes read as 1 x 1: the pieces' uvs are their raw ones), the composed
// model, its stair runs and ramps, the seal; arenaPlaques.js's two boards and the plaque row off a made-up room's rays.
// Matched by crates/dfo-scene/tests/arena.rs.
import './_worldpins.mjs';
import { readFileSync } from 'node:fs';
import { Arch3dFile } from '../../../src/formats/arch3dFile.js';
import { dfMeshToModel } from '../../../src/world/meshReader.js';
import * as A from '../../../src/world/arena/arenaModel.js';
import { plaqueModel, hallPlaquePlan } from '../../../src/world/arena/arenaPlaques.js';
import * as F from '../../../src/world/arena/arenaFloor.js';
import { arenaGroundTiles } from '../../../src/world/arena/arenaCity.js';
import { rng } from '../../../src/world/superDungeon/sdPixelKit.js';
import { readArena2 } from './_util.mjs';
import { model, f64s } from './_mesh.mjs';

const VENDOR = new URL('../../../vendor/daggerfall-arena/Models/', import.meta.url);

/** A made-up hall (arena.rs room_ray): a floor at y 0, walls at x -3 and 4, z -6 and 5, the z 5 wall open for x in
 *  [1, 2] onto a wall at z 9. The distance along d to the first, or Infinity past `max`. */
export function roomRay(o, d, max) {
  let best = Infinity;
  const hit = (t, ok) => {
    if (t > 1e-9 && t < best && ok) best = t;
  };
  if (d[1] !== 0) hit((0 - o[1]) / d[1], true);
  for (const x of [-3, 4]) if (d[0] !== 0) hit((x - o[0]) / d[0], true);
  if (d[2] !== 0) {
    hit((-6 - o[2]) / d[2], true);
    const t5 = (5 - o[2]) / d[2], x5 = o[0] + d[0] * t5;
    hit(t5, !(x5 >= 1 && x5 <= 2));
    hit((9 - o[2]) / d[2], true);
  }
  return best <= max ? best : Infinity;
}

/** A made-up tiered ground (arena.rs tiers): nothing inside 21 m, steps of 0.6 m every 1.5 m out, a ledge here and there. */
export function tiers(x, z) {
  const r = Math.hypot(x, z);
  if (r < 21) return null;
  if (r > 36) return 20;
  return 5.5 + Math.floor((r - 21) / 1.5) * 0.6 + (Math.sin(x * 0.3) > 0.95 ? 3 : 0);
}

/** The made block as rows: [type, position, index, x, y, z, modelIndex, xr, yr, zr, archive, record, radius]. */
const blockRows = (b) => ({
  models: b.rdbBlock.modelReferenceList.map((m) => [m.modelId, m.modelIdNum, m.description]),
  objects: b.rdbBlock.objectRootList[0].rdbObjects.map((o) => {
    const r = o.resources;
    return [o.type, o.position, o.index, o.xPos, o.yPos, o.zPos, r.modelResource.modelIndex, r.modelResource.xRotation, r.modelResource.yRotation, r.modelResource.zRotation, r.flatResource.textureArchive, r.flatResource.textureRecord, r.lightResource.radius];
  }),
});

function floorPart() {
  const c = F.floorCentre();
  const ground = F.arenaGroundModel(arenaGroundTiles(), c);
  const seats = F.crowdSeats(tiers);
  const coarse = F.crowdSeats(tiers, { step: 2.3 });
  return {
    centre: c,
    groundUp: F.CITY_GROUND_UP,
    blocks: [
      blockRows(F.arenaFloorBlock('ladder')),
      blockRows(F.arenaFloorBlock('watch')),
      blockRows(F.arenaFloorBlock('rival', undefined, { west: 'red', east: 'blue' })),
      blockRows(F.arenaFloorBlock('ladder', undefined, { west: 'blue', east: null })),
    ],
    ground: { ...model(ground), colliderOnlyFrom: ground.colliderOnlyFrom },
    doors: f64s(F.arenaExitDoors(c).flatMap((d) => [...d.matrix, d.centre.x, d.centre.y, d.centre.z, d.size.x, d.size.y, d.size.z, d.normal.x, d.normal.y, d.normal.z])),
    // raw numbers, not hashes: V8's cos (glibc's, not fdlibm's) and libm's can differ by an ulp at some angles
    seats: { n: seats.length, all: seats.flatMap((q) => [q.x, q.y, q.z, q.best ? 1 : 0]) },
    coarse: { n: coarse.length, all: coarse.flatMap((q) => [q.x, q.y, q.z, q.best ? 1 : 0]) },
    picked: F.pickSeats(seats, 40, rng(5)).flatMap((q) => [q.x, q.y, q.z]),
  };
}

export default async function (arena2) {
  const index = JSON.parse(readFileSync(new URL('864102.json', VENDOR), 'utf8'));
  const bin = new Uint8Array(readFileSync(new URL('864102.bin', VENDOR)));
  const arch = new Arch3dFile();
  if (!arch.load(readArena2(arena2, 'ARCH3D.BSA'))) throw new Error('ARCH3D.BSA did not load');
  const classicOf = (id) => {
    const i = arch.getRecordIndex(id);
    return i === -1 ? null : dfMeshToModel(arch.getMesh(i), () => ({ width: 1, height: 1 }));
  };
  const half = A.decodeArenaModel(index, bin);
  const pieces = (index.pieces ?? []).map((p) => {
    const c = classicOf(p.model);
    return c ? model(A.arenaPieceModel(c, p)) : null;
  });
  const whole = A.buildArenaModel(index, bin, classicOf);
  const ramped = A.withStairRamps(whole);
  const runs = A.arenaStairRuns(whole);
  const sealed = A.sealArenaSeams(whole);
  const transforms = [];
  for (let t = 0; t < 8; t++) transforms.push(...A.pieceTransform([1.5, -2, 0.25], t));
  const plans = [
    [0, 1, 0],
    [3.5, 1.2, 4.6],
    [1.5, 0.4, 3.9],
    [-2.5, 2, -5.5],
    [0, -1, 0],
  ].map((at, k) => {
    const p = hallPlaquePlan(at, roomRay, { max: [10, 3, 6, 10, 2][k] });
    return p && { floor: p.floor, wall: p.wall, plaques: f64s(p.plaques.flatMap((q) => [...q.pos, q.yawDeg, q.k])), n: p.plaques.length };
  });
  return {
    transforms: f64s(transforms),
    half: model(half),
    pieces,
    whole: model(whole),
    ramped: { ...model(ramped), colliderOnlyFrom: ramped.colliderOnlyFrom, stairRuns: ramped.stairRuns },
    runs: runs.map((r) => ({ head: f64s([...r.up, ...r.side, r.t0, r.t1, r.foot]), nosings: f64s(r.nosings.flatMap((q) => [q.s, q.y])) })),
    sealed: { ...model(sealed), stats: sealed.stats },
    plaque: model(plaqueModel(true)),
    bare: model(plaqueModel(false)),
    plans,
    floor: floorPart(),
  };
}
