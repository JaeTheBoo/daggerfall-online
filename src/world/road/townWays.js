// @ts-check
// A TOWN'S WAYS WORN INTO ITS GROUND: its streets, lanes, square and fields laid on the tile corners before the marching
// squares run, as the curves' tracks and the jungle's trails are - so every edge is the squares' own blend at any angle,
// never a block's stamped strip. A street and a lane wear the land to dirt, a town's square is laid in stone and a
// village's worn to earth, a field is ploughed earth. The frame is the pixel's tiles: x east and y north, 0 to 128, a corner (x, y) the tileData index
// x + y * 129 (world/terrain/terrainTiles.js assignTiles). Deterministic: sums, products and Math.sqrt alone.

const WATER = 0,
  DIRT = 1,
  STONE = 3;
/** The least half width a way is worn to, tiles: a band any narrower slips between corners on a diagonal. */
export const WAY_HALF_MIN = Object.freeze({ street: 0.9, lane: 0.75 });

/** A point's distance to a segment from (fromX, fromY) to (toX, toY), tiles. */
function segDist(x, y, fromX, fromY, toX, toY) {
  const alongX = toX - fromX,
    alongY = toY - fromY,
    length2 = alongX * alongX + alongY * alongY;
  let part = length2 > 0 ? ((x - fromX) * alongX + (y - fromY) * alongY) / length2 : 0;
  part = part < 0 ? 0 : part > 1 ? 1 : part;
  const dx = x - fromX - part * alongX,
    dy = y - fromY - part * alongY;
  return Math.sqrt(dx * dx + dy * dy);
}

/** Whether a point lies in a convex quad (its corners in turn, either way round). */
function inQuad(quad, x, y) {
  let sign = 0;
  for (let k = 0; k < 8; k += 2) {
    const fromX = quad[k],
      fromY = quad[k + 1],
      toX = quad[(k + 2) % 8],
      toY = quad[(k + 3) % 8];
    const cross = (toX - fromX) * (y - fromY) - (toY - fromY) * (x - fromX);
    if (cross === 0) continue;
    if (sign === 0) sign = cross > 0 ? 1 : -1;
    else if ((cross > 0 ? 1 : -1) !== sign) return false;
  }
  return true;
}

/**
 * Wear a town's ways into a pixel's tile corners: `streets` and `lanes` each [ax, ay, bx, by, half] (tiles), `squares`
 * each [cx, cy, r, paved] (stone, or a village's earth), `fields` each four corners in turn. Water keeps its corners. `paths` (the grass's mask) is told each
 * tile a street, a lane or a square wore two corners of; `touched`, each tile any way wore one of that no painter before
 * held (roadLine.js stampWays draws those). Answers how many corners it laid. @param {Uint8Array} tileData 129 x 129
 * @param {{ streets?: number[][], lanes?: number[][], squares?: number[][], fields?: number[][] }} ways
 * @param {?Uint8Array} [paths] 128 x 128 @param {number} [tdDim] @param {?Uint8Array} [touched] 128 x 128
 */
export function paintTownWays(tileData, ways, paths = null, tdDim = 129, touched = null) {
  const last = tdDim - 1,
    worn = new Uint8Array(tdDim * tdDim);
  let laid = 0;
  const lay = (x, y, ground, way) => {
    const i = x + y * tdDim;
    if (tileData[i] === WATER) return;
    tileData[i] = ground;
    if (way) worn[i] = 1;
    if (touched)
      for (const [tileX, tileY] of [[x - 1, y - 1], [x, y - 1], [x - 1, y], [x, y]])
        if (tileX >= 0 && tileY >= 0 && tileX < last && tileY < last && !paths?.[tileY * last + tileX]) touched[tileY * last + tileX] = 1;
    laid++;
  };
  const lo = (value) => Math.max(0, value),
    hi = (value) => Math.min(last, value);
  // a field first, so a way across it wears its own band
  for (const quad of ways.fields ?? []) {
    const cornersX = [quad[0], quad[2], quad[4], quad[6]],
      cornersY = [quad[1], quad[3], quad[5], quad[7]];
    for (let y = lo(Math.ceil(Math.min(...cornersY))); y <= hi(Math.floor(Math.max(...cornersY))); y++)
      for (let x = lo(Math.ceil(Math.min(...cornersX))); x <= hi(Math.floor(Math.max(...cornersX))); x++)
        if (inQuad(quad, x, y)) lay(x, y, DIRT, false);
  }
  const band = (segs, least) => {
    for (const [fromX, fromY, toX, toY, half] of segs ?? []) {
      const reach = half > least ? half : least;
      for (let y = lo(Math.floor(Math.min(fromY, toY) - reach)); y <= hi(Math.ceil(Math.max(fromY, toY) + reach)); y++)
        for (let x = lo(Math.floor(Math.min(fromX, toX) - reach)); x <= hi(Math.ceil(Math.max(fromX, toX) + reach)); x++)
          if (segDist(x, y, fromX, fromY, toX, toY) <= reach) lay(x, y, DIRT, true);
    }
  };
  band(ways.lanes, WAY_HALF_MIN.lane);
  band(ways.streets, WAY_HALF_MIN.street);
  for (const [midX, midY, radius, paved = 1] of ways.squares ?? []) {
    for (let y = lo(Math.floor(midY - radius)); y <= hi(Math.ceil(midY + radius)); y++)
      for (let x = lo(Math.floor(midX - radius)); x <= hi(Math.ceil(midX + radius)); x++) {
        const dx = x - midX,
          dy = y - midY;
        if (dx * dx + dy * dy <= radius * radius) lay(x, y, paved ? STONE : DIRT, true);
      }
  }
  if (paths)
    for (let y = 0; y < last; y++)
      for (let x = 0; x < last; x++) {
        const i = x + y * tdDim;
        if (worn[i] + worn[i + 1] + worn[i + tdDim] + worn[i + tdDim + 1] >= 2) paths[y * last + x] = 1;
      }
  return laid;
}
