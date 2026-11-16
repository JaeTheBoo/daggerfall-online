// @ts-check
// An errand's road as the page and the character's home both read it: each place's days there and back, the ventures,
// how many of the sworn may be abroad at once, and the minutes a road takes under its sky's Road share. The page's
// errands (revenantErrands.js) and the home that books them (server/src/homeErrand.js) read this one copy, which holds
// no item code, so the relay bundles nothing more for it.

/** How many of the sworn may be abroad at once, a character. */
export const ERRAND_MAX = 2;
/** The days a road to each province takes, there and back. */
export const ERRAND_DAYS = Object.freeze({
  HighRock: 1,
  Hammerfell: 1,
  Imperial: 2,
  Skyrim: 2,
  Valenwood: 2,
  Sumurset: 3,
  Elsweyr: 3,
  Morrowind: 3,
  BlackMarsh: 4,
});
/** The ventures an errand may go on. */
export const ERRAND_VENTURE_KEYS = Object.freeze(['plunder', 'forage', 'contract']);
/** The minutes of a day of the world's clock. */
const DAY_MINUTES = 1440;

/** Whether `key` names an errand's place. @param {unknown} key */
export const isErrandPlace = (key) => typeof key === 'string' && Object.hasOwn(ERRAND_DAYS, key);
/** Whether `v` names a venture. @param {unknown} v */
export const isErrandVenture = (v) => typeof v === 'string' && ERRAND_VENTURE_KEYS.includes(v);
/**
 * The minutes a road to `key` takes under `sky` (its Road's `road` share off the days), whole; 0 for no place.
 * @param {unknown} key @param {{ road?: number } | null | undefined} sky
 */
export const errandRoadMinutes = (key, sky) =>
  isErrandPlace(key)
    ? Math.round(ERRAND_DAYS[/** @type {keyof typeof ERRAND_DAYS} */ (key)] * (1 - (sky?.road ?? 0)) * DAY_MINUTES)
    : 0;
