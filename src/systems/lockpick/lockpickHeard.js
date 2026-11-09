// @ts-check
// Who hears a lock opened in its window (scenes/lockpickHost.js): the lock's key and how many picks snapped on it
// first. The game server counts those snaps with the lock, so the page's shadow of it listens (scenes/gsShadowHost.js).
// A leaf, so a listener need not load the window to hear it.

/** @typedef {{ key: string, snaps: number }} LockOpened */

/** @type {Set<(opened: LockOpened) => void>} */
const ears = new Set();

/** `fn` hears each lock opened from now on. Answers the call that stops it. */
export function onLockOpened(/** @type {(opened: LockOpened) => void} */ fn) {
  ears.add(fn);
  return () => ears.delete(fn);
}

/** A lock opened: every ear hears it, and one that throws keeps the rest from none. */
export function lockOpened(/** @type {LockOpened} */ opened) {
  for (const ear of ears) {
    try {
      ear(opened);
    } catch (e) {
      console.warn('[lockpick] an ear of the opened lock threw', e);
    }
  }
}
