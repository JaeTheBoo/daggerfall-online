// @ts-check
// Mining's four perks: two to choose from at rank 50 and two at rank 100, one of each pair for ore and one for gems. Both
// ends read them, for a Prospector's page stands veins that another miner's does not, and the account service must count
// them alike. Pure, with no imports.

/** The perks' ids. They are older than the perks' names: the tracks that hold a choice keep it by its id. */
export const ORE_PROSPECTOR = 'deep-delver';
export const GEM_PROSPECTOR = 'prospector';
export const ORE_SURVEYOR = 'stonebreaker';
export const GEM_SURVEYOR = 'motherlode-sense';

/** How many times as many veins of a Prospector's kind stand, on the land and in dungeons. */
export const PROSPECTOR_VEINS = 2;
/** What a Gem Surveyor adds to the odds of a Flawless or a Perfect gem: 1 is as much again. */
const SURVEYOR_BEST_GEMS = 1;

/** @typedef {object} MinerPerks what a miner's choices give
 * @property {boolean} moreOre twice as many ore veins stand (PROSPECTOR_VEINS)
 * @property {boolean} moreGems twice as many gem veins stand
 * @property {boolean} rareOres a surface vein is a rare ore more often, by the regional tables' own raise
 * @property {number} bestGemShare what is added to the odds of the two best grades of a mined gem
 */

/** What the choices `specs` of a Mining track give its miner. @param {Record<number, string | null> | null | undefined} specs by rank
 *  @returns {MinerPerks} */
export const minerPerks = (specs) => ({
  moreOre: specs?.[50] === ORE_PROSPECTOR,
  moreGems: specs?.[50] === GEM_PROSPECTOR,
  rareOres: specs?.[100] === ORE_SURVEYOR,
  bestGemShare: specs?.[100] === GEM_SURVEYOR ? SURVEYOR_BEST_GEMS : 0,
});
