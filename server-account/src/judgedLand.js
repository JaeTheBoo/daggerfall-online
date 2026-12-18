// @ts-check
// The account service's questions to the game server's judge about the land (src/net/realm/landLaw.js): the climates
// a region stands on, for its Court writs, and a UTC day's Motherlode sites, for the clock. The land does not change
// while the realm runs, so each isolate keeps every region's answer. A service with no judge bound, or a judge that
// does not answer in time, gets null: the region's writs and the day's Motherlodes wait for a later ask.
import { askJudge } from './judgeAsk.js';
import { JUDGE_WAIT_MS } from '../../src/net/realm/actKinds.js';
import { landRequest, landAnswerOf, lodeSitesRequest, lodeSitesAnswerOf } from '../../src/net/realm/landLaw.js';

/** @typedef {import('../../src/net/realm/landLaw.js').LodeSite} LodeSite */

/** How long a land ask waits, milliseconds: as long as an act may wait for a free thread, and a second for the
 *  thread's first read of the land besides. */
const LAND_WAIT_MS = JUDGE_WAIT_MS + 1_000;

/** Each region's climates as this isolate was told them. @type {Map<number, number[]>} */
const keptLand = new Map();

/**
 * The climates region `region` stands on, in rising order (none for a region with no land), or null when no judge is
 * bound, it does not answer in time, or it cannot read the land.
 * @param {any} env
 * @param {number} region
 * @returns {Promise<number[] | null>}
 */
export async function judgedLand(env, region) {
  const kept = keptLand.get(region);
  if (kept) return kept;
  const climates = landAnswerOf(await askJudge(env, landRequest(region), LAND_WAIT_MS));
  if (climates) keptLand.set(region, climates);
  return climates;
}

/**
 * UTC day `day`'s Motherlode sites as the judge picks them over its land, or null when no judge is bound, it does not
 * answer in time, or it cannot read the land.
 * @param {any} env
 * @param {number} day
 * @returns {Promise<LodeSite[] | null>}
 */
export const judgedLodeSites = async (env, day) =>
  lodeSitesAnswerOf(await askJudge(env, lodeSitesRequest(day), LAND_WAIT_MS));

/** Empties this isolate's kept land, for a test that binds a different judge. */
export function forgetJudgedLand() {
  keptLand.clear();
}
