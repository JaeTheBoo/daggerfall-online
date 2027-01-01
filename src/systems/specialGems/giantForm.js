// @ts-check
// Giant Form while it lasts, one answer for the damage, the reach and the ground a giant keeps under a heavy blow. How
// big a giant is drawn is giantSize.js's. The page and the game server each ask it of the state their own end keeps (gemState.js).
import { GEM_EFFECTS } from './effectNumbers.js';
import { gemNow } from './foeHolds.js';
import { gemStateOf } from './gemState.js';
import { workingEffects } from './workingGems.js';

const { damage, reach } = GEM_EFFECTS.giantForm;

/** Whether a player is a giant now. @param {any} entity */
export const isGiant = (entity) =>
  !!entity && gemNow() < gemStateOf(entity).giant.until && workingEffects(entity).has('giantForm');

/** How many times its damage a player's attack does for it. @param {any} entity */
export const giantTimes = (entity) => (isGiant(entity) ? 1 + damage / 100 : 1);
/** How much farther a player's weapon swing reaches for it, in metres. @param {any} entity */
export const giantReach = (entity) => (isGiant(entity) ? reach : 0);
