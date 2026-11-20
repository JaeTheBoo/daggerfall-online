// The town mods' stand-ins as src/world/townStandIns.js builds them: every painting, Rosy's hangings and rugs, every
// RMB Resource Pack piece (rocks, hills, stalls, blocks, domes, docks), a boulder off its own numbers, sliceModelX and
// cityWallFillModel on a made wall, recolourBedcloth on a made picture in each colour, and a block's hill seat and pads
// (blockHillSeat, blockHillPatch) for a few made placements. Procedural: no ARENA2 bytes are read. Recorded: each
// model's array hashes and sub-meshes; dfo_scene::townstand matches them (crates/dfo-scene/tests/townstand.rs).
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const T = await import('../../../src/world/townStandIns.js');
const { MeshBuilder } = await import('../../../src/world/detStandIns.js');

export const model = (m) =>
  m && {
    positions: fnv(m.positions),
    normals: fnv(m.normals),
    uvs: fnv(m.uvs),
    indices: fnv(Uint32Array.from(m.indices)),
    vertices: m.positions.length / 3,
    subMeshes: m.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
  };

/** A made wall: two boxes and a slanted face across the cuts, so the slab clips, keeps and drops faces. */
function madeWall() {
  const m = new MeshBuilder();
  m.box([445, 0], [0, 2, 0], [6.4, 4, 1], 0.5);
  m.box([445, 1], [-1.6, 4.5, 0], [1.6, 1, 1]); // its end face ON the low cut
  m.tri([445, 2], [-3, 0, 1], [3, 5, 1.2], [0.5, 0.1, 2], [0, 0, 1]);
  return m.build();
}

/** Turn about y by `deg`, scale `k`, at (x, y, z), as a Float32Array (a placement's matrix). */
const placement = (deg, k, x, y, z) => {
  const a = (deg * Math.PI) / 180;
  const c = Math.cos(a) * k,
    s = Math.sin(a) * k;
  return Float32Array.from([c, 0, -s, 0, 0, k, 0, 0, s, 0, c, 0, x, y, z, 1]);
};

/** Blocks of made placements on the pack's hills: houses (boxes, one with a door) and a post. */
function seatScenes() {
  const box = (y, w, h, d) => {
    const m = new MeshBuilder();
    m.box([1, 1], [0, y + h / 2, 0], [w, h, d]);
    return m.build();
  };
  const house = box(0, 5, 5, 5);
  house.doors = [{ vert0: { x: -1, y: 0, z: 2.5 }, vert1: { x: -1, y: 2.4, z: 2.5 }, vert2: { x: 1, y: 0, z: 2.5 }, normal: { x: 0, y: 0, z: 1 } }];
  const post = box(0, 0.25, 2, 0.25);
  const meshes = { 1: house, 2: post, 3: box(0, 3, 3, 8) };
  const drawn = (id) => (T.RMBRP_HILLS[id] ? T.RMBRP_PIECES[id]() : null);
  const scenes = [];
  for (const [hill, hm, rest] of [
    [52758, placement(0, 1, 0, 0, 0), [[1, placement(0, 1, 0, 0, 0), 0.1], [2, placement(0, 1, 3.6, 0, 0.5), -0.5]]],
    [52025, placement(30, 1.25, 4, 0, -2), [[3, placement(15, 1, 4, 0, -2), 0.3], [1, placement(-40, 1, 9, 0, 3), 0.6]]],
    [52463, placement(0, 1, 0, 0, 0), [[1, placement(90, 1, 2, 0, 1), 0.2], [3, placement(0, 1, -6, 0, 0), 2.5]]],
  ]) {
    const seat0 = T.blockHillSeat([{ modelIdNum: hill, matrix: hm }], drawn);
    const models = [{ modelIdNum: hill, matrix: hm }];
    for (const [id, m, over] of rest) {
      // stood `over` the drawn top under its origin
      const top = seat0.topAt(m[12], m[14]) ?? 0;
      const mm = Float32Array.from(m);
      mm[13] = top + over;
      models.push({ modelIdNum: id, matrix: mm });
    }
    const seat = T.blockHillSeat(models, drawn);
    const probes = [];
    for (let x = -12; x <= 12; x += 3) for (let z = -12; z <= 12; z += 4) probes.push(seat.topAt(x, z));
    const patch = T.blockHillPatch(seat, models, (p) => meshes[p.modelIdNum] ?? null, drawn);
    const after = [];
    for (let x = -12; x <= 12; x += 3) for (let z = -12; z <= 12; z += 4) after.push(seat.topAt(x, z));
    scenes.push({
      models: models.map((p) => ({ id: p.modelIdNum, matrix: [...p.matrix] })),
      probes: fnv(Float64Array.from(probes.map((v) => v ?? NaN))),
      patch: model(patch),
      after: fnv(Float64Array.from(after.map((v) => v ?? NaN))),
    });
  }
  return { scenes, meshes: Object.fromEntries(Object.entries(meshes).map(([k, m]) => [k, model(m)])) };
}

export default async function () {
  const wall = madeWall();
  const pic = { width: 4, height: 4, data: new Uint8Array(64) };
  for (let i = 0; i < 64; i++) pic.data[i] = (i * 37 + (i >> 2) * 11) & 255;
  for (const [i, rgb] of [[0, [60, 120, 60]], [4, [90, 160, 95]], [8, [250, 250, 250]], [12, [88, 70, 40]]])
    pic.data.set(rgb, i);
  const approach = T.doorApproach(
    { vert0: { x: -1, y: 0.2, z: 2.5 }, vert1: { x: -1, y: 2.4, z: 2.5 }, vert2: { x: 1, y: 0.1, z: 2.5 }, normal: { x: 0, y: 0, z: 1 } },
    placement(33, 1, 5, 1, -2),
  );
  return {
    paintings: Object.entries(T.TOWN_PAINTINGS).map(([id, spec]) => [Number(id), spec.hang, spec.picture, spec.mirror, model(T.paintingModel(spec))]),
    rosys: Object.entries(T.ROSYS_PIECES).map(([id, build]) => [Number(id), model(build())]),
    pieces: Object.entries(T.RMBRP_PIECES).map(([id, build]) => [Number(id), model(build())]),
    boulder: model(T.boulderMesh(2.5, 1.2, 0.3, 1.75, 0xdeadbeef, 0.25, -0.5)),
    wall: model(wall),
    slice: model(T.sliceModelX(wall, -1.6, 1.6)),
    sliceNone: T.sliceModelX(wall, 10, 11),
    fill: model(T.cityWallFillModel(wall)),
    cloths: T.TOWN_BED_COLOURS.map((c) => fnv(T.recolourBedcloth(pic, c).data)),
    picture: fnv(pic.data),
    approach: { ...approach, points: fnv(Float64Array.from(T.doorApproachPoints(approach).flat())) },
    seats: seatScenes(),
  };
}
