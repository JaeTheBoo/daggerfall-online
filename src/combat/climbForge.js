// @ts-check
// The climbing hands' forged frames: the first-person forge's own climbing arm (tools/sprite-forge/specs/CLIMB.json),
// fitted to each climbing painting and rendered with its hand opening in steps - the grip from holding the stone (0)
// to open (the last), the reach from a closed claw to a spread hand. Each frame is its painting's canvas grown by a
// pad, so open fingers have room. The paintings stay the fallback: a frame not loaded, or missing, draws its painting.

/** Where the frames are served from, beside the paintings. */
export const CLIMB_FORGE_DIR = 'art/climb/';

/** @typedef {{ name: string, count: number, w: number, h: number, pad: readonly number[] }} ClimbSeries */

/** The two series: their frame count, each frame's size and its pad round the painting's canvas (left, top, right,
 *  bottom, in the painting's own pixels; the right hand is the left mirrored, so its pad is too). */
export const CLIMB_FORGE = Object.freeze({
  grip: Object.freeze({ name: 'grip', count: 6, w: 115, h: 196, pad: Object.freeze([4, 44, 6, 0]) }),
  reach: Object.freeze({ name: 'reach', count: 5, w: 195, h: 134, pad: Object.freeze([0, 14, 12, 6]) }),
});

const clamp01 = (x) => Math.min(1, Math.max(0, Number.isFinite(x) ? x : 0));

/** A series' frame `k`, as served. */
export const climbFrameFile = (series, k) => `${CLIMB_FORGE_DIR}${series.name}-${k}.png`;

/** Every forged frame, as served. */
export const climbForgeFiles = () =>
  Object.values(CLIMB_FORGE).flatMap((s) => Array.from({ length: s.count }, (_, k) => climbFrameFile(s, k)));

/** The frame of a series that shows `open` (0..1): the nearest step. */
export const climbFrameAt = (series, open) => Math.round(clamp01(open) * (series.count - 1));

/**
 * A forged frame's box on the screen: the painting's box `b` (design pixels, `art` its painting's own size) grown by
 * the series' pad at the painting's scale, the pad mirrored with the hand.
 * @param {{ x: number, y: number, w: number, h: number, flip?: boolean }} b
 * @param {{ w: number, h: number }} art
 * @param {ClimbSeries} series
 */
export function climbFrameBox(b, art, series) {
  const sx = b.w / art.w,
    sy = b.h / art.h;
  const [l, t, r, d] = series.pad;
  const left = b.flip ? r : l,
    right = b.flip ? l : r;
  return { ...b, x: b.x - left * sx, y: b.y - t * sy, w: b.w + (left + right) * sx, h: b.h + (t + d) * sy };
}
