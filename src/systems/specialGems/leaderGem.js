// @ts-check
// The Unknown Gem that a fallen elite or champion may hold. The game server alone rolls one, with a body's own dice and
// after every other draw of it, so no older draw moves: the account service writes the gem's record from the server's
// signed word of who took it, and a gem that a page rolled would have none.
import { UNKNOWN_GEM_TYPES } from '../../net/gemVeins.js';
import { mintUnknownGem } from '../gems.js';
import { idFromRolls } from '../loot/grantUid.js';

/** The chance that an elite or a champion holds one, at every level. No Luck and no Magic Find changes it. */
export const LEADER_GEM_CHANCE = 0.01;

/** An Unknown Gem for a leader's body, every type as likely as the next, or null. @param {() => number} rolls */
export function leaderGem(rolls) {
  if (rolls() >= LEADER_GEM_CHANCE) return null;
  const type = UNKNOWN_GEM_TYPES[Math.floor(rolls() * UNKNOWN_GEM_TYPES.length)];
  return mintUnknownGem(type, idFromRolls(rolls));
}
