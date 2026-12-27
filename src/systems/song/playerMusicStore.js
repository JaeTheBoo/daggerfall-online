// @ts-check
// The player's own music, kept in this browser and never sent anywhere: the song files they added, the tag sets they
// gave any song and how it loops in each, the places they took a game song out of, and the songs of theirs that play in
// place of a game song.
// Every change is put in play at once: the tag sets and places through musicPlaylists.js, the files and the moments'
// songs through playerSongs.js.

import { MUSIC_EXTENSIONS } from '../musicReplacement.js';
import { CHOICES_ROW, OWN_SONG_PREFIX, SONG_ROW_PREFIX, keptMusicStore as store } from './playerMusicRows.js';
import { normaliseTags, tagsKey } from './musicTags.js';
import { playerTagSets, setPlayerMusic } from './musicPlaylists.js';
import { MOMENT_SONGS } from './musicMoments.js';
import { setMomentSongs, setPlayerSongs } from './playerSongs.js';

/** The pane and the tests read these here, beside the rest of the store's calls. */
export { OWN_SONG_PREFIX, usePlayerMusicStore } from './playerMusicRows.js';

/** The largest song file kept: a long track at a high rate, small enough to decode whole. */
export const OWN_SONG_MAX_BYTES = 64 * 1024 * 1024;
/** The longest title a song keeps. */
export const OWN_SONG_TITLE_MAX = 80;
/** The most tag sets one song keeps. */
export const SONG_TAG_SETS_MAX = 12;
/** The most times a looping song can play before it fades out or ends. */
export const LOOP_TIMES_MAX = 10;
/** The times a song set to loop is offered before it fades out or ends. */
export const LOOP_TIMES_DEFAULT = 2;
/** @typedef {import('./musicPlaylists.js').SongLoop} SongLoop */
/** @typedef {import('./musicPlaylists.js').PlaceLoop} PlaceLoop */
/** What a loop with a number of times does after them. */
const LOOP_ENDINGS = Object.freeze(['fade', 'end']);

/** @typedef {import('./musicTags.js').MusicTags} MusicTags */
/** @typedef {import('./musicPlaylists.js').WithheldPlace} WithheldPlace */
/** A song the player added: its name in play, its title and its file's name.
 *  @typedef {{ name: string, title: string, fileName: string, savedAt: number }} OwnSong */
/** The player's music: their songs, oldest first; each song's tag sets by its name; the places a game song was taken
 *  out of; the player's song that plays in place of a game song, by its name; and each song's loop in a tag set.
 *  @typedef {{ songs: OwnSong[], tags: Record<string, MusicTags[]>, withheld: WithheldPlace[],
 *    replacements: Record<string, string>, looping: PlaceLoop[] }} PlayerMusic */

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
  savedAt: Number(row.savedAt) || 0,
});

/** @param {unknown} entry @returns {entry is WithheldPlace} does it name a song and a place, as kept? */
const isSongPlace = (entry) =>
  typeof (/** @type {any} */ (entry)?.song) === 'string' && typeof (/** @type {any} */ (entry)?.place) === 'string';
/** @param {WithheldPlace} first @param {WithheldPlace} second */
const samePlace = (first, second) => first.song === second.song && first.place === second.place;
/**
 * The entries of a kept list that name a song and a place, once for each.
 * @param {unknown} entries
 * @returns {(WithheldPlace & Record<string, unknown>)[]}
 */
const oncePerPlace = (entries) =>
  /** @type {(WithheldPlace & Record<string, unknown>)[]} */ (
    Array.isArray(entries) ? entries.filter(isSongPlace) : []
  ).filter((entry, index, all) => all.findIndex((other) => samePlace(other, entry)) === index);
/**
 * A loop as kept: no ending but fade or end, and a number of times the player can choose.
 * @param {WithheldPlace & Record<string, any>} entry
 * @returns {PlaceLoop}
 */
const placeLoopOf = ({ song, place, ending, times }) => ({
  song,
  place,
  ending: LOOP_ENDINGS.includes(ending) ? ending : null,
  times: Number.isInteger(times) && times >= 1 && times <= LOOP_TIMES_MAX ? times : LOOP_TIMES_DEFAULT,
});
/**
 * A copy of a record without one key.
 * @template T
 * @param {Record<string, T>} record
 * @param {string} key
 * @returns {Record<string, T>}
 */
const without = (record, key) => Object.fromEntries(Object.entries(record).filter(([kept]) => kept !== key));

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
  const withheld = oncePerPlace(choices.withheld).map(({ song, place }) => ({ song, place }));
  /** @type {Record<string, string>} */
  const replacements = {};
  for (const [gameSong, ownSong] of Object.entries(choices.replacements ?? {}))
    if (typeof ownSong === 'string' && ownSong) replacements[gameSong] = ownSong;
  return { songs, tags, withheld, replacements, looping: oncePerPlace(choices.looping).map(placeLoopOf) };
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

/** What the choices row keeps: everything but the songs' files.
 *  @typedef {Omit<PlayerMusic, 'songs'>} PlayerChoices */
/** Keep the choices: the tags, the places taken out, the replacements and the loops. @param {PlayerChoices} choices */
const saveChoices = ({ tags, withheld, replacements, looping }) =>
  store().put(CHOICES_ROW, { tags, withheld, replacements, looping });

