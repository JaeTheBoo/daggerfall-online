// @ts-check
// The sounds of the grinding (systems/grindAct.js): the wheel, which turns from the first stone to the last and is louder
// while a stone is on it, and one sound for each facet, ground clean or spoiled. All three are found recordings;
// public/sfx/SOURCES.md and the About screen name who made them.
import { enhancedSoundsOn } from './enhancedSounds.js';
import { createClipInstaller } from './soundscape/clipInstall.js';
import { scapeSfxUrl } from './soundscape/soundscapeSfx.js';

/** Each sound's key on the bus, and its file under public/sfx. */
export const GRIND_SFX_FILES = Object.freeze({
  'gem:wheel': 'gem-wheel.wav',
  'gem:facet-clean': 'gem-facet-clean.wav',
  'gem:facet-spoiled': 'gem-facet-spoiled.wav',
});
/** How loud each is, so that the three sound level beside each other. */
const VOLUME = Object.freeze({ wheel: 0.43, clean: 0.62, spoiled: 0.86 });
/** How loud the wheel is with no stone on it, as a share of its volume. */
const IDLE_SHARE = 0.35;
/** How long the wheel takes to run down, in seconds. */
const RUN_DOWN_S = 0.6;

const clips = createClipInstaller(GRIND_SFX_FILES, { urlOf: scapeSfxUrl });

/** Loads the three sounds onto the bus, so the first press is heard. @param {any} audio */
export const installGrindSounds = (audio) => clips.install(audio);

/**
 * The ear of one grinding. A player who turned the game's own new sounds off hears none of it.
 * @param {any} audio the sound bus, or null @param {{ isOn?: () => boolean }} [options]
 */
export function createGrindEar(audio, { isOn = enhancedSoundsOn } = {}) {
  /** The wheel that turns now, or null. @type {{ setVolume: (volume: number) => void, fadeStop: (seconds: number) => void } | null} */
  let wheel = null;
  const canPlay = () => !!audio && isOn();
  return {
    /** The wheel starts to turn. */
    start() {
      wheel?.fadeStop(RUN_DOWN_S);
      wheel = canPlay() ? (audio.loop?.('gem:wheel', VOLUME.wheel * IDLE_SHARE) ?? null) : null;
    },
    /** A stone touches the wheel, or leaves it. @param {boolean} isGrinding */
    grinding(isGrinding) {
      wheel?.setVolume(VOLUME.wheel * (isGrinding ? 1 : IDLE_SHARE));
    },
    /** A facet is done. @param {boolean} isClean */
    facet(isClean) {
      if (canPlay())
        audio.playOneShot?.(isClean ? 'gem:facet-clean' : 'gem:facet-spoiled', isClean ? VOLUME.clean : VOLUME.spoiled);
    },
    /** The wheel runs down. */
    stop() {
      wheel?.fadeStop(RUN_DOWN_S);
      wheel = null;
    },
  };
}
