// @ts-check
// A journey's fare given back (actKinds.js journeyBack), for a journey that left and never arrived. The home keeps the
// last journey it took a fare for (heldClock.js `jv`). It gives back what that journey took, once, only while the
// character still sits where it asked from and only for JOURNEY_BACK_MS. The journey's minutes come off the held
// clock. A page's position is its own word already, so a refund gives a cheat nothing a lie about it would not.
import { heldOf } from '../../src/net/realm/heldClock.js';

/** How long after a journey its fare may be asked back: two minutes. */
export const JOURNEY_BACK_MS = 120_000;

/**
 * The home's answer to `journeyBack` on held clock `clock`, with the seat `at` it reads now, at time `now`: the fare
 * the last journey took as a numbered change, or a refusal. A seat elsewhere within the time answers `again`: the
 * relay may still be telling the seat the page came back to.
 * @param {unknown} clock @param {string | null} at @param {number} now
 * @returns {{ ok: true, set: {}, own: { c?: number, p?: number } } | { ok: false, why: string }}
 */
export function journeyBackAnswer(clock, at, now) {
  const j = heldOf(clock)?.jv;
  if (!j || j.r === 1 || !(j.c || j.p) || now - j.t > JOURNEY_BACK_MS) return { ok: false, why: 'back' };
  if (j.s !== at) return { ok: false, why: 'again' };
  return { ok: true, set: {}, own: { ...(j.c ? { c: j.c } : {}), ...(j.p ? { p: j.p } : {}) } };
}
