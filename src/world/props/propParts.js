// @ts-check
// THE PROP FORGE'S PARTS: the solids every family builds from - boxes, prisms, gables, pyramids and rocks - each face's
// picture laid at PROP_TEXELS_M by the face's own plane, and each face wound to its normal (cross(b - a, c - a) along
// it, as the collider reads a face). A family stands them in its piece's box; nothing here knows a classic model.
import { meshBuilder } from '../forge/forgeMesh.js';
import { laneRandom } from '../dungeon/plan/seedLanes.js';

/** Texels a metre a picture is laid at, as the chest's (world/chestModel.js CHEST_TEXELS_M). */
export const PROP_TEXELS_M = 40;
/** The wood a frame wears where its piece wore no wood of its own: TEXTURE.067's plain plank, 32 x 64. */
export const PROP_WOOD = Object.freeze([67, 0, 32, 64]);

const unit = (vector) => {
  const length = Math.hypot(vector[0], vector[1], vector[2]) || 1;
  return [vector[0] / length, vector[1] / length, vector[2] / length];
};
const minus = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const crossOf = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
/** A face's normal by its corners' order. */
const faceNormal = (corners) => unit(crossOf(minus(corners[1], corners[0]), minus(corners[2], corners[0])));
/** The way a picture's u runs over a face looking along `n`, as Daggerfall's own models lay it: the normal crossed
 *  with up, left to right as one faces it in the game's frame; on a level face `level` (else -x). */
export const pictureAcross = (n, level = [-1, 0, 0]) => (Math.abs(n[1]) < 0.99 ? unit(crossOf(n, [0, 1, 0])) : level);

/** A relief's height (m over its box's floor) at x, z: its nodes, spread evenly over [x0, x1] by [z0, z1], read
 *  between the four round the point. */
function reliefAt(relief, [x0, x1], [z0, z1], x, z) {
  const [columns, rows] = relief.grid;
  const place = (value, from, to, count) =>
    Math.min(count - 1, Math.max(0, ((value - from) / (to - from)) * (count - 1)));
  const across = place(x, x0, x1, columns),
    along = place(z, z0, z1, rows);
  const column = Math.min(columns - 2, Math.floor(across)),
    row = Math.min(rows - 2, Math.floor(along));
  const node = (k, j) => relief.tops[(row + j) * columns + column + k] / 100;
  const east = across - column,
    north = along - row;
  return (
    (node(0, 0) * (1 - east) + node(1, 0) * east) * (1 - north) + (node(0, 1) * (1 - east) + node(1, 1) * east) * north
  );
}

/** A builder of a piece's solids, and `crosswise()`, the same builder with x and z swapped - a family builds along its
 *  piece's long side in it, whichever axis that is. */
export function propParts() {
  const mesh = meshBuilder();
  const uvOf = (pic, corner, normal) => {
    const [, , wide, tall] = pic;
    // The plane its stored normal names (to a float's precision), so a face at a half turn is laid one way only.
    const [alongX, alongY, alongZ] = normal.map((value) => Math.abs(Math.fround(value)));
    // Laid as Daggerfall's own: u along the normal crossed with up (-x on a level face), v up it, so a picture reads
    // the right way round from the face's side.
    const [across, upward] =
      alongX >= alongY && alongX >= alongZ
        ? [Math.sign(normal[0]) * corner[2], corner[1]]
        : alongY >= alongZ
          ? [-corner[0], -Math.sign(normal[1]) * corner[2]]
          : [-Math.sign(normal[2]) * corner[0], corner[1]];
    return [(across * PROP_TEXELS_M) / wide, (upward * PROP_TEXELS_M) / tall];
  };
  /** A quad, its normal `normal` or its corners' own. */
  const quad = (pic, corners, normal = faceNormal(corners)) =>
    mesh.quad(
      [pic[0], pic[1]],
      corners,
      normal,
      corners.map((corner) => uvOf(pic, corner, normal)),
    );
  /** A triangle, its normal `normal` or its corners' own. */
  const tri = (pic, corners, normal = faceNormal(corners)) =>
    mesh.tri(
      [pic[0], pic[1]],
      corners,
      normal,
      corners.map((corner) => uvOf(pic, corner, normal)),
    );
  const model = () => mesh.model();
  /** A quad with its own UVs: a picture laid once over a face (a door's). */
  const quadUv = (pic, corners, normal, uv) => mesh.quad([pic[0], pic[1]], corners, normal, uv);
  /** The builder seen through `turn` (a point's map) and `turnNormal` (a normal's), itself able to turn again;
   *  `mirrored` where the turn is a reflection. */
  const seen = (turn, turnNormal, mirrored = false) => {
    const turnedQuad = (pic, corners, normal = faceNormal(corners)) => quad(pic, corners.map(turn), turnNormal(normal));
    const turnedTri = (pic, corners, normal = faceNormal(corners)) => tri(pic, corners.map(turn), turnNormal(normal));
    /** A triangle with its own UVs, a picture laid once over the face it is part of (a sign's, a front's): through a
     *  reflection its u runs back, so the picture still reads the right way round. */
    const turnedTriUv = (pic, corners, uv, normal = faceNormal(corners)) =>
      mesh.tri(
        [pic[0], pic[1]],
        corners.map(turn),
        turnNormal(normal),
        mirrored ? uv.map(([across, up]) => [1 - across, up]) : uv,
      );
    return {
      ...solids(turnedQuad, turnedTri),
      quad: turnedQuad,
      tri: turnedTri,
      triUv: turnedTriUv,
      quadUv,
      model,
      crosswise: () =>
        seen(
          (point) => turn(swap(point)),
          (n) => turnNormal(swap(n)),
          !mirrored,
        ),
      mirror: (zSum) =>
        seen(
          (point) => turn([point[0], point[1], zSum - point[2]]),
          (n) => turnNormal([n[0], n[1], -n[2]]),
          !mirrored,
        ),
    };
  };
  return seen(
    (point) => point,
    (n) => n,
  );
}

