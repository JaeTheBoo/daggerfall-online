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

const clamp = (v, r) => Math.max(-r, Math.min(r, v));

/** The move that lands point `p` ([u, v]) on `mark` ({ x, y }), at most `reach` each way. */
export function onto(p, mark, reach = TOOL_REACH) {
  if (!p || !mark) return { x: 0, y: 0 };
  return { x: clamp(mark.x - p[0], reach), y: clamp(mark.y - p[1], reach) };
}

/**
 * A strike that lands on its mark (`r` across and `ry` up its half-sizes on the screen). It takes the frame whose point
 * needs the least move to meet the mark's near side along its travel, so a thick trunk meets the edge earlier in the
 * swing. Drawn up to it before the blow (`hit`), held there bitten in for `hold`, then pulled back one frame.
 * @param {ReadonlyArray<ReadonlyArray<number>>} points each frame's working point, [u, v, ...]
 * @param {{ x: number, y: number, r?: number, ry?: number }} mark @param {number} q how far through the swing, 0 to 1
 * @param {{ hit?: number, hold?: number, reach?: number }} [o] @returns {{ frame: number, shift: { x: number, y: number }, contact: number }}
 */
export function strikeOnto(points, mark, q, { hit = MELEE_HIT_SHARE, hold = BITE_HOLD, reach = TOOL_REACH } = {}) {
  const n = points?.length ?? 0;
  if (n < 2 || !mark) return { frame: Math.max(0, Math.min(n - 1, Math.floor(q * n))), shift: { x: 0, y: 0 }, contact: -1 };
  let best = 1,
    bestD = Infinity,
    at = { x: mark.x, y: mark.y };
  for (let k = 1; k < n; k++) {
    const dx = points[k][0] - points[k - 1][0],
      dy = points[k][1] - points[k - 1][1];
    const l = Math.hypot(dx, dy) || 1;
    // the near side along the edge's travel, bitten into by BITE
    const t = { x: mark.x - (dx / l) * (mark.r ?? 0) * (1 - BITE), y: mark.y - (dy / l) * (mark.ry ?? 0) * (1 - BITE) };
    const d = Math.hypot(t.x - points[k][0], t.y - points[k][1]);
    if (d < bestD) {
      bestD = d;
      best = k;
      at = t;
    }
  }
  const frame = q < hit ? Math.min(best - 1, Math.floor((Math.max(0, q) / hit) * best)) : q < hit + hold ? best : best - 1;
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
  const p = viewPoint(target.look ? lookPoint(view.cam) : /** @type {number[]} */ (target.at), view.cam, canvas, view);
  if (!p) return null;
  const sx = canvas.width / NATIVE_W,
    sy = canvas.height / NATIVE_H;
  const x = p.x / sx;
  return {
    x: flip ? NATIVE_W - x : x,
    y: (p.y + offsetHeight) / sy,
    r: ((target.r ?? 0) * p.perMetre) / sy,
    ry: ((target.ry ?? 0) * p.perMetre) / sy,
  };
}
