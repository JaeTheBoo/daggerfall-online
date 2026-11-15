// @ts-check
// The climbing hands' forged frames: the first-person forge's own climbing arm (tools/sprite-forge/specs/CLIMB.json),
// fitted to each climbing painting and rendered with its hand opening in steps - the grip from holding the stone (0)
// to open (the last), the reach from a closed claw to a spread hand. Each frame is its painting's canvas grown by a
// pad, so open fingers have room. Each frame is a layer a garment: the arm's (the sleeve) under the hand's (the
// gauntlet), so armour swaps one without the rest. In an armour set's gauntlets the whole arm is one layer, the set's
// (tools/sprite-forge/fparmset.py). The paintings stay the fallback while a frame is not in.

/** Where the frames are served from, beside the paintings: a folder a garment. */
export const CLIMB_FORGE_DIR = 'art/climb/';

/** The layers, drawn in this order, and the garment each wears unless armour says otherwise. */
export const CLIMB_LAYERS = Object.freeze(['arm', 'hand']);
export const CLIMB_OUTFIT = Object.freeze({ arm: 'linen', hand: 'gauntlet' });

/** @typedef {{ name: string, count: number, w: number, h: number, pad: readonly number[] }} ClimbSeries */

/** The two series: their frame count, each frame's size and its pad round the painting's canvas (left, top, right,
 *  bottom, in the painting's own pixels; the right hand is the left mirrored, so its pad is too). */
export const CLIMB_FORGE = Object.freeze({
  grip: Object.freeze({ name: 'grip', count: 6, w: 115, h: 196, pad: Object.freeze([4, 44, 6, 0]) }),
  reach: Object.freeze({ name: 'reach', count: 5, w: 195, h: 134, pad: Object.freeze([0, 14, 12, 6]) }),
});

const clamp01 = (x) => Math.min(1, Math.max(0, Number.isFinite(x) ? x : 0));

/** A garment's frame `k` of a series, as served. */
export const climbFrameFile = (series, k, garment) => `${CLIMB_FORGE_DIR}${garment}/${series.name}-${k}.png`;

/** The garments a hand draws, a layer each in this order: in `set`'s gauntlets (fistArmour.js armourSetOf's names) the
 *  set's whole arm, else `outfit`'s. */
export const climbGarments = (outfit = CLIMB_OUTFIT, set = null) =>
  set ? [set] : CLIMB_LAYERS.map((layer) => outfit[layer] ?? CLIMB_OUTFIT[layer]);

/** Every forged frame of an armour set's arm, both series, as served. */
export const climbSetFiles = (set) =>
  Object.values(CLIMB_FORGE).flatMap((series) => Array.from({ length: series.count }, (_, k) => climbFrameFile(series, k, set)));

/** Every forged frame an outfit wears, as served. */
export const climbForgeFiles = (outfit = CLIMB_OUTFIT) =>
  CLIMB_LAYERS.flatMap((layer) =>
    Object.values(CLIMB_FORGE).flatMap((series) => Array.from({ length: series.count }, (_, k) => climbFrameFile(series, k, outfit[layer]))),
  );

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
  const scaleX = b.w / art.w,
    scaleY = b.h / art.h;
  const [padLeft, padTop, padRight, padBottom] = series.pad;
  const left = b.flip ? padRight : padLeft,
    right = b.flip ? padLeft : padRight;
  return { ...b, x: b.x - left * scaleX, y: b.y - padTop * scaleY, w: b.w + (left + right) * scaleX, h: b.h + (padTop + padBottom) * scaleY };
}
