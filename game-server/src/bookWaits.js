// A cast whose spell the seat's book does not hold yet: a spell made or bought since the room read the record. It waits
// while the record is read again (seatReread.js), as a worn set naming a piece bought a moment ago does (seatWear.js),
// and is judged once the book holds the spell, or refused past BOOK_WAIT_MS. Its page landed a self cast's heal at once
// and reports it before the read comes back, so that heal is credited now and taken back if the cast is refused.
import { spellKey, GS_VIT_REPORT_MS } from '../../src/net/gsWire.js';
import { madeByMaker } from '../../src/systems/spell/madeSpell.js';
import { castingLevel } from '../../src/systems/mentorMode.js';
import { bookKey, wellFormed } from './spellBook.js';
import { WEAR_REREAD_MS } from './seatWear.js';
import { CAST_PREPAID_MS } from './castPayment.js';

/**
 * How long a cast waits for its spell to reach the book: past a home's slowest answer (character.js
 * SEAT_HOME_WAIT_MS), and a report's pace short of CAST_PREPAID_MS, so what its page paid is still the cast's own.
 */
export const BOOK_WAIT_MS = CAST_PREPAID_MS - GS_VIT_REPORT_MS;
/** The most casts one seat holds waiting; one past them is refused. */
export const BOOK_WAITS_MAX = 4;

/** Whether the seat's book holds a spell with key `key`. @param {any} seat @param {number} key */
const inBook = (seat, key) => Array.isArray(seat.sheet?.spells) && seat.sheet.spells.some((/** @type {any} */ spell) => spell && bookKey(spell) === key);

/** The casts of a room's seats that wait for their records read again. */
export class BookWaits {
  /** @param {any} spells the room's spells (spells.js RoomSpells), which judge each cast. */
  constructor(spells) {
    this.spells = spells;
    /** The seats with casts that wait. @type {Set<any>} */
    this.seats = new Set();
  }

  get size() {
    return this.seats.size;
  }

  /**
   * Holds the seat's cast while its record is read again. Answers false where it cannot wait: a seat with no record
   * or no read to ask, or one with BOOK_WAITS_MAX casts waiting already. The cast is then refused.
   * @param {any} seat @param {any} cast as gsWire.js readGsCast reads it @param {number} nowMs
   */
  hold(seat, cast, nowMs) {
    if (seat.sheetFrom !== 'record' || typeof seat.wear?.reread !== 'function') return false;
    const waiting = (seat.bookWaits ??= { casts: [], askedAt: -Infinity });
    if (waiting.casts.length >= BOOK_WAITS_MAX) return false;
    waiting.casts.push({ cast, at: nowMs, ahead: this._ahead(seat, cast, nowMs) });
    this.seats.add(seat);
    this._ask(seat, waiting, nowMs);
    return true;
  }

  /** Each tick: a cast whose spell the book holds now is judged, and one past its wait is refused. @param {number} nowMs */
  step(nowMs) {
    for (const seat of this.seats) {
      const waiting = seat.bookWaits;
      if (seat.left || !waiting?.casts.length) {
        this.left(seat, nowMs);
        continue;
      }
      const due = waiting.casts.filter((held) => inBook(seat, held.cast.h) || nowMs - held.at >= BOOK_WAIT_MS);
      waiting.casts = waiting.casts.filter((held) => !due.includes(held));
      for (const held of due) this._judge(seat, held, nowMs);
      if (waiting.casts.length) this._ask(seat, waiting, nowMs);
      else this.seats.delete(seat);
    }
  }

  /**
   * The seat leaves (seats.js seatLeave): each cast it has waiting is judged now, so its leave line counts every
   * cast, and the count it carries to its next room holds no heal credited for a cast that was refused.
   * @param {any} seat @param {number} nowMs
   */
  left(seat, nowMs) {
    const held = seat.bookWaits?.casts ?? [];
    if (seat.bookWaits) seat.bookWaits.casts = [];
    this.seats.delete(seat);
    for (const one of held) this._judge(seat, one, nowMs);
  }

  /** A waiting cast judged on the book as it stands: one refused gives back what it credited ahead. */
  _judge(seat, held, nowMs) {
    const out = this.spells.cast(seat, held.cast, nowMs, { waited: true, ahead: !!held.ahead });
    if (out?.refused && held.ahead) this.spells.room.vitals.healBack(seat, held.ahead, nowMs);
  }

  /** The record asked again, at most once a WEAR_REREAD_MS. */
  _ask(seat, waiting, nowMs) {
    if (nowMs - waiting.askedAt < WEAR_REREAD_MS) return;
    waiting.askedAt = nowMs;
    Promise.resolve(seat.wear.reread()).catch(() => null);
  }

  /**
   * A self cast's heals, credited ahead of the read (seatVitals.js healAhead), from the spell its frame carries: a
   * stock spell by its index, or a made one the spell maker could make. Null for any other cast.
   */
  _ahead(seat, cast, nowMs) {
    const spell = cast.a ? null : this._carried(cast);
    if (spell?.rangeType !== 0) return null;
    return this.spells.room.vitals.healAhead(seat, spell, castingLevel(seat.sheet), nowMs);
  }

  /** The spell a cast frame carries, when its key is the cast's. */
  _carried(cast) {
    if (cast.s != null) {
      const stock = this.spells.book?.get(cast.s);
      return stock && spellKey(stock) === cast.h ? stock : null;
    }
    if (!cast.m) return null;
    const made = { name: '', index: -1, ...cast.m };
    return spellKey(made) === cast.h && wellFormed(made) && madeByMaker(made) ? made : null;
  }
}
