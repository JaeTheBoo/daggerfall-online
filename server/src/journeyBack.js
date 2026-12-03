// @ts-check
// A journey's fare given back (actKinds.js journeyBack), for a journey that left and never arrived. The home keeps the
// last journey it took a fare for (heldClock.js `jv`). It gives back what that journey took, once, only while the
// character still sits where it asked from, only for JOURNEY_BACK_MS, and only while that journey is the last money
// act the home kept: a room or a loan taken since read the clock with the trip's minutes on it. The journey's minutes
// come off the held clock. A page's position is its own word already, so a refund gives a cheat nothing a lie about
// it would not.
import { heldOf } from '../../src/net/realm/heldClock.js';

/** How long after a journey its fare may be asked back: two minutes. */
export const JOURNEY_BACK_MS = 120_000;

/**
 * The home's answer to `journeyBack` on held clock `clock`, with the seats `rooms` it holds now, at time `now`: the
 * fare the last journey took as a numbered change, or a refusal. With the journey's seat not among them within the
 * time it answers `again`: the relay may still be telling the seat the page came back to.
 * @param {unknown} clock @param {string[]} rooms @param {number} now
 * @returns {{ ok: true, set: {}, own: { c?: number, p?: number } } | { ok: false, why: string }}
 */
export function journeyBackAnswer(clock, rooms, now) {
  const held = heldOf(clock);
  const j = held?.jv;
  if (!j || j.r === 1 || !(j.c || j.p) || now - j.t > JOURNEY_BACK_MS) return { ok: false, why: 'back' };
  if (held?.ma?.at(-1)?.i !== j.i) return { ok: false, why: 'back' };
  if (!rooms.includes(j.s)) return { ok: false, why: 'again' };
  return { ok: true, set: {}, own: { ...(j.c ? { c: j.c } : {}), ...(j.p ? { p: j.p } : {}) } };
}
