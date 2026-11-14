// The online layer on a seat's sheet: the health and magicka a character holds only while it plays online, which no
// save carries (src/systems/renownLayer.js). Its page lays them over the stored maximum: Renown's share by the level
// the account service signs, the level floor by its class, level and Endurance, and the Firmament's share by its
// stars. The server lays the same on the record's sheet from what it knows itself, the token's Renown, the record
// and the sky its read carried (character.js wearSky), so the most it allows a seat is the most its page can show.
import { setRenownLayer } from '../../src/systems/renownLayer.js';
import { firmamentLayer } from '../../src/systems/firmamentPowers.js';
import { wornAgain } from './seatWear.js';

/** The Renown a token signs for its character, or null where it signs none: the layer is then off, as on its page. */
export const layerLevel = (who) => (Number.isSafeInteger(who?.lv) && who.lv >= 1 ? who.lv : null);

/**
 * Lays the online layer on the sheet a seat stands on, at the seat's Renown (`seat.renown`). Only a record's sheet
 * wears it: a sheet with no record is no character's. A sheet is one character's in every room, so laying it again
 * changes nothing.
 * @param {any} seat
 */
export function wearLayer(seat) {
  const sheet = seat?.sheet;
  if (!sheet || seat.sheetFrom !== 'record') return;
  setRenownLayer(sheet, Number.isSafeInteger(seat.renown) ? seat.renown : null);
  // the sky's health, magicka and Endurance ride the same layer, read off the sky the sheet plays under
  firmamentLayer(sheet);
  // a sheet read afresh wears what the server holds the seat wears now
  wornAgain(seat);
}
