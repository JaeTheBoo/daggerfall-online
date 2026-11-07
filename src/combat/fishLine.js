// @ts-check
// The fishing line on the screen: from the rod's tip in the frame the hand draws (the forge's, tools/sprite-forge/
// fptools.py `tip`) to the float the act puts in the world (combat/toolForge.js `floatOf`), seen through the world's
// own lens. The line is laid in whole texels of the 320 x 200 screen, as coarse as the frames it hangs from. Pure.
import { worldRectPx } from '../player/tapRay.js';
import { NATIVE_W, NATIVE_H } from '../ui/native/nativePanel.js';

/**
 * A world point on the canvas, seen from `cam` ({ pos, yaw, pitch }) through the world's lens: its field of view, its
 * strip of the canvas (`viewport`, a docked HUD's) and its aspect. Canvas units, the point's depth, and how many canvas
 * units a metre spans there. Null behind the eye.
 * @param {number[]} point @param {{ pos: number[], yaw?: number, pitch?: number }} cam @param {any} canvas
 * @param {{ fov: number, viewport?: any, aspect?: number|null }} lens
 */
export function viewPoint(point, cam, canvas, { fov, viewport = null, aspect = null }) {
  if (!point || !cam?.pos || !(fov > 0)) return null;
  const real = canvas.canvas ?? canvas, at = canvas.uiRect ?? { x: 0, y: 0 };
  const rect = worldRectPx(viewport, real.width, real.height);
  if (!(rect.w > 0) || !(rect.h > 0)) return null;
  const yaw = cam.yaw ?? 0, pitch = cam.pitch ?? 0;
  const forward = [Math.sin(yaw) * Math.cos(pitch), Math.sin(pitch), Math.cos(yaw) * Math.cos(pitch)];
  const right = [Math.cos(yaw), 0, -Math.sin(yaw)];   // at yaw 0, +x lands screen-right (player/tapRay.js's anchor)
  const up = [forward[1] * right[2] - forward[2] * right[1], forward[2] * right[0] - forward[0] * right[2], forward[0] * right[1] - forward[1] * right[0]];
  const offset = [point[0] - cam.pos[0], point[1] - cam.pos[1], point[2] - cam.pos[2]];
  const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  const z = dot(offset, forward);
  if (!(z > 0.05)) return null;
  const tanY = Math.tan(fov / 2), tanX = tanY * (aspect > 0 ? aspect : rect.w / rect.h);
  return {
    x: rect.x - at.x + rect.w / 2 + (dot(offset, right) / z / tanX) * (rect.w / 2),
    y: rect.y - at.y + rect.h / 2 - (dot(offset, up) / z / tanY) * (rect.h / 2),
    depth: z,
    perMetre: rect.h / 2 / (tanY * z),
  };
}

/** Where the rod's tip stands on the canvas: `tip` [u, v] in the screen's texels, the frame drawn at the bottom right
 *  (or, for a left hand, mirrored to the bottom left), `offsetHeight` above the canvas's foot. */
export function tipOnCanvas(tip, canvas, { flip = false, offsetHeight = 0 } = {}) {
  const scaleX = canvas.width / NATIVE_W, scaleY = canvas.height / NATIVE_H;
  return {
    x: flip ? (NATIVE_W - tip[0]) * scaleX : canvas.width - (NATIVE_W - tip[0]) * scaleX,
    y: canvas.height - offsetHeight - (NATIVE_H - tip[1]) * scaleY,
  };
}

/**
 * The line's texels from `a` to `b`, sagging `sag` canvas units at its middle: each the corner of a design texel's cell
 * (`sx` by `sy`), every cell once, in order from the tip.
 * @param {{ x: number, y: number }} a @param {{ x: number, y: number }} b @param {number} sag @param {number} cellWidth @param {number} cellHeight
 */
export function lineCells(a, b, sag, cellWidth, cellHeight) {
  const n = Math.max(1, Math.ceil(Math.max(Math.abs(b.x - a.x) / cellWidth, Math.abs(b.y - a.y) / cellHeight, Math.abs(sag) / cellHeight) * 1.5));
  const out = [];
  const seen = new Set();
  for (let i = 0; i <= n; i++) {
    const along = i / n;
    const cellX = Math.floor((a.x + (b.x - a.x) * along) / cellWidth), cellY = Math.floor((a.y + (b.y - a.y) * along + sag * 4 * along * (1 - along)) / cellHeight);
    const key = `${cellX},${cellY}`;
    if (seen.has(key)) continue;
    seen.add(key);
    out.push([cellX * cellWidth, cellY * cellHeight]);
  }
  return out;
}

/** How far the line sags at its middle, design texels: slack while the float waits, taut at the tug and on the haul,
 *  straight while it dangles or flies. */
export const lineSag = (line) => (!line || line.hang ? 0 : line.sunk >= 1 ? 0 : line.sunk > 0.5 ? 1 : 6);
