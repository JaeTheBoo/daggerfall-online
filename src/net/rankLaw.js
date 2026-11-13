// @ts-check
// The ranks: two tracks a player climbs for good, activity (hours played) and the market (silver sold to other
// players), each in three tiers. Pure. The account service counts and grants them (server-account/src/ranks.js).

/** The tiers, lowest first; a tier is its index plus one (0 is none). */
export const RANK_TIERS = Object.freeze(['Bronze', 'Silver', 'Gold']);
/** Each tier's colour, 0xRRGGBB: its Discord role's, and its name's in the game. */
export const RANK_TIER_COLOURS = Object.freeze([0xcd7f32, 0xc0c7cf, 0xe6c35a]);

/** The two tracks: their thresholds' defaults and how a board says them. A tier's words are each face's own: the game's
 *  through its text core (ui/playerBadge.js), Discord's beside the bot (server-account/src/ranks.js RANK_TITLES). */
export const RANK_TRACKS = Object.freeze({
  activity: Object.freeze({
    name: 'Activity',
    defaults: Object.freeze([25, 100, 300]),
    unit: 'hours played',
  }),
  market: Object.freeze({
    name: 'Market',
    defaults: Object.freeze([10_000, 100_000, 1_000_000]),
    unit: 'silver sold',
  }),
});
/** @typedef {keyof typeof RANK_TRACKS} RankTrack */
/** The tracks, in the order a board shows them. @type {ReadonlyArray<RankTrack>} */
export const RANK_TRACK_KEYS = Object.freeze(['market', 'activity']);

/**
 * A track's thresholds from its config word ('25,100,300'): three whole numbers, each above the last. Anything else
 * reads as the track's defaults, so a slip in the config never hands out a tier.
 * @param {RankTrack} track @param {unknown} raw @returns {readonly number[]}
 */
export function rankThresholds(track, raw) {
  const nums = String(raw ?? '')
    .split(',')
    .map((part) => Number(part.trim()));
  const ok =
    nums.length === RANK_TIERS.length &&
    nums.every((n, i) => Number.isSafeInteger(n) && n > 0 && (i === 0 || n > nums[i - 1]));
  return ok ? Object.freeze(nums) : RANK_TRACKS[track].defaults;
}

/** The tier `points` has reached: 0 none, 1 to 3 the tiers. @param {number} points @param {readonly number[]} thresholds */
export const rankTierOf = (points, thresholds) => thresholds.filter((line) => points >= line).length;
