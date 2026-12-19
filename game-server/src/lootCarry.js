// @ts-check
// Each seat's carry in a room whose loot the game server judges (loot.js): what the room granted it since its record
// was read, weighed on its next take by the carry law (src/systems/loot/lootCarry.js). A new sheet starts from what
// its record holds, as the seat's rounds do (shots.js). A take refused for its weight reads the record again a moment
// later, since the page saves at that refusal and a pack it lightened is then weighed as it is. A seat that is not on
// its record's sheet is not weighed: there is no pack to weigh.
import { carryRoom } from '../../src/systems/loot/lootCarry.js';
import { pieceKg } from '../../src/systems/inventory.js';

/** How long after a take refused for its weight the seat's record is read again: time for the save its page makes
 *  at the refusal to reach its home. A seat has one such read waiting at most. */
export const LOOT_CARRY_REREAD_MS = 2000;

/** Whether a seat's takes are weighed: it stands on its record's sheet. @param {any} seat */
const isWeighed = (seat) => seat?.sheetFrom === 'record' && !!seat.sheet;

/** The carry of one room's seats. */
export class LootCarry {
  constructor() {
    /** Per seat, the sheet its grants were counted on and what they weigh. @type {WeakMap<object, { sheet: any, grantedKg: number }>} */
    this.granted = new WeakMap();
    /** Per seat, when its record is read again after a take refused for its weight. @type {Map<any, number>} */
    this.rereads = new Map();
  }

  /** What `seat` was granted since its sheet stood: a sheet read since starts again from none. @param {any} seat */
  _grantedOf(seat) {
    let since = this.granted.get(seat);
    if (!since || since.sheet !== seat.sheet) this.granted.set(seat, (since = { sheet: seat.sheet, grantedKg: 0 }));
    return since;
  }

  /**
   * How many of `wanted` units of `piece` `seat` can take: all of them for a seat that is not weighed.
   * @param {any} seat @param {any} piece @param {number} wanted
   * @returns {number}
   */
  room(seat, piece, wanted) {
    if (!isWeighed(seat)) return wanted;
    return carryRoom(seat.sheet, piece, wanted, this._grantedOf(seat).grantedKg);
  }

  /**
   * `count` units of `piece` granted to `seat`: they weigh on its takes until its record is read again.
   * @param {any} seat @param {any} piece @param {number} count
   */
  took(seat, piece, count) {
    if (isWeighed(seat)) this._grantedOf(seat).grantedKg += pieceKg(piece, count);
  }

  /**
   * A take of `seat`'s refused for its weight at `nowMs`: its record is read again LOOT_CARRY_REREAD_MS later, unless
   * a read is waiting already or the seat cannot read. Answers whether a read was set.
   * @param {any} seat @param {number} nowMs
   * @returns {boolean}
   */
  refused(seat, nowMs) {
    if (typeof seat?.rereadRecord !== 'function' || this.rereads.has(seat)) return false;
    this.rereads.set(seat, nowMs + LOOT_CARRY_REREAD_MS);
    return true;
  }

  /**
   * Each read due by `nowMs`, asked. A seat that left reads nothing. Answers how many were asked.
   * @param {number} nowMs
   * @returns {number}
   */
  due(nowMs) {
    let asked = 0;
    for (const [seat, dueMs] of this.rereads) {
      if (dueMs > nowMs) continue;
      this.rereads.delete(seat);
      if (seat.left) continue;
      asked += 1;
      // a read that throws or fails leaves the sheet as it was: the next refusal asks again
      new Promise((resolve) => resolve(seat.rereadRecord())).catch(() => null);
    }
    return asked;
  }
}
