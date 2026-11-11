// @ts-check
// THE TWO SOUND MODS' CLIPS. Immersive Footsteps 1.01 asks for 105 clips by name in each of two qualities and Better
// Ambience 0.1.4 for 29; each name answers with its recording (audio/recordedClips.js, vendor/cc0-sounds), at the
// level our synth's clips were set to against Daggerfall's own sounds. The Low quality is the High recording at the
// retro quality. The two mods' laws (systems/immersiveFootsteps.js, systems/betterAmbience.js) are unchanged.
import { loudnessTo, mulberry32, rmsTo, soundSeed } from './dsp.js';
import { recordedClip, retro } from '../recordedClips.js';

/** @typedef {{ samples: Float32Array, rate: number }} Clip */

/** Immersive Footsteps' two qualities: High at 44.1 kHz, Low (Retro) at 22.05 kHz and 8 bits (recordedClips.js RETRO). */
export const IF_RATE = Object.freeze({ HQ: 44100, LQ: 22050 });
/** Each clip's length in ms, as the mod's own clips run - set by set, clips 1 to 6 (a sway 1-4, a landing 1-2). */
export const IF_CLIP_MS = Object.freeze({
  Chainmail_Footstep: [496, 444, 522, 366, 366, 340],
  Chainmail_Hard_Landing: [784, 784],
  Chainmail_Swaying: [653, 470, 601, 549],
  Deep_Water_Footstep: [496, 444, 522, 496, 522, 549],
  Grass_Footstep: [470, 470, 522, 549, 522, 549],
  Gravel_Footstep: [366, 313, 392, 444, 392, 340],
  Leather_Footstep: [496, 392, 418, 418, 418, 470],
  Leather_Hard_Landing: [418, 601],
  Leather_Swaying: [549, 418, 444, 470],
  Mud_Footstep: [418, 418, 418, 496, 366, 522],
  Path_Footstep: [313, 313, 340, 235, 340, 313],
  Plate_Footstep: [470, 496, 470, 418, 470, 392],
  Plate_Hard_Landing: [575, 601],
  Plate_Swaying: [261, 418, 340, 366],
  Sand_Footstep: [522, 418, 392, 705, 496, 470],
  Shallow_Water_Footstep: [313, 235, 366, 366, 366, 366],
  Snow_Footstep: [496, 418, 470, 418, 522, 549],
  Tile_Footstep: [261, 261, 209, 183, 287, 313],
  Unarmored_Footstep: [470, 418, 522, 392, 444, 470],
  Unarmored_Hard_Landing: [496, 601],
  Water_Landing: [914],
  Wood_Footstep: [313, 340, 261, 287, 340, 366],
});
/** How loud each kind is made (dsp.js loudnessOf, dB). The mod plays a step and a sway at 1 and a landing at 4 (12 dB
 *  up, LANDING_VOLUME_SCALE), so a step sits at the top of Daggerfall's own stride (DAGGER.SND 309-334 heard at 0.7:
 *  -32.5 to -39.8), a landing near its falls (91 and 92: -12.4 and -19.4) and the sways under the steps. */
export const IF_LOUDNESS = Object.freeze({
  step: -32,
  wade: -30,
  swim: -24,
  sway: -38,
  landing: -33,
  hurtLanding: -28,
  waterLanding: -30,
});
/** Each clip's own level, up to this many dB either side of its kind's, from its seed: no two steps of a set are
 *  struck alike. */
export const LEVEL_SPREAD_DB = 1.5;
const spread = (/** @type {number} */ seed) => (mulberry32(seed ^ 0x5bd1e995)() * 2 - 1) * LEVEL_SPREAD_DB;

/** Which of IF_LOUDNESS a clip takes. @param {string} stem @param {number} n */
function ifLoudnessKind(stem, n) {
  if (stem === 'Water_Landing') return 'waterLanding';
  if (stem.endsWith('_Hard_Landing')) return n === 2 ? 'hurtLanding' : 'landing';
  if (stem.endsWith('_Swaying')) return 'sway';
  return stem === 'Deep_Water_Footstep' ? 'swim' : stem === 'Shallow_Water_Footstep' ? 'wade' : 'step';
}

/** What an Immersive Footsteps name plays: its recording, its rate and quality, its level; null for a name the mod
 *  never asks for. @param {string} name */
