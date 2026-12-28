// @ts-check
// Whether the shared clock stands. A leaf: a shop's hours turn on it, and the map's workers reach those hours without
// the world's tick behind the clock.

let standing = false;

/** Whether the online world's shared clock stands. */
export const sharedClockOn = () => standing;

/** Say whether the shared clock stands: worldTick's setSharedClock alone calls it. @param {boolean} stands */
export function noteSharedClock(stands) {
  standing = stands;
}
