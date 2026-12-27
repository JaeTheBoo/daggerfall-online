// A seat reads its record again when its character's home asks (server/src/characterHome.js, in the home feed's answer):
// a checkpoint or an act moved a skill, a mastery or the pack, so the sheet the seat stands on is behind the record. Its
// uses go out first, weighed on the old sheet, and what it counts while the read is out waits for the new one. So each
// batch is weighed on one sheet, sent before the read or after it, and the home tells which by its time
// (src/net/realm/ownRead.js). A new sheet counts the seat's rounds afresh (shots.js), as a late record does.
import { sendUses, heldTallied } from './seatEvents.js';
import { wearLayer } from './seatLayer.js';
import { takeCompanions } from './swornRecords.js';

/**
 * Reads the record of `seat` again for the home that named it by its nonce `nonce`. Only a seat that plays a realm
 * character on its record reads, one read at a time. A read that finds the same save leaves its sheet as it is.
 * Answers whether the sheet changed.
 * @param {any} seat @param {unknown} nonce
 * @param {{ seatOf: any, clock?: () => number }} deps `seatOf` the seat source (character.js createSeatSource)
 */
export async function rereadSeat(seat, nonce, { seatOf, clock = () => performance.now() }) {
  const e = seat?.events;
  if (!e || seat.left || seat.nonce !== nonce || seat.sheetFrom !== 'record' || e.reading || typeof seatOf?.reread !== 'function') return false;
  sendUses(seat, clock(), true);
  e.reading = true;
  let read = null;
  try {
    read = await seatOf.reread(seat.ci, nonce, seat.account);
  } catch {
    read = null;
  }
  e.reading = false;
  if (seat.left) return false;
  const sheet = read?.sheet ?? null;
  const moved = !!sheet && sheet !== seat.sheet;
  if (moved) {
    seat.sheet = sheet;
    takeCompanions(seat, read);
    // the new sheet wears the online layer the old one wore
    wearLayer(seat);
  }
  heldTallied(seat, clock());
  return moved;
}
