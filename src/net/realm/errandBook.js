// @ts-check
// The errands a character's home has booked (server/src/homeErrand.js), kept in its spoils book (`er`, `rc`): each
// sworn one sent abroad, the seed the home drew for its haul, the world's minute it is due back and the sky it set out
// under; once its haul is rolled, the rank and odds it was rolled at, so the same roll is answered again. A recall keeps
// the seed for that sworn one's next errand, so no haul is drawn anew by calling it back. Pure.
import { keyOf } from './claimBook.js';
import { spoilBookOf, spoilOpen } from './spoilBook.js';
import { ERRAND_ROWS_MAX } from './spoilBookShape.js';

/** @typedef {import('./spoilBookShape.js').ErrandRow} ErrandRow */
/** @typedef {import('./spoilBookShape.js').SpoilBook} SpoilBook */

/** An errand's id: its character, the sworn one, the seed and the minute it is due. @param {string} ci @param {string} rid @param {number} seed @param {number} due */
export const errandIdOf = (ci, rid, seed, due) => keyOf('errand', `${ci}\n${rid}\n${seed}\n${due}`);
/** The id its haul's roll is kept by in the spoils book. @param {string} eid */
export const errandSpoilId = (eid) => keyOf('spoil', `errand\n${eid}`);

/** The rows of `book`. @param {SpoilBook | null} book @returns {ErrandRow[]} */
export const errandRows = (book) => book?.er ?? [];
/** The row of errand `eid`, or null. @param {SpoilBook | null} book @param {unknown} eid */
export const errandRowOf = (book, eid) => errandRows(book).find((e) => e[0] === eid) ?? null;
/** The errand sworn one `rid` is on and not back from, or null. @param {SpoilBook | null} book @param {string} rid */
export const errandAbroad = (book, rid) => errandRows(book).find((e) => e[1] === rid && e[7] === 0) ?? null;
/** How many are abroad. @param {SpoilBook | null} book */
export const errandsAbroadOf = (book) => errandRows(book).filter((e) => e[7] === 0).length;
/** The seed a recall kept for `rid`, or null. @param {SpoilBook | null} book @param {string} rid */
export const errandRecalled = (book, rid) => (book?.rc ?? []).find((e) => e[0] === rid)?.[1] ?? null;

/** A sky (revenantStars.js rvnErrandSky) as a row keeps it. @param {{ odds: number, haul: number, road: number, bold: boolean }} sky */
export const errandSkyRow = (sky) => [sky.odds, sky.haul, sky.road, sky.bold ? 1 : 0];
/** A row's sky. @param {ErrandRow} row */
export const errandSkyOf = (row) => ({ odds: row[6][0], haul: row[6][1], road: row[6][2], bold: row[6][3] === 1 });

/** `book` with the rows whose haul is rolled and taken gone: their roll is no longer open. @param {SpoilBook | null} book */
export function errandsTidied(book) {
  const b = spoilBookOf(book);
  if (!b?.er) return b;
  return spoilBookOf({ ...b, er: b.er.filter((e) => e[7] === 0 || spoilOpen(b, errandSpoilId(e[0]))) });
}

/** `book` with `row` booked, the seed a recall kept for its sworn one spent. @param {SpoilBook | null} book @param {ErrandRow} row */
export function errandBooked(book, row) {
  const b = errandsTidied(book) ?? {};
  const rc = (b.rc ?? []).filter((e) => e[0] !== row[1]);
  return spoilBookOf({ ...b, er: [...(b.er ?? []), row].slice(-ERRAND_ROWS_MAX), rc });
}

/**
 * `book` with sworn one `rid` called back: its errand gone, its seed kept for its next. Answers whether it was abroad.
 * @param {SpoilBook | null} book @param {string} rid @returns {{ book: SpoilBook | null, ok: boolean }}
 */
export function errandCalled(book, rid) {
  const b = spoilBookOf(book) ?? {};
  const row = errandAbroad(b, rid);
  if (!row) return { book: spoilBookOf(b), ok: false };
  const rc = [...(b.rc ?? []).filter((e) => e[0] !== rid), /** @type {[string, number]} */ ([rid, row[4]])].slice(
    -ERRAND_ROWS_MAX,
  );
  return { book: spoilBookOf({ ...b, er: (b.er ?? []).filter((e) => e !== row), rc }), ok: true };
}

/** `book` with errand `eid`'s haul rolled at `rank` and `odds`. @param {SpoilBook | null} book @param {string} eid @param {number} rank @param {number} odds */
export function errandRolled(book, eid, rank, odds) {
  const b = spoilBookOf(book) ?? {};
  return spoilBookOf({
    ...b,
    er: (b.er ?? []).map((e) => (e[0] === eid ? /** @type {ErrandRow} */ ([...e.slice(0, 7), [rank, odds]]) : e)),
  });
}
