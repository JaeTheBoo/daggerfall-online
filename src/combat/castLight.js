// @ts-check
// A SPELL'S LIGHT, ONE SCHEME FOR EVERY VIEW. Each element's light is drawn in the colours Daggerfall's casting archive
// draws it in, read off that archive in even shares of its brightness (tools/sprite-forge/fpspell.py `fit_ramps`). The
// first-person hands' light is drawn from this table, so a cast seen from outside reads the same table, and one element
// shows one set of colours whichever way it is seen.
import LIGHTS from '../../tools/sprite-forge/specs/CAST-elements.json' with { type: 'json' };
import { CAST_LIGHTS } from './castForge.js';

/** An element's light: its colours in even shares of its brightness, dimmest first; null for no element.
 *  @param {unknown} element the classic element index (fpsSpellCasting.js ELEMENT_TYPES) @returns {number[][] | null} */
export function castLightRamp(element) {
  const name = Number.isInteger(element) ? CAST_LIGHTS[/** @type {number} */ (element)] : undefined;
  return name ? LIGHTS[name].rgb : null;
}

/**
 * The colour an element's light is drawn in at `share` of its brightness (0 its dimmest, 1 its brightest), in whole
 * numbers; null for no element. Each colour on the ramp stands at the middle of its share.
 * @param {unknown} element @param {number} share
 */
export function castLightRgb(element, share) {
  const ramp = castLightRamp(element);
  if (!ramp) return null;
  const clamped = Math.min(1, Math.max(0, Number(share) || 0));
  const at = Math.min(ramp.length - 1, Math.max(0, clamped * ramp.length - 0.5));
  const below = Math.floor(at), above = Math.min(below + 1, ramp.length - 1), along = at - below;
  return ramp[below].map((channel, i) => Math.round(channel + (ramp[above][i] - channel) * along));
}
