// @ts-check
// What the Music page lists and says: every song the game has (the archive's and the made scores'), the tag sets the
// game plays each one in, and the songs of each of the game's moments. The intro's theme is a recording the film is
// cut to, not a song of the music service, so it is not listed; the player's own songs can still play there.

import { SONG_FILES, songFileToRecordName } from './songFiles.js';
import { MOMENT_SONGS } from './musicMoments.js';
import { gameTagSets } from './musicPlaylists.js';
import { SPECIAL_TAGS, tagsKey } from './musicTags.js';
import { INTRO_MOMENT } from './playerMusicRows.js';
import { REGION_NAMES } from '../../formats/mapsTables.js';

/** @typedef {import('./musicTags.js').MusicTags} MusicTags */

/** SongFiles' sentinel: the name of no song. */
const NO_SONG = 'song_none';
/** The intro's own songs: a recording plays there, not these. */
const UNLISTED = new Set(MOMENT_SONGS[INTRO_MOMENT]);

/** Every song the game has, the archive's in SongFiles' order and then the made scores', each once. */
export const GAME_SONGS = Object.freeze(
  [
    ...new Set([
      ...SONG_FILES.filter((name) => name !== NO_SONG).map(songFileToRecordName),
      ...Object.values(MOMENT_SONGS).flat(),
    ]),
  ].filter((name) => !UNLISTED.has(name)),
);

/** The game's tag sets, General MIDI's and FM's. */
const ALL_GAME_SETS = Object.freeze([...gameTagSets(false), ...gameTagSets(true)]);

/**
 * The tag sets the game plays a song in, each once. A moment's made song has none: its moment plays it.
 * @param {string} song
 * @returns {MusicTags[]}
 */
export function gamePlacesOfSong(song) {
  const places = new Map();
  for (const set of ALL_GAME_SETS) if (set.songs.includes(song)) places.set(tagsKey(set.tags), set.tags);
  return [...places.values()];
}

/**
 * The moments a song is one of the game's own songs for (the court's through its tag set).
 * @param {string} song
 * @returns {string[]}
 */
export const momentsOfSong = (song) => SPECIAL_TAGS.filter((moment) => gameSongsOfMoment(moment).includes(song));

/**
 * The game's own songs for a moment: the court's tag set, or the moment's scores. The intro has none listed.
 * @param {string} moment
 * @returns {readonly string[]}
 */
export function gameSongsOfMoment(moment) {
  if (moment === INTRO_MOMENT) return [];
  const songs = new Set(ALL_GAME_SETS.filter((set) => set.tags.special === moment).flatMap((set) => set.songs));
  for (const song of MOMENT_SONGS[/** @type {keyof typeof MOMENT_SONGS} */ (moment)] ?? []) songs.add(song);
  return [...songs];
}

/**
 * A region the player typed, as the map spells it, or null when no region has that name.
 * @param {string} typed
 * @returns {string | null}
 */
export function regionNamed(typed) {
  const wanted = String(typed ?? '')
    .trim()
    .toLowerCase();
  return REGION_NAMES.find((name) => name.toLowerCase() === wanted) ?? null;
}
