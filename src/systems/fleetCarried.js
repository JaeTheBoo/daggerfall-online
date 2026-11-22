// @ts-check
// The ships a character had before the server held its fleet, carried into the server's record once (`yardShips`), each
// marked as from before (`b` 1). The record then fights her and refits her by its acts. It never priced her, so her
// sale and the men aboard her stay the page's, paid as the sea's gain as before: a deed the page wrote itself is worth
// no more gold here than it was. The judge's boot carries them (game-server/src/actVerdict.js), asked by a home that
// holds the fleet and has not carried it yet (server/src/homeFleet.js). Pure.
import { FLEET_SAVE_VENDOR, UPGRADE_LINES, UPGRADE_TIERS } from './fleet.js';
import { HULL_PRICES } from './comeSailAway/comeSailAwayHulls.js';
import { YARD_SHIPS_MOST } from '../net/realm/saveOwners.js';

/** Whether ship `ship` of the record came from before the server held the fleet (her `b`). @param {any} ship */
export const shipFromBefore = (ship) => ship?.b === 1;

/** A ship's number as the fleet writes one: a whole number past 0. @param {unknown} uid */
const shipNumberOk = (uid) => Number.isSafeInteger(uid) && /** @type {number} */ (uid) > 0;
/** A hull the record holds: one of the fleet's hulls. @param {unknown} hull */
const hullOk = (hull) => Number.isInteger(hull) && /** @type {number} */ (hull) >= 0 && /** @type {number} */ (hull) < HULL_PRICES.length;

/** A fleet record's refits as the server's record keeps them: each line's tier, none past the last, the lines at 0 left
 *  out. @param {any} upgrades @returns {Record<string, number> | null} */
function refitsOf(upgrades) {
  /** @type {Record<string, number>} */
  const refits = {};
  for (const line of UPGRADE_LINES) {
    const tier = Math.max(0, Math.min(UPGRADE_TIERS, Number(upgrades?.[line.id]) | 0));
    if (tier > 0) refits[line.id] = tier;
  }
  return Object.keys(refits).length ? refits : null;
}

/**
 * The fleet's ships in save `save` (its `modData` Fleet record) carried into its `yardShips`, in place: each ship the
 * record does not hold yet, at her hull's price, with her refits and her hull's whole crew, marked as from before. A
 * ship the record holds already is left as it is. Answers how many it carried. @param {any} save
 */
export function fleetCarried(save) {
  const fleetShips = save?.modData?.[FLEET_SAVE_VENDOR]?.ships;
  if (!Array.isArray(fleetShips)) return 0;
  const record = Array.isArray(save.yardShips) ? save.yardShips : [];
  const held = new Set(record.map((/** @type {any} */ ship) => ship?.u));
  const carried = [];
  for (const ship of fleetShips) {
    if (record.length + carried.length >= YARD_SHIPS_MOST) break;
    if (!shipNumberOk(ship?.uid) || !hullOk(ship.hull) || held.has(ship.uid)) continue;
    held.add(ship.uid);
    const refits = refitsOf(ship.upgrades);
    carried.push({ u: ship.uid, h: ship.hull, v: HULL_PRICES[ship.hull], ...(refits ? { r: refits } : {}), b: 1 });
  }
  if (carried.length) save.yardShips = [...record, ...carried];
  return carried.length;
}
