// @ts-check
// The Gatherer affix at a harvest: the chance of one more of the material an act took. The page says in the act's report
// what its player wears, and the account service holds that to the affix's own most and rolls its own die.
import { GATHERER_MOST } from '../systems/loot/supportRules.js';

/** The chance, from 0 to 1, that an act's report gives one more material. @param {any} act @returns {number} */
export const gathererChance = (act) =>
  Number.isFinite(act?.gatherer) ? Math.max(0, Math.min(GATHERER_MOST, act.gatherer)) / 100 : 0;
