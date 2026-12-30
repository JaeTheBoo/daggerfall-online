// @ts-check
// The sounds of the jeweler's bench beside the wheel's (systems/grindSounds.js): the blows on an Unknown Gem's stone, the
// gem that comes free, a gem set in a piece, and a try for a socket that fails. All are found recordings;
// public/sfx/SOURCES.md and the About screen name who made them.
import { enhancedSoundsOn } from './enhancedSounds.js';
import { createClipInstaller } from './soundscape/clipInstall.js';
import { scapeSfxUrl } from './soundscape/soundscapeSfx.js';

/** Each sound's key on the bus, and its file under public/sfx. */
export const GEM_BENCH_SFX_FILES = Object.freeze({
  'gem:mallet': 'gem-chip-mallet.wav',
  'gem:chisel': 'gem-chip-chisel.wav',
  'gem:slip': 'gem-chip-slip.wav',
  'gem:free': 'gem-chip-free.wav',
  'gem:set': 'gem-set.wav',
  'gem:broken': 'gem-socket-broken.wav',
});
/** How loud each is, so that they sound level beside each other. */
const VOLUME = Object.freeze({ mallet: 0.93, chisel: 0.68, slip: 0.84, free: 0.89, set: 0.8, broken: 0.8 });
/** No two blows sound just alike: the lowest pitch, and how far above it one may lie. */
const PITCH = Object.freeze({ least: 0.92, spread: 0.16 });

const clips = createClipInstaller(GEM_BENCH_SFX_FILES, { urlOf: scapeSfxUrl });

/** Loads the sounds onto the bus, so the first blow is heard. @param {any} audio */
export const installGemBenchSounds = (audio) => clips.install(audio);

/**
 * The ear of the bench. A player who turned the game's own new sounds off hears none of it.
 * @param {any} audio the sound bus, or null @param {{ isOn?: () => boolean, rand?: () => number }} [options]
 */
export function createGemBenchEar(audio, { isOn = enhancedSoundsOn, rand = Math.random } = {}) {
  const play = (/** @type {keyof typeof VOLUME} */ name, pitch = 1) => {
    if (audio && isOn()) audio.playOneShot?.(`gem:${name}`, VOLUME[name], pitch);
  };
  return {
    /** A blow on the stone, or a slip on the gem. @param {'mallet'|'chisel'} tool @param {boolean} isSlip */
    blow: (tool, isSlip) => play(isSlip ? 'slip' : tool, PITCH.least + PITCH.spread * rand()),
    /** The gem comes free of its stone. */
    freed: () => play('free'),
    /** A gem is set in a piece. */
    set: () => play('set'),
    /** A try for a socket fails. */
    broken: () => play('broken'),
  };
}
