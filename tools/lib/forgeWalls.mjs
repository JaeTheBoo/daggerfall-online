// THE FORGES' WALLS, MEASURED: where a classic model's walls wear their pictures. Each upright face is read onto the
// plan's square behind it, so a wing knows the picture its walls wear most; and the faces that wear the glass, square
// to an axis, are gathered into panes on their wall's plane, so the windows stand where the classic's stood. Numbers
// only: where a picture is worn, never a face.

/** An upright face's normal rises less than this. */
const UPRIGHT = 0.3;
/** How far behind a face its square is read (m). */
const BEHIND_M = 0.2;

const round = (value) => Math.round(value * 100) / 100 || 0;

/** The upright faces of `faces` ({ points, key }), each with its unit normal, its area and its middle. */
function uprights(faces) {
  const out = [];
  for (const { points, key } of faces) {
    const edgeB = points[1].map((value, axis) => value - points[0][axis]),
      edgeC = points[2].map((value, axis) => value - points[0][axis]);
    const normal = [
      edgeB[1] * edgeC[2] - edgeB[2] * edgeC[1],
      edgeB[2] * edgeC[0] - edgeB[0] * edgeC[2],
      edgeB[0] * edgeC[1] - edgeB[1] * edgeC[0],
    ];
    const length = Math.hypot(...normal);
    if (length < 1e-6 || Math.abs(normal[1] / length) >= UPRIGHT) continue;
    const middle = [0, 1, 2].map((axis) => (points[0][axis] + points[1][axis] + points[2][axis]) / 3);
    out.push({ points, key, normal: normal.map((value) => value / length), area: length / 2, middle });
  }
  return out;
}

/**
 * The pictures the walls of each part of a plan wear, most first: `partAt(x, z)` names the part (a wing, a rectangle)
 * of the plan's square at a point in plan (or -1), `skip(key)` a picture that is no wall's (glass, a door). Answers a
 * Map part -> [[key, area], ...].
 */
export function wallsWorn(faces, partAt, skip) {
  const tally = new Map();
  for (const face of uprights(faces)) {
    if (skip(face.key)) continue;
    const flat = Math.hypot(face.normal[0], face.normal[2]) || 1;
    const part = partAt(
      face.middle[0] - (face.normal[0] / flat) * BEHIND_M,
      face.middle[2] - (face.normal[2] / flat) * BEHIND_M,
    );
    if (part < 0) continue;
    if (!tally.has(part)) tally.set(part, new Map());
    tally.get(part).set(face.key, (tally.get(part).get(face.key) ?? 0) + face.area);
  }
  const out = new Map();
  for (const [part, areas] of tally)
    out.set(
      part,
      [...areas].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1)),
    );
  return out;
}

/** The picture each wing's walls wear most (wallsWorn's leader for each): a Map wing -> key. */
export function wingWalls(faces, wingAt, skip) {
  return new Map([...wallsWorn(faces, wingAt, skip)].map(([wing, worn]) => [wing, worn[0][0]]));
}

/** Whether a point (u, v) lies within a triangle's shadow on the plane of axes (across, along). */
function within(tri, across, along, u, v) {
  const side = (from, to) =>
    (to[across] - from[across]) * (v - from[along]) - (to[along] - from[along]) * (u - from[across]);
  const sideA = side(tri[0], tri[1]),
    sideB = side(tri[1], tri[2]),
    sideC = side(tri[2], tri[0]);
  return !((sideA < -1e-9 || sideB < -1e-9 || sideC < -1e-9) && (sideA > 1e-9 || sideB > 1e-9 || sideC > 1e-9));
}

/**
 * The panes of glass on walls square to x or z: `[side, plane, from, low, to, high]` each, side 0..3 for a wall facing
 * -x, +x, -z, +z, plane its x or z, from..to along its other level axis and low..high up it (m). The faces of one plane
 * are cut on their corners' own lines, each cell they cover kept, the kept cells joined row by row.
 */
export function measurePanes(faces, isGlass) {
  const planes = new Map();
  for (const face of uprights(faces)) {
    if (!isGlass(face.key)) continue;
    const axis = Math.abs(face.normal[0]) > 0.999 ? 0 : Math.abs(face.normal[2]) > 0.999 ? 2 : -1;
    if (axis < 0) continue;
    const side = (axis ? 2 : 0) + (face.normal[axis] > 0 ? 1 : 0);
    const key = `${side}:${round(face.points[0][axis])}`;
    if (!planes.has(key)) planes.set(key, { side, plane: round(face.points[0][axis]), axis, tris: [] });
    planes.get(key).tris.push(face.points);
  }
  const panes = [];
  for (const { side, plane, axis, tris } of [...planes.values()].sort((a, b) => a.side - b.side || a.plane - b.plane)) {
    const across = axis ? 0 : 2;
    const lines = (pick) =>
      [...new Set(tris.flatMap((tri) => tri.map((point) => round(point[pick]))))].sort((a, b) => a - b);
    const acrossLines = lines(across),
      upLines = lines(1);
    const covered = upLines.slice(0, -1).map((low, row) =>
      acrossLines.slice(0, -1).map((from, column) => {
        const [u, v] = [(from + acrossLines[column + 1]) / 2, (low + upLines[row + 1]) / 2];
        return tris.some((tri) => within(tri, across, 1, u, v));
      }),
    );
    for (let row = 0; row < covered.length; row++)
      for (let column = 0; column < covered[row].length; column++) {
        if (!covered[row][column]) continue;
        let right = column;
        while (right + 1 < covered[row].length && covered[row][right + 1]) right++;
        let top = row;
        while (top + 1 < covered.length && covered[top + 1].slice(column, right + 1).every(Boolean)) top++;
        for (let rowAt = row; rowAt <= top; rowAt++)
          for (let columnAt = column; columnAt <= right; columnAt++) covered[rowAt][columnAt] = false;
        panes.push([side, plane, acrossLines[column], upLines[row], acrossLines[right + 1], upLines[top + 1]]);
      }
  }
  return panes;
}
