// @ts-check
// WHAT THE PAGE ADDS TO A SEAT'S CHRONICLE. The law words each history row (net/townSeatLaw.js chronicleLine). A Season's
// end also lowers every work of the seat a tier, which no row records, so the page says it on that line: on
// the Notice Board's Seat tab and in the Hall of Records. Kept out of the law's file, which the relay bundles.
import { chronicleLine } from '../net/townSeatLaw.js';
import { t } from '../systems/textManager.js';

/** What a Season's end did to the seat's works (net/fortLaw.js fortsAfterSeason). */
export const seasonWorksText = () => t('seat.chronicle.worksFell', 'Each of its Works lost a tier.');

/**
 * Words the lines of one seat's Chronicle: a Season's end also says that the works fell, every other line stays as the
 * law wrote it.
 * @param {any[] | null | undefined} rows the seat's history rows
 * @param {any} seat the seat they are of
 * @param {number | null} [zero] the week Season 0 began, or null where no Season is counted
 * @returns {(line: string) => string} a line of these rows, as the page shows it
 */
export function seatChronicleWords(rows, seat, zero = null) {
  const seasonEnds = new Set(
    (rows ?? []).filter((row) => row?.kind === 'season-end').map((row) => chronicleLine(row, seat, zero)),
  );
  return (line) => (seasonEnds.has(line) ? `${line} ${seasonWorksText()}` : line);
}
