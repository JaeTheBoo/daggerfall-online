// @ts-check
// The terms a page names for a site of the living world whose spoils its home rolls (server/src/homeSites.js): no
// server holds the trips, so where the site lies and what the road did there stay the page's word, watched. A
// hideout's chest names each party its band robbed (`rb`: the party's counter quality, and 1 where it kept a counter).
// A fallen resident's remains name its class (`c`), 1 for a woman (`x`), its name, town and home (`n`, `w`, `h`) and
// its id (`i`), for its class's loot and its keepsake. Pure and with no imports: the spoils book's shape reads it.

/** The pools whose spoils lie at a site the page names. */
export const SITE_POOLS = Object.freeze(['hideout', 'remains']);
/** The most robbed parties a chest's terms name: as many as fill a take's goods (outlaws.js TAKE_GOODS_MAX / TAKE_GOODS). */
export const SITE_ROBBED_MAX = 8;
/** A robbed party's counter quality, as a caravan's is (caravanDoor.js CARAVAN_QUALITY: 6 and up, to 20). */
export const SITE_QUALITY = Object.freeze([6, 20]);
/** The classes a resident who falls can be (census.js: every class of the living world's callings). */
export const SITE_CLASSES = Object.freeze([128, 145]);
const REMAINS_KEYS = new Set(['c', 'x', 'n', 'w', 'h', 'i']);

const whole = (/** @type {unknown} */ v, /** @type {number} */ lo, /** @type {number} */ hi) =>
  Number.isInteger(v) && /** @type {number} */ (v) >= lo && /** @type {number} */ (v) <= hi;
const text = (/** @type {unknown} */ v) => typeof v === 'string' && v.length > 0 && v.length <= 64 && !/[\n\r]/.test(v);
const robbedOk = (/** @type {unknown} */ r) =>
  Array.isArray(r) && r.length === 2 && whole(r[0], SITE_QUALITY[0], SITE_QUALITY[1]) && (r[1] === 0 || r[1] === 1);

/** Whether `t` is the terms of a site of pool `pool`. @param {unknown} pool @param {any} t */
export function siteTermsOk(pool, t) {
  if (!t || typeof t !== 'object' || Array.isArray(t)) return false;
  const keys = Object.keys(t);
  if (pool === 'hideout')
    return (
      keys.length === 1 &&
      Array.isArray(t.rb) &&
      t.rb.length >= 1 &&
      t.rb.length <= SITE_ROBBED_MAX &&
      t.rb.every(robbedOk)
    );
  if (pool !== 'remains' || !keys.every((k) => REMAINS_KEYS.has(k))) return false;
  return (
    whole(t.c, SITE_CLASSES[0], SITE_CLASSES[1]) &&
    (t.x === 0 || t.x === 1) &&
    text(t.n) &&
    whole(t.w, 0, 0xffffffff) &&
    (t.h == null || whole(t.h, 0, 0xffffffff)) &&
    text(t.i)
  );
}
