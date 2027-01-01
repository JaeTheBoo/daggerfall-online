// @ts-check
// The wounds each seat's hits left on a room's foes (src/systems/loot/foeWounds.js): poison, a bleed, an arrow's poison
// that jumps. A room keeps one book of them for each of its seats and pays them once a step, each as the seat's blow. A
// seat that left takes its book with it.
import { FoeWounds } from '../../src/systems/loot/foeWounds.js';
import { payWounds } from '../../src/systems/loot/damageWounds.js';
import { throughRoom } from './seatPowers.js';

export class SeatWounds {
  /** @type {Map<any, FoeWounds>} */
  #books = new Map();

  /** The book of `seat`'s wounds, opened the first time it is asked for. @param {any} seat @returns {FoeWounds} */
  of(seat) {
    let book = this.#books.get(seat);
    if (!book) this.#books.set(seat, (book = new FoeWounds()));
    return book;
  }

  /** Pays every seat's wounds due by `nowMs` on the foes of `room`. @param {any} room @param {number} nowMs */
  step(room, nowMs) {
    for (const [seat, book] of this.#books) {
      if (seat.left || !book.size) this.#books.delete(seat);
      else throughRoom(room, seat, nowMs, payWounds);
    }
  }
}
