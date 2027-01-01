// The online layer on a seat's sheet: the health and magicka a character holds only while it plays online, which no
// save carries (src/systems/renownLayer.js). Its page lays them over the stored maximum: Renown's share by the level
// the account service signs, the level floor by its class, level and Endurance, and the Firmament's share by its
// stars. The server lays the same on the record's sheet from what it knows itself, the token's Renown, the record
// and the sky its read carried (character.js wearSky), so the most it allows a seat is the most its page can show.
import { setRenownLayer } from '../../src/systems/renownLayer.js';
import { firmamentLayer } from '../../src/systems/firmamentPowers.js';
import { computeEntityMods } from '../../src/systems/entityMods.js';
import { wornAgain } from './seatWear.js';

/** The Renown a token signs for its character, or null where it signs none: the layer is then off, as on its page. */
export const layerLevel = (who) => (Number.isSafeInteger(who?.lv) && who.lv >= 1 ? who.lv : null);

/**
 * Lays `renown`, the level the seat's token signs or null, on a record's sheet: its sigils and sets wake at it, as on
 * its page. The sheet is folded again under it, so a set's attributes, skills, armour, resistances, health and magicka
 * are on the sheet its blows are rolled from and foes' blows are rolled at.
 * @param {any} sheet @param {number | null} renown
 */
export function wearRenown(sheet, renown) {
  if ((sheet.servedRenown ?? null) === renown) return;
  sheet.servedRenown = renown;
  computeEntityMods(sheet);
}

/**
 * Lays the choices its player made of what they wear on a record's sheet, and folds the sheet again under them: the
 * trade-offs picked to work, and the special gems' effects turned on or off.
 * @param {any} sheet @param {{ picks: string[], gemPicks: string[] }} choices
 */
export function wearPicks(sheet, { picks, gemPicks }) {
  if (String(sheet.tradeoffPicks ?? '') === String(picks) && String(sheet.gemPicks ?? '') === String(gemPicks)) return;
  sheet.tradeoffPicks = [...picks];
  sheet.gemPicks = [...gemPicks];
  computeEntityMods(sheet);
}

/**
 * Lays the online layer on the sheet a seat stands on, at the seat's Renown (`seat.renown`). Only a record's sheet
 * wears it: a sheet with no record is no character's. A sheet is one character's in every room, so laying it again
 * changes nothing.
 * @param {any} seat
 */
export function wearLayer(seat) {
  const sheet = seat?.sheet;
  if (!sheet || seat.sheetFrom !== 'record') return;
  const renown = Number.isSafeInteger(seat.renown) ? seat.renown : null;
  // its sets wake first, as the layer's health is laid over the maximum they raise
  wearRenown(sheet, renown);
  setRenownLayer(sheet, renown);
  // the sky's health, magicka and Endurance ride the same layer, read off the sky the sheet plays under
  firmamentLayer(sheet);
  // a sheet read afresh wears what the server holds the seat wears now
  wornAgain(seat);
}
