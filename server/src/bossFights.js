// @ts-check
// The big fights whose blows the game server rolls under BOSS_BLOWS (bossDoor.js), as the room wires them: each
// fight's frame asked by its own module, and the body counts its beat moved told by the fight's word.
import { gateBlowAsked, gateBodiesTold, gateBlowsSaid } from './gateBlows.js';
import { sdBlowAsked, sdBodiesTold, sdRaised } from './sdBlows.js';
import { dragonBodiesTold } from './dragonBlows.js';
import { ktBlowAsked, ktBodiesTold } from './ketchBlows.js';
import { siegeNpcStruck } from './siegeBlows.js';
import { serpentHitHeard } from './serpentBlows.js';
import { egBlowHeard } from './egBlows.js';
import { BOSS_REV_PATH, bossRevInternal } from './bossRev.js';

export { gateBlowAsked, gateBlowsSaid, sdBlowAsked, ktBlowAsked, sdRaised, siegeNpcStruck, serpentHitHeard, egBlowHeard, BOSS_REV_PATH, bossRevInternal };

/** What a fighter's welcome says of the mode (gateBlowsSaid), for any fight. */
export const bossBlowsSaid = gateBlowsSaid;

/** The counts a beat moved, by the fight's word `t`, told to the game server's where it rolls that fight. */
const TOLD = Object.freeze({ gate: gateBodiesTold, sd: sdBodiesTold, dragon: dragonBodiesTold, kt: ktBodiesTold });

/** Under `server`, the body counts of fight `f` (word `t`) told after its beat judged them. @param {any} room
 *  @param {string} t @param {any} f @param {number} now */
export async function bossCountsTold(room, t, f, now) {
  const told = Object.hasOwn(TOLD, t) ? TOLD[/** @type {'gate' | 'sd' | 'dragon' | 'kt'} */ (t)] : null;
  if (told) await told(room, f, now);
}
