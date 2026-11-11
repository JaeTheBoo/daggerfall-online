// @ts-check
// WINDFALL'S SOUNDS: the 27 clips Windfall 1.0.0 plays, each a public-domain recording (audio/recordedClips.js,
// vendor/cc0-sounds) at the name, rate and length of systems/windfallEffects.js WINDFALL_CLIP_TABLE - a passage is
// played to its table length before the next. Each is set to its family's level: a gust and a ruffle by their peak, a
// passage ("ultrasoft") by its RMS under a peak cap.
import { recordedClip, toLength } from '../../audio/recordedClips.js';

/** The level each family is set to: a gust and a ruffle by their peak, a passage by its RMS and its peak's cap. A
 *  gust's peak puts the recorded gusts at -23 (dsp.js loudnessOf) at the mod's 0.44, by Daggerfall's own wind. */
export const WINDFALL_LEVEL = Object.freeze({
  gustPeak: 0.53,
  passageRms: 0.05,
  passagePeak: 0.45,
  rufflePeak: 0.6,
});

/** A clip's family, read off its name. @param {string} name */
export function windfallVoiceFamily(name) {
  if (/^wind_gust_/.test(name)) return 'gust';
  if (/^wind_blowing_/.test(name)) return 'blowing';
  if (/^whistling_wind_/.test(name)) return 'whistling';
  if (/^open_wind_/.test(name)) return 'open';
  if (/^leaf_ruffle_/.test(name)) return 'ruffle';
  return null;
}

/** The scale that brings `samples` to its family's level. @param {string} family @param {Float32Array} samples */
export function windfallLevelOf(family, samples) {
  let peak = 0,
    sum = 0;
  for (let i = 0; i < samples.length; i++) {
    const value = samples[i];
    peak = Math.max(peak, Math.abs(value));
    sum += value * value;
  }
  if (peak <= 0) return 0;
  const level = WINDFALL_LEVEL;
  if (family === 'gust') return level.gustPeak / peak;
  if (family === 'ruffle') return level.rufflePeak / peak;
  return Math.min(level.passageRms / Math.sqrt(sum / samples.length), level.passagePeak / peak);
}

/** A clip's samples (`clip` the table's row: name, rate, samples): its recording at the table's rate and exact length,
 *  at its family's level; null where it cannot be had. @param {{ name: string, rate: number, samples: number }} clip */
export async function windfallClip(clip) {
  const made = await recordedClip('wind', clip.name, { rate: clip.rate, oneShot: false });
  if (!made) return null;
  const samples = toLength(made.samples, Math.max(2, Math.floor(clip.samples)));
  const scale = windfallLevelOf(windfallVoiceFamily(clip.name) ?? 'blowing', samples);
  for (let i = 0; i < samples.length; i++) samples[i] *= scale;
  return samples;
}
