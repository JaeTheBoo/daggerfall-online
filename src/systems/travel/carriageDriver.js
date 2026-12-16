// @ts-check
// Who a carriage driver is, apart from what he does (systems/travel/carriages.js), so the world's gate stands
// (world/carriageStops.js) place him without reaching the guild and tutorial code.

/** The drivers' faction id: past FACTION.TXT's last (977) and Roleplay & Realism's three (1020-1022). */
export const CARRIAGE_DRIVERS_FACTION_ID = 1030;
/** The drivers' two sprites, Daggerfall's Teachers of Dibella's (FACTION.TXT's flats for that faction): the standing
 *  "man in a blue coat" (TEXTURE.182 record 23) and the "elegantly dressed lady" (record 27), each with the portrait
 *  FLATS.CFG gives it. */
export const CARRIAGE_DRIVER_FLATS = Object.freeze({
  man: Object.freeze({ archive: 182, record: 23, face: 442 }),
  lady: Object.freeze({ archive: 182, record: 27, face: 446 }),
});
/** Which driver waits at each of Daggerfall's gate blocks: a walled city's north and south gates the man, its east and
 *  west gates the lady, so every city shows both. */
const DRIVER_BY_GATE = Object.freeze({ WALLAA08: 'man', WALLAA09: 'lady', WALLAA10: 'man', WALLAA11: 'lady' });

/**
 * The driver's sprite at gate block `gateName` ('WALLAA08' or 'WALLAA08.RMB'), the man where the name is no gate.
 * @param {string} gateName
 */
export function carriageDriverFlatOf(gateName) {
  const gate = String(gateName ?? '')
    .toUpperCase()
    .replace(/\.RMB$/, '');
  const driver = DRIVER_BY_GATE[/** @type {keyof typeof DRIVER_BY_GATE} */ (gate)] ?? 'man';
  return CARRIAGE_DRIVER_FLATS[/** @type {keyof typeof CARRIAGE_DRIVER_FLATS} */ (driver)];
}