const swapped = (fit) => ({
  ...fit,
  x0: fit.z0,
  x1: fit.z1,
  z0: fit.x0,
  z1: fit.x1,
  L: fit.D,
  D: fit.L,
  cx: fit.cz,
  cz: fit.cx,
});
/** Doors ({a, b, c, n}) seen through `point` (a corner's map) and `normal` (a normal's). */
const doorsSeen = (doors, point, normal) =>
  doors.map((door) => ({ ...door, a: point(door.a), b: point(door.b), c: point(door.c), n: normal(door.n) }));
const swap = (point) => [point[2], point[1], point[0]];

/** A family's builder, frame and doors, turned so the piece's long side runs along x: as they are where it does already. */
export function lengthwise(add, fit, doors = []) {
  if (fit.L >= fit.D) return { add, fit, doors };
  return { add: add.crosswise(), fit: swapped(fit), doors: doorsSeen(doors, swap, swap) };
}

/** A family's builder, frame and doors, turned so its first door faces +z, the side a family builds its front on. */
export function towardDoor(add, fit, doors) {
  const n = doors[0].n;
  if (Math.abs(n[0]) > Math.abs(n[2])) {
    const sum = fit.x0 + fit.x1;
    if (n[0] > 0) return { add: add.crosswise(), fit: swapped(fit), doors: doorsSeen(doors, swap, swap) };
    return {
      add: add.crosswise().mirror(sum),
      fit: swapped(fit),
      doors: doorsSeen(
        doors,
        (point) => [point[2], point[1], sum - point[0]],
        (normal) => [normal[2], normal[1], -normal[0]],
      ),
    };
  }
  if (n[2] >= 0) return { add, fit, doors };
  const sum = fit.z0 + fit.z1;
  return {
    add: add.mirror(sum),
    fit,
    doors: doorsSeen(
      doors,
      (point) => [point[0], point[1], sum - point[2]],
      (normal) => [normal[0], normal[1], -normal[2]],
    ),
  };
}

/** A door's frame of reference: the square its three measured corners span in its own plane (a door is measured as one
 *  triangle of its face, or two), that square's corners round its edge, its centre, its normal, the way across it as
 *  one faces it (`across`, left to right, as Daggerfall lays a picture's u) and up it (`up`), its width and its
 *  height. */
export function doorAxes(door) {
  const n = unit(door.n);
  const across = pictureAcross(n, unit(minus(door.b, door.a)));
  const up = crossOf(across, n);
  const dot = (point, axis) => point[0] * axis[0] + point[1] * axis[1] + point[2] * axis[2];
  const points = [door.a, door.b, door.c];
  const wide = points.map((point) => dot(point, across)),
    tall = points.map((point) => dot(point, up));
  const [left, right, low, high] = [Math.min(...wide), Math.max(...wide), Math.min(...tall), Math.max(...tall)];
  const plane = points.reduce((sum, point) => sum + dot(point, n), 0) / 3;
  const at = (side, rise) => [0, 1, 2].map((axis) => across[axis] * side + up[axis] * rise + n[axis] * plane);
  return {
    corners: [at(left, high), at(right, high), at(right, low), at(left, low)],
    centre: at((left + right) / 2, (low + high) / 2),
    n,
    across,
    up,
    width: right - left,
    height: high - low,
  };
}

/** A block behind a door, square to it: `margin` past each jamb, `above` over its head, `deep` back from its face - each
 *  given up, the margins first, where the block would leave the frame's box. */
export function behindDoor(add, pic, door, fit, { margin, above, deep }) {
  const { centre, n, across, up, width, height } = doorAxes(door);
  const inBox = (point) =>
    point[0] >= fit.x0 - 0.011 &&
    point[0] <= fit.x1 + 0.011 &&
    point[1] >= fit.y0 - 0.011 &&
    point[1] <= fit.y1 + 0.011 &&
    point[2] >= fit.z0 - 0.011 &&
    point[2] <= fit.z1 + 0.011;
  const at = (point, dir, by) => [point[0] + dir[0] * by, point[1] + dir[1] * by, point[2] + dir[2] * by];
  // Back level with the ground, so a door that leans back at the floor has its block behind it, not under it.
  const flat = Math.hypot(n[0], n[2]);
  const level = flat > 0.3 ? [-n[0] / flat, 0, -n[2] / flat] : [-n[0], -n[1], -n[2]];
  for (const [side, over] of [
    [margin, above],
    [0, above],
    [0, 0],
  ]) {
    const back = Math.min(deep, room(centre, level, fit) - 0.01);
    if (back <= 0.02) return;
    const origin = at(at(centre, across, -width / 2 - side), up, -height / 2);
    const wide = across.map((value) => value * (width + side * 2)),
      tall = up.map((x) => x * (height + over)),
      w = level.map((x) => x * back);
    const corners = [0, 1].flatMap((i) =>
      [0, 1].flatMap((j) => [0, 1].map((k) => at(at(at(origin, wide, i), tall, j), w, k))),
    );
    if (corners.every(inBox)) return add.block(pic, origin, wide, tall, w);
  }
}

