// @ts-check
// A mend done with a piece used up (a repair kit, lamp oil, firewood, a wagon kit, a Varla Stone) is told to the
// character's home with the pieces it mended, so their wear may rise where the home holds the rules
// (net/realm/mendLaw.js). The pack watch hands its teller in (packWatch.js packMended); with no watch nothing is
// told. Imports nothing, so any item law may call it.

/** @type {((used: any, on: any[]) => void) | null} */
let tell = null;

/** The pack watch's teller, or null. @param {((used: any, on: any[]) => void) | null} f */
export function setMendTeller(f) {
  tell = typeof f === 'function' ? f : null;
}

/** Piece `used` was used up (one of it, where it stacks) mending the pieces `on`. @param {any} used @param {any[]} on */
export function mendTold(used, on) {
  tell?.(used, on);
}
