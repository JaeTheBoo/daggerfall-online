// @ts-check
// The two special gems that move their wearer's own body: Wayfinder's pace away from a fight, and Sky Step's jump in
// mid-air. Both ride the entity's modifiers (entityMods.js), so the motor, the page's pace and the game server's law all
// read the same numbers. They rest where the affixes that move a body rest: in a fight with a player, and in an Elite
// Gate, whose jumps are proven for the game's own fastest body.
import { playerInPvpFight } from '../../combat/pvpPotions.js';
import { registerEntityFold } from '../entityMods.js';
import { spireRoomNow } from '../sigil/sigilSetPowers.js';
import { GEM_EFFECTS } from './effectNumbers.js';
import { gemNow } from './foeHolds.js';
import { gemStateOf } from './gemState.js';
import { workingEffects } from './workingGems.js';

/** How many times more a body jumps in mid-air by Sky Step. */
const SKY_JUMPS = 1;

/** Whether the player hit no enemy, and no enemy hit them, for as long as Wayfinder asks. @param {any} entity */
export const isRoaming = (entity) => gemNow() - gemStateOf(entity).foughtAt >= GEM_EFFECTS.wayfinder.after;

/** What the gems that move a body add to its wearer's modifiers, or null. @param {any} entity */
export function bodyGemsFold(entity) {
  if (playerInPvpFight() || spireRoomNow() != null) return null;
  const effects = workingEffects(entity);
  return {
    roamMore: effects.has('wayfinder') ? GEM_EFFECTS.wayfinder.speed : 0,
    airJumps: effects.has('skyStep') ? SKY_JUMPS : 0,
  };
}

registerEntityFold('specialGems', bodyGemsFold);