/** How far `point` may run along `dir` and stay in the frame's box. */
export function room(point, dir, fit) {
  const lo = [fit.x0, fit.y0, fit.z0],
    hi = [fit.x1, fit.y1, fit.z1];
  let reach = Infinity;
  for (let axis = 0; axis < 3; axis++)
    if (Math.abs(dir[axis]) > 1e-9)
      reach = Math.min(reach, ((dir[axis] > 0 ? hi[axis] : lo[axis]) - point[axis]) / dir[axis]);
  return reach;
}

/** The solids, each laid by `quad` and `tri`. */
function solids(quad, tri) {
  /**
   * A box x0..x1, y0..y1, z0..z1 in `pic`, but the faces `skip` names ('bottom', 'top', '-x', '+x', '-z', '+z').
   * @param {number[]} pic @param {number[]} xs @param {number[]} ys @param {number[]} zs @param {string[]} [skip]
   */
  function box(pic, [x0, x1], [y0, y1], [z0, z1], skip = ['bottom']) {
    if (x1 - x0 <= 1e-6 || y1 - y0 <= 1e-6 || z1 - z0 <= 1e-6) return;
    const off = new Set(skip);
    if (!off.has('+z'))
      quad(
        pic,
        [
          [x0, y0, z1],
          [x1, y0, z1],
          [x1, y1, z1],
          [x0, y1, z1],
        ],
        [0, 0, 1],
      );
    if (!off.has('-z'))
      quad(
        pic,
        [
          [x1, y0, z0],
          [x0, y0, z0],
          [x0, y1, z0],
          [x1, y1, z0],
        ],
        [0, 0, -1],
      );
    if (!off.has('-x'))
      quad(
        pic,
        [
          [x0, y0, z0],
          [x0, y0, z1],
          [x0, y1, z1],
          [x0, y1, z0],
        ],
        [-1, 0, 0],
      );
    if (!off.has('+x'))
      quad(
        pic,
        [
          [x1, y0, z1],
          [x1, y0, z0],
          [x1, y1, z0],
          [x1, y1, z1],
        ],
        [1, 0, 0],
      );
    if (!off.has('top'))
      quad(
        pic,
        [
          [x0, y1, z1],
          [x1, y1, z1],
          [x1, y1, z0],
          [x0, y1, z0],
        ],
        [0, 1, 0],
      );
    if (!off.has('bottom'))
      quad(
        pic,
        [
          [x0, y0, z0],
          [x1, y0, z0],
          [x1, y0, z1],
          [x0, y0, z1],
        ],
        [0, -1, 0],
      );
  }
  /**
   * An upright prism about (middleX, middleZ): `sides` corners on an ellipse of radii radiusX, radiusZ at y0, scaled
   * by `taper` at y1, its top capped, turned `turn` radians; a point where `taper` is 0. With `fill` its ring is
   * stretched to touch the ellipse's box on all four sides, so a round piece fills the box it stands in.
   */
  function prism(
    pic,
    middleX,
    middleZ,
    radiusX,
    radiusZ,
    y0,
    y1,
    sides,
    { taper = 1, top = true, turn = 0, fill = false } = {},
  ) {
    const angles = Array.from({ length: sides }, (_, k) => turn + (k / sides) * Math.PI * 2);
    const span = (trig) => (fill ? [Math.min(...angles.map(trig)), Math.max(...angles.map(trig))] : [-1, 1]);
    const [cosLow, cosHigh] = span(Math.cos),
      [sinLow, sinHigh] = span(Math.sin);
    const ring = (y, scale) =>
      angles.map((a) => [
        middleX + ((Math.cos(a) - (cosLow + cosHigh) / 2) / ((cosHigh - cosLow) / 2)) * radiusX * scale,
        y,
        middleZ + ((Math.sin(a) - (sinLow + sinHigh) / 2) / ((sinHigh - sinLow) / 2)) * radiusZ * scale,
      ]);
    const low = ring(y0, 1),
      high = ring(y1, taper);
    for (let k = 0; k < sides; k++) {
      const next = (k + 1) % sides;
      if (taper <= 1e-6) tri(pic, [low[next], low[k], high[k]], faceNormal([low[next], low[k], high[k]]));
      else quad(pic, [low[next], low[k], high[k], high[next]], faceNormal([low[next], low[k], high[k]]));
    }
    if (top && taper > 1e-6) for (let k = 1; k < sides - 1; k++) tri(pic, [high[0], high[k + 1], high[k]], [0, 1, 0]);
  }
  /** A gable over x0..x1 by z0..z1: its eaves at y0, its ridge at y1 along x (`ridge` 'x') or z; its two slopes and ends. */
  function gable(pic, [x0, x1], [y0, y1], [z0, z1], ridge = 'x', ends = pic) {
    if (ridge === 'x') {
      const midZ = (z0 + z1) / 2;
      quad(pic, [
        [x0, y0, z1],
        [x1, y0, z1],
        [x1, y1, midZ],
        [x0, y1, midZ],
      ]);
      quad(pic, [
        [x1, y0, z0],
        [x0, y0, z0],
        [x0, y1, midZ],
        [x1, y1, midZ],
      ]);
      tri(ends, [
        [x0, y0, z0],
        [x0, y0, z1],
        [x0, y1, midZ],
      ]);
      tri(ends, [
        [x1, y0, z1],
        [x1, y0, z0],
        [x1, y1, midZ],
      ]);
    } else {
      const midX = (x0 + x1) / 2;
      quad(pic, [
        [x1, y0, z1],
        [x1, y0, z0],
        [midX, y1, z0],
        [midX, y1, z1],
      ]);
      quad(pic, [
        [x0, y0, z0],
        [x0, y0, z1],
        [midX, y1, z1],
        [midX, y1, z0],
      ]);
      tri(ends, [
        [x0, y0, z1],
        [x1, y0, z1],
        [midX, y1, z1],
      ]);
      tri(ends, [
        [x1, y0, z0],
        [x0, y0, z0],
        [midX, y1, z0],
      ]);
    }
  }
  /** A four-sided pyramid over x0..x1 by z0..z1 from y0 to its point at y1. */
  function pyramid(pic, [x0, x1], [y0, y1], [z0, z1]) {
    const apex = [(x0 + x1) / 2, y1, (z0 + z1) / 2];
    tri(pic, [[x0, y0, z1], [x1, y0, z1], apex]);
    tri(pic, [[x1, y0, z1], [x1, y0, z0], apex]);
    tri(pic, [[x1, y0, z0], [x0, y0, z0], apex]);
    tri(pic, [[x0, y0, z0], [x0, y0, z1], apex]);
  }
  /** A wedge over x0..x1 by z0..z1: its high edge at y1 along z0, its low edge on y0 along z1 (a ramp, a ledger's lid). */
  function wedge(pic, [x0, x1], [y0, y1], [z0, z1]) {
    quad(pic, [
      [x0, y0, z1],
      [x1, y0, z1],
      [x1, y1, z0],
      [x0, y1, z0],
    ]);
    quad(
      pic,
      [
        [x1, y0, z0],
        [x0, y0, z0],
        [x0, y1, z0],
        [x1, y1, z0],
      ],
      [0, 0, -1],
    );
    tri(
      pic,
      [
        [x0, y0, z0],
        [x0, y0, z1],
        [x0, y1, z0],
      ],
      [-1, 0, 0],
    );
    tri(
      pic,
      [
        [x1, y0, z1],
        [x1, y0, z0],
        [x1, y1, z0],
      ],
      [1, 0, 0],
    );
  }
  /**
   * A rock filling x0..x1, y0..y1, z0..z1: an icosahedron once divided, each point pushed out or in by its own seed's
   * lane, flattened on the ground; flat-shaded. Over a `relief` (the classic's top, propBoxes.mjs) its middle stands
   * under the classic's peak and every point keeps under the classic's top, so the ways the classic left open stay
   * open; its highest point is lifted to the box's top.
   */
  function rock(pic, [x0, x1], [y0, y1], [z0, z1], seed, relief = null, spanAt = null) {
    const random = laneRandom(seed >>> 0);
    const golden = (1 + Math.sqrt(5)) / 2;
    let points = [
      [-1, golden, 0],
      [1, golden, 0],
      [-1, -golden, 0],
      [1, -golden, 0],
      [0, -1, golden],
      [0, 1, golden],
      [0, -1, -golden],
      [0, 1, -golden],
      [golden, 0, -1],
      [golden, 0, 1],
      [-golden, 0, -1],
      [-golden, 0, 1],
    ].map(unit);
    let faces = [
      [0, 11, 5],
      [0, 5, 1],
      [0, 1, 7],
      [0, 7, 10],
      [0, 10, 11],
      [1, 5, 9],
      [5, 11, 4],
      [11, 10, 2],
      [10, 7, 6],
      [7, 1, 8],
      [3, 9, 4],
      [3, 4, 2],
      [3, 2, 6],
      [3, 6, 8],
      [3, 8, 9],
      [4, 9, 5],
      [2, 4, 11],
      [6, 2, 10],
      [8, 6, 7],
      [9, 8, 1],
    ];
    const middle = new Map();
    const half = (a, b) => {
      const key = a < b ? `${a}:${b}` : `${b}:${a}`;
      if (!middle.has(key)) {
        middle.set(key, points.length);
        points.push(
          unit([
            (points[a][0] + points[b][0]) / 2,
            (points[a][1] + points[b][1]) / 2,
            (points[a][2] + points[b][2]) / 2,
          ]),
        );
      }
      return middle.get(key);
    };
    faces = faces.flatMap(([a, b, third]) => {
      const halfAB = half(a, b),
        halfBC = half(b, third),
        halfCA = half(third, a);
      return [
        [a, halfAB, halfCA],
        [b, halfBC, halfAB],
        [third, halfCA, halfBC],
        [halfAB, halfBC, halfCA],
      ];
    });
    points = points.map((point) => {
      const push = 0.78 + random.next() * 0.3;
      return [point[0] * push, point[1] * push, point[2] * push];
    });
    const lo = [Infinity, Infinity, Infinity],
      hi = [-Infinity, -Infinity, -Infinity];
    for (const point of points)
      for (let axis = 0; axis < 3; axis++)
        [lo[axis], hi[axis]] = [Math.min(lo[axis], point[axis]), Math.max(hi[axis], point[axis])];
    const ground = lo[1] + (hi[1] - lo[1]) * 0.18;
    // Across the box, the blob's middle at `middle` where a relief names its peak.
    const across = (value, axis, from, to, middle) => {
      const share = (value - lo[axis]) / (hi[axis] - lo[axis]);
      if (middle === undefined) return from + share * (to - from);
      return share < 0.5 ? from + (share / 0.5) * (middle - from) : middle + ((share - 0.5) / 0.5) * (to - middle);
    };
    // With its outline's section at each height, the blob's girth there is drawn out to the classic's, its corners
    // cut as the classic's are, along each point's own bearing from the blob's middle.
    const girth = (point, y, section) => {
      const [sx0, sx1, sz0, sz1, ...cuts] = section;
      const [frontLeft, frontRight, backRight, backLeft] = [0, 1, 2, 3].map((k) => cuts[k] ?? 0);
      const ring = [
        [sx0 + frontLeft, sz1],
        [sx1 - frontRight, sz1],
        [sx1, sz1 - frontRight],
        [sx1, sz0 + backRight],
        [sx1 - backRight, sz0],
        [sx0 + backLeft, sz0],
        [sx0, sz0 + backLeft],
        [sx0, sz1 - frontLeft],
      ];
      const middle = [0, 1].map((i) => ring.reduce((sum, corner) => sum + corner[i], 0) / ring.length);
      const rise = (point[1] - (lo[1] + hi[1]) / 2) / ((hi[1] - lo[1]) / 2);
      const across = (point[0] - (lo[0] + hi[0]) / 2) / ((hi[0] - lo[0]) / 2),
        along = (point[2] - (lo[2] + hi[2]) / 2) / ((hi[2] - lo[2]) / 2);
      const out = Math.min(1, Math.hypot(across, along) / Math.sqrt(Math.max(0.05, 1 - rise * rise)));
      const bearing = Math.atan2(along, across);
      const way = [Math.cos(bearing), Math.sin(bearing)];
      // How far the section's edge lies from its middle along that bearing.
      let reach = 0;
      for (let k = 0; k < ring.length; k++) {
        const [start, end] = [ring[k], ring[(k + 1) % ring.length]];
        const edge = [end[0] - start[0], end[1] - start[1]],
          from = [start[0] - middle[0], start[1] - middle[1]];
        const det = way[0] * -edge[1] + way[1] * edge[0];
        if (Math.abs(det) < 1e-12) continue;
        const far = (from[0] * -edge[1] + from[1] * edge[0]) / det,
          share = (way[0] * from[1] - way[1] * from[0]) / det;
        if (far > 0 && share >= -1e-9 && share <= 1 + 1e-9) reach = Math.max(reach, far);
      }
      return [middle[0] + way[0] * reach * out, y, middle[1] + way[1] * reach * out];
    };
    const drawn = points.map((point) => {
      const y = y0 + ((Math.max(point[1], ground) - ground) / (hi[1] - ground)) * (y1 - y0);
      const section = spanAt?.(y);
      return section
        ? girth(point, y, section)
        : [across(point[0], 0, x0, x1, relief?.peak[0]), y, across(point[2], 2, z0, z1, relief?.peak[1])];
    });
    // Drawn out to its outline, the blob still reaches each side of its box.
    const reach = [0, 2].map((axis) => [
      Math.min(...drawn.map((point) => point[axis])),
      Math.max(...drawn.map((point) => point[axis])),
    ]);
    const placed = drawn.map(([x, y, z]) => {
      const [drawnX, drawnZ] = spanAt
        ? [
            x0 + ((x - reach[0][0]) / (reach[0][1] - reach[0][0])) * (x1 - x0),
            z0 + ((z - reach[1][0]) / (reach[1][1] - reach[1][0])) * (z1 - z0),
          ]
        : [x, z];
      return [drawnX, relief ? Math.min(y, y0 + reliefAt(relief, [x0, x1], [z0, z1], drawnX, drawnZ)) : y, drawnZ];
    });
    if (relief) placed.reduce((best, point) => (point[1] > best[1] ? point : best))[1] = y1;
    for (const [a, b, third] of faces) {
      const corners = [placed[a], placed[b], placed[third]];
      const n = crossOf(minus(corners[1], corners[0]), minus(corners[2], corners[0]));
      if (Math.hypot(n[0], n[1], n[2]) < 1e-9) continue;
      tri(pic, corners, unit(n));
    }
  }
  /** A prism lying along x (`axis` 'x') from `from` to `to` about (middleY, middleAcross), middleAcross its z - or
   *  along z, middleAcross its x: `sides` corners on an ellipse of radii radiusY, radiusAcross, its two ends capped (a
   *  log, a fallen column, a wheel). */
  function lying(pic, from, to, middleY, middleAcross, radiusY, radiusAcross, sides, ends = true, axis = 'x') {
    const at = (along, y, cross) => (axis === 'x' ? [along, y, cross] : [cross, y, along]);
    const ring = (along) =>
      Array.from({ length: sides }, (_, k) => {
        const a = (k / sides) * Math.PI * 2;
        return at(along, middleY + Math.cos(a) * radiusY, middleAcross + Math.sin(a) * radiusAcross);
      });
    const near = ring(from),
      far = ring(to);
    const inside = at((from + to) / 2, middleY, middleAcross);
    for (let k = 0; k < sides; k++) {
      const next = (k + 1) % sides;
      facing(pic, [near[k], near[next], far[next], far[k]], inside);
    }
    if (ends)
      for (let k = 1; k < sides - 1; k++) {
        facing(pic, [near[0], near[k + 1], near[k]], inside);
        facing(pic, [far[0], far[k], far[k + 1]], inside);
      }
  }
  /** A wheel: a disc of radius `radius`, `thick` wide along its axle (`axis` 'x' or 'z'), about its centre. */
  const wheel = (pic, centreX, centreY, centreZ, radius, thick, axis = 'z') =>
    axis === 'x'
      ? lying(pic, centreX - thick / 2, centreX + thick / 2, centreY, centreZ, radius, radius, 10)
      : lying(pic, centreZ - thick / 2, centreZ + thick / 2, centreY, centreX, radius, radius, 10, true, 'z');
  /** A face (three corners or four) turned away from `inside`, a point within its solid (a hull's, a canopy's). */
  function facing(pic, corners, inside) {
    const n = faceNormal(corners);
    const middle = [0, 1, 2].map((axis) => corners.reduce((sum, corner) => sum + corner[axis], 0) / corners.length);
    const away = (middle[0] - inside[0]) * n[0] + (middle[1] - inside[1]) * n[1] + (middle[2] - inside[2]) * n[2];
    const out = away >= 0 ? n : [-n[0], -n[1], -n[2]];
    if (corners.length === 3) tri(pic, corners, out);
    else quad(pic, corners, out);
  }
  /** A box along any three edges `along`, `upward` and `w` from `origin` (a door's frame, a block square to a slanted
   *  door). */
  function block(pic, origin, along, upward, w) {
    const at = (i, j, k) => [0, 1, 2].map((axis) => origin[axis] + along[axis] * i + upward[axis] * j + w[axis] * k);
    const inside = at(0.5, 0.5, 0.5);
    for (const [i, j, k] of [
      [0, 1, 1],
      [1, 0, 1],
      [1, 1, 0],
    ])
      for (const side of [0, 1]) {
        const corner = (first, second) =>
          i === 0 ? at(side, first, second) : j === 0 ? at(first, side, second) : at(first, second, side);
        facing(pic, [corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)], inside);
      }
  }
  return { box, prism, gable, pyramid, wedge, rock, lying, wheel, facing, block };
}

