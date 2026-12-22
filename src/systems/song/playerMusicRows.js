// @ts-check
// Where the player's music is kept in this browser: the database, its rows' keys and the store every reader shares.
// The Music page writes through playerMusicStore.js. The main menu reads its song here, before the rest of the music
// has loaded, so this module imports nothing but the store.

import { browserKeyedStore } from '../keyedBrowserStore.js';

/** The database the player's music is kept in. */
export const PLAYER_MUSIC_DB = 'dfo-player-music';
/** What every song the player added is named with before its id, so its name never meets an archive song's. */
export const OWN_SONG_PREFIX = 'own:';
/** The key of a song file's row: this, then the song's name. */
export const SONG_ROW_PREFIX = 'song:';
/** The key of the one row that holds the tags and the withheld songs. */
export const CHOICES_ROW = 'choices';
/** The main menu's special tag (musicTags.js SPECIAL_TAGS): a song tagged with it plays in the main theme's place. */
export const INTRO_MOMENT = 'intro';

/** @typedef {import('../keyedBrowserStore.js').KeyedStore} KeyedStore */

/** @type {KeyedStore | null} */
let storeInUse = null;

/**
 * The store, opened on first use.
 * @returns {KeyedStore}
 */
export const keptMusicStore = () =>
  (storeInUse ??= browserKeyedStore({ database: PLAYER_MUSIC_DB, store: 'music', label: 'music' }));

/**
 * The tests' seam: a store of their own, or null to go back to this browser's.
 * @param {KeyedStore | null} keyed
 */
export function usePlayerMusicStore(keyed) {
  storeInUse = keyed ?? null;
}

/**
 * The file of the first song of the player's own tagged for the main menu, or null. Never throws: the menu plays the
 * main theme when nothing loads.
 * @returns {Promise<ArrayBuffer | null>}
 */
export async function introSongFile() {
  try {
    const choices = (await keptMusicStore().get(CHOICES_ROW)) ?? {};
    for (const [song, tagSets] of Object.entries(choices.tags ?? {})) {
      if (!Array.isArray(tagSets) || !tagSets.some((tags) => tags?.special === INTRO_MOMENT)) continue;
      // only a song the player added has a row of its own: a game song tagged for the main menu has no file to play
      const row = await keptMusicStore().get(SONG_ROW_PREFIX + song);
      if (row?.blob) return await row.blob.arrayBuffer();
    }
  } catch (e) {
    console.warn('[music] your main menu song could not be read:', e?.message ?? e);
  }
  return null;
}

/**
 * A fetch for the main theme that answers the player's main menu song when they tagged one, and asks `fetcher` when
 * they did not.
 * @param {(url: string, init?: object) => Promise<Response>} fetcher
 * @returns {(url: string, init?: object) => Promise<Response>}
 */
export const withIntroSong = (fetcher) => async (url, init) => {
  const own = await introSongFile();
  return own ? new Response(own) : fetcher(url, init);
};
