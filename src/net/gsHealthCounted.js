// @ts-check
// Whether a game server counts this player's health now. The client's vitals host (scenes/gsVitalsHost.js) says so
// while it reports. A power the server runs on its own count, as Titan's Mending, keeps off the page meanwhile.

/** @type {() => boolean} */
let countedProbe = () => false;

/**
 * Sets what answers whether a game server counts this player's health; anything but a function answers never.
 * @param {(() => boolean) | null} probe
 */
export function setHealthCountedProbe(probe) {
  countedProbe = typeof probe === 'function' ? probe : () => false;
}

/**
 * Whether a game server counts this player's health now.
 * @returns {boolean}
 */
export function healthCountedByServer() {
  return countedProbe() === true;
}
