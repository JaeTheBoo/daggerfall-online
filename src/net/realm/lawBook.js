// @ts-check
// The law book: the crimes the home holds of a realm character where the server holds its legal standing
// (`law:server`, ownedFields.js OWN_HELD_GROUPS). A crime the server saw is kept with the seat it was done at: a theft
// its stock caught, a pocket its room saw fail, a blow on a watchman it holds, a door's bash it noticed. The court's
// acts (systems/courtActs.js) try only a crime kept here, or a name the home holds below the watch's line, and the
// trial they open is kept here until its plea, or until the character leaves its place and the home passes sentence.
// It rides the held clock as `lb` (heldClock.js).
import { CRIMES } from '../../systems/crimes.js';
import { REGION_NAMES } from '../../formats/mapsTables.js';
import { isCellRoom } from '../wire.js';

/** The crimes the server sees, the lightest first by the court's base penalty (court.js BASE_PENALTY): a graver one
 *  takes the place of the one kept, a lighter one does not. A door's bash (seatBash.js) is the two breakings in.
 *  @type {readonly number[]} */
export const LAW_CRIMES = Object.freeze([
  CRIMES.Pickpocketing,
  CRIMES.Theft,
  CRIMES.Attempted_Breaking_And_Entering,
  CRIMES.Breaking_And_Entering,
  CRIMES.Assault,
  CRIMES.Murder,
]);
/** The crimes a court may try: the ones the server sees, and the watch's own charge on a name it knows.
 *  @type {readonly number[]} */
export const TRIED_CRIMES = Object.freeze([...LAW_CRIMES, CRIMES.Criminal_Conspiracy]);
/** A seat a crime is kept with: a town, a building in one, or the road's cell a town's street stands in (homeSeats.js
 *  SEAT_KINDS `street`). */
const SEAT_RE = /^(?:(?:town|interior):m\d{1,10}(?:\.[\w~-]{1,40})?|world:-?\d{1,3},-?\d{1,3})$/;
/** A seat in a town or a building: a place a map id names. */
const PLACE_SEAT_RE = /^(?:town|interior):(m\d{1,10})(?:\.|$)/;
/** The most a court's numbers may be: the dearest penalty's units, all coin or all days (court.js MAX_PENALTY). */
const FINE_MOST = 12_000;
const DAYS_MOST = 900;
/** A legal standing as the court reads it (court.js LEGAL_REP_MIN, LEGAL_REP_MAX), with room for a charge below. */
const REP_MOST = 1000;

/** The regions a law book's maps may name: every region of Tamriel (regionConditions.js REGION_COUNT). */
const REGIONS = REGION_NAMES.length;
/** The book's maps by region: `bn` a banishment's end (the world's minute), `pd` the pardons and `pn` the penances paid
 *  (each price's step), `wr` 1 where the watch has warned a first offence. */
export const LAW_MAPS = Object.freeze(['bn', 'pd', 'pn', 'wr']);
const regionKeyOk = (/** @type {string} */ k) => String(Number(k)) === k && Number(k) >= 0 && Number(k) < REGIONS;
/** Whether `v` is such a map: each region named once, each with a whole number above 0. @param {unknown} v */
const lawMapOk = (v) =>
  !!v &&
  typeof v === 'object' &&
  !Array.isArray(v) &&
  Object.entries(v).every(([k, n]) => regionKeyOk(k) && count(n) && n > 0);
/** `v` as such a map, a fresh copy, or null when it is none or names none. @param {unknown} v @returns {Record<string, number> | null} */
export const lawMapOf = (v) =>
  lawMapOk(v) && Object.keys(/** @type {object} */ (v)).length
    ? { .../** @type {Record<string, number>} */ (v) }
    : null;
/** Whether every map and the world's minute `wn` an act carries has its shape. @param {any} a */
export const lawMapsOk = (a) =>
  LAW_MAPS.every((k) => a?.[k] === undefined || lawMapOk(a[k])) && (a?.wn === undefined || count(a.wn));

