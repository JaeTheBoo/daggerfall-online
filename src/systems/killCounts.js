// @ts-check
// Which kills count for the player. A leaf over the enemies' types, so every power that answers a kill asks it.
import { KNIGHT_CITY_WATCH } from '../characters/mobile/mobileTypes.js';

/** Whether a kill never pays: a watchman of a town, or an ally of the player's. @param {any} entity the dead one's */
export const killNeverCounts = (entity) =>
  entity?.mobileType === KNIGHT_CITY_WATCH || entity?.team === 'PlayerAlly' || entity?.mobileTeam === 'PlayerAlly';
