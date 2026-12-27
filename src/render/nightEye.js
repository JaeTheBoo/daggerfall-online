// @ts-check
// Night Eye, a potion's: the dark brightens while it lasts. The renderer draws its ambient light, the flat one and a
// dungeon's trilight, lifted toward its own default ambient, each colour in its own hue. A light already that bright
// stays as it is, and so does a black one. Every lifted light remembers the scene's own beneath it, so a pass that
// saves the light and puts it back never lifts it twice. The page alone draws it.

/** The level a dark ambient's brightest channel is lifted to: the renderer's own default ambient. */
export const NIGHT_EYE_LEVEL = 0.45;

/** The most a dark ambient is multiplied by. */
export const NIGHT_EYE_MAX_GAIN = 6;

/** Each lifted light, and the scene's own it was lifted from. */
const LIFTED = new WeakMap();

/** @typedef {{ sky: Float32Array<ArrayBuffer>, ground: Float32Array<ArrayBuffer> }} Trilight */

/**
 * A colour as Night Eye shows it: scaled so its brightest channel reaches NIGHT_EYE_LEVEL, at most NIGHT_EYE_MAX_GAIN
 * times, never darker.
 * @param {ArrayLike<number>} src the colour
 * @returns {Float32Array<ArrayBuffer>} a new colour
 */
export function nightEyeColour(src) {
  const top = Math.max(src[0], src[1], src[2]);
  const gain = top > 0 && top < NIGHT_EYE_LEVEL ? Math.min(NIGHT_EYE_MAX_GAIN, NIGHT_EYE_LEVEL / top) : 1;
  return new Float32Array([src[0] * gain, src[1] * gain, src[2] * gain]);
}

/**
 * The scene's own light under a lifted one, or the light itself when it was never lifted.
 * @template T
 * @param {T} light
 * @returns {T}
 */
export const sceneLightOf = (light) => (light && typeof light === 'object' && LIFTED.get(light)) || light;

/**
 * The flat ambient Night Eye draws: the scene's own, lifted anew each time, so a colour its owner changes in place is
 * followed.
 * @param {ArrayLike<number>} current the renderer's ambient now, lifted or not
 * @returns {Float32Array<ArrayBuffer>}
 */
export function nightEyeAmbient(current) {
  const own = sceneLightOf(current);
  const lit = nightEyeColour(own);
  LIFTED.set(lit, own);
  return lit;
}

/**
 * The trilight Night Eye draws: the scene's own, lifted once for each trilight set (the renderer copies a trilight
 * when it is set, so it never changes in place). Null stays null.
 * @param {Trilight|null} current
 * @returns {Trilight|null}
 */
export function nightEyeTrilight(current) {
  if (!current || LIFTED.has(current)) return current;
  const lit = { sky: nightEyeColour(current.sky), ground: nightEyeColour(current.ground) };
  LIFTED.set(lit, current);
  return lit;
}
