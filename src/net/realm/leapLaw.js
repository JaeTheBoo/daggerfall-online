// @ts-check
// The leap law: whether the server knows why a character stands where a room heard it. A realm character's home keeps
// the map pixel it last stood in. Each landing a room tells (server/src/stepWatch.js: a socket's first pose, a jump
// its page declared, and its place each while as it moves) is explained or it is not: by the ground a body covers in
// the time since, by a journey the home kept, by a portal a stone opened, by the anchor the character laid where it
// stood, or by a death it said. What nothing explains is a warp, which the home counts. Pure.
import { worldPixelOk } from '../wire.js';
import { LAND_LAW, landOfStamp } from '../../world/tamriel/landLaw.js';

/** The kind the judge answers a place room's map pixel by, beside its acts (game-server/src/actVerdict.js). */
export const PLACE_KIND = 'place';
/** Metres across a map pixel. */
export const LEAP_PIXEL_M = 819.2;
/** How many pixels a landing may stand from what explains it: a town covers more than one, and a pose lags. */
export const LEAP_NEAR_PX = 3;
/** The fastest a body crosses the map by its own means, in metres a second (stepLaw.js STEP_MPS.wing), and the most
 *  milliseconds since the home heard its place that count toward the ground it covered. */
export const LEAP_MPS = 60;
export const LEAP_GAP_MS = 120_000;
/** A declared jump longer than this, in metres, is told to the home: a ladder, a door or a bed moves a body less. */
export const LEAP_LOCAL_M = 150;
/** How long a journey kept, a portal opened and a death said each explain a landing, in milliseconds. A death's is
 *  long: the dead may lie a while before they wake, and it explains a landing near by alone. */
export const LEAP_JOURNEY_MS = 600_000;
export const LEAP_PORTAL_MS = 150_000;
export const LEAP_FALL_MS = 900_000;
/** How far from where it died a character may wake, in pixels: the nearest temple, town or door. */
export const LEAP_HAVEN_PX = 64;
/** The portal stone's template (systems/gate/gateSpoils.js PORTAL_STONE_TEMPLATE). */
export const LEAP_STONE_TEMPLATE = 572;
/** How a room names a landing: a socket's first pose, a jump the page declared, or the place of a body as it moves. */
export const LEAP_KINDS = Object.freeze(['first', 'told', 'seen']);

/** Whether `v` is a map pixel as a pair. @param {unknown} v */
export const leapPixelOk = (v) => Array.isArray(v) && v.length === 2 && worldPixelOk(v[0]) && worldPixelOk(v[1]);
const stamped = (/** @type {unknown} */ v) =>
  Array.isArray(v) && v.length === 3 && leapPixelOk(v.slice(0, 2)) && Number.isSafeInteger(v[2]) && v[2] >= 0;

/**
 * The leap book, which rides the held clock as `lp`: the pixel the character last stood in (`s`), the anchor the home
 * saw it lay (`a`, with `k` 1 once the home looked at its save's anchor), and with the time of each in milliseconds
 * the last journey's end (`j`), the far end of the last portal it opened (`p`) and where it last said it died (`d`).
 * `w` is the land past the Bay its pixels stand on (world/tamriel/landLaw.js): a book from an older land explains
 * nothing and accuses nothing, since a save from it is carried to a town as it loads.
 * @typedef {{ s?: [number, number], a?: [number, number], k?: 1, j?: [number, number, number], p?: [number, number, number], d?: [number, number, number], w?: number }} LeapBook
 */
/** `v` as a leap book, a fresh copy, or null when it holds nothing. @param {unknown} v @returns {LeapBook | null} */
export function leapBookOf(v) {
  if (!v || typeof v !== 'object' || Array.isArray(v)) return null;
  const o = /** @type {Record<string, any>} */ (v);
  /** @type {LeapBook} */
  const out = {};
  if (leapPixelOk(o.s)) out.s = [o.s[0], o.s[1]];
  if (leapPixelOk(o.a)) out.a = [o.a[0], o.a[1]];
  if (o.k === 1) out.k = 1;
  if (landOfStamp(o.w)) out.w = o.w;
  for (const f of /** @type {('j' | 'p' | 'd')[]} */ (['j', 'p', 'd']))
    if (stamped(o[f])) out[f] = [o[f][0], o[f][1], o[f][2]];
  return Object.keys(out).length ? out : null;
}

/** How many pixels lie between two map pixels. @param {ArrayLike<number>} a @param {ArrayLike<number>} b */
export const leapApart = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1]);

/** Whether `m` carries a landing as a room tells one: its kind and, where it knows them, its pixel, the metres a
 *  declared jump ran and the pace of the journey the pose said. @param {any} m */
export const landFrameOk = (m) =>
  LEAP_KINDS.includes(m?.k) &&
  (m.at === undefined || leapPixelOk(m.at)) &&
  (m.far === undefined || (Number.isSafeInteger(m.far) && m.far >= 0)) &&
  (m.tv === undefined || (Number.isSafeInteger(m.tv) && m.tv >= 2 && m.tv <= 100)) &&
  (m.dd === undefined || m.dd === 1);

/**
 * A landing at pixel `at` judged on the book. `heard` is when the home last heard the character's place in this
 * sitting, or null; `portal` says one stands open from where it stood to here (the hub's word). Answers the pixels
 * leapt and `v`: `start` (the home never heard a place), `near` (ground a body covers in that time), `journey`,
 * `portal`, `anchor`, `fall`, `paced` (ground covered only at the travel pace its page said) or `warp`. A declared
 * jump covers no ground: only its own length makes it near. @returns {{ v: string, px: number }}
 * @param {LeapBook | null} book @param {{ at: [number, number], k: string, far?: number, tv?: number }} land @param {{ now: number, heard: number | null, portal?: boolean }} at
 */
