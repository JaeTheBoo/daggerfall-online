// @ts-check
// A body's pace read off its seat's sheet folds every power the sheet holds, too much to do for each batch. So a body
// keeps the last reading and reads again only when the seat stands another sheet or PACE_ASK_MS has passed, so a buff
// or a piece put on still reaches it.
import { PACE_ASK_MS } from '../../src/net/realm/stepLaw.js';

/**
 * A reader that answers `read(sheet)`, kept while the sheet is the same one and PACE_ASK_MS has not passed since the
 * reading. Each body makes its own.
 * @template T
 * @param {(sheet: any) => T} read what a sheet answers: a pace, or a bound made from one
 * @returns {(sheet: any, atMs: number) => T} the reader: the seat's sheet now (null when it has none) and the time
 */
export function sheetPaceMemo(read) {
  /** @type {{ sheet: any, atMs: number, value: T } | null} */
  let last = null;
  return (sheet, atMs) => {
    if (last && last.sheet === sheet && atMs - last.atMs < PACE_ASK_MS) return last.value;
    last = { sheet, atMs, value: read(sheet) };
    return last.value;
  };
}