/**
 * The book: `c` the crime on record and `s` the seat it was done at (both left out for none), `w` 1 when a watchman
 * fell to the character in its chase, `n` the courts opened so far, which seeds each one's rolls, and `t` the trial
 * open: its count `n`, crime `c`, seat `s`, punishment `y` (2 a fine and days, 0 banishment), fine `f`, days `d`,
 * `fr` the standing charged, `rg` its court's region. The maps by region (LAW_MAPS); `dm` the drift's last minute.
 * @typedef {{ n: number, c: number, s: string, y: number, f: number, d: number, fr: number, rg?: number }} LawTrial
 * @typedef {{ c?: number, s?: string, w?: 1, n?: number, t?: LawTrial, bn?: Record<string, number>, pd?: Record<string, number>, pn?: Record<string, number>, wr?: Record<string, number>, dm?: number }} LawBook
 */

const count = (/** @type {unknown} */ v, most = Number.MAX_SAFE_INTEGER) =>
  Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0 && /** @type {number} */ (v) <= most;
/** Whether `v` is a crime the server keeps. @param {unknown} v */
export const lawCrimeOk = (v) => LAW_CRIMES.includes(/** @type {number} */ (v));
/** Whether `v` is a seat a crime is kept with. @param {unknown} v */
export const lawSeatOk = (v) => typeof v === 'string' && SEAT_RE.test(v);

/** `v` as a trial, a fresh copy, or null. @param {unknown} v @returns {LawTrial | null} */
export function lawTrialOf(v) {
  const t = /** @type {any} */ (v);
  const ok =
    !!t &&
    typeof t === 'object' &&
    count(t.n) &&
    TRIED_CRIMES.includes(t.c) &&
    lawSeatOk(t.s) &&
    (t.y === 0 || t.y === 2) &&
    count(t.f, FINE_MOST) &&
    count(t.d, DAYS_MOST) &&
    Number.isSafeInteger(t.fr) &&
    Math.abs(t.fr) <= REP_MOST &&
    (t.rg === undefined || (count(t.rg) && t.rg < REGIONS));
  return ok
    ? { n: t.n, c: t.c, s: t.s, y: t.y, f: t.f, d: t.d, fr: t.fr, ...(t.rg !== undefined ? { rg: t.rg } : {}) }
    : null;
}

/** `v` as a law book, a fresh copy, or null when it holds nothing. @param {unknown} v @returns {LawBook | null} */
export function lawBookOf(v) {
  const b = /** @type {any} */ (v);
  if (!b || typeof b !== 'object' || Array.isArray(b)) return null;
  /** @type {LawBook} */
  const out = {};
  if (lawCrimeOk(b.c) && lawSeatOk(b.s))
    Object.assign(out, { c: b.c, s: b.s }, b.w === 1 ? { w: /** @type {1} */ (1) } : {});
  if (count(b.n) && b.n > 0) out.n = b.n;
  const t = lawTrialOf(b.t);
  if (t) out.t = t;
  for (const k of LAW_MAPS) {
    const m = lawMapOf(b[k]);
    if (m) /** @type {any} */ (out)[k] = m;
  }
  if (count(b.dm)) out.dm = b.dm;
  return Object.keys(out).length ? out : null;
}

/**
 * `book` with crime `crime` seen at `seat`: kept when no crime stands, or when it is graver than the one that does; a
 * watchman fallen (`slain`) is kept with any. A crime that is no crime of the server's, or a seat in no town, changes
 * nothing. @param {LawBook | null} book @param {number} crime @param {string} seat @param {{ slain?: boolean }} [o]
 * @returns {LawBook}
 */
export function lawCrimeSeen(book, crime, seat, { slain = false } = {}) {
  const b = lawBookOf(book) ?? {};
  if (!lawCrimeOk(crime) || !lawSeatOk(seat)) return b;
  const graver = b.c === undefined || LAW_CRIMES.indexOf(crime) > LAW_CRIMES.indexOf(b.c);
  const out = graver ? { ...b, c: crime, s: seat } : { ...b };
  if (slain) out.w = 1;
  return out;
}

