// @ts-check
// The log's whole record of what a home did with each piece a page told it of: one line a piece, whatever the answer,
// proved, kept on the page's word, or refused. A line says the rule that spoke and its reason in words, where the
// character sat, the piece as the page told it and the home's own copy beside it. It is for whoever reads the log
// after a player's report, so nothing has to be guessed from a second source. The home prints the lines.
import { arrivalNamed, arrivalOrigin, keptWhy } from '../../src/net/realm/pieceBook.js';

/** The most lines one frame or one save prints: past it, a count of the rest. */
export const ITEM_LINES_MAX = 24;
/** The most characters of a piece's record a line carries. */
export const PIECE_TOLD_MAX = 480;

/** A piece as one bounded line of JSON. @param {unknown} it */
export function pieceTold(it) {
  try {
    return (JSON.stringify(it ?? null) ?? 'null').slice(0, PIECE_TOLD_MAX);
  } catch {
    return '?';
  }
}

/** What a page put down, sold or used up, named: a single piece by the home's copy, a stacking kind by its key and
 *  count. @param {{ uid?: unknown, key?: unknown, n?: unknown, g?: unknown }} o @param {ReadonlyMap<string, any>} by */
export function offerNamed(o, by) {
  if (typeof o.uid === 'string') return by.has(o.uid) ? arrivalNamed({ it: by.get(o.uid) }) : `piece ${o.uid.replace(/[^\w]/g, '').slice(0, 16)} the home does not hold`;
  return `${String(o.key ?? '?').replace(/[^\w:.,|~-]/g, '').slice(0, 60)} x${Number.isSafeInteger(o.n) ? o.n : '?'}`;
}

/**
 * A recorder of one frame's or one save's pieces for character `id`, under the mode's word `tag`, sat in `room`.
 * `note(what, out, name, more)` keeps a line: `what` is `in`, `out`, `change`, `wear`, `save` or `grant`; `out` the
 * answer in a word or two; `more` the rule's word (`said`), its reason where the word is no rule of the piece book
 * (`why`), what proved it (`by`), the page's record (`page`) and the home's (`server`). `flush()` prints them.
 * @param {string} id @param {string} tag @param {string} room @param {(line: string) => void} [print]
 */
export function itemLog(id, tag, room, print = console.log) {
  /** @type {string[]} */
  const lines = [];
  return {
    lines,
    /** @param {string} what @param {string} out @param {string} name @param {{ said?: string | null, why?: string | null, by?: string | null, page?: unknown, server?: unknown }} [more] */
    note(what, out, name, { said = null, why = null, by = null, page, server } = {}) {
      const rule = said ? `; rule ${said}: ${why ?? keptWhy(said)}` : '';
      lines.push(`items: ${id} ${tag} ${what} ${out}: ${name}${rule}${by ? `; by ${by}` : ''}; in ${room}${page !== undefined ? `; page ${pieceTold(page)}` : ''}${server ? `; server ${pieceTold(server)}` : ''}`);
    },
    /** An arrival's line. @param {any} a @param {string} out @param {Parameters<ReturnType<typeof itemLog>['note']>[3]} [more] */
    arrival(a, out, more = {}) {
      this.note('in', out, `${arrivalNamed(a)} (${arrivalOrigin(a)})`, { page: a.it, ...more });
    },
    flush() {
      for (const l of lines.slice(0, ITEM_LINES_MAX)) print(l);
      if (lines.length > ITEM_LINES_MAX) print(`items: ${id} ${tag} and ${lines.length - ITEM_LINES_MAX} more this time`);
      lines.length = 0;
    },
  };
}