/** A box's extents and sizes: x along it, z across (its front +z), y up from its floor. */
export const boxFrame = (/** @type {{ min: number[], max: number[] }} */ b) => {
  const [x0, y0, z0] = b.min,
    [x1, y1, z1] = b.max;
  return { x0, x1, y0, y1, z0, z1, L: x1 - x0, H: y1 - y0, D: z1 - z0, cx: (x0 + x1) / 2, cz: (z0 + z1) / 2 };
};
export const clampTo = (value, lo, hi) => Math.min(hi, Math.max(lo, value));

/** Twice a triangle's area. */
const doubleArea = (corners) => Math.hypot(...crossOf(minus(corners[1], corners[0]), minus(corners[2], corners[0])));

/** Each corner's place in a picture laid once over a face looking along `out`: u from `from` to `to` left to right
 *  as one faces it (pictureAcross), v from `low` to `high` up it.
 *  @param {number[][]} corners @param {number[]} out @param {number[]} share @param {number[]} rise */
function onceUv(corners, out, [from, to], [low, high]) {
  const across = pictureAcross(out),
    up = crossOf(across, out);
  const place = (axis, [start, end]) => {
    const at = corners.map((corner) => dotOf(corner, axis));
    const [least, most] = [Math.min(...at), Math.max(...at)];
    return at.map((value) => start + ((value - least) / (most - least || 1)) * (end - start));
  };
  const [lefts, rises] = [place(across, [from, to]), place(up, [low, high])];
  return corners.map((_, k) => [lefts[k], rises[k]]);
}

