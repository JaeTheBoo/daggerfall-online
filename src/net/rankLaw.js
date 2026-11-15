// @ts-check
// The ranks: two tracks a player climbs for good, activity (hours played) and the market (silver sold to other
// players), each in three tiers. Pure. The account service counts and grants them (server-account/src/ranks.js).

/** The tiers, lowest first; a tier is its index plus one (0 is none). */
export const RANK_TIERS = Object.freeze(['Bronze', 'Silver', 'Gold']);
/** Each tier's colour, 0xRRGGBB: its Discord role's, and its name's in the game. */
export const RANK_TIER_COLOURS = Object.freeze([0xcd7f32, 0xc0c7cf, 0xe6c35a]);

/** The two tracks: each tier's title and glyph word in the game's vocabulary (net/identityToken.js TITLES, GLYPHS), the
 *  thresholds' defaults and how a board says them. A tier's words are each face's own: the game's through its text core
 *  (ui/playerBadge.js), Discord's beside the bot (server-account/src/ranks.js RANK_TITLES). */
export const RANK_TRACKS = Object.freeze({
  activity: Object.freeze({
    name: 'Activity',
    keys: Object.freeze(['wayfarer', 'pathfinder', 'livinglegend']),
    glyphs: Object.freeze(['compassbronze', 'compasssilver', 'compassgold']),
    defaults: Object.freeze([25, 100, 300]),
    unit: 'hours played',
  }),
  market: Object.freeze({
    name: 'Market',
    keys: Object.freeze(['peddler', 'trader', 'marketmagnate']),
    glyphs: Object.freeze(['coinbronze', 'coinsilver', 'coingold']),
    defaults: Object.freeze([250_000, 2_500_000, 25_000_000]),
    unit: 'silver sold',
  }),
});
/** @typedef {keyof typeof RANK_TRACKS} RankTrack */
/** The tracks, in the order a board shows them. @type {ReadonlyArray<RankTrack>} */
export const RANK_TRACK_KEYS = Object.freeze(['market', 'activity']);
/** Each track's tier titles as Discord says them: the tier roles' names, and the words of the posts and the board. The
 *  server speaks English; the game words its titles itself (ui/playerBadge.js TITLE_TEXT). */
export const RANK_TITLES = Object.freeze({
  activity: Object.freeze(['Wayfarer', 'Pathfinder', 'Living Legend']),
  market: Object.freeze(['Peddler', 'Trader', 'Market Magnate']),
});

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

/** Every rank title and glyph word, the vocabulary's. */
export const RANK_TITLE_KEYS = Object.freeze(RANK_TRACK_KEYS.flatMap((track) => RANK_TRACKS[track].keys));
export const RANK_GLYPH_KEYS = Object.freeze(RANK_TRACK_KEYS.flatMap((track) => RANK_TRACKS[track].glyphs));

/**
 * The tiers an account holds, read off its row's `rank_tiers` word: each track's first letter and its tier ('a2 m1').
 * A track missing, or a word that is not one, reads as no tier.
 * @param {unknown} word @returns {Record<RankTrack, number>}
 */
export function rankTiersOf(word) {
  const out = { activity: 0, market: 0 };
  for (const part of String(word ?? '').split(' ')) {
    const track = RANK_TRACK_KEYS.find((key) => key[0] === part[0]);
    const tier = Number(part.slice(1));
    if (track && part.length === 2 && tier >= 1 && tier <= RANK_TIERS.length) out[track] = tier;
  }
  return out;
}
/** The rank titles an account holds: every tier's on a track up to the one reached, so a Gold player may still wear
 *  Bronze's. @param {unknown} word */
export const rankTitlesHeld = (word) => {
  const tiers = rankTiersOf(word);
  return RANK_TRACK_KEYS.flatMap((track) => RANK_TRACKS[track].keys.slice(0, tiers[track]));
};
/** The rank glyphs true of an account: each track's highest tier's alone. @param {unknown} word */
export const rankGlyphsHeld = (word) => {
  const tiers = rankTiersOf(word);
  return RANK_TRACK_KEYS.filter((track) => tiers[track] > 0).map((track) => RANK_TRACKS[track].glyphs[tiers[track] - 1]);
};
/** A worn title's rank tier, 1 to 3, or 0 for a title that is not a rank's: what paints the wearer's name. */
export const rankTierOfTitle = (/** @type {unknown} */ key) => {
  for (const track of RANK_TRACK_KEYS) {
    const at = RANK_TRACKS[track].keys.indexOf(/** @type {string} */ (key));
    if (at >= 0) return at + 1;
  }
  return 0;
};