export function immersiveFootstepsRecipe(name) {
  const match = /^(HQ|LQ)_(.+)_(\d)$/.exec(String(name));
  if (!match) return null;
  const [, quality, stem, digit] = match;
  const n = Number(digit);
  if (!(/** @type {Record<string, number[]>} */ (IF_CLIP_MS)[stem]?.[n - 1])) return null;
  const seed = soundSeed(`if:${stem}_${n}`);
  return {
    recording: `${stem}_${n}`,
    rate: quality === 'HQ' ? IF_RATE.HQ : IF_RATE.LQ,
    retro: quality === 'LQ',
    loudness: IF_LOUDNESS[ifLoudnessKind(stem, n)] + spread(seed),
  };
}

/** An Immersive Footsteps clip by the name LoadAudio asks for, decoded and set to its level; null for a name it never
 *  asks for, or where the recording cannot be had. @param {string} name @returns {Promise<Clip | null>} */
export async function immersiveFootstepsClipInTurn(name) {
  const recipe = immersiveFootstepsRecipe(name);
  const clip = recipe && (await recordedClip('if', recipe.recording, { rate: recipe.rate }));
  if (!recipe || !clip) return null;
  const samples = recipe.retro ? retro(clip.samples) : clip.samples;
  return { samples: Float32Array.from(loudnessTo(samples, clip.rate, recipe.loudness)), rate: clip.rate };
}

/** Better Ambience's lists: each stem's rate, its clips' lengths in ms (`_000` on; which clips there are) and its
 *  loudness (dsp.js loudnessOf). The water list's `_001` never was (the mod's list plays five), so it is no clip here
 *  either. Each list plays at its own volume times 0.7 (LIST_VOLUME, BA_FOOTSTEP_VOLUME_SCALE), which brings a step to
 *  -33, the water to -30 and the armour's clank to -38, under the step it rides on. */
export const BA_CLIPS = Object.freeze({
  sfx_footstep_wood: Object.freeze({ rate: 44100, ms: [321, 436, 475, 377], loudness: -21.9 }),
  sfx_footstep_stone: Object.freeze({ rate: 44100, ms: [145, 174, 184, 188], loudness: -19.4 }),
  sfx_footstep_armor_light: Object.freeze({ rate: 44100, ms: [771, 397, 406, 406, 519, 452, 474, 504, 467, 704, 489], loudness: -26.9 }),
  'sfx_footstep_crunchy-grass': Object.freeze({ rate: 44100, ms: [740, 777, 685, 606], loudness: -13.4 }),
  sfx_footstep_water: Object.freeze({ rate: 22050, ms: [963, null, 1068, 1253, 836, 1172], loudness: -18.9 }),
});
export const BA_RAIN_CLIP = 'AmbientRaining';
/** The rain loop's layers: the one recording, a seamless loop. */
export const BA_RAIN_LAYERS = Object.freeze([BA_RAIN_CLIP]);
/** The rain loop's rate and level (its RMS, dBFS). */
export const RAIN_LEVEL = Object.freeze({ rate: 22050, rmsDb: -22.2 });

/** What a Better Ambience name plays: its rate and level; null for a miss. @param {string} name */
export function betterAmbienceRecipe(name) {
  if (name === BA_RAIN_CLIP) return { rate: RAIN_LEVEL.rate, loop: true, loudness: null };
  const match = /^(.+)_(\d{3})$/.exec(String(name));
  const list = match ? /** @type {Record<string, { rate: number, ms: (number | null)[], loudness: number }>} */ (BA_CLIPS)[match[1]] : null;
  if (!list || !list.ms[Number(match?.[2])]) return null;
  return { rate: list.rate, loop: false, loudness: list.loudness + spread(soundSeed(`ba:${name}`)) };
}

/** A Better Ambience clip by the name TryImportAudioClips asks for, decoded and set to its level; null for a miss.
 *  @param {string} name @returns {Promise<Clip | null>} */
export async function betterAmbienceClipInTurn(name) {
  const recipe = betterAmbienceRecipe(name);
  const clip = recipe && (await recordedClip('ba', name, { rate: recipe.rate, oneShot: !recipe.loop }));
  if (!recipe || !clip) return null;
  const pcm = /** @type {any} */ (clip.samples);   // levelled in place, a Float32Array as well as a Float64Array
  const level = recipe.loudness === null ? rmsTo(pcm, RAIN_LEVEL.rmsDb) : loudnessTo(pcm, clip.rate, recipe.loudness);
  return { samples: Float32Array.from(level), rate: clip.rate };
}
