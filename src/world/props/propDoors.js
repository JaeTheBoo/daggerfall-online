// @ts-check
// THE PROP FORGE'S DOORS: a piece with a way in (a hut, a temple, a cave mouth, a tent) keeps the doors its classic
// piece had, as measured, so the world's door lookups read it as before. Its own faces are cut clear of each door's
// passage - the space before the door, a hand past its edges - and the door's picture and frame are laid: the frame
// runs back into the piece and forward through the cut, so a door set deep in a rock or a tent opens on a clean way in.
import { propParts, doorAxes, room } from './propParts.js';

/** How wide a door's frame stands round it (m): the cut a passage makes lies inside it. */
export const DOOR_FRAME_M = 0.12;
/** How far past a door's edges its passage is cut (m), and how far before it the cut may run. */
const DOOR_CLEAR_M = 0.06;
const DOOR_REACH_M = 4;
const DOOR_FLOOR_M = 0.5;
const DOOR_ACROSS_M = 2;
const DOOR_PROUD_M = 0.04,
  DOOR_DEPTH_M = 0.5;
/** How far a door's picture stands off its face (m), clear of a wall in the same plane. */
const DOOR_OFF_M = 0.004;

const minus = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const crossOf = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const step = (point, dir, by) => [point[0] + dir[0] * by, point[1] + dir[1] * by, point[2] + dir[2] * by];
const xyz = (point) => ({ x: point[0], y: point[1], z: point[2] });

/** The piece's doors as dfMeshToModel gives a model's: the table's, as they were measured, each its classic index
 *  (its place in the list, unless the table names another). */
export const doorsOf = (measure) =>
  (measure.doors ?? []).map((door, place) => ({
    index: door.index ?? place,
    type: door.type,
    vert0: xyz(door.a),
    vert1: xyz(door.b),
    vert2: xyz(door.c),
    normal: xyz(door.n),
  }));

/** A door's passage: the planes ({n, d}; within where dot(n, p) < d on all) of the space before it, from just off its
 *  face out to DOOR_REACH_M, DOOR_CLEAR_M past its jambs and head and from just over its sill. */
export function passageOf(door) {
  const { corners, centre, n, across, up } = doorAxes(door);
  const span = (axis) => corners.map((point) => dot(point, axis));
  const face = dot(n, centre);
  const planes = [
    { n: n.map((value) => -value), d: -(face + 0.005) },
    { n, d: face + DOOR_REACH_M },
  ];
  // Past the jambs and the head by a hand; above the sill only, so a floor level with it stays whole.
  planes.push({ n: across, d: Math.max(...span(across)) + DOOR_CLEAR_M });
  planes.push({ n: across.map((value) => -value), d: -(Math.min(...span(across)) - DOOR_CLEAR_M) });
  planes.push({ n: up, d: Math.max(...span(up)) + DOOR_CLEAR_M });
  planes.push({ n: up.map((value) => -value), d: -(Math.min(...span(up)) + 0.005) });
  const sill = Math.min(...corners.map((point) => point[1]));
  return { planes, n, face, sill };
}

/** A vertex between two, `share` of the way: its point, normal and picture place. */
const between = (a, b, share) => ({
  p: a.p.map((value, i) => value + (b.p[i] - value) * share),
  n: a.n.map((value, i) => value + (b.n[i] - value) * share),
  uv: a.uv.map((value, i) => value + (b.uv[i] - value) * share),
});

/** A polygon split by a plane: its part where dot(n, p) >= d, and its part where it is less. */
function split(poly, plane) {
  const out = [],
    inn = [];
  for (let k = 0; k < poly.length; k++) {
    const a = poly[k],
      b = poly[(k + 1) % poly.length];
    const fromA = dot(plane.n, a.p) - plane.d,
      fromB = dot(plane.n, b.p) - plane.d;
    (fromA >= 0 ? out : inn).push(a);
    if (fromA >= 0 !== fromB >= 0) {
      const cut = between(a, b, fromA / (fromA - fromB));
      out.push(cut);
      inn.push(cut);
    }
  }
  return [out, inn];
}

/** A polygon less a passage: the pieces of it outside, and the part cut away (null if none). A polygon wholly outside
 *  one of the passage's planes is kept whole, and so is one DOOR_ACROSS_M or more out that looks back at the door - a
 *  wall across the way, what the door opens onto (the far side of a passage with a door at each end) - or a floor up
 *  to DOOR_FLOOR_M over its sill, the ground or the roof it opens onto. */
