// @ts-check
// A touch's moment as the player meets it (horseTouch.js): its sounds, cued through the moment (a pet's nicker; an
// apple's bite and then the chewing; the oats' chewing), on the horse's volume. With the port's own sounds off, a pet
// is answered by Daggerfall's neigh pitched low and soft, and a feed is silent. Stepped each frame by the mount rig.

import { HORSE_SFX, installHorseSounds } from './horseVoice.js';
import { touchMoment } from './horseTouch.js';
import { SOUND } from '../soundClips.js';

/** Each moment's cues: [seconds in, clip]. */
export const TOUCH_CUES = Object.freeze({
  pet: Object.freeze([[0.35, HORSE_SFX.nicker]]),
  apple: Object.freeze([
    [0.85, HORSE_SFX.bite],
    [1.15, HORSE_SFX.chew],
  ]),
  oats: Object.freeze([[0.85, HORSE_SFX.chew]]),
});
/** The neigh's pitch and share of the volume a pet takes with the port's own sounds off. */
const DFU_PET = Object.freeze({ pitch: 0.7, gain: 0.35 });

/**
 * The moment's player: `step(dt, { audio, soundsOn, volume })` plays each cue once as its moment passes it. `moment` is
 * a test's door (touchMoment).
 */
export function createTouchView({ moment = touchMoment } = {}) {
  let playing = /** @type {number | null} */ (null),
    played = 0;
  return {
    step(dt, { audio = null, soundsOn = () => false, volume = () => 1 } = {}) {
      const now = moment();
      if (!now) {
        playing = null;
        return null;
      }
      if (now.id !== playing) {
        playing = now.id;
        played = 0;
      }
      const cues = TOUCH_CUES[now.kind] ?? [];
      const ours = !!soundsOn();
      if (ours && audio) installHorseSounds(audio);
      while (played < cues.length && now.t >= cues[played][0]) {
        const [, clip] = cues[played++];
        if (!audio) continue;
        if (ours) audio.playOneShot(clip, volume());
        else if (clip === HORSE_SFX.nicker)
          audio.playOneShot(SOUND.AnimalHorse, volume() * DFU_PET.gain, DFU_PET.pitch);
      }
      return now;
    },
  };
}
