// @ts-check
// The services of a building that give a page's pools at once: a temple's free heal for its own and a Mages Guild's
// recharge for its Sorcerers (guild/guildServiceFlow.js onPushEffects), and a tavern's drink (survival/tavernMenu.js
// tavernRefresh). The vitals host hears each and names it in its next report (scenes/gsVitalsHost.js), so a game
// server that counts this player's pools credits it by the same rule, where its room is that building and its record
// is owed it (game-server/src/placeUses.js).

/** The services a report may name, by their code. */
export const GS_VIT_PLACES = Object.freeze({ heal: 1, drink: 2, recharge: 3 });
const CODES = /** @type {readonly number[]} */ (Object.freeze(Object.values(GS_VIT_PLACES)));

/** @type {((code: number) => void) | null} */
let heard = null;
/** The one listener (the vitals host's), or none. */
export function setPlaceUseListener(/** @type {((code: number) => void) | null} */ fn) {
  heard = typeof fn === 'function' ? fn : null;
}
/** The page used the service `code`: told to the listener. */
export function placeUsed(/** @type {number} */ code) {
  if (heard && CODES.includes(code)) heard(code);
}
/** Whether `code` names a service a report may carry. */
export const isPlaceCode = (/** @type {unknown} */ code) => CODES.includes(/** @type {number} */ (code));
