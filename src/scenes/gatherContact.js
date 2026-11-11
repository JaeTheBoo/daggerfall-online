// @ts-check
// WHERE A TOOL MEETS ITS WORK. A blow lands where the player looks, so each gathering act is handed, every frame, the
// point the look meets on the thing worked: the axe's on a trunk (a standing cylinder about the tree's root), the
// pick's on a rock (its face as the eye sees it), the sickle's and the hand's on the ground of a patch. The acts score
// the place; the host draws the tool, the chips and the cut there. Pure.

const DEG = 180 / Math.PI;

/**
 * The look from `eye` along `dir` against a standing trunk: a cylinder of `radius` about `root` (its foot's centre, the
 * world's), from `low` to `high` metres up it. `{ on, h, a, point }` - whether the look meets the wood within `reach`
 * metres of the eye, the height up the trunk it meets it at, the bearing round the trunk (radians, the trunk's own:
 * atan2 of the hit's x and z off its axis), and the point. A look that misses meets nothing: `on` false and the rest the
 * trunk's nearest point to the look, so an act may still say where it would have landed.
 * @param {ArrayLike<number>} eye @param {ArrayLike<number>} dir @param {ArrayLike<number>} root
 * @param {{ radius: number, low?: number, high?: number, reach?: number }} o
 */
export function trunkContact(eye, dir, root, { radius, low = 0, high = 2.5, reach = 4 }) {
  const ox = eye[0] - root[0],
    oz = eye[2] - root[2];
  const dl = Math.hypot(dir[0], dir[1], dir[2]) || 1;
  const dx = dir[0] / dl,
    dy = dir[1] / dl,
    dz = dir[2] / dl;
  const a = dx * dx + dz * dz,
    b = 2 * (ox * dx + oz * dz),
    c = ox * ox + oz * oz - radius * radius;
  let t = -1;
  if (a > 1e-9) {
    const disc = b * b - 4 * a * c;
    if (disc >= 0) {
      const s = Math.sqrt(disc);
      t = (-b - s) / (2 * a);
      if (t < 0) t = (-b + s) / (2 * a);
    }
  }
  const point = (k) => [eye[0] + dx * k, eye[1] + dy * k, eye[2] + dz * k];
  if (t >= 0 && t <= reach) {
    const p = point(t);
    const h = p[1] - root[1];
    if (h >= low && h <= high) return { on: true, h, a: Math.atan2(p[0] - root[0], p[2] - root[2]), point: p };
  }
  // missed: the trunk's point nearest the look's closest pass, for the act's words and the hand's aim
  const k = a > 1e-9 ? Math.max(0, -(ox * dx + oz * dz) / a) : 0;
  const p = point(Math.min(k, reach));
  const h = Math.max(low, Math.min(high, p[1] - root[1]));
  const ax = Math.atan2(eye[0] - root[0], eye[2] - root[2]);
  return { on: false, h, a: ax, point: [root[0] + Math.sin(ax) * radius, root[1] + h, root[2] + Math.cos(ax) * radius] };
}

/**
 * The look against a rock's face, as the eye sees it: `aim` the look's bearing from the rock's centre (degrees, yaw to
 * the right and pitch up - scenes/gatherHost.js aimAt) and the face's half-size there, degrees, for a rock `w` metres
 * across and `h` high at `dist` metres. `{ on, off }` - whether the look is on the rock, and how far it is from its heart.
 * @param {{ yaw: number, pitch: number }|null} aim @param {{ w: number, h: number }} size @param {number} dist
 */
export function faceContact(aim, size, dist) {
  if (!aim || !Number.isFinite(aim.yaw) || !Number.isFinite(aim.pitch)) return { on: false, off: Infinity };
  const d = Math.max(0.3, Number(dist) || 0.3);
  const halfW = Math.atan2(size.w / 2, d) * DEG,
    halfH = Math.atan2(size.h / 2, d) * DEG;
  const on = Math.abs(aim.yaw) <= halfW && Math.abs(aim.pitch) <= halfH;
  return { on, off: Math.hypot(aim.yaw, aim.pitch) };
}

/**
 * Where the look meets the level ground at height `y`, at most `reach` metres along the ground from the eye - a look
 * at the sky or level meets it at that reach, straight ahead. `[x, y, z]`.
 * @param {ArrayLike<number>} eye @param {ArrayLike<number>} dir @param {number} y
 */
export function groundPoint(eye, dir, y, reach = 4) {
  const flat = Math.hypot(dir[0], dir[2]) || 1e-6;
  let along = reach;
  if (dir[1] < -1e-4) along = Math.min(reach, ((eye[1] - y) / -dir[1]) * flat);
  return [eye[0] + (dir[0] / flat) * along, y, eye[2] + (dir[2] / flat) * along];
}

/** The index of the point among `points` (world places, null for one gone) nearest `at` on the ground, or -1 for none. */
export function nearestOnGround(at, points) {
  let best = -1,
    bestD = Infinity;
  points.forEach((p, i) => {
    if (!p) return;
    const d = Math.hypot(p[0] - at[0], p[2] - at[2]);
    if (d < bestD) {
      bestD = d;
      best = i;
    }
  });
  return best;
}

/** The shortest turn between two bearings round a trunk, radians. */
export const turnBetween = (a, b) => {
  let d = (a - b) % (2 * Math.PI);
  if (d > Math.PI) d -= 2 * Math.PI;
  if (d < -Math.PI) d += 2 * Math.PI;
  return Math.abs(d);
};
