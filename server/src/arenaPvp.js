// @ts-check
// Whether the arena's bouts between players run on this relay: the setting `arenaPvp` (ARENA_PVP). Unset, every bout
// runs. `queue` shuts the hall's matchmaking, rated and casual. `closed` shuts matchmaking and private sessions. The
// ladder against the relay's own fighters and the exhibitions run either way.
import { relayCfgValue } from '../../src/net/relayCfg.js';

/** The setting's values that shut something. */
export const ARENA_PVP_MODES = Object.freeze(['queue', 'closed']);

/** The setting as room `room` holds it: the hub's over the var. @param {any} room */
const modeOf = (room) => relayCfgValue(room?._relayCfg, room?.env, 'arenaPvp');

/** Whether the hall takes nobody into its queue and pairs nobody. @param {any} room */
export const arenaQueueShut = (room) => ARENA_PVP_MODES.includes(/** @type {string} */ (modeOf(room)));

/** Whether no private session is opened or joined. @param {any} room */
export const arenaSessionsShut = (room) => modeOf(room) === 'closed';