/**
 * A picture laid once over a flat face (a sign's board, a cupboard's front, an inscription): `corners` round its edge,
 * the picture upright on it as one faces it, facing away from `inside`; `share` the share of the picture across it
 * from its left, where one picture spans several faces (a pair of doors), and `rise` the share up it, where a face
 * shows a part of its picture (a firebox its fire).
 * @param {any} add @param {any} pic @param {number[][]} corners @param {number[]} inside @param {number[]} [share]
 * @param {number[]} [rise]
 */
export function face(add, pic, corners, inside, share = [0, 1], rise = [0, 1]) {
  const n = faceNormal(corners);
  const middle = [0, 1, 2].map((axis) => corners.reduce((sum, corner) => sum + corner[axis], 0) / corners.length);
  const out = dotOf(minus(middle, inside), n) >= 0 ? n : n.map((value) => -value);
  const uv = onceUv(corners, out, share, rise);
  add.triUv(pic, [corners[0], corners[1], corners[2]], [uv[0], uv[1], uv[2]], out);
  add.triUv(pic, [corners[0], corners[2], corners[3]], [uv[0], uv[2], uv[3]], out);
}
const dotOf = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

/**
 * A monument stacked from its floor up along its outline (propTable's): between each two levels a solid whose section
 * runs from the lower's to the upper's, its square corners cut back a little, so a dressed stone's edges catch the
 * light; each run in the looks its outline names for its front, its sides and its top. A front whose picture is not its
 * sides' (an inscription, a panel) wears it once over the face, as a carved face is. Its bottom is open on the floor.
 * @param {any} add @param {any} looks @param {{ rings: number[][], wear: number[][], inner?: number }} outline
 */
