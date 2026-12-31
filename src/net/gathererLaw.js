// @ts-check
// The Gatherer affix at a harvest: the chance of one more of the material an act took. The page says in the act's report
// what its player's clothing gives, and the account service holds that to the affix's own most. The tool's part comes from
// the word its home signed (toolGifts.js). The service rolls its own die.
import { GATHERER_MOST } from '../systems/loot/supportRules.js';

/** The most that clothing and a tool give together, in per cent. */
export const GATHERER_TOTAL_MOST = 40;

/** The chance, from 0 to 1, that an act gives one more material.
 *  @param {any} act its report @param {number} [tool] the equipped tool's part, in per cent @returns {number} */
export function gathererChance(act, tool = 0) {
  const worn = Number.isFinite(act?.gatherer) ? Math.max(0, Math.min(GATHERER_MOST, act.gatherer)) : 0;
  return Math.min(GATHERER_TOTAL_MOST, worn + tool) / 100;
}
