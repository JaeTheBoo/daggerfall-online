// @ts-check
// Where a station's fee may be paid (actKinds.js stationFee), read off the newest seat the home knows for its
// character (homeSeats.js seatFor). A station stands in a building, or in a caravan's, a cabin's or a private house's
// room, which the relay seats nowhere; a ship's cabin at sea rides the cell it sails in. The joinery's workbench stands
// in a town's street. No station stands in a dungeon, and none but that workbench in a street. Where the home holds
// the item rules (claims `on`) a fee asked from such a seat is refused, so no voucher goes out and the work it would
// pay for is not made; under `log` it is counted and paid as before.
import { seatFor } from './homeSeats.js';

/**
 * Whether station `f` may stand where the newest seat `at` is (null: no seat the relay tells).
 * @param {string} f @param {string | null} at
 */
export function stationSeatOk(f, at) {
  if (at == null) return true;
  if (at.startsWith('dungeon:')) return false;
  if (at.startsWith('town:')) return f === 'workbench';
  return true;
}

/**
 * Answer `r` of a station act `k` with arguments `a`, held to the seat it was asked from: `rooms` the seats the home
 * keeps, `mode` the claims setting. A fee from no station's seat is refused `seat` under `on`, logged under `log`.
 * @template {{ ok: boolean }} R
 * @param {R} r @param {string} k @param {any} a @param {string[]} rooms @param {string} mode @param {string} id
 * @returns {R | { ok: false, why: string }}
 */
export function stationSeatAnswer(r, k, a, rooms, mode, id) {
  if (!r.ok || k !== 'stationFee' || mode === 'off') return r;
  const at = seatFor(rooms, 'any');
  if (stationSeatOk(a?.f, at)) return r;
  console.log(`acts: ${id} stationFee ${a?.f} asked from ${at}, where no such station stands`);
  return mode === 'on' ? { ok: false, why: 'seat' } : r;
}
