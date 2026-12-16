// @ts-check
// The stand-in figure a shop's preview shows an aura or an armory kit on, and the stage it stands on: the figure's
// boxes and mesh, the camera's stage and lens, and the stroll that walks it. render/characterStage.js draws it with
// the game's own passes, so a piece looks in the window as it does on a player.
import { armoryHeadTip } from './armoryPass.js';
import { newPose, poseAtRest } from './armoryPose.js';

/** The stand-in figure, boxes about its feet facing +z: [x, y, z, half-width, half-height, half-depth]. Its shoulders
 *  stand where the cloak's rest pose hangs a cape (CLOAK_SHOULDER_Y, 1.42 m), its head where the hood's middle is. */
export const PREVIEW_FIGURE = Object.freeze(
  [
    [-0.09, 0.42, 0, 0.065, 0.42, 0.075],
    [0.09, 0.42, 0, 0.065, 0.42, 0.075], // legs
    [0, 0.9, 0, 0.17, 0.08, 0.1],
    [0, 1.17, 0, 0.18, 0.25, 0.11],
    [0, 1.39, 0, 0.21, 0.05, 0.115], // hips, chest, shoulders
    [-0.25, 1.08, 0, 0.05, 0.32, 0.055],
    [0.25, 1.08, 0, 0.05, 0.32, 0.055], // arms
    [0, 1.48, 0, 0.05, 0.05, 0.05],
    [0, 1.64, 0.01, 0.1, 0.12, 0.11], // neck, head
  ].map((b) => Object.freeze(b)),
);
/** The floor's reach (m), the camera's distance and height (m), what it looks at, and its field of view (rad); the
 *  highest a kit's head piece stands before the camera looks up to keep it in the frame (`top`, m). */
export const PREVIEW_STAGE = Object.freeze({ floorR: 2.4, dist: 3.1, height: 1.55, lookY: 0.95, fov: 0.78, top: 2 });
/** The camera drawn in on one part of the frame, `focus` its middle's share down the frame and how many times larger
 *  (`{ y, zoom }`): what it looks at and its field of view, from the same place. Null for none: the stage's own. Pure.
 *  @param {{ y: number, zoom: number } | null} focus */
export function stageLens(focus) {
  const S = PREVIEW_STAGE,
    half = Math.tan(S.fov / 2);
  if (!focus) return { lookY: S.lookY, fov: S.fov };
  return { lookY: S.lookY + (1 - 2 * focus.y) * half * S.dist, fov: 2 * Math.atan(half / Math.max(1, focus.zoom)) };
}
/** Where the stage looks with `kit` worn alone and no focus: up by as far as its head piece floats over the stage's
 *  `top`, so a crown over the head stays in the frame; `lookY` for any other kit or none. Pure. */
export function kitLookY(/** @type {string|null} */ kit, /** @type {number} */ lookY) {
  const tip = kit ? armoryHeadTip({ kit, pose: poseAtRest(newPose()) }) : null;
  return tip != null && tip > PREVIEW_STAGE.top ? lookY + tip - PREVIEW_STAGE.top : lookY;
}
/** The stroll that swings a cape: its pace (m/s), the seconds of one walk and stop, and of one sway of its facing. */
export const PREVIEW_STROLL = Object.freeze({ pace: 1.7, walkS: 9, turnS: 13, turn: 0.45 });

/** The figure's and the floor's triangles: (x, y, z, nx, ny, nz) a vertex, the floor first - its count `floorN`. Pure. */
export function previewMesh() {
  const v = [];
  const ring = 48;
  for (let i = 0; i < ring; i++) {
    const a = (i / ring) * Math.PI * 2,
      b = ((i + 1) / ring) * Math.PI * 2,
      R = PREVIEW_STAGE.floorR;
    v.push(
      0,
      0,
      0,
      0,
      1,
      0,
      Math.cos(a) * R,
      0,
      Math.sin(a) * R,
      0,
      1,
      0,
      Math.cos(b) * R,
      0,
      Math.sin(b) * R,
      0,
      1,
      0,
    );
  }
  const floorN = v.length / 6;
  for (const [x, y, z, hx, hy, hz] of PREVIEW_FIGURE) {
    for (const [ax, s] of [
      [0, 1],
      [0, -1],
      [1, 1],
      [1, -1],
      [2, 1],
      [2, -1],
    ]) {
      const n = [0, 0, 0];
      n[ax] = s;
      const [u, w] = [
        [1, 2],
        [0, 2],
        [0, 1],
      ][ax];
      const h = [hx, hy, hz],
        c = [x, y, z];
      const corner = (du, dw) => {
        const p = [...c];
        p[ax] += s * h[ax];
        p[u] += du * h[u];
        p[w] += dw * h[w];
        return [...p, ...n];
      };
      v.push(
        ...corner(-1, -1),
        ...corner(1, -1),
        ...corner(1, 1),
        ...corner(-1, -1),
        ...corner(1, 1),
        ...corner(-1, 1),
      );
    }
  }
  return { data: new Float32Array(v), floorN, count: v.length / 6 };
}

/** The stroll at `t` seconds: how fast the figure walks (m/s, 0 standing) and which way it faces (rad). Pure. */
export function previewStroll(/** @type {number} */ t) {
  const s = PREVIEW_STROLL,
    walk = Math.sin((2 * Math.PI * t) / s.walkS);
  return { pace: s.pace * Math.max(0, walk) ** 0.6, yaw: s.turn * Math.sin((2 * Math.PI * t) / s.turnS) };
}
