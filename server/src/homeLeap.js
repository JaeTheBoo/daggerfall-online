// @ts-check
// A home's leap ledger (src/net/realm/leapLaw.js): the leap book as the held clock carries it, a landing a room told
// judged on it, and a portal stone spent on the save the home holds. The home's own methods call these, hold its
// queue and write its flags and its log; nothing here writes a store.
import { heldOf, newHeld } from '../../src/net/realm/heldClock.js';
import {
  leapBookOf, landingJudged, leapStood, leapBound, leapFell, leapAnchored, anchorPixelOf, stonesTaken, leapPixelOk,
} from '../../src/net/realm/leapLaw.js';
import { possessedItemLists } from '../../src/systems/item/possessedItems.js';
import { isCellRoom } from '../../src/net/wire.js';
import { askPlace } from './homePace.js';
import { portalThrough } from './portalRing.js';

/** @typedef {import('../../src/net/realm/leapLaw.js').LeapBook} LeapBook */

/** The leap book of held character `h`, or null. @param {any} h @returns {LeapBook | null} */
export const leapBookHeld = (h) => /** @type {any} */ (heldOf(h.heldClock) ?? newHeld()).lp ?? null;
/** The held clock `held` with the leap book `book`. @param {unknown} held @param {unknown} book */
export function clockLeapt(held, book) {
  const clock = /** @type {any} */ ({ ...(heldOf(held) ?? newHeld()) });
  delete clock.lp;
  const lp = leapBookOf(book);
  return lp ? { ...clock, lp } : clock;
}
/** The held clock `held` with a journey to pixel `to` kept at `now`, so the landing there is one the home knows;
 *  unchanged where `to` is no pixel. @param {unknown} held @param {unknown} to @param {number} now */
export const clockJourneyed = (held, to, now) =>
  leapPixelOk(to) ? clockLeapt(held, leapBound(/** @type {any} */ (heldOf(held) ?? newHeld()).lp ?? null, 'j', /** @type {number[]} */ (to), now)) : held;

/**
 * The pixel a landing `m` stands at: the one its room said (a world cell reads it off the pose), else the place
 * room's own, asked of the judge once. Null where neither says one. @param {any} env @param {any} m
 * @returns {Promise<[number, number] | null>}
 */
export async function landingPixel(env, m) {
  if (leapPixelOk(m.at)) return [m.at[0], m.at[1]];
  return isCellRoom(m.room) ? null : askPlace(env, m.room);
}

/**
 * A landing at pixel `at` judged on the book of `h`, the hub asked for an open portal only where nothing the home
 * holds explains it. A death the pose said is kept first, where the character stood. Answers the book after, with
 * the character standing at `at`, the verdict and the pixel it stood in before.
 * @param {any} env @param {any} h @param {any} m the room's word @param {[number, number]} at
 * @param {{ now: number, heard: number | null }} o
 */
export async function landed(env, h, m, at, { now, heard }) {
  const was = m.dd === 1 ? leapFell(leapBookHeld(h), now) : leapBookHeld(h);
  const land = { at, k: m.k, ...(m.far !== undefined ? { far: m.far } : {}), ...(m.tv !== undefined ? { tv: m.tv } : {}) };
  let r = landingJudged(was, land, { now, heard });
  if ((r.v === 'warp' || r.v === 'paced') && was?.s && (await portalThrough(env, was.s, at))) r = { v: 'portal', px: r.px };
  return { book: leapStood(was, at), v: r.v, px: r.px, from: was?.s ?? null };
}

/**
 * The book of `h` after the home looked at the anchor of the save `save` it is taking (leapLaw.js leapAnchored), and
 * the anchor's pixel where the book did not take it. @param {any} h @param {any} save
 */
export function anchorLooked(h, save) {
  const anchor = anchorPixelOf(save);
  const r = leapAnchored(leapBookHeld(h), anchor);
  return { book: r.book, refused: r.ok ? null : anchor };
}

/** `n` portal stones taken out of the save `save`, in place; answers how many were. @param {any} save @param {number} [n] */
export const stonesOut = (save, n = 1) =>
  save && typeof save === 'object' && !Array.isArray(save) ? stonesTaken(possessedItemLists(save, { crossed: true }), n) : 0;
