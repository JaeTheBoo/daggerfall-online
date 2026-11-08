// @ts-check
// The songbook: the songs a character can perform, each with the UTC day its sheet was read. Every bard knows the
// starter song before any sheet. Kept in the save's per-mod slot, as the music box's tunes are (musicBox.js).
import { registerModSaveData } from '../modSaveData.js';
import { SONGS, STARTER_SONG, songIndexOf } from './songScores.js';

export const SONGBOOK_VENDOR = 'songbook';

const fresh = () => ({ songs: /** @type {Record<string, number>} */ ({}) });
let book = fresh();

/** A save's record read: songs the table knows, each with a whole UTC day. A row out of its law is dropped. */
export function readSongbook(/** @type {any} */ rec) {
  const out = fresh();
  const songs = rec?.songs;
  if (songs && typeof songs === 'object' && !Array.isArray(songs)) {
    for (const [k, day] of Object.entries(songs)) {
      if (songIndexOf(k) >= 0 && k !== STARTER_SONG && Number.isSafeInteger(day) && day >= 0) out.songs[k] = day;
    }
  }
  return out;
}

/** Whether the character can perform the song `key`. */
export const knowsSong = (/** @type {string} */ key) => key === STARTER_SONG || Object.hasOwn(book.songs, key);

/** The song `key` learned on UTC day `day`. Whether it was new. */
export function learnSong(/** @type {string} */ key, /** @type {number} */ day) {
  if (songIndexOf(key) < 0 || knowsSong(key)) return false;
  book.songs[key] = Number.isSafeInteger(day) && day >= 0 ? day : 0;
  return true;
}

/** The songs known, in the table's order. */
export const songsKnown = () => SONGS.filter((song) => knowsSong(song.key));
/** The day each found song was learned, `{ key: day }` - a copy. The starter song has none. */
export const songsLearned = () => ({ ...book.songs });
/** How many of the table are known. */
export const songCount = () => ({ held: songsKnown().length, total: SONGS.length });

export const _resetSongbookForTests = (/** @type {any} */ rec = null) => {
  book = readSongbook(rec);
};

registerModSaveData(SONGBOOK_VENDOR, {
  newSaveData: () => fresh(),
  getSaveData: () => readSongbook(book),
  restoreSaveData: (rec) => {
    book = readSongbook(rec);
  },
});
