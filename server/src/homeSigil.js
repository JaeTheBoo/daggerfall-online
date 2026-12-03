// @ts-check
// The sigil prover (homeProofs.js PROVERS): a held piece whose sigil drank Renown XP (src/systems/sigil/sigil.js
// drinkSigil) is a change of power of the kind `sigil`. The page earns that XP itself, and the account service holds it
// to RENOWN_XP_REPORT_MAX a report and RENOWN_XP_HOUR_MAX an hour. The home holds each piece's rise to the same bounds,
// times CATCH_UP_MULT for a piece behind its set: what an hour of held time earns, and a report's worth banked.
import { validSigil, SIGIL_XP_MAX } from '../../src/systems/sigil/sigil.js';
import { CATCH_UP_MULT } from '../../src/systems/sigil/setReach.js';
import { RENOWN_XP_HOUR_MAX, RENOWN_XP_REPORT_MAX } from '../../src/net/renown.js';
import { printOf, PIECE_UID_RE } from '../../src/net/realm/pieceBook.js';

/** The most pieces whose rise the prover's book keeps: the newest. A piece past it comes back with a report banked. */
export const SIGIL_BOOK_PIECES = 48;

/** The Renown XP the home allows by `seconds` of held time: RENOWN_XP_HOUR_MAX an hour. @param {number} seconds */
export const sigilEarnable = (seconds) => Math.floor((Math.max(0, seconds) * RENOWN_XP_HOUR_MAX) / 3600);

/** The book's pieces: `[uid, mark]` each, the mark the earnable Renown XP the piece has drunk to. @param {any} book */
const marksOf = (book) =>
  Array.isArray(book?.p)
    ? /** @type {[string, number][]} */ (book.p.filter((/** @type {any} */ e) => Array.isArray(e) && typeof e[0] === 'string' && PIECE_UID_RE.test(e[0]) && Number.isSafeInteger(e[1])))
    : [];

/** Whether `now` is `was` with only its sigil's XP risen, within the law. @param {any} was @param {any} now */
function onlyDrank(was, now) {
  if (!validSigil(was?.sigil) || !validSigil(now?.sigil) || now.sigil.xp <= was.sigil.xp || now.sigil.xp > SIGIL_XP_MAX) return false;
  return printOf({ ...now, sigil: { ...now.sigil, xp: was.sigil.xp } }) === printOf(was);
}

/**
 * A held piece's change (`u`) against the home's copy (`was`): a sigil's rise alone, each spent once by the piece's id
 * and its new XP. A rise past what held time allows is refused (`sigil`). Any other change is no word of this prover,
 * and is judged by the rules from before proofs.
 * @param {import('./homeProofs.js').ProofAt} at @param {any} u @param {any} was
 */
function sigilPower(at, u, was) {
  const uid = u?.it?.uid;
  if (typeof uid !== 'string' || !PIECE_UID_RE.test(uid) || !onlyDrank(was, u.it)) return null;
  const marks = marksOf(at.book);
  const now = sigilEarnable(at.seconds);
  const mark = Math.max(marks.find(([id]) => id === uid)?.[1] ?? -Infinity, now - RENOWN_XP_REPORT_MAX);
  const spend = Math.ceil((u.it.sigil.xp - was.sigil.xp) / CATCH_UP_MULT);
  if (mark + spend > now) return { no: 'sigil' };
  const p = [...marks.filter(([id]) => id !== uid), [uid, mark + spend]].slice(-SIGIL_BOOK_PIECES);
  return { id: `${uid}:${u.it.sigil.xp}`, b: { p } };
}

export const sigilProver = Object.freeze({ power: sigilPower });