/** The place a seat stands in, as a crime is kept and cleared by: its map id's word (`m123`), the road's cell itself
 *  (`world:3,4`), or null for a seat in neither. @param {unknown} room */
export const seatPlaceOf = (room) =>
  typeof room !== 'string' ? null : isCellRoom(room) ? room : (PLACE_SEAT_RE.exec(room)?.[1] ?? null);
/** Whether one of two seats is the road's cell and the other a town or a building: a town's street is a cell, and the
 *  home holds no map to say which cell a building stands in, so the two do not part a crime (the judge reads it).
 *  @param {string} seat @param {string} room */
const streetAndPlace = (seat, room) =>
  (isCellRoom(seat) && PLACE_SEAT_RE.test(room)) || (isCellRoom(room) && PLACE_SEAT_RE.test(seat));

/**
 * Whether a seat told at `room` takes the character out of the place its crime was done in, so the crime clears as
 * the page's does when it leaves the location (court.js clearCrimeOnLocationExit): another town, a dungeon, another
 * of the road's cells. A building and a cell do not part it (streetAndPlace).
 * @param {LawBook | null} book @param {string} room
 */
export const lawSeatLeaves = (book, room) =>
  !!book?.s && !streetAndPlace(book.s, room) && seatPlaceOf(room) !== seatPlaceOf(book.s);

/**
 * `book` with a crime done in a building kept at the road's cell `room` the character walked out into, so the watch
 * follows it into the street and the next cell clears it. A crime done in the street stays with its cell when the
 * character goes indoors: the judge reads whether the building stands in that cell. Else `book` as it stands.
 * @param {LawBook | null} book @param {string} room @returns {LawBook | null}
 */
export const lawFollowedOut = (book, room) =>
  book?.s && PLACE_SEAT_RE.test(book.s) && isCellRoom(room) ? { ...book, s: room } : book;

/** The drift's week: a standing below zero recovers a point each one (court.js RECOVERY_INTERVAL_MINUTES, pinned by
 *  test). */
export const LAW_DRIFT_MINUTES = 7 * 1440;
/**
 * Legal standing `rep` after the drift from the world's minute `from` to `to`: a point back toward zero for a standing
 * below it at each week's boundary crossed, as an absence pays it (worldTick.js normalizeAcross). A standing above zero
 * is kept. @param {Record<string, number>} rep @param {number} from @param {number} to @returns {Record<string, number>}
 */
export function lawDrift(rep, from, to) {
  const steps = Math.max(0, Math.floor((to - 1) / LAW_DRIFT_MINUTES) - Math.floor((from - 1) / LAW_DRIFT_MINUTES));
  if (!steps) return rep;
  return Object.fromEntries(Object.entries(rep).map(([k, v]) => [k, v < 0 ? v + Math.min(steps, -v) : v]));
}

/** `book` with its crime and its chase cleared, the open trial with them: what a release leaves. @param {LawBook | null} book @returns {LawBook} */
export function lawCleared(book) {
  const kept = /** @type {any} */ ({ ...(lawBookOf(book) ?? {}) });
  for (const k of ['c', 's', 'w', 't']) delete kept[k];
  return kept;
}

/** `book` with its crime and its chase cleared and its open trial kept: what leaving the place leaves, as a trial is
 *  answered only by its court. @param {LawBook | null} book @returns {LawBook} */
export function lawLeft(book) {
  const kept = /** @type {any} */ ({ ...(lawBookOf(book) ?? {}) });
  for (const k of ['c', 's', 'w']) delete kept[k];
  return kept;
}

/** Whether a seat told at `room` takes the character out of the place its open trial sits in (its seat `t.s`).
 *  @param {LawBook | null} book @param {string} room */
export const lawTrialLeaves = (book, room) => !!book?.t && seatPlaceOf(room) !== seatPlaceOf(book.t.s);

/** `book` with trial `t` open, and the courts counted. @param {LawBook | null} book @param {LawTrial} t @returns {LawBook} */
export function lawTrialOpen(book, t) {
  const b = lawBookOf(book) ?? {};
  return { ...b, n: Math.max(b.n ?? 0, t.n + 1), t };
}
