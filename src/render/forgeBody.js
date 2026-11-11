// @ts-check
// A FORGE PICTURE'S POINTS IN THE BODY'S OWN FRAME. The forge drew each third-person picture through an orthographic eye
// looking 8 degrees down at 62 px a metre, the body turned to the view (tools/sprite-forge/stage.py, forge.py VIEW_YAW),
// and wrote where each of its points stands in the picture and how deep along the eye's line (forgepoints.py). Undo the
// eye's tilt and the view's turn and a point is where the body holds it: [right, up, forward] metres from the painted
// feet, at the picture's drawn size. Turned by the yaw its card portrays (auraCardYaw), it lands on its own pixel, so
// what hangs on the body sits on the picture in every view, mirrored ones too.

/** The forge's eye: its pixels a metre, how far it looks down (rad), and the turn between two views (rad). */
export const FORGE_PX_PER_M = 62;
export const FORGE_ELEVATION = (8 * Math.PI) / 180;
export const FORGE_VIEW_TURN = Math.PI / 4;
const COS_E = Math.cos(FORGE_ELEVATION),
  SIN_E = Math.sin(FORGE_ELEVATION);

/** Each point's partner across the body in `names` (shL's is shR), itself where it has none. Pure. */
export const forgeMirrorOf = (/** @type {readonly string[]} */ names) =>
  Object.freeze(
    names.map((n, i) => {
      const other = n.endsWith('L') ? 'R' : n.endsWith('R') ? 'L' : null;
      const j = other ? names.indexOf(n.slice(0, -1) + other) : -1;
      return j >= 0 ? j : i;
    }),
  );

/**
 * Point `k` of a forge frame (forgePoints.js forgeFramePoints': `pts` its pixels and depth, `w` by `h` the picture, `mpp`,
 * `view`, `rootX` and `rootY` its painted feet, `flip`) in the body's own frame, into `out`: [right, up, forward] m, up
 * over the picture's foot and the other two from its painted feet. A mirrored picture is the body turned the other way
 * with its sides swapped, so it reads `partner`, k's point across the body. `lieCm`, where given, stands for the
 * point's own depth along the eye's line (cm): a point moved onto the painted surface. Pure but for `out`.
 * @param {any} src @param {number} k @param {number} partner @param {number[] | Float32Array} out @param {number|null} [lieCm]
 */
export function forgeBodyPoint(src, k, partner, out, lieCm = null) {
  const points = src.pts,
    j = (src.flip ? partner : k) * 4,
    way = src.flip ? -1 : 1;
  const rootX = Number.isFinite(src.rootX) ? src.rootX : src.w / 2,
    rootY = Number.isFinite(src.rootY) ? src.rootY : src.h;
  const across = ((points[j] - rootX) * way) / FORGE_PX_PER_M,
    up = (rootY - points[j + 1]) / FORGE_PX_PER_M; // the forge's metres, as drawn
  const level = ((lieCm ?? (points[j + 2] || 0)) / 100) * COS_E + up * SIN_E; // the eye's tilt undone: how far past the feet, level
  const turn = -FORGE_VIEW_TURN * (src.view || 0) * way,
    cosTurn = Math.cos(turn),
    sinTurn = Math.sin(turn);
  const bodyX = across * cosTurn + level * sinTurn,
    bodyY = level * cosTurn - across * sinTurn; // the view's turn undone: the body facing the eye, its right -x, its front -y
  const metres = src.mpp * FORGE_PX_PER_M; // the drawn picture's metres a forge metre
  out[0] = -bodyX * metres;
  out[1] = (src.h - points[j + 1]) * src.mpp;
  out[2] = -bodyY * metres;
  return out;
}

/** The yaw a camera-flat card portrays: `portrayed` (mobilePortrayedYaw's, read against the eye's bearing on `at`)
 *  read against the camera's own facing `camYaw` instead - the quad lies flat to the camera, so its picture faces as the
 *  camera does, not as the line from the eye to the feet does. Pure. */
export function auraCardYaw(
  /** @type {number} */ portrayed,
  /** @type {ArrayLike<number>} */ at,
  /** @type {ArrayLike<number>} */ eye,
  /** @type {number} */ camYaw,
) {
  const bearing = Math.atan2(eye[0] - at[0], eye[2] - at[2]);
  const y = portrayed - bearing + camYaw + Math.PI;
  return Math.atan2(Math.sin(y), Math.cos(y));
}

/** The card's normal, level and away from `eye` - `right` the card's right (level, unit) and `feet` on the card -
 *  into `out`. Pure but for `out`. */
export function cardForward(
  /** @type {ArrayLike<number>} */ right,
  /** @type {ArrayLike<number>} */ feet,
  /** @type {ArrayLike<number>} */ eye,
  out = [0, 0, 0],
) {
  const way = (feet[0] - eye[0]) * -right[2] + (feet[2] - eye[2]) * right[0] < 0 ? -1 : 1;
  out[0] = -right[2] * way;
  out[1] = 0;
  out[2] = right[0] * way;
  return out;
}

/** A body-frame point `b` of a body at `feet` turned `yaw` (poseWorld's law) moved along the eye's line to stand
 *  where its own pixel is seen. The picture is the forge's square view and the eye is a perspective one, so a point
 *  off the card plane, laid where its pixel is across and up the card, is seen beside it. Moved onto the ray from
 *  `eye` through that pixel, at its own depth past the card along `fwd` (cardForward's), it is seen on its pixel
 *  exactly. Pure but for `b`. */
export function forgeOnRay(
  /** @type {number[] | Float32Array} */ b,
  /** @type {ArrayLike<number>} */ feet,
  /** @type {number} */ yaw,
  /** @type {ArrayLike<number>} */ eye,
  /** @type {ArrayLike<number>} */ fwd,
) {
  const cosYaw = Math.cos(yaw),
    sinYaw = Math.sin(yaw);
  const worldX = cosYaw * b[0] + sinYaw * b[2],
    worldZ = -sinYaw * b[0] + cosYaw * b[2];
  const depth = worldX * fwd[0] + worldZ * fwd[2],
    reach = (feet[0] - eye[0]) * fwd[0] + (feet[2] - eye[2]) * fwd[2];
  if (!(reach > 1e-3) || !(reach + depth > 1e-3)) return b;
  const k = 1 + depth / reach; // its pixel's card point, carried along the eye's ray to the point's own depth
  const rayX = (feet[0] + worldX - depth * fwd[0] - eye[0]) * k + eye[0] - feet[0],
    rayY = (feet[1] + b[1] - eye[1]) * k + eye[1] - feet[1],
    rayZ = (feet[2] + worldZ - depth * fwd[2] - eye[2]) * k + eye[2] - feet[2];
  b[0] = cosYaw * rayX - sinYaw * rayZ;
  b[1] = rayY;
  b[2] = sinYaw * rayX + cosYaw * rayZ;
  return b;
}
