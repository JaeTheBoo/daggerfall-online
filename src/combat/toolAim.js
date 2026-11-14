// @ts-check
// A TOOL ON ITS MARK. The forge says where each frame's working point lands on the 320 x 200 screen (the axe's edge,
// the pick's point, the sickle's hook, the knife's tip, the gathering hand's palm: tools/sprite-forge/fptools.py
// `point`), and the act says what the tool works in the world (a trunk, a glint on the rock, a stem, a find). The frame
// is moved so its point stands on that mark, at most TOOL_REACH texels each way: the forge draws that far past the
// screen's edges, so a moved frame never shows a cut edge. A strike also picks the frame that meets the mark, so the
// edge stops at the trunk's side instead of passing through it. Pure.
import { MELEE_HIT_SHARE } from '../characters/weaponStates.js';
import { NATIVE_W, NATIVE_H } from '../ui/native/nativePanel.js';
import { viewPoint } from './fishLine.js';

/** How far a tool is moved onto its mark, texels of the 320 x 200 screen each way (fptools.py OVER). */
export const TOOL_REACH = 64;
/** How far an edge bites into its mark: a share of the mark's half-width, from its near side. */
export const BITE = 0.25;
/** How long an edge stays in its mark after the blow lands, a share of the swing: then it is pulled free. */
export const BITE_HOLD = 0.3;

const clamp = (value, limit) => Math.max(-limit, Math.min(limit, value));

/** The move that lands point `p` ([u, v]) on `mark` ({ x, y }), at most `reach` each way. */
export function onto(point, mark, reach = TOOL_REACH) {
  if (!point || !mark) return { x: 0, y: 0 };
  return { x: clamp(mark.x - point[0], reach), y: clamp(mark.y - point[1], reach) };
}

/**
 * A strike that lands on its mark (`r` across and `ry` up its half-sizes on the screen). It takes the frame whose point
 * needs the least move to meet the mark's near side along its travel, so a thick trunk meets the edge earlier in the
 * swing. Drawn up to it before the blow (`hit`), held there bitten in for `hold`, then pulled back one frame.
 * @param {ReadonlyArray<ReadonlyArray<number>>} points each frame's working point, [u, v, ...]
 * @param {{ x: number, y: number, r?: number, ry?: number }} mark @param {number} swingLeft how far through the swing, 0 to 1
 * @param {{ hit?: number, hold?: number, reach?: number }} [o] @returns {{ frame: number, shift: { x: number, y: number }, contact: number }}
 */
export function strikeOnto(points, mark, swingLeft, { hit = MELEE_HIT_SHARE, hold = BITE_HOLD, reach = TOOL_REACH } = {}) {
  const n = points?.length ?? 0;
  if (n < 2 || !mark) return { frame: Math.max(0, Math.min(n - 1, Math.floor(swingLeft * n))), shift: { x: 0, y: 0 }, contact: -1 };
  let best = 1,
    bestD = Infinity,
    at = { x: mark.x, y: mark.y };
  for (let k = 1; k < n; k++) {
    const dx = points[k][0] - points[k - 1][0],
      dy = points[k][1] - points[k - 1][1];
    const length = Math.hypot(dx, dy) || 1;
    // the near side along the edge's travel, bitten into by BITE
    const target = { x: mark.x - (dx / length) * (mark.r ?? 0) * (1 - BITE), y: mark.y - (dy / length) * (mark.ry ?? 0) * (1 - BITE) };
    const distance = Math.hypot(target.x - points[k][0], target.y - points[k][1]);
    if (distance < bestD) {
      bestD = distance;
      best = k;
      at = target;
    }
  }
  const frame = swingLeft < hit ? Math.min(best - 1, Math.floor((Math.max(0, swingLeft) / hit) * best)) : swingLeft < hit + hold ? best : best - 1;
  return { frame, shift: onto(points[best], at, reach), contact: best };
}

/** Where the crosshair lies, a little ahead of the eye `cam` ({ pos, yaw, pitch }, radians) along its look. */
export function lookPoint(cam, ahead = 2) {
  const yaw = cam.yaw ?? 0,
    pitch = cam.pitch ?? 0;
  return [cam.pos[0] + Math.sin(yaw) * Math.cos(pitch) * ahead, cam.pos[1] + Math.sin(pitch) * ahead, cam.pos[2] + Math.cos(yaw) * Math.cos(pitch) * ahead];
}

/**
 * A mark in the world on the 320 x 200 screen, as the frame it moves is drawn: `target` ({ at: [x, y, z], r?, ry? },
 * metres, or { look: true }: the crosshair) seen through `view` ({ cam, fov, viewport, aspect }), the frames lifted
 * `offsetHeight` canvas units, and for a left hand mirrored. Null behind the eye or with no view.
 * @param {{ at?: number[]|null, look?: boolean, r?: number, ry?: number }|null|undefined} target @param {any} view
 * @param {any} canvas @param {{ offsetHeight?: number, flip?: boolean }} [o]
 */
export function markOnScreen(target, view, canvas, { offsetHeight = 0, flip = false } = {}) {
  if (!view?.cam?.pos || !(target?.at || target?.look)) return null;
  const point = viewPoint(target.look ? lookPoint(view.cam) : /** @type {number[]} */ (target.at), view.cam, canvas, view);
  if (!point) return null;
  const scaleX = canvas.width / NATIVE_W,
    scaleY = canvas.height / NATIVE_H;
  const x = point.x / scaleX;
  return {
    x: flip ? NATIVE_W - x : x,
    y: (point.y + offsetHeight) / scaleY,
    r: ((target.r ?? 0) * point.perMetre) / scaleY,
    ry: ((target.ry ?? 0) * point.perMetre) / scaleY,
  };
}
