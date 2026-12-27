// @ts-check
// The title screen's one view: the whole continent from high over its middle, north up, under a mid-morning sun from
// the east, the provinces' borders inked and the Imperial City marked. Metres in the frame introTamriel.js measures
// (x east, y up, z south, the Imperial City at the origin). The picture is still, so every light here is a constant.
import { tamrielCentre, tamrielSpan } from './introTamriel.js';

const toRadians = (degrees) => (degrees * Math.PI) / 180;

/** The view looks down at this pitch from the south, steep enough that the land fills the frame and no sky shows. */
export const MAP_PITCH = toRadians(-78);
/** The view's horizontal field of view (radians). */
export const MAP_FOV = 1.04;
/** The narrowest aspect the view widens for: a narrower screen keeps this one's height and crops its sides. */
const NARROWEST_ASPECT = 0.45;

/**
 * How far the view stands from the land's middle (metres): the whole land between the letterbox's bars, its width
 * held on a narrow screen and its height on a wide one.
 * @param {number} [aspect] the screen's width over its height
 * @returns {number}
 */
export function mapDistance(aspect = 16 / 9) {
  const [width, height] = tamrielSpan();
  const halfVertical = Math.tan(MAP_FOV / 2) / Math.max(NARROWEST_ASPECT, aspect);
  return 0.93 * Math.max((width * 0.56) / Math.tan(MAP_FOV / 2), (height * 0.62) / (halfVertical * 0.89));
}

/**
 * The view's camera for a screen of this aspect: where it stands, what it looks at, its vertical field of view.
 * @param {number} [aspect] the screen's width over its height
 * @returns {{ eye: number[], aim: number[], fov: number }}
 */
export function titleCamera(aspect = 16 / 9) {
  const [centreX, centreZ] = tamrielCentre();
  const distance = mapDistance(aspect);
  const aim = [centreX, 0, centreZ];
  const eye = [centreX, -Math.sin(MAP_PITCH) * distance, centreZ + Math.cos(MAP_PITCH) * distance];
  const fov = 2 * Math.atan(Math.tan(MAP_FOV / 2) / Math.max(NARROWEST_ASPECT, aspect));
  return { eye, aim, fov };
}

/** The sun's height over the horizon and its bearing clockwise from north (radians). */
const SUN_ELEVATION = toRadians(23.9);
const SUN_BEARING = toRadians(96);

/**
 * The light over the view, in the renderer's linear units: the sun (a unit vector toward it) and its colour, the sky's
 * and the ground's ambient light, a thin mist and haze, a few clouds over the land, the borders inked,
 * the Imperial City's mark lit, and the grade's warmth. `time` is the shaders' clock for their noise.
 */
export const TITLE_ATMOSPHERE = Object.freeze({
  sun: Object.freeze([
    Math.sin(SUN_BEARING) * Math.cos(SUN_ELEVATION),
    Math.sin(SUN_ELEVATION),
    -Math.cos(SUN_BEARING) * Math.cos(SUN_ELEVATION),
  ]),
  sunCol: Object.freeze([1.0, 0.82, 0.63].map((share) => share * 2.35)),
  skyAmb: Object.freeze([0.19, 0.25, 0.35]),
  groundAmb: Object.freeze([0.08, 0.07, 0.05]),
  mist: 0.1,
  fogA: 1 / 32000,
  fogH: 1700,
  clouds: 0.18,
  borders: 1,
  marker: 1,
  warm: 0.8,
  time: 47.714,
});
