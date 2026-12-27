// @ts-check
// The player's own songs where they play: a song file the player added, a file in place of one of the game's songs,
// and the songs the player tagged for one of the game's moments. The music store registers them; the music service
// asks here before it plays a song, and loads a file only when it plays. This module imports nothing, so the music
// service reads it without reaching the store or the scores.

/** Loads a stored song file's bytes by its store key.
 *  @typedef {(storeKey: string) => Promise<ArrayBuffer | Uint8Array | null>} SongLoader */

/** @type {Map<string, string>} a song's name (the player's own, or a game song they replaced) -> its file's key */
let songFiles = new Map();
/** @type {Map<string, readonly string[]>} a moment's special tag -> the songs the player tagged for it */
let momentSongs = new Map();
/** @type {Map<string, { moment: string, index: number }>} a moment's own song -> its moment and place in the list */
let momentOfSong = new Map();
/** @type {SongLoader | null} */
let loadSong = null;
/** @type {Set<() => void>} */
const changeListeners = new Set();

/**
 * Hear each time the player's songs are registered again, so a song sounding can follow a change at once.
 * @param {() => void} listener
 * @returns {() => void}  stops listening
 */
export function onPlayerSongsChange(listener) {
  changeListeners.add(listener);
  return () => changeListeners.delete(listener);
}

/**
 * Register the player's songs, and tell the listeners.
 * @param {{ files?: Map<string, string>, moments?: Map<string, readonly string[]>, load?: SongLoader | null }} [songs]
 */
export function setPlayerSongs({ files = new Map(), moments = new Map(), load = null } = {}) {
  songFiles = new Map(files);
  momentSongs = new Map(moments);
  loadSong = typeof load === 'function' ? load : null;
  for (const listener of [...changeListeners]) listener();
}

/**
 * Register the moments' own songs, so a song the player tagged for a moment can stand in for them.
 * @param {Readonly<Record<string, readonly string[]>>} songsByMoment
 */
export function setMomentSongs(songsByMoment) {
  momentOfSong = new Map();
  for (const [moment, songs] of Object.entries(songsByMoment))
    songs.forEach((song, index) => momentOfSong.set(song, { moment, index }));
}

/**
 * Does this song play from a file of the player's?
 * @param {string} name
 * @returns {boolean}
 */
export const hasPlayerSong = (name) => songFiles.has(name);

/**
 * The stored file a song plays from, by its store key, or null when it plays the game's own.
 * @param {string} name
 * @returns {string | null}
 */
export const playerSongFileOf = (name) => songFiles.get(name) ?? null;

/**
 * The song to play when a moment asks for one of its own: the player's song for the moment at the same place in
 * their list (going round it), or the song asked for.
 * @param {string} name
 * @returns {string}
 */
export function playerSongInstead(name) {
  const own = momentOfSong.get(name);
  const songs = own ? momentSongs.get(own.moment) : null;
  return songs?.length ? songs[own.index % songs.length] : name;
}

/**
 * A player's song file's bytes, or null. Never throws: a file that will not load leaves the game's song to play.
 * @param {string} name
 * @returns {Promise<ArrayBuffer | Uint8Array | null>}
 */
export async function playerSongBytes(name) {
  const key = songFiles.get(name);
  if (!key || !loadSong) return null;
  try {
    const bytes = await loadSong(key);
    return bytes && bytes.byteLength > 0 ? bytes : null;
  } catch (e) {
    console.warn(`[music] your song ${name} would not load:`, e?.message ?? e);
    return null;
  }
}
