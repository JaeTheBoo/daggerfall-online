// THE FORGES' RADII, MEASURED: a piece that spreads round its middle (a great tree's trunk and the roots that slope
// out from it) as its reach along each of a few bearings round its middle, level by level up from its floor. Numbers
// only: how far it reaches, never a face of it.

/** The bearings read round the middle, evenly from +x toward +z. */
export const RADIAL_BEARINGS = 24;
/** The most levels kept, and how far a level dropped may stray from the run between its neighbours on the mean of its
 *  bearings (m). */
const MOST_LEVELS = 6;
const RADIAL_TOL_M = 0.1;
/** Two heights nearer than this are one level (m). */
const LEVEL_STEP_M = 0.3;

const cm = (value) => Math.round(value * 100) / 100 || 0;

/** The section of `tris` ({ points }) at height y: its pieces in plan, each [[x, z], [x, z]]. */
function piecesAt(tris, y) {
  const pieces = [];
  for (const tri of tris) {
    const { points } = tri;
    const cut = [];
    for (let k = 0; k < 3; k++) {
      const [p, q] = [points[k], points[(k + 1) % 3]];
      if ((p[1] - y) * (q[1] - y) >= 0) continue;
      const share = (y - p[1]) / (q[1] - p[1]);
      cut.push([p[0] + (q[0] - p[0]) * share, p[2] + (q[2] - p[2]) * share]);
    }
    if (cut.length === 2) pieces.push([...cut, tri]);
  }
  return pieces;
}

/** How far a ray from `centre` along `way` reaches through `pieces`: its farthest crossing, or 0, and the face
 *  there pushed to `outer` where one is given. */
function reach(pieces, centre, way, outer = null) {
  let far = 0,
    face = null;
  for (const [a, b, tri] of pieces) {
    const run = [b[0] - a[0], b[1] - a[1]];
    const det = way[0] * -run[1] - way[1] * -run[0];
    if (Math.abs(det) < 1e-12) continue;
    const off = [a[0] - centre[0], a[1] - centre[1]];
    const along = (off[0] * -run[1] - off[1] * -run[0]) / det;
    const share = (way[0] * off[1] - way[1] * off[0]) / det;
    if (along > 0 && share >= 0 && share <= 1 && along > far) [far, face] = [along, tri];
  }
  if (face) outer?.push(face);
  return far;
}

/**
 * The radii of `tris` in the box min..max: `{ centre: [x, z], levels: [[y, r0, r1, ...], ...] }`, the centre the
 * middle of its section three quarters up, each level its reach along each of RADIAL_BEARINGS bearings; the fewest
 * levels, at most MOST_LEVELS, that keep the rest within RADIAL_TOL_M of the runs between them on their mean.
 */
export function measureRadial(tris, min, max, stretched = false) {
  const high = min[1] + (max[1] - min[1]) * 0.75;
  const ring = piecesAt(tris, high).flatMap(([a, b]) => [a, b]);
  if (!ring.length) return null;
  const centre = [0, 1].map((axis) => ring.reduce((sum, point) => sum + point[axis], 0) / ring.length);
  // A long piece (a hull) has its bearings drawn out along its length, so they fall evenly round its outline.
  const stretch = stretched ? [1, cm((max[2] - min[2]) / (max[0] - min[0]))] : null;
  const ways = radialWays(stretch);
  // The heights its corners stand at, those within a step of the one below dropped: the top a gentle slope reaches
  // is read at its foot and stood at the box's top.
  const heights = [];
  for (const y of [...new Set(tris.flatMap(({ points }) => points.map((p) => cm(p[1]))))].sort((a, b) => a - b))
    if (!heights.length || y - heights[heights.length - 1] > LEVEL_STEP_M) heights.push(y);
  const near = 0.01;
  const outer = [];
  const levels = heights.map((y, k) => {
    const at = k === 0 ? y + near : y - near;
    const pieces = piecesAt(tris, at);
    return [k === heights.length - 1 ? cm(max[1]) : y, ...ways.map((way) => reach(pieces, centre, way, outer))];
  });
  // The fewest levels that keep every other within the tolerance of the run between its neighbours.
  const off = (from, to, k) =>
    levels[k].slice(1).reduce((sum, radius, i) => {
      const share = (levels[k][0] - levels[from][0]) / (levels[to][0] - levels[from][0] || 1);
      return sum + Math.abs(radius - (levels[from][i + 1] + (levels[to][i + 1] - levels[from][i + 1]) * share));
    }, 0) / RADIAL_BEARINGS;
  let tol = RADIAL_TOL_M;
  let kept;
  for (;;) {
    const keep = new Set([0, levels.length - 1]);
    const split = (from, to) => {
      let worst = -1,
        far = tol;
      for (let k = from + 1; k < to; k++) if (off(from, to, k) > far) [worst, far] = [k, off(from, to, k)];
      if (worst < 0) return;
      keep.add(worst);
      split(from, worst);
      split(worst, to);
    };
    split(0, levels.length - 1);
    kept = [...keep].sort((a, b) => a - b);
    if (kept.length <= MOST_LEVELS) break;
    tol *= 1.4;
  }
  // The faces its outline met: what it wears round its sides (not kept in the measure).
  return Object.defineProperty(
    { centre: centre.map(cm), ...(stretch ? { stretch } : {}), levels: kept.map((k) => levels[k].map(cm)) },
    'outer',
    { value: outer },
  );
}

/** The bearings round the middle, evenly from +x toward +z, each drawn out by `stretch` ([x, z]) where one is given. */
export function radialWays(stretch = null, bearings = RADIAL_BEARINGS) {
  return Array.from({ length: bearings }, (_, k) => {
    const turn = (k / bearings) * Math.PI * 2;
    const way = [Math.cos(turn) * (stretch?.[0] ?? 1), Math.sin(turn) * (stretch?.[1] ?? 1)];
    const length = Math.hypot(way[0], way[1]);
    return [way[0] / length, way[1] / length];
  });
}
