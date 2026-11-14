// @ts-check
// The races of men and mer on the forge's bodies. The bare body is rendered once, and each race's skin is laid on it
// as a frame is composed. A body's skin texels lie on its skin's ramp (its mannequin's grade, a ramp a view), so a
// texel's brightness gives its share of the ramp. The race keeps the body's light at that share, Daggerfall's shade
// and all, and takes its own tone there: its colour over the races' mean colour at that share, channel by channel
// (forgeRaceSkins.json, tools/sprite-forge/raceskins.mjs: read off Daggerfall's paper-doll bodies, lit as no sprite
// is). A face under a helm or a hood takes the race's tone as a whole. The beast races wear bodies of their own.
import SKINS from './forgeRaceSkins.json' with { type: 'json' };
import { RACES } from '../races.js';

/** Each race the forge names, by its race id. */
export const FORGE_RACES = Object.freeze({
  [RACES.Breton]: 'breton', [RACES.Redguard]: 'redguard', [RACES.Nord]: 'nord', [RACES.DarkElf]: 'darkelf',
  [RACES.HighElf]: 'highelf', [RACES.WoodElf]: 'woodelf', [RACES.Khajiit]: 'khajiit', [RACES.Argonian]: 'argonian',
});

/** The forge's name for a race id, or null. @param {number | null | undefined} raceId */
export const forgeRaceOf = (raceId) => FORGE_RACES[/** @type {number} */ (raceId)] ?? null;

/** Whether a layer is skin the race lays its colour on: the bare body by its ramp, a painted face by its tone. */
const ON_RAMP = (layer) => layer === 'body';
const PAINTED = (layer) => layer === 'face' || layer.startsWith('face_');

const sum3 = (colour) => colour[0] + colour[1] + colour[2];

/** A colour along a ramp at a fractional index, the shares either side mixed. */
function along(ramp, at) {
  const i = Math.max(0, Math.min(ramp.length - 1, at)), lo = Math.floor(i), hi = Math.min(ramp.length - 1, lo + 1);
  const share = i - lo;
  return [0, 1, 2].map((channel) => ramp[lo][channel] * (1 - share) + ramp[hi][channel] * share);
}

const luts = new Map();
const mixes = new Map();

/** The races' mean skin on a body, share for share: the tone a race's own is read against. */
function racesMean(own, skins) {
  if (skins === SKINS && mixes.has(own)) return mixes.get(own);
  const ramps = Object.values(own.races ?? {});
  const length = ramps[0]?.length ?? 0;
  const mean = Array.from({ length }, (_, i) => [0, 1, 2].map((channel) => ramps.reduce((total, ramp) => total + ramp[i][channel], 0) / ramps.length));
  if (skins === SKINS) mixes.set(own, mean);
  return mean;
}

/** How wide a race's tone is smoothed, in its ramp's shares either side: a paper-doll's steps are uneven. */
const TONE_SPAN = 12;

/** A race's tone at each share of its ramp: its colour over the races' mean, smoothed, held within a third and three
 *  times. */
function raceTones(own, ramp, skins) {
  const mean = racesMean(own, skins);
  const raw = ramp.map((colour, i) => [0, 1, 2].map((channel) => colour[channel] / Math.max(1, mean[i][channel])));
  return raw.map((_, i) => {
    const near = raw.slice(Math.max(0, i - TONE_SPAN), i + TONE_SPAN + 1);
    return [0, 1, 2].map((channel) => Math.max(1 / 3, Math.min(3, near.reduce((total, rawTone) => total + rawTone[channel], 0) / near.length)));
  });
}

/**
 * A body's skin in a race's colours, in one view: for each brightness 0..255 (a texel's mean), [r, g, b] - the body's
 * own colour at the share of its ramp that brightness lies at, times the race's tone there (`raceTones`). Under the
 * ramp's floor the floor, as much darker as the texel is; over
 * its top, its top. Null where the race or the body has no skin ramp.
 * @param {string} body @param {string | null | undefined} race @param {number} view @returns {Uint8Array | null}
 */
export function raceSkinLut(body, race, view, skins = SKINS) {
  const own = /** @type {any} */ (skins).bodies?.[body];
  const ramp = race ? own?.races?.[race] : null;
  const skin = own?.skin?.[view];
  if (!ramp || !skin) return null;
  const key = `${body}:${race}:${view}`;
  if (skins === SKINS && luts.has(key)) return luts.get(key);
  const tones = raceTones(own, ramp, skins);
  const lum = skin.map((colour) => sum3(colour) / 3), n = lum.length;
  const toneAt = (i) => along(tones, ((i + 0.5) / n) * tones.length - 0.5);   // the body's share i, on the races' ramps
  const lut = new Uint8Array(256 * 3);
  for (let b = 0; b < 256; b++) {
    let at, scale = 1;
    if (b <= lum[0]) {
      at = 0;
      scale = b / Math.max(1, lum[0]);
    } else if (b >= lum[n - 1]) at = n - 1;
    else {
      let i = 0;
      while (lum[i + 1] <= b) i++;
      const span = lum[i + 1] - lum[i];
      at = i + (span > 0 ? (b - lum[i]) / span : 0);
    }
    const base = along(skin, at), tone = toneAt(at);
    let colour = base.map((value, channel) => value * scale * tone[channel]);
    // never darker than the texel below it: the palette leaves runs of shares at one light in different hues
    const floor = b ? sum3(lut.subarray(b * 3 - 3, b * 3)) : 0, got = sum3(colour);
    if (got < floor && got > 0) colour = colour.map((value) => value * (floor / got));
    lut.set(colour.map((value) => Math.max(0, Math.min(255, Math.round(value)))), b * 3);
  }
  if (skins === SKINS) luts.set(key, lut);
  return lut;
}

/** A race's tone on a body: its skin's mean over the races' mean, [r, g, b] factors; null where it has none. */
export function raceTone(body, race, skins = SKINS) {
  const own = /** @type {any} */ (skins).bodies?.[body];
  const ramp = race ? own?.races?.[race] : null;
  if (!ramp || !own?.skin?.length) return null;
  const mean = (list) => [0, 1, 2].map((channel) => list.reduce((total, col) => total + col[channel], 0) / list.length);
  const mine = mean(ramp), theirs = mean(racesMean(own, skins));
  return mine.map((value, channel) => value / Math.max(1, theirs[channel]));
}

/**
 * How a layer's texels take a look's race in one view: `(rgb) => rgb` in place, or null where the layer is not skin
 * or the race keeps the body's own. @param {string} layer @param {string} body @param {string | null | undefined} race
 * @param {number} view @returns {((rgb: number[]) => void) | null}
 */
export function raceSkinOf(layer, body, race, view, skins = SKINS) {
  if (!race) return null;
  if (ON_RAMP(layer)) {
    const lut = raceSkinLut(body, race, view, skins);
    return lut && ((rgb) => {
      const at = Math.round(sum3(rgb) / 3) * 3;
      rgb[0] = lut[at]; rgb[1] = lut[at + 1]; rgb[2] = lut[at + 2];
    });
  }
  if (PAINTED(layer)) {
    const tone = raceTone(body, race, skins);
    return tone && ((rgb) => {
      for (let channel = 0; channel < 3; channel++) rgb[channel] = Math.min(255, Math.round(rgb[channel] * tone[channel]));
    });
  }
  return null;
}
