// @ts-check
// The frame: one grid that holds the whole of Tamriel, with Daggerfall's own 1000 x 500 map standing in it unchanged.
// A frame pixel is a Bay pixel, 819.2 m of ground, so a point of the Bay is a point of Tamriel by one offset and no
// scale: every pixel, pose and mark the game keeps stays what it was. The continent is laid out in map squares on the
// lore land's grid (loreLandData.js), PICTURE_W x PICTURE_H squares of PIXELS_PER_PICTURE_UNIT Bay pixels, with the Bay
// at BAY_ORIGIN. Every reader converts through the functions below, which read the live fit (setTamrielFit).

import { MAP_WIDTH, MAP_HEIGHT } from '../../formats/woodsFile.js';
/** The continent's grid of map squares: the lore land's (loreLandData.js pictureWidth, pictureHeight). */
export const PICTURE_W = 320;
export const PICTURE_H = 256;
/** Bay pixels a map square: the lore land's registration of the Bay on the heightmap (loreLandData.js bayPixelsPerUnit). */
export const PIXELS_PER_PICTURE_UNIT = 15.458937;
/** The continent's grid, in Bay pixels (819.2 m each). */
export const TAMRIEL_W = PICTURE_W * PIXELS_PER_PICTURE_UNIT; // 4947
export const TAMRIEL_H = PICTURE_H * PIXELS_PER_PICTURE_UNIT; // 3957
/** The Bay's own map, as the frame knows it: WOODS.WLD's 1000 x 500. */
export const BAY_W = MAP_WIDTH;
export const BAY_H = MAP_HEIGHT;
/** Where the Bay's pixel (0, 0) stands on the continent's grid, in Bay pixels from its corner: the lore land's
 *  bayOrigin, map square (65.125, 79.375), at the scale. */
export const BAY_ORIGIN = Object.freeze({ x: 65.125 * PIXELS_PER_PICTURE_UNIT, y: 79.375 * PIXELS_PER_PICTURE_UNIT });

/** The live fit: the Bay's origin (Bay pixels from the frame's corner) and the scale (Bay pixels a map square) every
 *  conversion reads. The lore land's own until a caller installs another (a test's); `null` puts it back. */
let _fit = { ox: BAY_ORIGIN.x, oy: BAY_ORIGIN.y, ppu: PIXELS_PER_PICTURE_UNIT };
export function setTamrielFit(fit) {
  _fit =
    fit && Number.isFinite(fit.ox) && Number.isFinite(fit.oy) && fit.ppu > 0
      ? { ox: fit.ox, oy: fit.oy, ppu: fit.ppu }
      : { ox: BAY_ORIGIN.x, oy: BAY_ORIGIN.y, ppu: PIXELS_PER_PICTURE_UNIT };
}
export const tamrielFit = () => _fit;
/** The continent's grid at the live scale, Bay pixels. */
export const tamrielSize = () => ({ w: PICTURE_W * _fit.ppu, h: PICTURE_H * _fit.ppu });

/** The kilometres a map pixel spans: MapsFile's own 32768 world units at 40 a metre (net/wire.js PIXEL_UNITS), held to
 *  the wire's units by test/ui/tamriel.test.js. Not imported from the wire: the terrain worker reads this module, and
 *  the wire would drag twenty modules into its bundle. */
export const KM_PER_PIXEL = 0.8192;

/** A Bay pixel's place on the continent's grid. Fractions allowed: a point, not only a pixel. */
export function bayToTamriel(x, y) {
  return [x + _fit.ox, y + _fit.oy];
}
/** A point of the continent's grid in the Bay's own coordinates (negative west and north of the Bay). */
export function tamrielToBay(tx, ty) {
  return [tx - _fit.ox, ty - _fit.oy];
}
/** A point in map squares in the Bay's coordinates - what the held map draws in. */
export function pictureToBay(px, py) {
  return [px * _fit.ppu - _fit.ox, py * _fit.ppu - _fit.oy];
}
/** A Bay-coordinate point on the picture grid - the inverse of pictureToBay. */
export function bayToPicture(x, y) {
  return [(x + _fit.ox) / _fit.ppu, (y + _fit.oy) / _fit.ppu];
}
/** Is a Bay-coordinate point on the Bay's own map - the data's ground, where nothing authored is drawn? */
export function inBay(x, y) {
  return x >= 0 && y >= 0 && x < BAY_W && y < BAY_H; // BAY-OWN: inBay itself
}
/** The Bay's rectangle on the picture grid: {x0, y0, x1, y1}, picture units. */
export function bayPictureRect() {
  const [x0, y0] = bayToPicture(0, 0);
  const [x1, y1] = bayToPicture(BAY_W, BAY_H);
  return { x0, y0, x1, y1 };
}
/** The whole frame in the Bay's coordinates: the box the held map may pan over when it shows the continent -
 *  {x0, y0, w, h}, with the Bay at (0, 0)..(BAY_W, BAY_H) inside it. */
export function tamrielFrameInBay() {
  const [x0, y0] = tamrielToBay(0, 0);
  const { w, h } = tamrielSize();
  return { x0, y0, w, h };
}
/** A length on the grid in kilometres - the continent's width, say. */
export const pixelsToKm = (px) => px * KM_PER_PIXEL;
