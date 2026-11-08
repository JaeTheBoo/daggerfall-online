// @ts-check
// The shared clock songs are played on: the relay's time, so every player in a song hears its bars together. The
// welcome sets it roughly (net/online.js, its one-way delay late); the relay's clock pings then correct it as an Elite
// Breach corrects its own (net/eliteGates/egClock.js, the same law: the median of a burst of samples, each the relay's
// time less the midpoint of the ping's round trip). Before any relay it is this machine's clock; a relay lost leaves its
// offset standing.
import { egClockNew, egClockDue, egClockHeard, egClockOffset } from './eliteGates/egClock.js';

let _offset = 0;
let _fine = false;
let _clock = egClockNew();

/** The shared time now, ms. */
export const sharedNowMs = () => Date.now() + _offset;
/** Whether the pings have corrected the clock. */
export const sharedClockFine = () => _fine;

/** How far a welcome's rough offset may stand from the corrected one and still be its own error (a one-way delay).
 *  Past it, this machine's clock has moved (a laptop woken, a time sync), and the welcome is the better word. */
export const ROUGH_OVERRULES_MS = 2000;

/** The welcome's rough offset: taken until the pings have a sample, or when it says this machine's clock has moved. */
export function setSharedClockRough(/** @type {number} */ offsetMs) {
  if (!Number.isFinite(offsetMs) || (_fine && Math.abs(offsetMs - _offset) <= ROUGH_OVERRULES_MS)) return;
  _offset = offsetMs;
  _fine = false;
}

/** The ping due now on the relay's socket, or null (egClockDue's burst and wait). */
export const sharedClockDue = (wall = Date.now()) => egClockDue(_clock, wall);

/** A ping's answer: the relay's `now` for ping `c`. Whether it was a sample. */
export function sharedClockAnswer(/** @type {number} */ ping, /** @type {number} */ now, wall = Date.now()) {
  if (!egClockHeard(_clock, ping, now, wall)) return false;
  const off = egClockOffset(_clock);
  if (off != null) {
    _offset = off;
    _fine = true;
  }
  return true;
}

/** A new room: its relay's samples are taken afresh, a burst asked at once. The corrected offset stands (every relay
 *  keeps one time, so the offset is this machine's clock's, not the room's) unless the welcome says the clock moved. */
export function resetSharedClock() {
  _clock = egClockNew();
}

/** Whether the clock is worth its pings now: an instrument up, or a song played near. Each ping wakes the room's
 *  relay, which a quiet room is let sleep between poses, so it pings only while music is in play. */
let _wanted = false;
export const setSharedClockWanted = (/** @type {boolean} */ on) => {
  _wanted = !!on;
};
export const sharedClockWanted = () => _wanted;

export const _resetSharedClockForTests = () => {
  _offset = 0;
  _fine = false;
  _wanted = false;
  resetSharedClock();
};
