// @ts-check
// The player's own music, kept in this browser and never sent anywhere: the song files they added, the tag sets they
// gave any song, and the game's songs they took out of play. Every change is put in play at once: the tag sets through
// musicPlaylists.js, the files and the moments' songs through playerSongs.js.

import { browserKeyedStore } from '../keyedBrowserStore.js';
import { MUSIC_EXTENSIONS } from '../musicReplacement.js';
import { normaliseTags, tagsKey } from './musicTags.js';
import { playerTagSets, setPlayerMusic } from './musicPlaylists.js';
import { MOMENT_SONGS } from './musicMoments.js';
import { setMomentSongs, setPlayerSongs } from './playerSongs.js';

/** The database the player's music is kept in. */
export const PLAYER_MUSIC_DB = 'dfo-player-music';
/** What every song the player added is named with before its id, so its name never meets an archive song's. */
export const OWN_SONG_PREFIX = 'own:';
/** The largest song file kept: a long track at a high rate, small enough to decode whole. */
export const OWN_SONG_MAX_BYTES = 64 * 1024 * 1024;
/** The longest title a song keeps. */
export const OWN_SONG_TITLE_MAX = 80;
/** The most tag sets one song keeps. */
export const SONG_TAG_SETS_MAX = 12;

/** The key of a song file's row: this, then the song's name. */
const SONG_ROW_PREFIX = 'song:';
/** The key of the one row that holds the tags and the withheld songs. */
const CHOICES_ROW = 'choices';

/** @typedef {import('./musicTags.js').MusicTags} MusicTags */
/** @typedef {import('../keyedBrowserStore.js').KeyedStore} KeyedStore */
/** A song the player added: its name in play, its title, its file's name, the game song it replaces (or null).
 *  @typedef {{ name: string, title: string, fileName: string, replaces: string | null, savedAt: number }} OwnSong */
/** The player's music: their songs, oldest first; each song's tag sets by its name; the game songs out of play.
 *  @typedef {{ songs: OwnSong[], tags: Record<string, MusicTags[]>, withheld: string[] }} PlayerMusic */
/** @typedef {'kind' | 'empty' | 'size'} SongRefusal  not a sound file this game plays, an empty file, too large */

/** @type {KeyedStore | null} */
let storeInUse = null;
/** The store, opened on first use. */
const store = () => (storeInUse ??= browserKeyedStore({ database: PLAYER_MUSIC_DB, store: 'music', label: 'music' }));

/**
 * The tests' seam: a store of their own, or null to go back to this browser's.
 * @param {KeyedStore | null} keyed
 */
export function usePlayerMusicStore(keyed) {
  storeInUse = keyed ?? null;
}

const listeners = new Set();
/**
 * Hear every change to the player's music.
 * @param {() => void} listener
 * @returns {() => void}  stops listening
 */