export function landingJudged(book, land, { now, heard, portal = false }) {
  const b = book ?? {};
  if (!b.s || landOfStamp(b.w) !== LAND_LAW) return { v: 'start', px: 0 };
  const px = leapApart(b.s, land.at);
  const told = land.k === 'told';
  const dt = heard == null ? LEAP_GAP_MS : Math.min(LEAP_GAP_MS, Math.max(0, now - heard));
  const run = told ? 0 : (dt * LEAP_MPS) / 1000 / LEAP_PIXEL_M;
  if (told ? (land.far ?? Infinity) <= LEAP_LOCAL_M : px <= LEAP_NEAR_PX + run) return { v: 'near', px };
  const by = (
    /** @type {[number, number, number] | undefined} */ e,
    /** @type {number} */ life,
    reach = LEAP_NEAR_PX,
  ) => !!e && now - e[2] <= life && leapApart(e, land.at) <= reach;
  if (by(b.j, LEAP_JOURNEY_MS)) return { v: 'journey', px };
  if (portal || by(b.p, LEAP_PORTAL_MS)) return { v: 'portal', px };
  if (b.a && leapApart(b.a, land.at) <= LEAP_NEAR_PX) return { v: 'anchor', px };
  if (by(b.d, LEAP_FALL_MS, LEAP_HAVEN_PX)) return { v: 'fall', px };
  if (!told && px <= LEAP_NEAR_PX + run * (land.tv ?? 1)) return { v: 'paced', px };
  return { v: 'warp', px };
}

/** The book with the character standing at `at`. @param {LeapBook | null} book @param {[number, number]} at @returns {LeapBook} */
export const leapStood = (book, at) => ({ ...(book ?? {}), s: [at[0], at[1]], w: LAND_LAW });
/** The book with `f` (`j` a journey's end, `p` a portal's far end) at pixel `to`, at `now`.
 *  @param {LeapBook | null} book @param {'j' | 'p'} f @param {ArrayLike<number>} to @param {number} now @returns {LeapBook} */
export const leapBound = (book, f, to, now) => ({ ...(book ?? {}), [f]: [to[0], to[1], now] });
/** The book with a death said where the character stands, at `now`: unchanged where the home never heard its place.
 *  @param {LeapBook | null} book @param {number} now @returns {LeapBook | null} */
export const leapFell = (book, now) => (book?.s ? { ...book, d: [book.s[0], book.s[1], now] } : book);

/** The pixel of the anchor a save holds (systems/teleportAnchor.js makeAnchor), or null. @param {any} save */
export function anchorPixelOf(save) {
  const p = save?.anchorPosition?.pixel;
  const at = p && typeof p === 'object' ? [p.x, p.y] : null;
  return leapPixelOk(at) ? /** @type {[number, number]} */ (at) : null;
}

/**
 * The book after the home looked at the anchor of a save it took. The first look takes the anchor as it stands, since
 * it was laid before the home kept one. After that a new anchor is taken only where the character stands, within
 * LEAP_NEAR_PX: one laid elsewhere is the page's word alone, and the book keeps the last it saw. Answers the book and
 * whether the save's anchor is the book's. @param {LeapBook | null} book @param {[number, number] | null} anchor
 * @returns {{ book: LeapBook, ok: boolean }}
 */
export function leapAnchored(book, anchor) {
  const { a, ...rest } = book ?? {};
  /** @type {LeapBook} */
  const seen = { ...rest, k: 1 };
  if (!anchor) return { book: seen, ok: true };
  const same = !!a && a[0] === anchor[0] && a[1] === anchor[1];
  const here = !!rest.s && leapApart(rest.s, anchor) <= LEAP_NEAR_PX;
  if (same || rest.k !== 1 || here) return { book: { ...seen, a: [anchor[0], anchor[1]] }, ok: true };
  return { book: a ? { ...seen, a } : seen, ok: false };
}

/** A record of a save's lists that is a portal stone. @param {any} it */
const isStone = (it) => !!it && typeof it === 'object' && it.templateIndex === LEAP_STONE_TEMPLATE;
/**
 * `n` portal stones taken out of the lists `lists` of a save, in place, from the last record back: a stack loses
 * count, and a record that holds no more leaves its list. Answers how many were taken.
 * @param {any[][]} lists @param {number} [n]
 */
export function stonesTaken(lists, n = 1) {
  let left = n;
  for (let l = lists.length - 1; l >= 0 && left > 0; l--)
    for (let i = lists[l].length - 1; i >= 0 && left > 0; i--) {
      const it = lists[l][i];
      if (!isStone(it)) continue;
      const have = Number.isSafeInteger(it.stackCount) && it.stackCount > 0 ? it.stackCount : 1;
      const take = Math.min(have, left);
      left -= take;
      if (take >= have) lists[l].splice(i, 1);
      else it.stackCount = have - take;
    }
  return n - left;
}

/** Whether `m` is a page's word that it opened a portal: its number, the count of the last save it took and the
 *  far end's pixel. @param {any} m */
export const portalFrameOk = (m) =>
  Number.isSafeInteger(m?.q) && Number.isSafeInteger(m.n) && m.n >= 0 && leapPixelOk(m.to);
