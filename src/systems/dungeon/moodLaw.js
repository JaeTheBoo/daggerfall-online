// MOODS: Daggerfall Unity lights every dungeon light the same white, at intensity 0.8, whatever burns there. Here a
// light takes the hue of the light flat it hangs beside - a torch burns warm, a candle pale, a Turkis lamp teal - and
// every light and the dungeon's ambient lean toward the dungeon type's own tone: a volcanic cave reddens, a crypt goes
// cold. Only the hue moves: each hue is scaled to a luma of one, so no light and no ambient gets brighter or darker.
// The source hues are DFU's own, from the colours DaggerfallInterior.AddLight gives each light record indoors.
import { interiorLightProperties } from '../../world/interior/interiorLights.js';

export const MOOD_PREF = 'dungeonMoods';
/** A light takes the hue of the nearest light flat within this distance (m); most hang within two. */
export const MOOD_SOURCE_M = 2.5;

/** Rec. 709 luma: how bright a colour reads. */
export const luma = (tint) => 0.2126 * tint[0] + 0.7152 * tint[1] + 0.0722 * tint[2];
/** The colour scaled to a luma of one: its hue alone. */
export function hueOf(tint) {
  const y = luma(tint);
  return y > 0 ? Float32Array.from(tint, (channel) => channel / y) : Float32Array.of(1, 1, 1);
}

/** The records DFU's switch leaves at the prefab's white, read from their art: each takes the colour of the record it
 *  shows. */
const LIKE = Object.freeze({
  1: 0, // a campfire's flames: the bowl of fire's
  3: 2, // a candle: the skull candle's pale flame
  4: 2, // a candle with a base: the same
  11: 2, // a candle in a lamp: the same
  12: 8, // a teal globe: the Turkis lamp's
  14: 24, // a lantern on a pole: the lanterns'
  15: 13, // a lit globe on a pole: the round lamp's
  16: 6, // a torch: the skull torch's flame
  18: 6, // a torch: the same
  19: 0, // a brazier on a pedestal: the bowl of fire's
  23: 9, // a lit chandelier: the other lit chandelier's
  28: 13, // a globe on a pole: the round lamp's
  29: 24, // a lantern on a pole: the lanterns'
});
/** The two unlit chandeliers (records 7 and 10) give no light of their own: a light beside one takes the type's tone. */
const UNLIT = new Set([7, 10]);

/** The hue a light flat's record gives its light, or null for none: an unlit flat, or no record at all. */
export function sourceHue(record) {
  if (!Number.isInteger(record) || UNLIT.has(record)) return null;
  return hueOf(interiorLightProperties(LIKE[record] ?? record).color);
}

/** Each dungeon type's tone (DUNGEON_TYPES 0..18), mild, as a hue: it leans, it never floods. */
const TYPE_TONES = [
  [0.92, 0.97, 1.08], // Crypt: cold
  [1.08, 0.98, 0.88], // OrcStronghold: smoke
  [1.04, 1.0, 0.94], // HumanStronghold: hearth
  [0.97, 1.02, 0.97], // Prison: damp
  [1.04, 0.94, 1.06], // DesecratedTemple: sour
  [1.08, 0.98, 0.86], // Mine: lamp-oil
  [0.95, 1.03, 0.98], // NaturalCave: moss
  [0.98, 0.94, 1.12], // Coven: violet
  [1.1, 0.92, 0.96], // VampireHaunt: crimson
  [0.94, 1.03, 1.04], // Laboratory: alchemical
  [1.03, 1.0, 0.92], // HarpyNest: dry
  [1.0, 1.0, 0.98], // RuinedCastle: plain
  [0.96, 1.03, 0.96], // SpiderNest: sickly
  [1.05, 0.99, 0.9], // GiantStronghold: hide
  [1.12, 0.95, 0.78], // DragonsDen: fire
  [1.08, 0.98, 0.86], // BarbarianStronghold: embers
  [1.2, 0.9, 0.7], // VolcanicCaves: red
  [1.08, 1.0, 0.82], // ScorpionNest: sand
  [0.94, 0.99, 1.06], // Cemetery: cold
];
export const TYPE_HUES = Object.freeze(TYPE_TONES.map((tint) => hueOf(tint)));
/** A type's hue; a type the table does not know is neutral. */
export const typeHue = (type) => TYPE_HUES[type] ?? Float32Array.of(1, 1, 1);

/**
 * The hue each light takes: its nearest light flat's within MOOD_SOURCE_M (by `record`), leaned toward the type's
 * tone; with no lit flat near, the type's tone alone. `lights` are the layout's lights and `flats` its light flats,
 * both in dungeon coordinates. Answers one hue for each light, in order.
 */
export function moodHues(lights, flats, type) {
  const tone = typeHue(type);
  return (lights ?? []).map((light) => {
    let best = MOOD_SOURCE_M,
      src = null;
    for (const flat of flats ?? []) {
      const apart = Math.hypot(flat.x - light.x, flat.y - light.y, flat.z - light.z);
      if (apart > best) continue;
      best = apart;
      src = sourceHue(flat.record);
    }
    return src ? hueOf([src[0] * tone[0], src[1] * tone[1], src[2] * tone[2]]) : tone;
  });
}

const _out = new Float32Array(3);
/**
 * A light's colour under its mood: the base colour's brightness in the light's hue. A light with no hue (`moodHue`
 * unset: moods off, or a light the layout did not hang) keeps the base. The answer is a shared scratch: read it before
 * the next call.
 */
export function moodColor(base, light) {
  const lightHue = light?.moodHue;
  if (!lightHue) return base;
  const y = luma(base);
  _out[0] = y * lightHue[0];
  _out[1] = y * lightHue[1];
  _out[2] = y * lightHue[2];
  return _out;
}

/** The ambient under the type's tone: its brightness, the type's hue. */
export function moodAmbient(rgb, hue) {
  const y = luma(rgb);
  return [y * hue[0], y * hue[1], y * hue[2]];
}
