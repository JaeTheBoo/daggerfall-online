// @ts-check
// Who a carriage driver is, apart from what he does (systems/travel/carriages.js), so the world's gate stops
// (world/carriageStops.js) stand him without reaching the guild and tutorial code.

/** The drivers' faction id: past FACTION.TXT's last (977) and Roleplay & Realism's three (1020-1022). */
export const CARRIAGE_DRIVERS_FACTION_ID = 1030;
/** The driver's sprite, Daggerfall's standing "man in a blue coat" (TEXTURE.182 record 23), and the portrait FLATS.CFG
 *  gives it. */
export const CARRIAGE_DRIVER_FLAT = Object.freeze({ archive: 182, record: 23, face: 442 });