export function carve(poly, passage) {
  const ahead = Math.min(...poly.map((vertex) => dot(vertex.p, passage.n) - passage.face));
  if (dot(poly[0].n, passage.n) < -0.5 && ahead >= DOOR_ACROSS_M) return { kept: [poly], cut: null };
  if (poly[0].n[1] > 0.9 && Math.max(...poly.map((vertex) => vertex.p[1])) <= passage.sill + DOOR_FLOOR_M)
    return { kept: [poly], cut: null };
  if (passage.planes.some((plane) => poly.every((vertex) => dot(plane.n, vertex.p) >= plane.d)))
    return { kept: [poly], cut: null };
  const kept = [];
  let rest = poly;
  for (const plane of passage.planes) {
    const [out, inn] = split(rest, plane);
    if (out.length >= 3) kept.push(out);
    if (inn.length < 3) return { kept, cut: null };
    rest = inn;
  }
  return { kept, cut: rest };
}

/** One door's picture, laid once over its face, upright as one faces it, and its frame: two jambs, a lintel and a sill
 *  round it, back into the piece and forward to stand proud of it. Where the cut ran through the piece's own faces (a
 *  door deep in a rock) each side of the frame runs on as far as the cut beside it, lining the way in. A part that would leave the piece's box
 *  is left out (a sill under the floor). */
function dressDoor(parts, door, fit, face, side, cut) {
  const { corners, centre, n, across, up } = doorAxes(door);
  const wide = corners.map((point) => dot(point, across)),
    tall = corners.map((point) => dot(point, up));
  const [left, right, low, high] = [Math.min(...wide), Math.max(...wide), Math.min(...tall), Math.max(...tall)];
  const plane = dot(n, centre);
  const at = (sideways, upward, forward) =>
    [0, 1, 2].map((axis) => across[axis] * sideways + up[axis] * upward + n[axis] * (plane + forward));
  // The picture over the door's square in its own axes, so a door measured a little askew is covered to its frame.
  if (face)
    parts.quadUv(
      face,
      [at(left, low, DOOR_OFF_M), at(right, low, DOOR_OFF_M), at(right, high, DOOR_OFF_M), at(left, high, DOOR_OFF_M)],
      n,
      [
        [0, 0],
        [1, 0],
        [1, 1],
        [0, 1],
      ],
    );
  const lo = [fit.x0, fit.y0, fit.z0],
    hi = [fit.x1, fit.y1, fit.z1];
  const inBox = (point) => point.every((value, axis) => value >= lo[axis] - 0.011 && value <= hi[axis] + 0.011);
  // Back into the piece level with the ground, so a door that leans back at the floor still has a frame behind it.
  const level =
    Math.hypot(n[0], n[2]) > 0.3
      ? [-n[0], 0, -n[2]].map((value) => value / Math.hypot(n[0], n[2]))
      : n.map((value) => -value);
  /** How far forward the cut ran beside the door where `beside` holds: the frame on that side runs as far. */
  const reach = (beside) => Math.max(DOOR_PROUD_M, ...cut.filter(beside).map((point) => dot(n, point) - plane + 0.02));
  const rim = DOOR_FRAME_M;
  /** A slab across sideFrom..sideTo and up riseFrom..riseTo, its front as far forward as `forward` and the box allow, back into the piece. */
  const slab = ([sideFrom, sideTo], [riseFrom, riseTo], forward) => {
    const face4 = [at(sideFrom, riseFrom, 0), at(sideTo, riseFrom, 0), at(sideTo, riseTo, 0), at(sideFrom, riseTo, 0)];
    const proud = Math.max(0.006, Math.min(forward, ...face4.map((corner) => room(corner, n, fit) - 0.002)));
    const depth = Math.max(0.02, Math.min(DOOR_DEPTH_M, ...face4.map((corner) => room(corner, level, fit))));
    const origin = at(sideFrom, riseFrom, proud),
      acrossSlab = minus(at(sideTo, riseFrom, proud), origin),
      upSlab = minus(at(sideFrom, riseTo, proud), origin);
    const w = [0, 1, 2].map((axis) => -n[axis] * proud + level[axis] * depth);
    const corners8 = [0, 1].flatMap((i) =>
      [0, 1].flatMap((j) =>
        [0, 1].map((k) =>
          [0, 1, 2].map((axis) => origin[axis] + acrossSlab[axis] * i + upSlab[axis] * j + w[axis] * k),
        ),
      ),
    );
    if (!corners8.every(inBox)) return;
    parts.block(side, origin, acrossSlab, upSlab, w);
  };
  slab(
    [left - rim, left],
    [low, high],
    reach((point) => dot(across, point) <= left + 0.001),
  );
  slab(
    [right, right + rim],
    [low, high],
    reach((point) => dot(across, point) >= right - 0.001),
  );
  slab(
    [left - rim, right + rim],
    [high, high + rim],
    reach((point) => dot(up, point) >= high - 0.001),
  );
  slab(
    [left - rim, right + rim],
    [low - rim, low],
    reach((point) => dot(up, point) <= low + 0.001),
  );
}

