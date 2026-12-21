// @ts-check
// The playlists the music tags choose, from two layers: the player's own tag sets, then the game's. The game's are
// DFU's playlists, each tagged with where AssignPlaylist plays it, so with nothing of the player's the choice is DFU's.
// The first layer with a matching set answers, and in it the sets of the highest rank play together. A player's set
// outranks every set of the game's: a song tagged Hammerfell plays all over Hammerfell, its taverns and dungeons too,
// until a more exact set of the player's own takes over there.

import { MUSIC_ENV, playlistForEnvironment } from './songManager.js';
import { WEATHER_TAGS, normaliseTags, tagRank, tagsKey, tagsMatch } from './musicTags.js';

/** @typedef {import('./musicTags.js').MusicTags} MusicTags */
/** @typedef {import('./musicTags.js').MusicPlace} MusicPlace */
/** A tag set and the songs it plays, in order (a repeat in DFU's arrays is kept: it weighs that song's pick).
 *  @typedef {{ id: string, tags: MusicTags, songs: readonly string[] }} MusicTagSet */
/** One song of the player's and the tag sets it plays in.
 *  @typedef {{ song: string, tags: readonly unknown[] }} PlayerSongTags */
const OUTDOORS = Object.freeze([MUSIC_ENV.City, MUSIC_ENV.Wilderness]);

/** The answer for a place: the songs to play and the layer they came from.
 *  @typedef {{ playlist: readonly string[], layer: 'player' | 'game' }} PlaceMusic */

/** The kinds of place whose playlist is one list at any hour and in any weather (AssignPlaylist's other arms). */
const ONE_LIST_PLACES = Object.freeze([
  MUSIC_ENV.Castle,
  MUSIC_ENV.DungeonInterior,
  MUSIC_ENV.MagesGuild,
  MUSIC_ENV.FighterTrainers,
  MUSIC_ENV.Palace,
  MUSIC_ENV.Shop,
  MUSIC_ENV.Tavern,
  MUSIC_ENV.TempleGood,
  MUSIC_ENV.TempleNeutral,
  MUSIC_ENV.TempleBad,
  MUSIC_ENV.Interior,
]);

/**
 * The game's tag sets for the General MIDI or the FM songs. Each holds the very array AssignPlaylist answers, so a
 * playlist is the same object DFU's would be. A dungeon's entrance and a graveyard take the night songs at any hour.
 * @param {boolean} fm
 * @returns {readonly MusicTagSet[]}
 */
function buildGameTagSets(fm) {
  /** @type {(id: string, tags: MusicTags, songs: readonly string[]) => MusicTagSet} */
  const set = (id, tags, songs) =>
    Object.freeze({ id: `game:${fm ? 'fm' : 'gm'}:${id}`, tags: Object.freeze(tags), songs });
  return Object.freeze([
    set('court', { special: 'court' }, playlistForEnvironment(MUSIC_ENV.City, { arrested: true, fm })),
    ...WEATHER_TAGS.map((weather) =>
      set(
        `day.${weather}`,
        { type: OUTDOORS, time: ['day'], weather: [weather] },
        playlistForEnvironment(MUSIC_ENV.City, { weather, fm }),
      ),
    ),
    set('night', { type: OUTDOORS, time: ['night'] }, playlistForEnvironment(MUSIC_ENV.City, { night: true, fm })),
    set(
      'nightPlaces',
      { type: [MUSIC_ENV.DungeonExterior, MUSIC_ENV.Graveyard] },
      playlistForEnvironment(MUSIC_ENV.Graveyard, { fm }),
    ),
    ...ONE_LIST_PLACES.map((place) => set(place, { type: [place] }, playlistForEnvironment(place, { fm }))),
  ]);
}

const GAME_TAG_SETS = Object.freeze({ gm: buildGameTagSets(false), fm: buildGameTagSets(true) });

/**
 * The game's own tag sets, as shipped: General MIDI or FM.
 * @param {boolean} [fm]
 * @returns {readonly MusicTagSet[]}
 */
export const gameTagSets = (fm = false) => (fm ? GAME_TAG_SETS.fm : GAME_TAG_SETS.gm);

/** @type {readonly MusicTagSet[]} */
let playerSets = Object.freeze([]);
/** @type {ReadonlySet<string>} */
let withheldSongs = new Set();
/** The game's sets with the withheld songs taken out, built once per change, by FM or not. */
/** @type {Map<boolean, readonly MusicTagSet[]>} */
const gameSetsInPlay = new Map();
/** Playlists merged from several winning sets, by their ids, so a place keeps answering the same array. */
/** @type {Map<string, readonly string[]>} */
const mergedPlaylists = new Map();
/** How many times the player's music has changed: a director asks again when it moves. */
let playerMusicChanges = 0;

