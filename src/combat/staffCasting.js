// A staff in hand is the mage's tool: its damage spells cost a quarter less magicka (and land up to spellPower.js
// PVE_CAST_STAFF_PER_SKILL at a foe, pvpSpellCrit.js PVP_CAST_STAFF_PER_SKILL at a player), so a caster's pool lasts a
// fight beside the weapons. Online alone; offline keeps Daggerfall's price.
import { registerSpellCostMod } from '../systems/spellcost.js';
import { isDamageHealthEffect } from '../systems/spellcast.js';
import { isOnlinePage } from '../systems/online/onlineLane.js';
import { staffInHand } from '../systems/spell/spellPower.js';

/** The share of a damage spell's cost a staff in hand takes off. */
export const STAFF_CAST_COST_CUT = 0.25;

/** The cost door: a damage spell, online, cast with a staff in hand (the PvP bar's Damage too). */
export function staffCastCost(entity, cost, spell, { online = isOnlinePage() } = {}) {
  if (!online || !staffInHand(entity) || !spell?.effects?.some(isDamageHealthEffect)) return cost;
  return cost * (1 - STAFF_CAST_COST_CUT);
}

export const STAFF_CAST_MOD = 'staff-cast';
registerSpellCostMod(STAFF_CAST_MOD, staffCastCost);