export function onPlayerMusicChange(listener) {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

/** A song row as the page reads it: everything but the file. @param {any} row @returns {OwnSong} */
const songOf = (row) => ({
  name: String(row.name),
  title: String(row.title ?? ''),
  fileName: String(row.fileName ?? ''),
  replaces: typeof row.replaces === 'string' ? row.replaces : null,
  savedAt: Number(row.savedAt) || 0,
});

/**
 * Tag sets as kept: each one normalised, none twice, at most SONG_TAG_SETS_MAX.
 * @param {unknown} tagSets
 * @returns {MusicTags[]}
 */
function cleanTagSets(tagSets) {
  const kept = new Map();
  for (const raw of Array.isArray(tagSets) ? tagSets : []) {
    const tags = normaliseTags(raw);
    if (tags && !kept.has(tagsKey(tags))) kept.set(tagsKey(tags), tags);
  }
  return [...kept.values()].slice(0, SONG_TAG_SETS_MAX);
}

/**
 * Everything the player keeps.
 * @returns {Promise<PlayerMusic>}
 */
export async function readPlayerMusic() {
  const rows = await store().entries();
  const songs = rows
    .filter(([key]) => key.startsWith(SONG_ROW_PREFIX))
    .map(([, row]) => songOf(row))
    .sort((first, second) => first.savedAt - second.savedAt);
  const choices = rows.find(([key]) => key === CHOICES_ROW)?.[1] ?? {};
  /** @type {Record<string, MusicTags[]>} */
  const tags = {};
  for (const [song, tagSets] of Object.entries(choices.tags ?? {})) {
    const kept = cleanTagSets(tagSets);
    if (kept.length) tags[song] = kept;
  }
  const withheld = Array.isArray(choices.withheld) ? choices.withheld.filter((name) => typeof name === 'string') : [];
  return { songs, tags, withheld: [...new Set(withheld)] };
}

/** Put the kept music in play and tell the listeners. */
async function changed() {
  await registerPlayerMusic();
  for (const listener of [...listeners]) {
    try {
      listener();
    } catch (e) {
      console.warn('[music] a listener failed:', e?.message ?? e);
    }
  }
}

/** Keep the tags and the withheld songs. @param {{ tags: Record<string, MusicTags[]>, withheld: string[] }} choices */
const saveChoices = ({ tags, withheld }) => store().put(CHOICES_ROW, { tags, withheld });

/**
 * Why a file would not be kept as a song, or null.
 * @param {{ name: string, size: number }} file
 * @returns {SongRefusal | null}
 */
export function songRefusal(file) {
  const extension = String(file.name).split('.').pop()?.toLowerCase() ?? '';
  if (!String(file.name).includes('.') || !MUSIC_EXTENSIONS.includes(extension)) return 'kind';
  if (!(file.size > 0)) return 'empty';
  if (file.size > OWN_SONG_MAX_BYTES) return 'size';
  return null;
}

/** A fresh song name: the time and a random part, so two songs added at once differ. */
const newSongName = () => `${OWN_SONG_PREFIX}${Date.now().toString(36)}${Math.random().toString(36).slice(2, 8)}`;

/**
 * Keep a song file the player chose: a song of their own, or one that plays in place of a game song.
 * @param {Blob & { name: string }} file
 * @param {{ replaces?: string | null }} [options]  the game song it plays in place of
 * @returns {Promise<{ song: OwnSong } | { refused: SongRefusal }>}
 */
export async function addOwnSong(file, { replaces = null } = {}) {
  const refused = songRefusal(file);
  if (refused) return { refused };
  if (replaces) await removeReplacement(replaces, { quietly: true });
  const baseName = String(file.name).slice(String(file.name).lastIndexOf('/') + 1);
  const row = {
    name: newSongName(),
    title:
      baseName
        .replace(/\.[^.]+$/, '')
        .trim()
        .slice(0, OWN_SONG_TITLE_MAX) || baseName,
    fileName: baseName,
    replaces: replaces || null,
    savedAt: Date.now(),
    blob: file,
  };
  await store().put(SONG_ROW_PREFIX + row.name, row);
  await changed();
  return { song: songOf(row) };
}

/**
 * Forget a song the player added, its tags with it.
 * @param {string} name
 */
export async function removeOwnSong(name) {
  await store().remove(SONG_ROW_PREFIX + name);
  const { tags, withheld } = await readPlayerMusic();
  delete tags[name];
  await saveChoices({ tags, withheld });
  await changed();
}

/**
 * Let a game song play its own file again.
 * @param {string} gameSong
 * @param {{ quietly?: boolean }} [options]  leave putting the change in play to the caller
 */
export async function removeReplacement(gameSong, { quietly = false } = {}) {
  const { songs } = await readPlayerMusic();
  for (const song of songs.filter((own) => own.replaces === gameSong))
    await store().remove(SONG_ROW_PREFIX + song.name);
  if (!quietly) await changed();
}

/**
 * Give a song the tag sets it plays in, the player's own or the game's; none leaves it to the game's places.
 * @param {string} song
 * @param {readonly unknown[]} tagSets
 */
export async function setSongTags(song, tagSets) {
  const { tags, withheld } = await readPlayerMusic();
  const kept = cleanTagSets(tagSets);
  if (kept.length) tags[song] = kept;
  else delete tags[song];
  await saveChoices({ tags, withheld });
  await changed();
}

/**
 * Take a game song out of the places the game plays it, or put it back.
 * @param {string} song
 * @param {boolean} withheld
 */
export async function setSongWithheld(song, withheld) {
  const music = await readPlayerMusic();
  const others = music.withheld.filter((name) => name !== song);
  await saveChoices({ tags: music.tags, withheld: withheld ? [...others, song] : others });
  await changed();
}

/** Forget everything the player kept: their songs, their tags, the songs they took out of play. */
export async function resetPlayerMusic() {
  for (const [key] of await store().entries()) await store().remove(key);
  await changed();
}

/**
 * A song file's bytes by its row's key, or null.
 * @param {string} key
 * @returns {Promise<Uint8Array | null>}
 */
async function songFileBytes(key) {
  const row = await store().get(key);
  return row?.blob ? new Uint8Array(await row.blob.arrayBuffer()) : null;
}

/**
 * Put the kept music in play: the tag sets, the files by the names they play under, and the songs tagged for the
 * game's moments. Answers how many songs the player added; never throws.
 * @returns {Promise<number>}
 */
export async function registerPlayerMusic() {
  /** @type {PlayerMusic} */
  let music = { songs: [], tags: {}, withheld: [] };
  try {
    music = await readPlayerMusic();
  } catch (e) {
    console.warn('[music] your music could not be read:', e?.message ?? e);
  }
  const ownNames = new Set(music.songs.map((song) => song.name));
  const tagged = Object.entries(music.tags).filter(([song]) => !song.startsWith(OWN_SONG_PREFIX) || ownNames.has(song));
  setPlayerMusic({ songs: tagged.map(([song, tags]) => ({ song, tags })), withheld: music.withheld });
  const files = new Map();
  for (const song of music.songs) files.set(song.replaces ?? song.name, SONG_ROW_PREFIX + song.name);
  /** @type {Map<string, string[]>} */
  const moments = new Map();
  for (const set of playerTagSets()) {
    const moment = set.tags.special;
    if (moment && moment in MOMENT_SONGS) moments.set(moment, [...(moments.get(moment) ?? []), ...set.songs]);
  }
  setMomentSongs(MOMENT_SONGS);
  setPlayerSongs({ files, moments, load: songFileBytes });
  return music.songs.length;
}