/**
 * The model with its doors: its faces cut clear of each door's passage, each door's picture and frame laid, and the
 * doors as measured, the frames in `frameLook`. A room's kit, whose doors stand in its own faces already, asks for
 * neither cut nor picture (`cut`, `picture` false): its doors are framed only. A model with no doors is itself.
 * @param {any} model @param {any} measure @param {any} fit @param {number[]} [frameLook]
 * @param {{ cut?: boolean, picture?: boolean }} [options]
 */
export function withDoors(model, measure, fit, frameLook = measure.looks[0], { cut = true, picture = true } = {}) {
  const doors = measure.doors ?? [];
  if (!doors.length) return model;
  const passages = cut ? doors.map(passageOf) : [],
    cuts = doors.map(() => []);
  const vertex = (i) => ({
    p: [model.positions[i * 3], model.positions[i * 3 + 1], model.positions[i * 3 + 2]],
    n: [model.normals[i * 3], model.normals[i * 3 + 1], model.normals[i * 3 + 2]],
    uv: [model.uvs[i * 2], model.uvs[i * 2 + 1]],
  });
  const positions = [],
    normals = [],
    uvs = [],
    indices = [],
    subMeshes = [];
  // A polygon laid as a fan, each sliver a cut left at an edge left out.
  const lay = (poly) => {
    const base = positions.length / 3;
    for (const vertex of poly) {
      positions.push(...vertex.p);
      normals.push(...vertex.n);
      uvs.push(...vertex.uv);
    }
    for (let k = 1; k < poly.length - 1; k++)
      if (Math.hypot(...crossOf(minus(poly[k].p, poly[0].p), minus(poly[k + 1].p, poly[0].p))) > 1e-6)
        indices.push(base, base + k, base + k + 1);
  };
  for (const subMesh of model.subMeshes) {
    const start = indices.length;
    for (let tri = 0; tri < subMesh.primitiveCount; tri++) {
      let pieces = [[0, 1, 2].map((k) => vertex(model.indices[subMesh.startIndex + tri * 3 + k]))];
      passages.forEach((passage, index) => {
        pieces = pieces.flatMap((poly) => {
          const { kept, cut } = carve(poly, passage);
          if (cut) cuts[index].push(...cut.map((vertex) => vertex.p));
          return kept;
        });
      });
      pieces.forEach(lay);
    }
    if (indices.length > start)
      subMeshes.push({ ...subMesh, startIndex: start, primitiveCount: (indices.length - start) / 3 });
  }
  const dressing = propParts();
  // A door measured as two triangles of one face is one door: dressed once.
  const seen = new Set();
  doors.forEach((door, index) => {
    const { centre, width, height } = doorAxes(door);
    const key = [...centre, width, height].map((value) => Math.round(value * 100)).join();
    if (seen.has(key)) return;
    seen.add(key);
    dressDoor(dressing, door, fit, picture ? (measure.doorLook ?? measure.looks[0]) : null, frameLook, cuts[index]);
  });
  const extra = dressing.model(),
    base = positions.length / 3;
  return {
    ...byPicture({
      positions: [...positions, ...extra.positions],
      normals: [...normals, ...extra.normals],
      uvs: [...uvs, ...extra.uvs],
      indices: [...indices, ...Array.from(extra.indices, (i) => i + base)],
      subMeshes: [
        ...subMeshes,
        ...extra.subMeshes.map((subMesh) => ({ ...subMesh, startIndex: subMesh.startIndex + indices.length })),
      ],
    }),
    doors: doorsOf(measure),
  };
}

/** A model's faces gathered by picture, one draw each, in the order each picture first came. */
function byPicture(model) {
  const groups = new Map();
  for (const subMesh of model.subMeshes) {
    const key = `${subMesh.textureArchive}.${subMesh.textureRecord}`;
    if (!groups.has(key)) groups.set(key, { subMesh, indices: [] });
    groups
      .get(key)
      .indices.push(...model.indices.slice(subMesh.startIndex, subMesh.startIndex + subMesh.primitiveCount * 3));
  }
  const indices = [],
    subMeshes = [];
  for (const { subMesh, indices: own } of groups.values()) {
    subMeshes.push({ ...subMesh, startIndex: indices.length, primitiveCount: own.length / 3 });
    indices.push(...own);
  }
  return {
    positions: Float32Array.from(model.positions),
    normals: Float32Array.from(model.normals),
    uvs: Float32Array.from(model.uvs),
    indices: Uint32Array.from(indices),
    subMeshes,
  };
}
