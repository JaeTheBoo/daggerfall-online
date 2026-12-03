// @ts-check
// The page's word to its home that its character spent a stone on a portal (net/realm/leapLaw.js). The home spends it
// on its own copy of the save and keeps where the portal leads, so the landing at its far end is one the server
// knows, the opener's and every traveller's who steps through. A home that was busy is asked again a few times. With
// no home, nothing is told.
import { leapPixelOk } from '../net/realm/leapLaw.js';

/** How many times a portal is told to a home that was busy, and the milliseconds between two. */
export const PORTAL_SAY_TRIES = 4;
export const PORTAL_SAY_MS = 500;
/** What a home answers when it could not take the word yet. */
const AGAIN = Object.freeze(['held', 'busy']);

/** @type {any} the home's session the portals are told through */
let home = null;
const pause = (/** @type {number} */ ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** The home's session a portal is told through, or null for none. @param {any} session */
export function setPortalHome(session) {
  home = session && typeof session.portal === 'function' ? session : null;
}
/** `session` has left: no portal is told through it. @param {any} session */
export function portalLeft(session) {
  if (home === session) home = null;
}

/**
 * A portal just opened to the map pixel `pixel`, told to the home. Each ask carries the count of the save taken
 * before the stone was spent, so the home takes the stone out of a save that old. Answers whether the home took it.
 * @param {{ x: number, y: number } | null | undefined} pixel
 * @param {{ tries?: number, wait?: (ms: number) => Promise<unknown> }} [o]
 */
export async function portalSaid(pixel, { tries = PORTAL_SAY_TRIES, wait = pause } = {}) {
  const s = home;
  const to = [pixel?.x, pixel?.y];
  if (!s || !leapPixelOk(to)) return false;
  /** @type {number | undefined} */
  let n;
  for (let i = 0; i < tries; i++) {
    if (i > 0) await wait(PORTAL_SAY_MS);
    if (home !== s) return false;
    const r = await s.portal(to, n);
    if (r?.ok === true) return true;
    if (!AGAIN.includes(r?.why)) return false;
    n = r.n;
  }
  return false;
}