/**
 * Change the kept choices and put them in play.
 * @param {(choices: PlayerChoices) => Partial<PlayerChoices>} change  answers the choices it changes
 */
async function changeChoices(change) {
  const { tags, withheld, replacements, looping } = await readPlayerMusic();
  const choices = { tags, withheld, replacements, looping };
  await saveChoices({ ...choices, ...change(choices) });
  await changed();
}

/** @typedef {'kind' | 'empty' | 'size'} SongRefusal  not a sound file this game plays, an empty file, too large */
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
 * Keep a song file the player chose as a song of their own.
 * @param {Blob & { name: string }} file
 * @returns {Promise<{ song: OwnSong } | { refused: SongRefusal }>}
 */
export async function addOwnSong(file) {
  const refused = songRefusal(file);
  if (refused) return { refused };
  const baseName = String(file.name).slice(String(file.name).lastIndexOf('/') + 1);
  const row = {
    name: newSongName(),
    title:
      baseName
        .replace(/\.[^.]+$/, '')
        .trim()
        .slice(0, OWN_SONG_TITLE_MAX) || baseName,
    fileName: baseName,
    savedAt: Date.now(),
    blob: file,
  };
  await store().put(SONG_ROW_PREFIX + row.name, row);
  await changed();
  return { song: songOf(row) };
}

/**
 * Forget a song the player added: its tags, and the game songs it played in place of, go with it.
 * @param {string} name
 */
export async function removeOwnSong(name) {
  await store().remove(SONG_ROW_PREFIX + name);
  await changeChoices(({ tags, replacements, looping }) => ({
    tags: without(tags, name),
    replacements: Object.fromEntries(Object.entries(replacements).filter(([, ownSong]) => ownSong !== name)),
    looping: looping.filter((loop) => loop.song !== name),
  }));
}

/**
 * Play one of the player's songs in place of a game song, or null to let the game's own play again.
 * @param {string} gameSong
 * @param {string | null} ownSong
 */
export function setSongReplacement(gameSong, ownSong) {
  return changeChoices(({ replacements }) => ({
    replacements: ownSong ? { ...replacements, [gameSong]: ownSong } : without(replacements, gameSong),
  }));
}

/**
 * Loop a song in one of its tag sets, where it would give way to the next song of the set, or not.
 * @param {string} song
 * @param {string} place  the tag set by its key (musicTags.js tagsKey)
 * @param {SongLoop | null} loop  how it loops, or null to play it through once in its turn
 */
export function setSongLoop(song, place, loop) {
  const entry = { song, place };
  return changeChoices(({ looping }) => {
    const others = looping.filter((kept) => !samePlace(kept, entry));
    return { looping: loop ? [...others, placeLoopOf({ ...entry, ...loop })] : others };
  });
}

/**
 * Give a song the tag sets it plays in, the player's own or the game's; none leaves it to the game's places. A loop
 * goes with its tag set.
 * @param {string} song
 * @param {readonly unknown[]} tagSets
 */
export function setSongTags(song, tagSets) {
  const kept = cleanTagSets(tagSets);
  const places = new Set(kept.map((tags) => tagsKey(tags)));
  return changeChoices(({ tags, looping }) => ({
    tags: kept.length ? { ...tags, [song]: kept } : without(tags, song),
    looping: looping.filter((loop) => loop.song !== song || places.has(loop.place)),
  }));
}

/**
 * Take a game song out of one place the game plays it, or put it back there.
 * @param {string} song
 * @param {string} place  the game's tag set for the place, by its key (musicTags.js tagsKey)
 * @param {boolean} takenOut
 */
export function setPlaceWithheld(song, place, takenOut) {
  const entry = { song, place };
  return changeChoices(({ withheld }) => {
    const others = withheld.filter((kept) => !samePlace(kept, entry));
    return { withheld: takenOut ? [...others, entry] : others };
  });
}

/**
 * Forget every change to one song: its tag sets and loops, the places it was taken out of and the song played in its
 * place.
 * @param {string} song
 */
export function resetSong(song) {
  return changeChoices(({ tags, withheld, replacements, looping }) => ({
    tags: without(tags, song),
    looping: looping.filter((loop) => loop.song !== song),
    withheld: withheld.filter((kept) => kept.song !== song),
    replacements: without(replacements, song),
  }));
}

/** Forget everything the player kept: their songs, their tags, the places, the replacements and the loops. */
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
  let music = { songs: [], tags: {}, withheld: [], replacements: {}, looping: [] };
  try {
    music = await readPlayerMusic();
  } catch (e) {
    console.warn('[music] your music could not be read:', e?.message ?? e);
  }
  const ownNames = new Set(music.songs.map((song) => song.name));
  const tagged = Object.entries(music.tags).filter(([song]) => !song.startsWith(OWN_SONG_PREFIX) || ownNames.has(song));
  const files = new Map();
  for (const song of music.songs) files.set(song.name, SONG_ROW_PREFIX + song.name);
  for (const [gameSong, ownSong] of Object.entries(music.replacements))
    if (ownNames.has(ownSong)) files.set(gameSong, SONG_ROW_PREFIX + ownSong);
  setPlayerMusic({
    songs: tagged.map(([song, tags]) => ({ song, tags })),
    withheld: music.withheld,
    looping: music.looping,
  });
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
