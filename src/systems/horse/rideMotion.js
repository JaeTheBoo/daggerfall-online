// @ts-check
// The ride's motion in first person: which of the forged shots (rideForge.js) the mount and the hands show this frame.
// A stride is the riding animator's four frames on its own clock, as Daggerfall's picture steps (riding.js
// RidingAnimator). A turn is read off the look's yaw: turning faster than TURN_RATE draws the horse's head into the
// turn and the inside hand's rein, held TURN_HOLD past the turn so a stutter of the mouse does not flicker it. On a
// bench the turn is the front axle's instead (benchView.js). Standing still and not turning, the horse now and then
// flicks an ear.

import { RIDE_FIDGETS, RIDE_GAITS, rideShotKey } from './rideForge.js';

/** Seconds a fidget's frame is shown, and the seconds between fidgets while the horse stands (the least and the most). */
export const FIDGET_FRAME_TIME = 0.11;
export const FIDGET_GAP = Object.freeze([3, 9]);
/** Radians a second of yaw that read as a turn, and the seconds a turn is held past it. */
export const TURN_RATE = 0.7;
export const TURN_HOLD = 0.25;

/** An angle's change wrapped into (-PI, PI]. */
const wrap = (/** @type {number} */ a) => Math.atan2(Math.sin(a), Math.cos(a));

/**
 * The ride's motion: `step` each frame with the frame's seconds and the rider's state (the animator's frame, still,
 * walking, the look's yaw in radians, the game paused) answers `{ strip, k, turn, key }`: the shot's strip (a gait or
 * a fidget), its frame, the turn ('L', 'R' or '') and its key. The cam's yaw rises to the right (lookFilter.js: a mouse
 * moved right adds to it). `steer`, a turn read elsewhere ('L', 'R' or ''), stands in for the yaw's. `rand` is the
 * fidgets' dice, a test's door.
 */
export function createRideMotion({ rand = Math.random } = {}) {
  let lastYaw = /** @type {number | null} */ (null),
    turn = '',
    held = 0,
    fidget = /** @type {{ name: string, t: number } | null} */ (null);
  const gap = () => FIDGET_GAP[0] + (FIDGET_GAP[1] - FIDGET_GAP[0]) * rand();
  let wait = gap();
  let now = { strip: 'stand', k: 0, turn: '', key: rideShotKey('stand', 0) };
  /** The shot `strip`'s frame `k` turned `turn`: the one answered last while it is that shot, so a frame that shows
   *  the shot the frame before showed makes no new one. */
  const shot = (strip, k, turn) =>
    now.strip === strip && now.k === k && now.turn === turn
      ? now
      : { strip, k, turn, key: rideShotKey(strip, k, turn) };
  return {
    step(dt, { frame = 0, standing = false, walking = false, yaw = null, paused = false, steer = null } = {}) {
      if (paused || !(dt >= 0)) return now;
      const gait = standing ? 'stand' : walking ? 'walk' : 'gallop';
      if (typeof steer === 'string') {
        turn = steer;
        held = 0;
      } else if (Number.isFinite(yaw) && lastYaw != null && dt > 0) {
        const rate = wrap(yaw - lastYaw) / dt;
        if (Math.abs(rate) > TURN_RATE) {
          turn = rate > 0 ? 'R' : 'L';
          held = TURN_HOLD;
        } else if ((held -= dt) <= 0) turn = '';
      }
      lastYaw = Number.isFinite(yaw) ? yaw : null;
      if (gait !== 'stand' || turn) fidget = null;
      else if (fidget) fidget.t += dt;
      else if ((wait -= dt) <= 0) {
        const names = Object.keys(RIDE_FIDGETS);
        fidget = { name: names[Math.min(names.length - 1, Math.floor(rand() * names.length))], t: 0 };
      }
      if (fidget) {
        const k = Math.floor(fidget.t / FIDGET_FRAME_TIME);
        if (k < RIDE_FIDGETS[fidget.name]) return (now = shot(fidget.name, k, ''));
        fidget = null;
        wait = gap();
      }
      const n = RIDE_GAITS[gait];
      const k = gait === 'stand' ? 0 : (((frame | 0) % n) + n) % n;
      return (now = shot(gait, k, turn));
    },
    /** The shot last answered. */
    now: () => now,
  };
}
