// @ts-check
// The sky's clock over one player: this page's own sky for the player who sits here, and the shared sky for a record that
// a game server rolls from, since no page's clock runs there.
import { skyClassicMinutes } from '../net/skyLaw.js';
import { servedRecord } from './ownPowers.js';
import { skyMinutes } from './worldTick.js';

/** The sky's minutes over this player, on the classic calendar. @param {any} entity @returns {number} */
export const skyMinutesOver = (entity) => (servedRecord(entity) ? skyClassicMinutes(Date.now()) : skyMinutes());
