// @ts-check
// WHERE A TOOL MEETS ITS WORK. A blow lands where the player looks, so each gathering act is handed, every frame, the
// point the look meets on the thing worked: the axe's on a trunk (a standing cylinder about the tree's root), the
// pick's on a rock (its face as the eye sees it), the sickle's and the hand's on the ground of a patch. The acts score
// the place; the host draws the tool, the chips and the cut there. Pure.

const DEG = 180 / Math.PI;

/**
 * The look from `eye` along `dir` against a standing trunk: a cylinder of `radius` about `root` (its foot, the world's),
 * `low` to `high` metres up. `{ on, h, a, point }`: whether the look meets the wood within `reach` metres, the height up
 * the trunk, the bearing round it (radians, atan2 of the hit's x and z off its axis) and the point. A look that misses
 * has `on` false and the trunk's nearest point to it, so an act may still say where it would have landed.
 * @param {ArrayLike<number>} eye @param {ArrayLike<number>} dir @param {ArrayLike<number>} root
 * @param {{ radius: number, low?: number, high?: number, reach?: number }} o
 */
export function trunkContact(eye, dir, root, { radius, low = 0, high = 2.5, reach = 4 }) {
  const offX = eye[0] - root[0],
    offZ = eye[2] - root[2];
  const length = Math.hypot(dir[0], dir[1], dir[2]) || 1;
  const dx = dir[0] / length,
    dy = dir[1] / length,
    dz = dir[2] / length;
  // the look's flat path against the trunk's circle: a quadratic in the distance along it
  const a = dx * dx + dz * dz,
    b = 2 * (offX * dx + offZ * dz),
    gap = offX * offX + offZ * offZ - radius * radius;
  let hitAt = -1;
  if (a > 1e-9) {
    const disc = b * b - 4 * a * gap;
    if (disc >= 0) {
      const sqrtDisc = Math.sqrt(disc);
      hitAt = (-b - sqrtDisc) / (2 * a);
      if (hitAt < 0) hitAt = (-b + sqrtDisc) / (2 * a);
    }
  }
  const point = (k) => [eye[0] + dx * k, eye[1] + dy * k, eye[2] + dz * k];
  if (hitAt >= 0 && hitAt <= reach) {
    const hit = point(hitAt);
    const height = hit[1] - root[1];
    if (height >= low && height <= high) return { on: true, h: height, a: Math.atan2(hit[0] - root[0], hit[2] - root[2]), point: hit };
  }
  // missed: the trunk's point nearest the look's closest pass, for the act's words and the hand's aim
  const k = a > 1e-9 ? Math.max(0, -(offX * dx + offZ * dz) / a) : 0;
  const pass = point(Math.min(k, reach));
  const height = Math.max(low, Math.min(high, pass[1] - root[1]));
  const facing = Math.atan2(eye[0] - root[0], eye[2] - root[2]);
  return {
    on: false,
    h: height,
    a: facing,
    point: [root[0] + Math.sin(facing) * radius, root[1] + height, root[2] + Math.cos(facing) * radius],
  };
}

/**
 * The look against a rock's face, as the eye sees it: `aim` the look's bearing from the rock's centre (degrees, yaw to
 * the right and pitch up - scenes/gatherHost.js aimAt) and the face's half-size there, degrees, for a rock `w` metres
 * across and `h` high at `dist` metres. `{ on, off }` - whether the look is on the rock, and how far it is from its heart.
 * @param {{ yaw: number, pitch: number }|null} aim @param {{ w: number, h: number }} size @param {number} dist
 */
export function faceContact(aim, size, dist) {
  if (!aim || !Number.isFinite(aim.yaw) || !Number.isFinite(aim.pitch)) return { on: false, off: Infinity };
  const metres = Math.max(0.3, Number(dist) || 0.3);
  const halfW = Math.atan2(size.w / 2, metres) * DEG,
    halfH = Math.atan2(size.h / 2, metres) * DEG;
  const on = Math.abs(aim.yaw) <= halfW && Math.abs(aim.pitch) <= halfH;
  return { on, off: Math.hypot(aim.yaw, aim.pitch) };
}

/**
 * Where the look meets the level ground at height `y`, at most `reach` metres along the ground from the eye - the ground
 * above the eye (a patch up a slope) as well as below it. A look that never meets it ahead (level with it, or turned
 * away from it) meets it at that reach, straight ahead. `[x, y, z]`.
 * @param {ArrayLike<number>} eye @param {ArrayLike<number>} dir @param {number} y
 */
export function groundPoint(eye, dir, y, reach = 4) {
  const flat = Math.hypot(dir[0], dir[2]) || 1e-6;
  let along = reach;
  const ahead = Math.abs(dir[1]) > 1e-4 ? (y - eye[1]) / dir[1] : -1; // how far along the look the plane lies
  if (ahead > 0) along = Math.min(reach, ahead * flat);
  return [eye[0] + (dir[0] / flat) * along, y, eye[2] + (dir[2] / flat) * along];
}

/** The index of the point among `points` (world places, null for one gone) nearest `at` on the ground, within `most`
 *  metres, or -1 for none. */
export function nearestOnGround(at, points, most = Infinity) {
  let best = -1,
    bestD = most;
  if (!at || !points) return best;
  points.forEach((place, i) => {
    if (!place) return;
    const metres = Math.hypot(place[0] - at[0], place[2] - at[2]);
    if (metres <= bestD) {
      bestD = metres;
      best = i;
    }
  });
  return best;
}

/** The shortest turn between two bearings round a trunk, radians. */
export const turnBetween = (a, b) => {
  let turn = (a - b) % (2 * Math.PI);
  if (turn > Math.PI) turn -= 2 * Math.PI;
  if (turn < -Math.PI) turn += 2 * Math.PI;
  return Math.abs(turn);
};

/** An angle in degrees brought into (-180, 180]: the shortest signed turn, given a difference of bearings. */
export const wrapDegrees = (degrees) => {
  let x = degrees % 360;
  if (x > 180) x -= 360;
  if (x <= -180) x += 360;
  return x;
};