export function loft(add, looks, { rings, wear, inner }, square = false, round = 0) {
  const pic = (k) => looks[k] ?? looks[0];
  // Each corner cut back as far as its section's is, and a little at least, a little less along z than along x so no
  // cut faces two ways at once (its picture laid by one plane); a cut kept a little short of the classic's own.
  /** @param {number[]} ring */
  const octagon = (ring) => {
    const [y, x0, x1, z0, z1] = ring,
      cuts = ring.slice(5, 9);
    // A square part's corners each drawn a little along one side, so none stands on a corner of the classic's - a
    // little less along z, so no face of a part leaning corner-first looks two ways at once.
    // A round part (a fountain's basin): a ring of `round` corners stretched to its span, turned a little off the
    // classic's own corners, a corner first along +x.
    if (round) {
      const angles = Array.from({ length: round }, (_, k) => ROUND_TURN + (k / round) * Math.PI * 2);
      const span = (trig) => [Math.min(...angles.map(trig)), Math.max(...angles.map(trig))];
      const [[cosLow, cosHigh], [sinLow, sinHigh]] = [span(Math.cos), span(Math.sin)];
      return angles.map((angle) => [
        x0 + ((Math.cos(angle) - cosLow) / (cosHigh - cosLow)) * (x1 - x0),
        y,
        z0 + ((Math.sin(angle) - sinLow) / (sinHigh - sinLow)) * (z1 - z0),
      ]);
    }
    if (square) {
      const shift = Math.min(0.015, (x1 - x0) * 0.2, (z1 - z0) * 0.2),
        shiftZ = shift * 0.8;
      return [
        [x0 + shift, y, z1],
        [x1, y, z1 - shiftZ],
        [x1 - shift, y, z0],
        [x0, y, z0 + shiftZ],
      ];
    }
    const least = Math.min(0.035, (x1 - x0) * 0.18, (z1 - z0) * 0.18);
    const [frontLeft, frontRight, backRight, backLeft] = [0, 1, 2, 3].map((k) =>
      Math.max(least, (cuts[k] ?? 0) * 0.88),
    );
    const along = (cut, room) => Math.min(cut, room * 0.5);
    const [wide, deep] = [x1 - x0, z1 - z0];
    return [
      [x0 + along(frontLeft, wide), y, z1],
      [x1 - along(frontRight, wide), y, z1],
      [x1, y, z1 - along(frontRight, deep) * 0.94],
      [x1, y, z0 + along(backRight, deep) * 0.94],
      [x1 - along(backRight, wide), y, z0],
      [x0 + along(backLeft, wide), y, z0],
      [x0, y, z0 + along(backLeft, deep) * 0.94],
      [x0, y, z1 - along(frontLeft, deep) * 0.94],
    ];
  };
  // A hollow level's inside: its hollow's span, its corners cut a little.
  const within = (ring) => (ring.length > 9 ? octagon([ring[0], ...ring.slice(9, 13)]) : null);
  const centreOf = (ring) => [(ring[1] + ring[2]) / 2, ring[0], (ring[3] + ring[4]) / 2];
  // A run's broad faces (its front and back where it is wider than deep, else its sides) wear their picture once over
  // each stretch of runs that wears it there and another at its narrow faces: an inscription, a sign's board.
  const broad = (k) =>
    rings[k][2] - rings[k][1] + rings[k + 1][2] - rings[k + 1][1] >=
    rings[k][4] - rings[k][3] + rings[k + 1][4] - rings[k + 1][3]
      ? 0
      : 1;
  const once = (k) =>
    rings[k + 1][0] > rings[k][0] && (wear[k][0] !== wear[k][1] || (wear[k][3] ?? wear[k][1]) !== wear[k][1]);
  const stretch = rings.map(() => null);
  for (let k = 0; k + 1 < rings.length; k++)
    if (once(k)) {
      const joins = k > 0 && stretch[k - 1] && broad(k - 1) === broad(k) && wear[k - 1][broad(k)] === wear[k][broad(k)];
      const from = joins ? stretch[k - 1] : { low: rings[k][0] };
      from.high = rings[k + 1][0];
      stretch[k] = from;
    }
  /** A triangle facing away from `from` (toward it, with `toward`). */
  const emit = (look, corners, from, uv = null, toward = false) => {
    if (doubleArea(corners) < 1e-9) return;
    const n = faceNormal(corners);
    const middle = [0, 1, 2].map((axis) => (corners[0][axis] + corners[1][axis] + corners[2][axis]) / 3);
    const out = dotOf(minus(middle, from), n) >= 0 !== toward ? n : n.map((value) => -value);
    if (uv) add.triUv(look, corners, uv, out);
    else add.tri(look, corners, out);
  };
  /** @param {number[][]} quad */
  const band = (look, quad, from, toward = false) => {
    emit(look, [quad[0], quad[1], quad[2]], from, null, toward);
    emit(look, [quad[0], quad[2], quad[3]], from, null, toward);
  };
  for (let k = 0; k + 1 < rings.length; k++) {
    const [low, high] = [rings[k], rings[k + 1]];
    if (high[0] - low[0] < 1e-4) continue;
    const a = octagon(low),
      b = octagon(high);
    const [middleLow, middleHigh] = [centreOf(low), centreOf(high)];
    const inside = [(middleLow[0] + middleHigh[0]) / 2, (low[0] + high[0]) / 2, (middleLow[2] + middleHigh[2]) / 2];
    const [front, side] = [pic(wear[k][0]), pic(wear[k][1])];
    const edges = a.length,
      back = edges / 2;
    const span = stretch[k],
      wide = broad(k) === 0 ? [0, back] : [edges / 4, (edges * 3) / 4];
    for (let i = 0; i < edges; i++) {
      const j = (i + 1) % edges;
      const quad = [a[i], a[j], b[j], b[i]];
      const look = round
        ? Math.abs(a[j][0] - a[i][0]) >= Math.abs(a[j][2] - a[i][2])
          ? front
          : side
        : i === 0
          ? front
          : i === back
            ? pic(wear[k][3] ?? wear[k][0])
            : side;
      if (span && wide.includes(i) && !round) {
        // Once across the face, its foot the picture's foot over the whole stretch of runs.
        const n = faceNormal(quad);
        const out = dotOf(minus(a[i], inside), n) >= 0 ? n : n.map((value) => -value);
        const uv = onceUv(quad, out, [0, 1], [0, 1]).map(([left], k) => [
          left,
          (quad[k][1] - span.low) / (span.high - span.low),
        ]);
        emit(look, [quad[0], quad[1], quad[2]], inside, [uv[0], uv[1], uv[2]]);
        emit(look, [quad[0], quad[2], quad[3]], inside, [uv[0], uv[2], uv[3]]);
        continue;
      }
      band(look, quad, inside);
    }
    // A hollow run's inside faces in, toward its middle.
    const [hollowLow, hollowHigh] = [within(low), within(high)];
    if (hollowLow && hollowHigh)
      for (let i = 0; i < edges; i++)
        band(
          pic(inner),
          [hollowLow[i], hollowLow[(i + 1) % edges], hollowHigh[(i + 1) % edges], hollowHigh[i]],
          inside,
          true,
        );
    // Its top where it is the last or the next steps in at its head (a hollow's a rim round it), and the next's
    // underside where it overhangs.
    const last = k + 2 >= rings.length;
    const step = !last && rings[k + 2][0] - high[0] < 1e-4 ? rings[k + 2] : null;
    const wider = (outer, held) =>
      outer[1] <= held[1] + 1e-4 &&
      outer[2] >= held[2] - 1e-4 &&
      outer[3] <= held[3] + 1e-4 &&
      outer[4] >= held[4] - 1e-4;
    if (last || (step && !wider(step, high))) {
      const top = pic(step ? wear[k + 1][2] : wear[k][2]),
        below = [middleHigh[0], high[0] - 1, middleHigh[2]];
      if (hollowHigh)
        for (let i = 0; i < edges; i++)
          band(top, [b[i], b[(i + 1) % edges], hollowHigh[(i + 1) % edges], hollowHigh[i]], below);
      else for (let i = 1; i < edges - 1; i++) emit(top, [b[0], b[i], b[i + 1]], below);
    }
    if (step && !wider(high, step)) {
      const over = octagon(step);
      for (let i = 1; i < edges - 1; i++)
        emit(side, [over[0], over[i], over[i + 1]], [middleHigh[0], high[0] + 1, middleHigh[2]]);
    }
  }
}
/** An outline's section at height y - its span [x0, x1, z0, z1] and its corners' cuts - read between the two levels
 *  round it. */
