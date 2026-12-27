// @ts-check
// What the main thread tells a seat on the server's own word, by its character (rooms.js CharacterSeats word): a
// judged act's gift (actJudge.js onGift), or a Renown level whose signed order the main thread verified (seatRenown.js).
// It reaches the seat's thread as an entry of its own (pool.js WORD) and runs there, in the room the seat sits in.
import { judgedGift } from './judgedGifts.js';
import { wearLayerAgain } from './vitalsCarry.js';

/** The kinds of word a seat takes: a judged act's gift, a Renown level, and a journey the judge let go. */
export const SEAT_WORDS = Object.freeze(['gift', 'renown', 'journey']);

/**
 * A Renown level `lv` its order signed: the seat stands at it, its record's sheet wears the layer it lays, and the
 * count of the room keeps its health and magicka at the fraction of the new maximums they held, as its page's layer
 * keeps them (renownLayer.js setRenownLayer). Only a rise is taken. Answers whether the seat took it.
 * @param {any} seat @param {unknown} lv @param {any} vitals the room's RoomVitals, or null
 */
export function renowned(seat, lv, vitals = null) {
  if (!Number.isSafeInteger(lv) || /** @type {number} */ (lv) <= (seat.renown ?? 0)) return false;
  seat.renown = lv;
  wearLayerAgain(seat, vitals);
  return true;
}

/**
 * Word `word` for `seat`, in the rooms of its thread: `{ k: 'gift', minutes }`, `{ k: 'renown', lv }` or
 * `{ k: 'journey', to }`. A seat that has left, or a word of no kind it takes, is let go. Answers whether the seat
 * took it.
 * @param {any} rooms @param {any} seat @param {any} word
 */
export function seatWord(rooms, seat, word) {
  if (!seat || seat.left || !word || !SEAT_WORDS.includes(word.k)) return false;
  const vitals = rooms.get(seat.roomKey)?.foes?.vitals ?? null;
  if (word.k === 'renown') return renowned(seat, word.lv, vitals);
  if (word.k === 'journey') return seat.shadow?.causes?.journeyTo?.(word.to, seat.shadow.clock?.() ?? seat.shadow.nowMs ?? 0) === true;
  return vitals ? judgedGift(vitals, seat, word) : false;
}
