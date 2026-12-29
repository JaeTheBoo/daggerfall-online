// @ts-check
// What a player's worn Ruthless affixes (systems/loot/damageAffixes.js) add to a critical strike's own damage: per cents
// beside the critical's, never a share of the whole. The page and the game server roll a blow through the same formula,
// so both read these, and so does the Stats page. Nothing at a player.
import { entityMight } from '../systems/entityMods.js';

/** The share of the blow, of 1, that Ruthless adds to a critical strike on `target`. @param {any} attacker @param {any} [target] */
export const ruthlessShare = (attacker, target = null) =>
  target?.isPlayer ? 0 : entityMight(attacker, 'ruthless') / 100;

/**
 * A critical strike of `damage` under a rule whose critical strikes only hit more often: Ruthless alone adds to it.
 * @param {any} attacker @param {any} target @param {number} damage @returns {number}
 */
export function ruthlessBlow(attacker, target, damage) {
  const share = damage > 0 ? ruthlessShare(attacker, target) : 0;
  return share > 0 ? Math.round(damage * (1 + share)) : damage;
}
