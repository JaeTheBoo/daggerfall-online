// @ts-check
// A flail's chain swings as its bearer walks. Daggerfall drew a weapon's idle as one frame (DFU's FPSWeapon draws record
// 0's only frame, Weapon Widget's Bob moves it whole); a chain hanging still from a walking hand is why we depart. The
// forge renders the idle with its ball swung through an arc (tools/sprite-forge/fpforge.py, a spec's `sway`), and a
// pendulum stepped by the walk picks the frame worn as the idle. The frames stand as a record past the file's own, so
// the studio serves them as any forge frame. Their canvas shares the idle's bottom-right corner, where the idle's row
// of the table anchors it, so either lane draws a frame worn in the idle's place where the idle is.

import { forgeWeaponPicture } from '../systems/studioArt/studioArt.js';
import { placedRow, placeOf, snapForgeFrame } from './forgeFrames.js';

/** Each weapon file the forge swings: the record its frames stand as, how many, their canvas, the arc's half (degrees
 *  about the eye, either way; the first frame the far left, the middle at rest, the last the far right). */
export const FORGE_SWAY = Object.freeze({
  'WEAPON06.CIF': Object.freeze({ record: 7, frames: 9, width: 130, height: 109, angle: 25 }),
});

/**
 * A file's swing frames, snapped, worn (`wear`, weaponWear.js, by the record and frame each stands as) and baked, their
 * `place` and `box` carried; null unless every one is on one canvas (forgeFrames.js placedRow): a gap jumps.
 * @param {string} file @param {any} palette @param {(bmp: { width: number, height: number, data: Uint8Array, worn?: number }, k: number) => any} bake
 * @param {string | null} [metal] @param {typeof forgeWeaponPicture} [ask]
 * @param {((bmp: { width: number, height: number, data: Uint8Array }, record: number, frame: number) => Promise<any>) | null} [wear]
 * @returns {Promise<{ width: number, height: number, frames: any[], place?: number[], box?: number[] } | null>}
 */
export async function forgeSwayFrames(file, palette, bake, metal = null, ask = forgeWeaponPicture, wear = null) {
  const sway = FORGE_SWAY[/** @type {keyof typeof FORGE_SWAY} */ (String(file).toUpperCase())];
  if (!sway || !palette) return null;
  const pics = placedRow(await Promise.all(Array.from({ length: sway.frames }, (_, k) =>
    Promise.resolve(ask(file, sway.record, k, metal)).catch(() => null))), sway);
  if (pics.some((pic) => !pic)) return null;
  const snapped = pics.map((pic) => ({ ...snapForgeFrame(pic, palette), ...placeOf(pic) }));
  const worn = wear ? await Promise.all(snapped.map((bmp, k) => wear(bmp, sway.record, k))) : snapped;
  const [first] = pics;
  return { width: first.width, height: first.height, frames: worn.map((bmp, k) => bake(bmp, k)), ...placeOf(first) };
}

/** The pendulum's laws: the chain's own swing (radians a second), how fast a free swing dies, how quick and how damped
 *  a stride holds it to the walk's sway, the walk's and the run's arc (shares of the frames' arc), and how far a strafe
 *  kicks it. */
export const SWING = Object.freeze({
  natural: 2 * Math.PI * 1.0,   // a chain a hand's length long swings about once a second
  freeDamp: 0.14,               // a free swing dies over a few seconds
  follow: 2 * Math.PI * 2.4,    // held to the stride it follows the hand, quicker than it swings on its own
  heldDamp: 0.6,                // and without ringing
  stride: 0.9,                  // sways a second at a walk (one left and right a stride)
  walkArc: 0.55,
  runArc: 0.85,
  strafeKick: 1.2,              // a strafe's change of speed (a share of the walk's) kicks it this much a second
  maxDt: 0.05,
});

/**
 * A chain's pendulum: `step(dt, motion)` with the frame's motion (weaponRig's: grounded, standing, crouching, riding,
 * speedRatio, baseSpeed, localVel - right, up, forward) answers where the ball hangs, -1 the arc's far left to 1 its far
 * right, 0 at rest. While walking it sways with the stride, wider at a run; stopped, it swings on at its own rate and
 * settles. A strafe kicks it: the ball lags the hand.
 * @param {Partial<typeof SWING>} [laws]
 */
export function createChainSwing(laws = {}) {
  const law = { ...SWING, ...laws };
  let angle = 0, speed = 0, phase = 0, lastLat = 0;
  return {
    step(/** @type {number} */ dt, /** @type {any} */ motion = {}) {
      const tick = Math.min(Math.max(Number(dt) || 0, 0), law.maxDt);
      if (!tick) return angle;
      let pace = Number.isFinite(motion.speedRatio) ? Math.max(0, motion.speedRatio) : 0;
      if (motion.crouching || motion.riding) pace *= 0.5;
      const walking = motion.grounded !== false && !motion.standing && pace > 0.05;
      const base = Number.isFinite(motion.baseSpeed) && motion.baseSpeed > 0 ? motion.baseSpeed : 1;
      const lat = Array.isArray(motion.localVel) && Number.isFinite(motion.localVel[0]) ? motion.localVel[0] / base : 0;
      speed -= law.strafeKick * (lat - lastLat);
      lastLat = lat;
      const natural = law.natural;
      let pull;
      if (walking) {
        phase = (phase + 2 * Math.PI * law.stride * Math.min(pace, 2) * tick) % (2 * Math.PI);
        const arc = pace <= 1 ? law.walkArc * pace : law.walkArc + (law.runArc - law.walkArc) * Math.min(1, pace - 1);
        pull = law.follow * law.follow * (arc * Math.sin(phase) - angle) - 2 * law.heldDamp * law.follow * speed;
      } else {
        pull = -natural * natural * angle - 2 * law.freeDamp * natural * speed;
      }
      speed += pull * tick;
      angle += speed * tick;
      if (Math.abs(angle) > 1) {   // the arc's end: the frames go no further
        angle = Math.sign(angle);
        speed *= -0.3;
      }
      return angle;
    },
    /** Where it hangs now, without a step. */
    at: () => angle,
  };
}

/** The swing frame for where the ball hangs (-1 to 1): the nearest of `n`. */
export const swayFrame = (/** @type {number} */ at, /** @type {number} */ n) =>
  Math.min(n - 1, Math.max(0, Math.round(((Math.max(-1, Math.min(1, at)) + 1) / 2) * (n - 1))));

/**
 * Wear the swing as the idle: the idle record's one frame is the swing's frame for where the ball hangs, at the swing's
 * canvas, its place and box with it. Both lanes read the record as they draw, so the frame they draw is this one. An
 * art with no swing is left be.
 * @param {{ records: Array<{ width: number, height: number, frames: any[], place?: number[], box?: number[] }>, sway?: { width: number, height: number, frames: any[], place?: number[], box?: number[] } }} art
 * @param {number} at
 */
export function wearSway(art, at) {
  const sway = art?.sway, idle = art?.records?.[0];
  if (!sway || !idle) return;
  idle.width = sway.width;
  idle.height = sway.height;
  delete idle.place;
  delete idle.box;
  Object.assign(idle, placeOf(sway));
  idle.frames[0] = sway.frames[swayFrame(at, sway.frames.length)];
}
