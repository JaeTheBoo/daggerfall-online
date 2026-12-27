// @ts-check
// SongManager.UpdateSong with the two departures the owner chose. The playlist comes from the music tags
// (musicPlaylists.js), so the player's own songs take the places they are tagged for. And a song that ends hands over
// to the next song of its playlist, where UpdateSong plays the same one again (PlayCurrentSong at SongManager.cs:229).
// DFU's first pick stands: a new playlist, day or location starts on the song SelectCurrentSong chooses, and the
// playlist goes round from there. A playlist of one song loops, as every song did before, and so does a song the
// player set to loop where it plays, on and on or until it has played the times they chose.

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
/** How long a song takes to fade out, in seconds, once it has played the times the player chose. */
export const LOOP_FADE_SECONDS = 10;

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

/** The manager's sinks: play a song (looped or once), stop, fade out, and a song's times through (null when another
 *  sounds); then FM or not, the unseeded pick's roll, a place's music, and the count that moves with the player's.
 *  @typedef {{ play?: (name: string, options: { loop: boolean }) => void, stop?: () => void,
 *    fadeOut?: (seconds: number) => void, passesOf?: (name: string) => number | null, fm?: boolean,
 *    random?: () => number, playlistFor?: (place: MusicPlace, options: { fm: boolean }) => PlaceMusic | null,
 *    generation?: () => number }} ManagerSinks */
/** DFU's SongManager, playing the playlists the music tags choose, each song in turn. */
export class TaggedSongManager extends SongManager {
  /** @param {ManagerSinks} [sinks] */
  constructor({
    play,
    stop,
    fadeOut = () => {},
    passesOf = () => 0,
    fm = false,
    random = Math.random,
    playlistFor = playlistForPlace,
    generation = playerMusicGeneration,
  } = {}) {
    super({ play: () => {}, stop: stop ?? (() => {}), fm }); // the play sink is wrapped below, to carry the loop wish
    this.random = random;
    const playSink = play ?? (() => {});
    this.fadeOut = fadeOut;
    this.passesOf = passesOf;
    /** @type {string | null} the song last sent to the play sink */
    this.songSent = null;
    /** Whether the song last sent was asked to loop, to send it again when that answer changes. */
    this.loopSent = true;
    /** Is the song sounding fading out, having played the times its loop gives it? */
    this.fading = false;
    /** Did the only song of the playlist end by its loop? Then silence lasts until the music changes. */
    this.resting = false;
    this._play = (/** @type {string} */ name) => {
      this.songSent = name;
      this.fading = false;
      this.loopSent = this.wantsLoop(name, this.passesOf(name) ?? 0);
      playSink(name, { loop: this.loopSent });
    };
    this.playlistFor = playlistFor;
    this.generation = generation;
    /** The player's music as the current playlist was chosen under it. */
    this.musicGeneration = generation();
    /** @type {PlaceMusic | null} */
    this.placeMusic = null;
    /** @type {readonly string[] | null} */
    this.currentPlaylist = null;
  }

  /** Does the current playlist hold one song only (perhaps repeated)? Then that song loops instead of ending. */
  loopsCurrentPlaylist() {
    return new Set(this.currentPlaylist ?? NO_SONGS).size <= 1;
  }

  /** The loop the player gave a song where it plays now, or null. @param {string | null} name */
  loopOf(name) {
    return (name && this.placeMusic?.loops?.get(name)) || null;
  }

  /**
   * Does a song loop now: the only song of its playlist, or one the player set to loop, until the last of its times?
   * @param {string} name
   * @param {number} passes  how many times it has played through
   */
  wantsLoop(name, passes) {
    const loop = this.loopOf(name);
    if (!loop) return this.loopsCurrentPlaylist();
    return loop.ending !== 'end' || passes + 1 < loop.times;
  }

  /** Keep the song sounding to its loop: let it end on the last of its times, or fade it out past them. A change the
   *  player makes to its loop is heard at once, and one that keeps it playing brings a fading song back. */
  followLoop() {
    const passes = this._playing ? this.passesOf(this._playing) : null;
    if (passes === null) return;
    const loop = this.loopOf(this._playing);
    if (loop?.ending === 'fade' && passes >= loop.times) {
      if (!this.fading) this.fadeOut(LOOP_FADE_SECONDS);
      this.fading = true;
    } else if (this.fading || this.loopSent !== this.wantsLoop(this._playing, passes)) this._play(this._playing);
  }

  /** Did the song that finished end by its loop: faded out, or on the last of its times? */
  endedByLoop() {
    return this.fading || (this.loopOf(this.songSent)?.ending === 'end' && !this.loopSent);
  }

  /** A song its loop ended gives way to the next other song of the playlist. Where it was the only one, the place
   *  stays silent until the music changes. */
  moveOn() {
    const playlist = this.currentPlaylist ?? NO_SONGS;
    for (let step = 1; step < playlist.length; step++) {
      const index = (this.currentSongIndex + step) % playlist.length;
      if (playlist[index] === this.songSent) continue;
      this.currentSongIndex = index;
      this.currentSong = playlist[index];
      this._playCurrentSong();
      return;
    }
    this.resting = true;
    this.currentSong = null;
  }

  /**
   * One frame. A context that moved, or no song sounding, asks the tags for the playlist again; a new one, a new day or
   * location, or a change to the player's music in a silent place picks a song afresh. Otherwise a song that ended gives
   * way to the next, and one that never got going (no sound before the first click) is asked for again.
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
    const musicChanged = generation !== this.musicGeneration;
    const moved = musicChanged || !contextEquals(current, last) || tagFactsKey(current) !== tagFactsKey(last ?? {});
    this.musicGeneration = generation;
    if (moved || (songEnded && this.playSong && !this.resting)) {
      this._last = current;
      const lastPlaylist = this.currentPlaylist;
      this.placeMusic = this.playlistFor(musicPlaceOf(current), { fm: this.fm });
      this.currentPlaylist = this.placeMusic?.playlist ?? NO_SONGS;
      const newDay = current.gameDays !== last?.gameDays;
      const newLocation = current.locationIndex !== last?.locationIndex;
      const newPlaylist = !samePlaylist(this.currentPlaylist, lastPlaylist);
      if (newPlaylist || newDay || newLocation || last === null || (this.resting && musicChanged)) {
        this.pickAfresh();
        return this.currentSong;
      }
    }
    if (!songEnded) this.followLoop();
    else if (this.playSong && !this.resting) {
      if (!songFinished) this._playCurrentSong();
      else if (this.endedByLoop()) this.moveOn();
      else this.playNextSong();
    }
    return this.currentSong;
  }

  /** A new song for a new playlist, by DFU's SelectCurrentSong; silence where the tags give no song at all. A song kept
   *  across the change takes the new playlist's loop. */
  pickAfresh() {
    this.resting = false;
    if (!this.currentPlaylist?.length) {
      this.fading = false;
      this.currentSong = null;
      this._playing = null;
      this._stop();
      return;
    }
    this._playAnotherSong();
    this.followLoop();
  }
}