export function spanAt({ rings }, y) {
  const above = rings.findIndex((ring) => ring[0] >= y);
  const channels = [1, 2, 3, 4, 5, 6, 7, 8];
  if (above <= 0) return channels.map((i) => rings[Math.max(0, above)][i] ?? 0);
  const [low, high] = [rings[above - 1], rings[above]];
  const share = high[0] > low[0] ? (y - low[0]) / (high[0] - low[0]) : 1;
  return channels.map((i) => (low[i] ?? 0) + ((high[i] ?? 0) - (low[i] ?? 0)) * share);
}

/** How far a round part's corners turn off the classic's (radians). */
const ROUND_TURN = 0.05;

/** A piece built of its parts, each stacked along its own outline (propTable's) as a monument is; with `round`, each a
 *  ring of that many corners. */
export function assemble(add, looks, parts, round = 0) {
  // A part whose corners its section does not cut back is laid square: four faces a run, not eight.
  for (const part of parts)
    loft(
      add,
      looks,
      part,
      !round && part.rings.every((ring) => ring.slice(5, 9).every((cut) => cut < SQUARE_CUT_M)),
      round,
    );
}
/** A corner cut back less than this (m) is a square part's. */
const SQUARE_CUT_M = 0.03;

/** Four posts at a frame's corners, `inset` in, `side` square, from y0 up `high`. */
export function posts(add, pic, fit, inset, side, y0, high) {
  for (const x of [fit.x0 + inset, fit.x1 - inset - side])
    for (const z of [fit.z0 + inset, fit.z1 - inset - side])
      add.box(pic, [x, x + side], [y0, y0 + high], [z, z + side]);
}
