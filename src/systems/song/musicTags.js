// @ts-check
// Where a song plays, said as tags. A tag set names a list of values at some levels of a ladder and leaves the rest
// open; it matches a place when each level it names holds one of the place's values there. Among matching sets the
// one naming the highest level wins, then the next level down: one bit per level, so the larger rank wins and
// Hammerfell/Mountain/Dungeon/Daedra/Combat outranks Combat alone, which outranks Hammerfell/Mountain/Dungeon/Daedra.
// A special tag is one of the game's own moments (the court, a helm at sea): its sets play only in that moment.

import { MUSIC_ENVIRONMENTS, outdoorPlaylist } from './songManager.js';
import { CLIMATES, REGION_NAMES } from '../../formats/mapsTables.js';

/** The ladder's levels, lowest precedence first: naming a level outranks naming any number of levels below it. */
export const MUSIC_TAG_LEVELS = Object.freeze(
  /** @type {const} */ (['weather', 'time', 'region', 'climate', 'type', 'enemies', 'mode', 'location']),
);

/** @typedef {typeof MUSIC_TAG_LEVELS[number]} TagLevel */
/** A tag set: the values each named level accepts, and the special moment it belongs to, if any.
 *  @typedef {{ special?: string } & Partial<Record<TagLevel, readonly string[]>>} MusicTags */
/** A place as the music reads it: at each level a value, a list (a region and its province, a town and a building in it)
 *  or nothing.
 *  @typedef {{ special?: string | null } & Partial<Record<TagLevel, string | readonly string[] | null>>} MusicPlace */

/** The skies a weather tag names: DFU's five outdoor weather playlists. */
export const WEATHER_TAGS = Object.freeze(['sunny', 'cloudy', 'overcast', 'rain', 'snow']);

/** The two halves of the day (DFU's night playlist against the weather's). */
export const TIME_TAGS = Object.freeze(['day', 'night']);

/** The climates of the world map (MapsFile's climate values), each named as its key reads in camel case. */
export const CLIMATE_TAGS = Object.freeze(Object.keys(CLIMATES).map((name) => name[0].toLowerCase() + name.slice(1)));

/** The kinds of place: DFU's PlayerMusicEnvironment, by the names songManager.js gives it. */
export const TYPE_TAGS = MUSIC_ENVIRONMENTS;

/** The families a dungeon's main foes belong to. */
export const ENEMY_TAGS = Object.freeze(['undead', 'daedra', 'humans', 'orcs', 'beasts', 'monsters']);

/** Fighting, or anything else. */
export const MODE_TAGS = Object.freeze(['exploration', 'combat']);

/** The game's own moments with music of their own: arrested, the classic title screen, the main menu and the made scores. */
export const SPECIAL_TAGS = Object.freeze(['court', 'title', 'intro', 'oblivionGate', 'hour', 'arena', 'sea', 'spire']);

/** The values each level with a fixed list accepts. A region is named as REGION_NAMES spells it; past the Bay a
 *  province's region carries the province's name, so one name covers both. The location level takes typed names. */
const LEVEL_VALUES = Object.freeze({
  weather: WEATHER_TAGS,
  time: TIME_TAGS,
  region: REGION_NAMES,
  climate: CLIMATE_TAGS,
  type: TYPE_TAGS,
  enemies: ENEMY_TAGS,
  mode: MODE_TAGS,
});

/** The longest place name a location tag keeps: longer than any town or building name the game gives. */
export const LOCATION_NAME_MAX_LENGTH = 64;

/** The most place names one tag set's location level keeps. */
export const LOCATION_NAMES_MAX = 8;

/**
 * A tag set's rank: a bit for each level it names, a higher level's bit above all the lower ones together.
 * @param {MusicTags} tags
 * @returns {number}
 */
export function tagRank(tags) {
  let rank = 0;
  MUSIC_TAG_LEVELS.forEach((level, index) => {
    if (tags[level]?.length) rank += 2 ** index;
  });
  return rank;
}

