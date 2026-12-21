// @ts-check
// SongManager.UpdateSong with the two departures the owner chose. The playlist comes from the music tags
// (musicPlaylists.js), so the player's own songs take the places they are tagged for. And a song that ends hands over
// to the next song of its playlist, where UpdateSong plays the same one again (PlayCurrentSong at SongManager.cs:229).
// DFU's first pick stands: a new playlist, day or location starts on the song SelectCurrentSong chooses, and the
// playlist goes round from there. A playlist of one song loops, as every song did before.

import { MUSIC_ENV, SongManager, contextEquals } from './songManager.js';
import { playerMusicGeneration, playlistForPlace } from './musicPlaylists.js';
import { weatherTag } from './musicTags.js';

/** A fact only the tags read: one value, a list (a region and its province, a town and its building) or nothing.
 *  @typedef {string | readonly string[] | null} TagFact */
/** What the director knows each frame: DFU's PlayerMusicContext, the dungeon's song seed (songManager.js dungeonKey)
 *  and the facts only the tags read. The environment is DFU's PlayerMusicEnvironment by songManager.js's name.
 *  @typedef {{ environment?: string, weather?: string, night?: boolean, gameDays?: number, locationIndex?: number,
 *    arrested?: boolean, dungeonKey?: number | null, region?: TagFact, climate?: TagFact, enemies?: TagFact,
 *    mode?: TagFact, location?: TagFact }} MusicContext */
/** The playlist of a place no layer has a song for. */
const NO_SONGS = Object.freeze([]);

/** @typedef {import('./musicTags.js').MusicPlace} MusicPlace */
/** @typedef {import('./musicPlaylists.js').PlaceMusic} PlaceMusic */
/**
 * A fact the tags read, as one value, a list or null.
 * @param {TagFact | undefined} value
 * @returns {TagFact}
 */
const factOf = (value) => (value === undefined || value === '' ? null : value);

/**
 * The place a context describes, in the tags' terms. Being arrested is the court's special moment.
 * @param {MusicContext} context
 * @returns {MusicPlace}
 */
export function musicPlaceOf(context) {
  return {
    special: context.arrested ? 'court' : null,
    weather: weatherTag(context.weather),
    time: context.night ? 'night' : 'day',
    region: factOf(context.region),
    climate: factOf(context.climate),
    type: context.environment ?? MUSIC_ENV.Wilderness,
    enemies: factOf(context.enemies),
    mode: factOf(context.mode),
    location: factOf(context.location),
  };
}

/**
 * The tags' facts of a context as one text, so two frames compare in one step.
 * @param {MusicContext} context
 * @returns {string}
 */
const tagFactsKey = (context) =>
  JSON.stringify([context.region, context.climate, context.enemies, context.mode, context.location]);

/**
 * Do two playlists hold the same songs in the same order? A list rebuilt by a change elsewhere is the same playlist.
 * @param {readonly string[] | null} first
 * @param {readonly string[] | null} second
 * @returns {boolean}
 */
const samePlaylist = (first, second) =>
  first === second ||
  (!!first && !!second && first.length === second.length && first.every((song, index) => song === second[index]));

/** DFU's SongManager, playing the playlists the music tags choose, each song in turn. */
export class TaggedSongManager extends SongManager {
  /** @param {object} [sinks]
   * @param {(name: string, options: { loop: boolean }) => void} [sinks.play]  start this song, looped or once
   * @param {() => void} [sinks.stop]  silence
   * @param {boolean} [sinks.fm]  take the FM songs
   * @param {() => number} [sinks.random]  the unseeded pick's roll
   * @param {(place: MusicPlace, options: { fm: boolean }) => PlaceMusic | null} [sinks.playlistFor]
   * @param {() => number} [sinks.generation]  moves when the player's music changes
   */
  constructor({
    play,
    stop,
    fm = false,
    random = Math.random,
    playlistFor = playlistForPlace,
    generation = playerMusicGeneration,
  } = {}) {
    super({ play: () => {}, stop: stop ?? (() => {}), fm }); // the play sink is wrapped below, to carry the loop wish
    this.random = random;
    const playSink = play ?? (() => {});
    /** Whether the song last sent was asked to loop, to send it again when its playlist changes that answer. */
    this.loopSent = true;
    this._play = (/** @type {string} */ name) => {
      this.loopSent = this.loopsCurrentPlaylist();
      playSink(name, { loop: this.loopSent });
    };
    this.playlistFor = playlistFor;
    this.generation = generation;
    /** The player's music as the current playlist was chosen under it. */
    this.musicGeneration = generation();
    /** @type {readonly string[] | null} */
    this.currentPlaylist = null;
  }

  /** Does the current playlist hold one song only (perhaps repeated)? Then that song loops instead of ending. */
  loopsCurrentPlaylist() {
    return new Set(this.currentPlaylist ?? NO_SONGS).size <= 1;
  }

  /**
   * One frame. A context that moved, or no song sounding, asks the tags for the playlist again; a new playlist, a new
   * day or a new location picks a song afresh. Otherwise a song that played to its end gives way to the next one in
   * turn, and a song that never got going (no sound before the first click) is asked for again.
   * @param {MusicContext} context
   * @param {{ songEnded?: boolean, songFinished?: boolean }} [frame]  nothing sounds; and something sounded last frame
   * @returns {string | null}  the song now playing
   */
  update(context, { songEnded = false, songFinished = false } = {}) {
    const current = {
      environment: context.environment ?? MUSIC_ENV.Wilderness,
      weather: context.weather ?? 'sunny',
      night: Boolean(context.night),
      gameDays: Math.trunc(context.gameDays ?? 0),
      locationIndex: context.locationIndex ?? -1,
      arrested: Boolean(context.arrested),
      dungeonKey: context.dungeonKey ?? null,
      region: factOf(context.region),
      climate: factOf(context.climate),
      enemies: factOf(context.enemies),
      mode: factOf(context.mode),
      location: factOf(context.location),
    };
    this._current = current;
    if (songEnded) this._playing = null;

    const last = this._last;
    const generation = this.generation();
    const moved =
      generation !== this.musicGeneration ||
      !contextEquals(current, last) ||
      tagFactsKey(current) !== tagFactsKey(last ?? {});
    this.musicGeneration = generation;
    if (moved || (songEnded && this.playSong)) {
      this._last = current;
      const lastPlaylist = this.currentPlaylist;
      this.currentPlaylist = this.playlistFor(musicPlaceOf(current), { fm: this.fm })?.playlist ?? NO_SONGS;
      const newDay = current.gameDays !== last?.gameDays;
      const newLocation = current.locationIndex !== last?.locationIndex;
      if (!samePlaylist(this.currentPlaylist, lastPlaylist) || newDay || newLocation || last === null) {
        this.pickAfresh();
        return this.currentSong;
      }
    }
    if (songEnded && this.playSong) {
      if (songFinished) this.playNextSong();
      else this._playCurrentSong();
    }
    return this.currentSong;
  }

  /** A new song for a new playlist, by DFU's SelectCurrentSong; silence where the tags give no song at all. A song kept
   *  across the change is sent again when the new playlist changes whether it loops. */
  pickAfresh() {
    if (!this.currentPlaylist?.length) {
      this.currentSong = null;
      this._playing = null;
      this._stop();
      return;
    }
    this._playAnotherSong();
    if (this._playing && this.loopSent !== this.loopsCurrentPlaylist()) this._play(this._playing);
  }
}
