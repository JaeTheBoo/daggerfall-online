// @ts-check
// The items a page uses that give its pools at once: a tonic (rest/restItems.js useTonic), a candle's kneel (meditate)
// and a forage food (foraging/foragingInstall.js eatForagingFood). The vitals host hears each and names it in its next
// report (scenes/gsVitalsHost.js), so a game server that counts this player's pools credits the item by the same rule
// while the record holds it (game-server/src/seatVitals.js).
import { REST_ITEM } from '../systems/rest/restItemRows.js';
import { FOODS } from '../systems/foraging/foragingLaw.js';

/** The templates a report may name as used, each of the 'UselessItems2' group. */
export const GS_VIT_ITEMS = Object.freeze([REST_ITEM.Tonic, REST_ITEM.Candle, ...Object.keys(FOODS).map(Number)]);

/** @type {((templateIndex: number) => void) | null} */
let heard = null;
/** The one listener (the vitals host's), or none. */
export function setItemUseListener(/** @type {((templateIndex: number) => void) | null} */ fn) {
  heard = typeof fn === 'function' ? fn : null;
}
/** The page used `item`: a template the reports name is told to the listener. */
export function itemUsed(/** @type {any} */ item) {
  if (heard && GS_VIT_ITEMS.includes(item?.templateIndex)) heard(item.templateIndex);
}
