// @ts-check
// One tile of the land past the Bay painted on a map worker: the page's own painter (pastBayPaint.js) run to its end
// on a canvas off the page, its picture handed back whole.
import { TILE_PX } from '../tamrielTiles.js';
import { createCoverage } from '../inkRaster.js';
import { pastBayJob } from './pastBayPaint.js';

/**
 * A tile as the page asks for it: its view (its corner and its level's scale), the device's pixels a paper pixel, the
 * paint's own options and the places' marks the page read for it.
 * @typedef {{ view: import('./pen.js').View, dpr: number,
 *   marks: import('./pastBayPaint.js').PlaceMark[], paint: { band: string, filters: any, inks: any } }} TileRequest
 */

/** A painter that keeps its scratch canvas, its mask and its pixels between tiles.
 *  @param {(side: number) => any} makeCanvas a square canvas off the page */
export function createTilePainter(makeCanvas) {
  const canvas = makeCanvas(TILE_PX),
    scratch = makeCanvas(TILE_PX),
    coverage = createCoverage(TILE_PX, TILE_PX),
    pixels = new Uint8ClampedArray(TILE_PX * TILE_PX * 4);
  /** A canvas cleared, its context at the tile's transform. */
  const blank = (/** @type {any} */ target, /** @type {number} */ dpr) => {
    // the page's own kind of canvas, never read back, so a tile's lines are the sheet's to the pixel
    const ctx = target.getContext('2d');
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.clearRect(0, 0, TILE_PX, TILE_PX);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    return ctx;
  };
  /**
   * The tile painted. Answers the canvas, for its caller to take the picture off.
   * @param {TileRequest} request
   */
  return ({ view, dpr, paint, marks }) => {
    const side = TILE_PX / dpr;
    const job = { scratch: () => blank(scratch, dpr), coverage: () => coverage, pixels: () => pixels };
    const steps = pastBayJob(
      blank(canvas, dpr),
      view,
      { ...paint, paperW: side, paperH: side, marks: () => marks },
      job,
    );
    while (!steps.next().done);
    return canvas;
  };
}