/**
 * Put the player's own music in play: each song with the tag sets it plays in, and the game's songs the player took
 * out of their default places. Songs sharing a tag set play together, in the order given.
 * @param {{ songs?: readonly PlayerSongTags[], withheld?: readonly string[] }} [music]
 */
export function setPlayerMusic({ songs = [], withheld = [] } = {}) {
  /** @type {Map<string, { id: string, tags: MusicTags, songs: string[] }>} */
  const byKey = new Map();
  for (const entry of songs) {
    if (typeof entry?.song !== 'string' || !entry.song || !Array.isArray(entry.tags)) continue;
    for (const raw of entry.tags) {
      const tags = normaliseTags(raw);
      if (!tags) continue;
      const key = tagsKey(tags);
      if (!byKey.has(key)) byKey.set(key, { id: `player:${key}`, tags, songs: [] });
      const set = /** @type {{ songs: string[] }} */ (byKey.get(key));
      if (!set.songs.includes(entry.song)) set.songs.push(entry.song);
    }
  }
  playerSets = Object.freeze(
    [...byKey.values()].map((set) => Object.freeze({ ...set, songs: Object.freeze(set.songs) })),
  );
  withheldSongs = new Set(withheld.filter((name) => typeof name === 'string'));
  gameSetsInPlay.clear();
  mergedPlaylists.clear();
  playerMusicChanges += 1;
}

/**
 * A number that moves each time the player's music changes.
 * @returns {number}
 */
export const playerMusicGeneration = () => playerMusicChanges;

/**
 * The player's tag sets in play.
 * @returns {readonly MusicTagSet[]}
 */
export const playerTagSets = () => playerSets;

/**
 * The game's tag sets in play: the shipped ones, less the songs the player withheld. Untouched sets keep DFU's arrays.
 * @param {boolean} fm
 * @returns {readonly MusicTagSet[]}
 */
function gameSetsFor(fm) {
  const cached = gameSetsInPlay.get(fm);
  if (cached) return cached;
  const sets = gameTagSets(fm).map((set) =>
    set.songs.some((song) => withheldSongs.has(song))
      ? Object.freeze({ ...set, songs: Object.freeze(set.songs.filter((song) => !withheldSongs.has(song))) })
      : set,
  );
  gameSetsInPlay.set(fm, Object.freeze(sets));
  return /** @type {readonly MusicTagSet[]} */ (gameSetsInPlay.get(fm));
}

/**
 * The sets of one layer that match a place and share the highest rank among those that do. A set with no songs left
 * matches nothing.
 * @param {readonly MusicTagSet[]} sets
 * @param {MusicPlace} place
 * @returns {MusicTagSet[]}
 */
function bestMatches(sets, place) {
  let bestRank = -1;
  /** @type {MusicTagSet[]} */
  let winners = [];
  for (const set of sets) {
    if (!set.songs.length || !tagsMatch(set.tags, place)) continue;
    const rank = tagRank(set.tags);
    if (rank > bestRank) {
      bestRank = rank;
      winners = [];
    }
    if (rank === bestRank) winners.push(set);
  }
  return winners;
}

/**
 * The playlist of a layer's winning sets: one set's own array, or the sets' songs merged once, without repeats.
 * @param {readonly MusicTagSet[]} winners
 * @returns {readonly string[]}
 */
function playlistOf(winners) {
  if (winners.length === 1) return winners[0].songs;
  const key = winners.map((set) => set.id).join('\n');
  let merged = mergedPlaylists.get(key);
  if (!merged) {
    merged = Object.freeze([...new Set(winners.flatMap((set) => set.songs))]);
    mergedPlaylists.set(key, merged);
  }
  return merged;
}

/**
 * The music for a place: the player's best-matching sets, or else the game's. Null when neither layer has a song
 * there, which only happens when the player has withheld every song of a game set.
 * @param {MusicPlace} place
 * @param {{ fm?: boolean }} [options]
 * @returns {PlaceMusic | null}
 */
export function playlistForPlace(place, { fm = false } = {}) {
  const playerWinners = bestMatches(playerSets, place);
  if (playerWinners.length) return { playlist: playlistOf(playerWinners), layer: 'player' };
  const gameWinners = bestMatches(gameSetsFor(fm), place);
  if (gameWinners.length) return { playlist: playlistOf(gameWinners), layer: 'game' };
  return null;
}
