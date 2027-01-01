// @ts-check
// What a press that chooses many pieces at once leaves for the player to choose by hand: the pack's batch salvage and the
// Enchanting Station's disenchant both destroy what they take.
import { lostGemLines } from '../specialGems/specialGemWords.js';

/** Whether a piece is a Legendary (an Exalted one with it), or has a gem set in it that would be destroyed with it.
 *  @param {any} item @returns {boolean} */
export const sweepSpares = (item) => item?.rarity === 'legendary' || lostGemLines(item).length > 0;
