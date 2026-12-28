// @ts-check
// The held map's kept tiles of the land past the Bay (tamrielTiles.js) over their one painter: on the tile workers where
// there are any (ink/tilePool.js), on the page a step a frame where there are none.
import { createTamrielTiles, TILE_PX } from './tamrielTiles.js';
import { paintPastBay, pastBayMarks, pastBayStamp } from './tamrielInk.js';
import { tilePool, restTilePool } from './ink/tilePool.js';

/** @typedef {import('./ink/tilePaintJob.js').TileRequest} TileRequest */

/**
 * What a worker paints a tile from: its view, the paint's own options, and the places' marks, read here.
 * @param {TileRequest['view']} view @param {number} dpr @param {any} opts paintPastBay's
 * @returns {TileRequest}
 */
export function tileRequest(view, dpr, opts) {
  const { band, filters, inks } = opts,
    side = TILE_PX / dpr;
  return {
    view,
    dpr,
    paint: { band, filters, inks },
    marks: pastBayMarks(view, { ...opts, paperW: side, paperH: side }),
  };
}

/**
 * The tiles for a map that opens: createTamrielTiles over paintPastBay and its word. `clear` lets them go with the map.
 * @param {ReturnType<typeof tilePool>} [pool] the tests' own pool
 */
export function createPastBayTiles(pool = tilePool()) {
  const tiles = createTamrielTiles({
    paint: (ctx, view, paperW, paperH, opts, job) => paintPastBay(ctx, view, { ...opts, paperW, paperH }, job),
    stamp: pastBayStamp,
    away: {
      get isOpen() {
        return pool.isOpen;
      },
      paint: (view, dpr, opts) => pool.paint(() => tileRequest(view, dpr, opts)),
    },
  });
  return {
    ...tiles,
    clear() {
      tiles.clear();
      restTilePool();
    },
  };
}
