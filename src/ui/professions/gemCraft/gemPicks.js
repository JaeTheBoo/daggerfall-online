// @ts-check
// The gems a player has chosen for the piece on a station's page. Each station keeps its own three places, so a change of
// metal or of piece keeps the gems, and a metal with fewer places leaves the last ones out until there is room again.
import { CHAOS_RESULTS, GEM_RESULTS, gemIdOfKey } from '../../../net/gemCraftLaw.js';
import { gemPlaces, takesGems } from '../../../net/recipeLaw.js';
import { toolAffixesOpen } from '../../../net/newAffixSwitch.js';
import { GEM_GRADES, GEM_IDS, gemId, gemKind } from '../../../systems/loot/gemGrades.js';

/** The places of the piece that holds the most. */
export const PLACES_MOST = 3;
/** The strength whose affixes the cards show first. */
const SHOWN_FIRST = 'strong';

/** A station's gems. `places` holds a gem's key in the Stores for each place, `shown` is the strength the cards list, and
 *  `picking` the place whose gem is being chosen.
 *  @typedef {{ places: (string | null)[], shown: string, picking: number | null }} GemPicks */

/** @returns {GemPicks} */
const freshPicks = () => ({ places: Array(PLACES_MOST).fill(null), shown: SHOWN_FIRST, picking: null });
/** A station's gems, made the first time they are asked for. @param {any} state the station's page state @returns {GemPicks} */
export const gemPicksOf = (state) => (state.gems ??= freshPicks());
/** A fresh visit starts with no gem chosen. @param {any} state */
export const resetGemPicks = (state) => {
  state.gems = freshPicks();
};

/** Whether a recipe's piece has a craft's three affixes for this crafter now: a tool only while tools' affixes are open.
 *  @param {any} recipe */
export const hasCraftAffixes = (recipe) => takesGems(recipe) && (recipe.kind !== 'tool' || toolAffixesOpen());

/**
 * The gems set in a recipe's piece now, by their keys, in the order of their places. None on a station where gem crafting
 * is not open.
 * @param {any} state @param {any} recipe @param {boolean} [isOpen] whether the crafter may set gems
 * @param {number} [rank] the crafter's, which opens a tool's places
 * @returns {string[]}
 */
export function gemsSet(state, recipe, isOpen = true, rank) {
  if (!isOpen || !takesGems(recipe)) return [];
  return /** @type {string[]} */ (gemPicksOf(state).places.slice(0, gemPlaces(recipe, rank)).filter(Boolean));
}

/** Sets a gem in a place, or empties the place. @param {any} state @param {number} place @param {string | null} key */
export function placeGem(state, place, key) {
  const picks = gemPicksOf(state);
  picks.places = picks.places.map((held, index) => (index === place ? key : held));
  picks.picking = null;
}

/** How many of a gem the player can still set in a place: what they hold, less the same gem in the other places.
 *  @param {any} state @param {any} recipe @param {number} place @param {string} key @param {(key: string) => number} held
 *  @param {number} [rank] the crafter's, which opens a tool's places */
export function gemsLeft(state, recipe, place, key, held, rank) {
  const others = gemPicksOf(state)
    .places.slice(0, gemPlaces(recipe, rank))
    .filter((set, index) => index !== place && set === key);
  return Math.max(0, held(key) - others.length);
}

/** A gem's key in the Stores. @param {string} kind @param {string} grade */
export const gemKeyOf = (kind, grade) => `gem:${gemId(kind, grade)}`;
/** The gems by kind and grade, as the picker and the Combine tab lay them out: a row a kind, a column a grade, poorest first. */
export const GEM_TABLE = Object.freeze(
  GEM_IDS.map((kind) => Object.freeze({ kind, keys: Object.freeze(GEM_GRADES.map((grade) => gemKeyOf(kind, grade))) })),
);

/** The kind of the gem a key names, or ''. @param {string | null} key */
export const kindOfKey = (key) => gemKind(gemIdOfKey(key)) ?? '';
/** What the cards can list: the four strengths, and chaos. */
export const SHOWN = GEM_RESULTS;
/** The nine results of a chaos roll, by their ids. */
export const CHAOS_IDS = Object.freeze(CHAOS_RESULTS.map((result) => result.id));