/**
 * A place name reduced to what a match compares: its letters, trimmed and in lower case.
 * @param {unknown} name
 * @returns {string}
 */
export const locationKey = (name) =>
  String(name ?? '')
    .trim()
    .toLowerCase();

/**
 * The values a place holds at one level, as a list.
 * @param {MusicPlace} place
 * @param {TagLevel} level
 * @returns {readonly string[]}
 */
function placeValuesAt(place, level) {
  const value = place[level];
  if (value === null || value === undefined) return [];
  return typeof value === 'string' ? [value] : value;
}

/**
 * Does a tag set match a place? Its special moment must be the place's (none matches none), and each level it names
 * must hold one of the place's values there. A location matches by name, whatever its case or spacing.
 * @param {MusicTags} tags
 * @param {MusicPlace} place
 * @returns {boolean}
 */
export function tagsMatch(tags, place) {
  if ((tags.special ?? null) !== (place.special ?? null)) return false;
  for (const level of MUSIC_TAG_LEVELS) {
    const accepted = tags[level];
    if (!accepted?.length) continue;
    const values = placeValuesAt(place, level);
    const matches =
      level === 'location'
        ? values.some((value) => accepted.some((name) => locationKey(name) === locationKey(value)))
        : values.some((value) => accepted.includes(value));
    if (!matches) return false;
  }
  return true;
}

/**
 * Typed place names, cleaned: trimmed, cut to length, empty and repeated names dropped, at most LOCATION_NAMES_MAX.
 * @param {readonly unknown[]} names
 * @returns {string[]}
 */
function cleanLocationNames(names) {
  const kept = new Map();
  for (const name of names) {
    if (typeof name !== 'string') continue;
    const trimmed = name.trim().slice(0, LOCATION_NAME_MAX_LENGTH).trim();
    if (trimmed && !kept.has(locationKey(trimmed))) kept.set(locationKey(trimmed), trimmed);
  }
  return [...kept.values()].slice(0, LOCATION_NAMES_MAX);
}

/**
 * A tag set read from storage or a form, kept to known levels and values with no repeats. A set that names nothing
 * would take over every place, so it answers null: a song with no tags is simply not placed.
 * @param {unknown} raw
 * @returns {MusicTags | null}
 */
export function normaliseTags(raw) {
  if (!raw || typeof raw !== 'object') return null;
  const source = /** @type {Record<string, unknown>} */ (raw);
  /** @type {Record<string, unknown>} */
  const tags = {};
  if (typeof source.special === 'string' && SPECIAL_TAGS.includes(source.special)) tags.special = source.special;
  for (const level of MUSIC_TAG_LEVELS) {
    const listed = Array.isArray(source[level]) ? /** @type {unknown[]} */ (source[level]) : [];
    const values =
      level === 'location'
        ? cleanLocationNames(listed)
        : [...new Set(listed.filter((value) => typeof value === 'string' && LEVEL_VALUES[level].includes(value)))];
    if (values.length) tags[level] = Object.freeze(values);
  }
  return Object.keys(tags).length ? /** @type {MusicTags} */ (Object.freeze(tags)) : null;
}

/**
 * One text for every tag set that matches the same places: its special moment and each level's values, sorted.
 * @param {MusicTags} tags
 * @returns {string}
 */
export function tagsKey(tags) {
  const levels = MUSIC_TAG_LEVELS.map((level) =>
    [...(tags[level] ?? [])].map((value) => (level === 'location' ? locationKey(value) : value)).sort(),
  );
  return JSON.stringify([tags.special ?? '', ...levels]);
}

/**
 * The weather tag for the sky's word, folded as DFU folds it (fog and ashfall are overcast, thunder is rain, an
 * unknown sky is sunny). Read off the playlist outdoorPlaylist gives each word, so the folding has one home.
 * @param {unknown} weather
 * @returns {string}
 */
export function weatherTag(weather) {
  const playlist = outdoorPlaylist({ weather: String(weather ?? 'sunny') });
  return WEATHER_TAGS.find((tag) => outdoorPlaylist({ weather: tag }) === playlist) ?? 'sunny';
}
