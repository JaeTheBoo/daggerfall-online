// @ts-check
// A WATER BODY IS A LEVEL, NOT A TILE. A grid vertex the tiles mark as water stands at its body's level -
// the body's own law where one speaks (the sea, World 2.0, Cyrodiil: `levelAt`), else the uncarved ground - and the dry
// vertices beside it borrow that level, never above their own ground, so the plane runs on into the bank and the
// ground cuts it there. The sheet stands at the level; where it runs on over ground no higher than it, a smoothed cut
// field ends it, and on a rising bank the smoothed rise does. Drawn only: the feet and the townsfolk read the law's table.
import { WATER_DRAW_MASK_TABLE, RISE_MAX } from './waterCorners.js';
import { CLIP_SENTINEL } from '../terrain/terrainSurface.js';
import { SCALED_OCEAN_ELEVATION, STREAMING_TERRAIN_SCALE } from '../terrain/terrainSampler.js';

/** The sea's level in the scene: the kernel's ocean clamp at the streamed scale (34). */
export const SEA_LEVEL_Y = Math.fround(SCALED_OCEAN_ELEVATION * STREAMING_TERRAIN_SCALE);
/** How near the sea's level a vertex's ground stands to be the sea (the clamp, through a float). */
export const SEA_GROUND_EPSILON = 0.01;
/** How far a borrowing vertex's ground must stand over the level for the ground, not the cut field, to end the water
 *  there: past the sheet's lift and its calmest swell, so the depth test meets the plane inside the cell. */
export const DEPTH_CUT_RISE = 0.25;

/**
 * Each vertex's share of the tiles meeting it that call that corner water (the draw's table): 0 none, 1 all. A tile past
 * the map is no vote - each pixel marks its seam by its own tiles, so the two sides agree wherever both are water (the
 * bed's halo cannot see a painted river). A Deep Waters clip is the open sea, water at every corner.
 * @param {Uint8Array} bytes the converted tilemap, `tileDim` a row
 * @param {{stride?: number, tileDim?: number, width?: number, height?: number, table?: Uint8Array|number[]}} [o]
 * @returns {Float32Array|null} (width/stride + 1) x (height/stride + 1), x fastest; null where no tile is water
 */
export function waterVotes(
  bytes,
  { stride = 1, tileDim = 128, width = tileDim, height = tileDim, table = WATER_DRAW_MASK_TABLE } = {},
) {
  const gridColumns = width / stride + 1,
    gridRows = height / stride + 1,
    votes = new Float32Array(gridColumns * gridRows);
  /** a tile's corner bits, or -1 for no vote */
  const bitsAt = (tileX, tileZ) => {
    if (!(tileX >= 0 && tileZ >= 0 && tileX < width && tileZ < height)) return -1;
    return bitsOf(bytes[tileZ * tileDim + tileX], table);
  };
  let any = false;
  for (let vertexZ = 0; vertexZ < gridRows; vertexZ++) {
    const cornerZ = vertexZ * stride;
    for (let vertexX = 0; vertexX < gridColumns; vertexX++) {
      const cornerX = vertexX * stride,
        southWest = bitsAt(cornerX - 1, cornerZ - 1),
        southEast = bitsAt(cornerX, cornerZ - 1),
        northWest = bitsAt(cornerX - 1, cornerZ),
        northEast = bitsAt(cornerX, cornerZ);
      const wet =
        (southWest >= 0 && southWest & 8 ? 1 : 0) +
        (southEast >= 0 && southEast & 4 ? 1 : 0) +
        (northWest >= 0 && northWest & 2 ? 1 : 0) +
        (northEast >= 0 && northEast & 1 ? 1 : 0);
      if (!wet) continue;
      votes[vertexZ * gridColumns + vertexX] =
        wet /
        ((southWest >= 0 ? 1 : 0) + (southEast >= 0 ? 1 : 0) + (northWest >= 0 ? 1 : 0) + (northEast >= 0 ? 1 : 0));
      any = true;
    }
  }
  return any ? votes : null;
}

/** The ground's two triangles meet on a quad's (0,0)-(1,1) diagonal (terrainSurface.js buildTerrainIndices), so the
 *  ground under a quad's centre is that diagonal's middle. */
const centreGround = (pos, firstCorner, farCorner) => (pos[firstCorner * 3 + 1] + pos[farCorner * 3 + 1]) / 2;
const corners = (mask) => ((mask & 1) + ((mask >> 1) & 1) + ((mask >> 2) & 1) + ((mask >> 3) & 1)) / 4;

/**
 * THE LEVELS: a vertex the tiles mark takes `levelAt`'s level (vx, vz and its uncarved ground; NaN for none) or its
 * uncarved ground; a dry vertex beside one borrows its neighbours' mean, never above its own ground. The cut: 1 - 2 x
 * the vote share at the water's vertices; at a borrowing vertex -1 where its ground rises through the plane (the depth
 * test is the shore there), 1 where the plane runs on over it (the cut field ends it). NaN levels hold none.
 * @param {{grid: Float32Array, gx: number, gz: number, votes: Float32Array, levelAt?: ?((vx: number, vz: number, y: number) => number)}} o
 * @returns {{level: Float32Array, cut: Float32Array}}
 */
export function waterLevels({ grid, gx: gridColumns, gz: gridRows, votes, levelAt = null }) {
  const n = gridColumns * gridRows,
    level = new Float32Array(n).fill(NaN),
    cut = new Float32Array(n);
  for (let vertexZ = 0; vertexZ < gridRows; vertexZ++) {
    for (let vertexX = 0; vertexX < gridColumns; vertexX++) {
      const i = vertexZ * gridColumns + vertexX;
      if (!(votes[i] > 0)) continue;
      const own = levelAt ? levelAt(vertexX, vertexZ, grid[i * 3 + 1]) : NaN;
      level[i] = Number.isFinite(own) ? own : grid[i * 3 + 1];
      cut[i] = 1 - 2 * votes[i];
    }
  }
  for (let z = 0; z < gridRows; z++) {
    for (let x = 0; x < gridColumns; x++) {
      const i = z * gridColumns + x;
      if (votes[i] > 0) continue;
      let sum = 0,
        k = 0;
      for (let dz = -1; dz <= 1; dz++)
        for (let dx = -1; dx <= 1; dx++) {
          const neighbourX = x + dx,
            neighbourZ = z + dz;
          if (
            neighbourX < 0 ||
            neighbourZ < 0 ||
            neighbourX >= gridColumns ||
            neighbourZ >= gridRows ||
            !(votes[neighbourZ * gridColumns + neighbourX] > 0)
          )
            continue;
          sum += level[neighbourZ * gridColumns + neighbourX];
          k++;
        }
      if (!k) continue;
      const y = grid[i * 3 + 1];
      level[i] = Math.min(sum / k, y);
      cut[i] = y > level[i] + DEPTH_CUT_RISE ? -1 : 1;
    }
  }
  return { level, cut };
}

/**
 * THE SHEET at its level: a quad whose four corners hold a level, one the water's own, as four triangles about its centre
 * (the tile's own water there). Attributes: the level; the depth over the carved `ground` and the shading's (never under
 * `bedDepths`); the cut (waterLevels'); `sea`, the clip's share about a vertex and its standing at the sea's level.
 * `shore` (stride 1): r the cut (COAST_EDGE's by the cap), g the bed's own water, b the clip's share, a the bank's rise.
 * @param {{grid: Float32Array, ground: Float32Array, gx: number, gz: number, votes: Float32Array, level: Float32Array, cut: Float32Array, bedDepths?: ?Float32Array, bytes: Uint8Array, stride?: number, tileDim?: number, table?: Uint8Array|number[], shoreAt?: ?((vx: number, vz: number) => number)}} o
 * @returns {{positions: Float32Array, depths: Float32Array, cut: Float32Array, sea: Float32Array, shore: ?{w: number, h: number, data: Uint8Array}, indices: Uint32Array}|null}
 */
export function waterSheet({
  grid,
  ground,
  gx: gridColumns,
  gz: gridRows,
  votes,
  level,
  cut,
  bedDepths = null,
  bytes,
  stride = 1,
  tileDim = 128,
  table = WATER_DRAW_MASK_TABLE,
  shoreAt = null,
}) {
  const n = gridColumns * gridRows;
  const quads = [];
  for (let z = 0; z < gridRows - 1; z++) {
    for (let x = 0; x < gridColumns - 1; x++) {
      const vertex00 = z * gridColumns + x,
        vertex10 = vertex00 + 1,
        vertex01 = vertex00 + gridColumns,
        vertex11 = vertex01 + 1;
      if (!(
        Number.isFinite(level[vertex00]) &&
        Number.isFinite(level[vertex10]) &&
        Number.isFinite(level[vertex01]) &&
        Number.isFinite(level[vertex11])
      ))
        continue;
      if (!(votes[vertex00] > 0 || votes[vertex10] > 0 || votes[vertex01] > 0 || votes[vertex11] > 0)) continue;
      quads.push(vertex00);
    }
  }
  if (!quads.length) return null;
  const total = n + quads.length,
    positions = new Float32Array(total * 3),
    depths = new Float32Array(total * 2),
    cuts = new Float32Array(total),
    sea = new Float32Array(total * 2);
  const shade = (i) => Math.max(level[i] - ground[i * 3 + 1], bedDepths ? bedDepths[i] : 0);
  const tilesWide = (gridColumns - 1) * stride,
    tilesDeep = (gridRows - 1) * stride;
  for (let i = 0; i < n; i++) {
    if (!Number.isFinite(level[i])) continue;
    const col = i % gridColumns,
      row = (i - col) / gridColumns;
    positions[i * 3] = grid[i * 3];
    positions[i * 3 + 1] = level[i];
    positions[i * 3 + 2] = grid[i * 3 + 2];
    depths[i * 2] = level[i] - ground[i * 3 + 1];
    depths[i * 2 + 1] = shade(i);
    cuts[i] = cut[i];
    sea[i * 2] = clipShare(
      bytes,
      col * stride - 1,
      row * stride - 1,
      col * stride + 1,
      row * stride + 1,
      tilesWide,
      tilesDeep,
      tileDim,
    );
    sea[i * 2 + 1] = level[i] === SEA_LEVEL_Y ? 1 : 0;
  }
  const centre = (x, z) => {
    const corner = z * gridColumns + x,
      at = (i) => (Number.isFinite(level[i]) ? cut[i] : 1);
    const mean = (at(corner) + at(corner + 1) + at(corner + gridColumns) + at(corner + gridColumns + 1)) / 4;
    return stride === 1 ? Math.min(mean, 1 - 2 * corners(bitsOf(bytes[z * tileDim + x], table))) : mean;
  };
  const indices = new Uint32Array(quads.length * 12);
  // Water with no bed under it - no vertex deeper than its ground, none by the clip - shades at NO_BED_DEPTH: a film
  // of shallows would read as foam lace from bank to bank
  const film = filmOf(quads, gridColumns, n, (i) => depths[i * 2 + 1] > 0 || sea[i * 2] > 0);
  for (let i = 0; i < n; i++) if (film[i]) depths[i * 2 + 1] = NO_BED_DEPTH;
  quads.forEach((vertex00, quadIndex) => {
    const vertex10 = vertex00 + 1,
      vertex01 = vertex00 + gridColumns,
      vertex11 = vertex01 + 1,
      centreVertex = n + quadIndex,
      x = vertex00 % gridColumns,
      z = (vertex00 - x) / gridColumns;
    const centreLevel = (level[vertex00] + level[vertex10] + level[vertex01] + level[vertex11]) / 4,
      depth = centreLevel - centreGround(ground, vertex00, vertex11);
    positions[centreVertex * 3] = (grid[vertex00 * 3] + grid[vertex11 * 3]) / 2;
    positions[centreVertex * 3 + 1] = centreLevel;
    positions[centreVertex * 3 + 2] = (grid[vertex00 * 3 + 2] + grid[vertex11 * 3 + 2]) / 2;
    depths[centreVertex * 2] = depth;
    depths[centreVertex * 2 + 1] = Math.max(
      depth,
      (depths[vertex00 * 2 + 1] + depths[vertex10 * 2 + 1] + depths[vertex01 * 2 + 1] + depths[vertex11 * 2 + 1]) / 4,
    );
    cuts[centreVertex] = centre(x, z);
    sea[centreVertex * 2] = clipShare(
      bytes,
      x * stride,
      z * stride,
      (x + 1) * stride,
      (z + 1) * stride,
      tilesWide,
      tilesDeep,
      tileDim,
    );
    sea[centreVertex * 2 + 1] =
      (sea[vertex00 * 2 + 1] + sea[vertex10 * 2 + 1] + sea[vertex01 * 2 + 1] + sea[vertex11 * 2 + 1]) / 4;
    const offset = quadIndex * 12;
    indices[offset] = centreVertex;
    indices[offset + 1] = vertex00;
    indices[offset + 2] = vertex01;
    indices[offset + 3] = centreVertex;
    indices[offset + 4] = vertex01;
    indices[offset + 5] = vertex11;
    indices[offset + 6] = centreVertex;
    indices[offset + 7] = vertex11;
    indices[offset + 8] = vertex10;
    indices[offset + 9] = centreVertex;
    indices[offset + 10] = vertex10;
    indices[offset + 11] = vertex00;
  });
  let shore = null;
  if (stride === 1) {
    const quadCount = (gridColumns - 1) * (gridRows - 1),
      cutAt = new Float32Array(n),
      wet = new Float32Array(n),
      open = new Float32Array(n),
      rise = new Float32Array(n),
      atSea = new Float32Array(n);
    const cutMid = new Float32Array(quadCount),
      wetMid = new Float32Array(quadCount),
      openMid = new Float32Array(quadCount),
      riseMid = new Float32Array(quadCount),
      atSeaMid = new Float32Array(quadCount),
      held = new Int8Array((2 * gridColumns - 1) * (2 * gridRows - 1));
    for (let i = 0; i < n; i++) {
      const col = i % gridColumns,
        row = (i - col) / gridColumns;
      cutAt[i] = Number.isFinite(level[i]) ? cut[i] : 1;
      wet[i] = 1 - 2 * (votes[i] > 0 ? votes[i] : 0);
      open[i] = clipShare(bytes, col - 1, row - 1, col + 1, row + 1, tilesWide, tilesDeep, tileDim);
      rise[i] = Number.isFinite(level[i]) ? Math.max(0, ground[i * 3 + 1] - level[i]) : RISE_MAX;
      atSea[i] = level[i] === SEA_LEVEL_Y ? 1 : 0;
    }
    const under = (i) => ground[i * 3 + 1] <= level[i]; // the plane runs on over this corner (NaN: no)
    const clipped = (x, z) =>
        x < 0 || z < 0 || x >= gridColumns - 1 || z >= gridRows - 1 || bytes[z * tileDim + x] === CLIP_SENTINEL,
      cols = 2 * gridColumns - 1;
    for (let z = 0; z < gridRows - 1; z++) {
      for (let x = 0; x < gridColumns - 1; x++) {
        const near = z * gridColumns + x,
          k = z * (gridColumns - 1) + x,
          tile = bytes[z * tileDim + x],
          far = near + gridColumns + 1;
        cutMid[k] = centre(x, z);
        wetMid[k] = Math.min(
          (wet[near] + wet[near + 1] + wet[near + gridColumns] + wet[far]) / 4,
          1 - 2 * corners(bitsOf(tile, table)),
        );
        openMid[k] = tile === CLIP_SENTINEL ? 1 : 0;
        const meanLevel = (level[near] + level[near + 1] + level[near + gridColumns] + level[far]) / 4;
        riseMid[k] = Number.isFinite(meanLevel) ? Math.max(0, centreGround(ground, near, far) - meanLevel) : RISE_MAX;
        atSeaMid[k] = (atSea[near] + atSea[near + 1] + atSea[near + gridColumns] + atSea[far]) / 4;
        const mid = (2 * z + 1) * cols + 2 * x + 1;
        if (tile === CLIP_SENTINEL) {
          // a channel the cap clipped a tile wide: kept ground either side, the clip on along it - its spine water
          const alongZ = !clipped(x - 1, z) && !clipped(x + 1, z) && clipped(x, z - 1) && clipped(x, z + 1),
            alongX = !clipped(x, z - 1) && !clipped(x, z + 1) && clipped(x - 1, z) && clipped(x + 1, z);
          if (alongZ) held[mid - cols] = held[mid] = held[mid + cols] = -1;
          if (alongX) held[mid - 1] = held[mid] = held[mid + 1] = -1;
        } else if (
          bitsOf(tile, table) === 0 &&
          under(near) &&
          under(near + 1) &&
          under(near + gridColumns) &&
          under(far)
        )
          held[mid] = 1;
      }
    }
    if (shoreAt) lawShore(shoreAt, gridColumns, gridRows, votes, cutAt, wet, cutMid, wetMid);
    const cutField = shoreMap(gridColumns, gridRows, cutAt, cutMid).field,
      wetField = shoreMap(gridColumns, gridRows, wet, wetMid).field,
      openMap = shoreMap(gridColumns, gridRows, open, openMid, OPEN_SIGMA, Infinity);
    const riseField = shoreMap(gridColumns, gridRows, rise, riseMid, RISE_SIGMA, Infinity).field,
      seaField = shoreMap(gridColumns, gridRows, atSea, atSeaMid, RISE_SIGMA, Infinity).field,
      data = new Uint8Array(openMap.field.length * 4);
    for (let k = 0; k < openMap.field.length; k++) {
      // By the cap's clip the sea ends on the clip's smoothed share, and the ground under it keeps its own art
      const share = openMap.field[k],
        coast = seaField[k] * Math.min(1, COAST_NEAR * share),
        line = Math.max(-1, Math.min(1, (COAST_EDGE - share) * COAST_RAMP));
      // Held however the blur pulls: a clipped channel a tile wide keeps its water down its spine, and a dry tile the
      // plane runs on over (a causeway) its dry centre - but not by the cap's coast, whose line rounds over its tiles
      const own = held[k] < 0 || coast === 0 ? held[k] : 0;
      data[k * 4] = toByte(own || cutField[k] + (line - cutField[k]) * coast);
      data[k * 4 + 1] = toByte(own > 0 ? 1 : wetField[k] + (1 - wetField[k]) * coast);
      data[k * 4 + 2] = Math.round(openMap.field[k] * 255);
      data[k * 4 + 3] = Math.round(Math.min(1, riseField[k] / RISE_MAX) * 255);
    }
    shore = { w: openMap.w, h: openMap.h, data };
  }
  return { positions, depths, cut: cuts, sea, shore, indices };
}

/** The shading's depth of water no bed lies under (a pond or a stream a tile wide on ground never carved): a pond's
 *  tint, not a film's foam. */
export const NO_BED_DEPTH = 1.2;

/** The vertices of water no bed lies under, 1 each: every quad about them is in a body (quads joined by an edge) with
 *  no `deep` vertex. `across` the grid's row length. */
function filmOf(quads, across, n, deep) {
  const quadAt = new Map(quads.map((corner, quad) => [corner, quad])),
    body = new Int32Array(quads.length).fill(-1),
    bare = [];
  for (let first = 0; first < quads.length; first++) {
    if (body[first] >= 0) continue;
    const id = bare.length,
      stack = [first];
    let none = true;
    body[first] = id;
    while (stack.length) {
      const corner = quads[stack.pop()];
      if (deep(corner) || deep(corner + 1) || deep(corner + across) || deep(corner + across + 1)) none = false;
      for (const next of [corner - 1, corner + 1, corner - across, corner + across]) {
        const found = quadAt.get(next);
        if (found !== undefined && body[found] < 0) {
          body[found] = id;
          stack.push(found);
        }
      }
    }
    bare.push(none);
  }
  const film = new Uint8Array(n),
    kept = new Uint8Array(n);
  quads.forEach((corner, quad) => {
    for (const i of [corner, corner + 1, corner + across, corner + across + 1]) {
      if (bare[body[quad]]) film[i] = 1;
      else kept[i] = 1;
    }
  });
  for (let i = 0; i < n; i++) film[i] &= 1 - kept[i];
  return film;
}

/**
 * A LAW'S WATER'S OWN EDGE: where a law's water reaches (Cyrodiil's, World 2.0's - `shoreAt`, tiles from its edge, under 0
 * in it), the cut and the bed's own water are that distance, 2 a tile as a straight shore of tiles runs, not its tiles'
 * votes: a law's bank is as round as its law. A tile beside law water the paint left dry (a ford's road, a town's rect)
 * keeps its votes.
 */
function lawShore(shoreAt, across, down, votes, cutAt, wet, cutMid, wetMid) {
  const n = across * down,
    away = new Float32Array(n),
    left = new Uint8Array(n);
  for (let i = 0; i < n; i++) {
    const col = i % across;
    away[i] = shoreAt(col, (i - col) / across);
    left[i] = away[i] < 0 && !(votes[i] > 0) ? 1 : 0;
  }
  const skip = new Uint8Array(n);
  for (let z = 0; z < down - 1; z++)
    for (let x = 0; x < across - 1; x++) {
      const near = z * across + x,
        far = near + across + 1,
        k = z * (across - 1) + x;
      const corners4 = [near, near + 1, near + across, far];
      if (corners4.some((i) => left[i])) {
        for (const i of corners4) skip[i] = 1;
        continue;
      }
      const mid = shoreAt(x + 0.5, z + 0.5);
      if (!Number.isFinite(mid) || corners4.some((i) => !Number.isFinite(away[i]))) continue;
      cutMid[k] = wetMid[k] = edgeOf(mid);
    }
  for (let i = 0; i < n; i++) if (Number.isFinite(away[i]) && !skip[i]) cutAt[i] = wet[i] = edgeOf(away[i]);
}
/** A distance from a shore, tiles, as a cut: -1 a half tile into the water, 1 a half tile out of it. */
const edgeOf = (away) => Math.max(-1, Math.min(1, 2 * away));

/** The Gaussian's spread over the fan's field, in tiles - wide enough to round a tile's step into the
 *  coast's own line. */
export const SHORE_SIGMA = 0.6;
/** How far the smoothed field may stray from the fan's (a straight shore runs 2 a tile), so a stream or a
 *  pool a tile wide keeps its heart and a causeway its spine. */
export const SHORE_HOLD = 0.7;
/** The clip's share's spread, in tiles - the band over which the open sea's look fades in. */
export const OPEN_SIGMA = 1;
/** THE CAP'S COAST. By Deep Waters' clip the sea's water ends where the clip's smoothed share (`OPEN_SIGMA`) stands
 *  at COAST_EDGE, not on the votes: the clip's tiles are a staircase, its share a curve. The cut runs from 1 to -1
 *  over 2 / COAST_RAMP of share, and takes over within 1 / COAST_NEAR of share from the clip, at the sea's level. */
export const COAST_EDGE = 0.5;
export const COAST_RAMP = 8;
export const COAST_NEAR = 3;
/** THE BANK'S RISE - how far the drawn ground stands over the plane (0 under it), smoothed by RISE_SIGMA
 *  tiles, enough to iron out a triangle's zigzag; the texel holds 0 to RISE_MAX units (waterCorners.js, the program's
 *  read too), a vertex with no level the most. The program fades the water out on it (waterSurface.js RISE_FADE). */
export const RISE_SIGMA = 0.35;
export { RISE_MAX };

/**
 * A SHORE IS A LINE, NOT A TILE'S EDGE. The fan's field (`corner` at the vertices of a `gx` x `gz` grid,
 * `centre` at its quads' middles) on a lattice of half tiles, blurred by SHORE_SIGMA and held within SHORE_HOLD of
 * itself. The GPU reads it bilinear (renderer.js createWaterSheet), so the zero line - the shore - is a curve.
 * @param {number} gridColumns @param {number} gridRows @param {Float32Array} corner @param {Float32Array} centre
 * @param {number} [sigma] @param {number} [hold]
 * @returns {{w: number, h: number, field: Float32Array}} (2 gx - 1) x (2 gz - 1), x fastest
 */
export function shoreMap(gridColumns, gridRows, corner, centre, sigma = SHORE_SIGMA, hold = SHORE_HOLD) {
  const cols = 2 * gridColumns - 1,
    rows = 2 * gridRows - 1,
    fan = new Float32Array(cols * rows);
  for (let j = 0; j < rows; j++) {
    for (let i = 0; i < cols; i++) {
      const x = i >> 1,
        z = j >> 1,
        at = z * gridColumns + x;
      fan[j * cols + i] =
        i & 1
          ? j & 1
            ? centre[z * (gridColumns - 1) + x]
            : (corner[at] + corner[at + 1]) / 2
          : j & 1
            ? (corner[at] + corner[at + gridColumns]) / 2
            : corner[at];
    }
  }
  const spread = 2 * sigma,
    reach = Math.ceil(2.5 * spread),
    kernel = new Float32Array(2 * reach + 1);
  let sum = 0;
  for (let step = -reach; step <= reach; step++)
    sum += kernel[step + reach] = Math.exp(-(step * step) / (2 * spread * spread));
  for (let step = 0; step <= 2 * reach; step++) kernel[step] /= sum;
  const tmp = new Float32Array(cols * rows),
    field = new Float32Array(cols * rows);
  blurLine(fan, tmp, cols, rows, 1, cols, kernel, reach);
  blurLine(tmp, field, rows, cols, cols, 1, kernel, reach);
  for (let i = 0; i < cols * rows; i++) field[i] = Math.max(fan[i] - hold, Math.min(fan[i] + hold, field[i]));
  return { w: cols, h: rows, field };
}

/** One pass of a separable blur: `n` lines of `len` samples, `step` apart within a line and `across` between lines,
 *  the edge sample held past the end. */
function blurLine(src, dst, len, n, step, across, kernel, reach) {
  for (let line = 0; line < n; line++) {
    const base = line * across;
    for (let i = 0; i < len; i++) {
      let sum = 0;
      if (i >= reach && i < len - reach)
        for (let off = -reach, at = base + (i - reach) * step; off <= reach; off++, at += step)
          sum += kernel[off + reach] * src[at];
      else
        for (let off = -reach; off <= reach; off++)
          sum += kernel[off + reach] * src[base + Math.min(len - 1, Math.max(0, i + off)) * step];
      dst[base + i * step] = sum;
    }
  }
}

/** A field in -1..1 as a texel byte (0 at -1, 255 at 1). */
const toByte = (value) => Math.round((Math.max(-1, Math.min(1, value)) + 1) * 127.5);
/** The share of the tiles [x0, x1) x [z0, z1) inside the map (`width` x `height`) Deep Waters clipped. */
function clipShare(bytes, x0, z0, x1, z1, width, height, tileDim) {
  let k = 0,
    all = 0;
  for (let z = Math.max(0, z0); z < Math.min(height, z1); z++)
    for (let x = Math.max(0, x0); x < Math.min(width, x1); x++) {
      all++;
      if (bytes[z * tileDim + x] === CLIP_SENTINEL) k++;
    }
  return all ? k / all : 0;
}

/** The cut the GPU interpolates at (fx, fy) in a sheet's quad - its four triangles about the centre (`cc`), corners
 *  `c00` (0,0), `c10` (1,0), `c01` (0,1), `c11` (1,1): the JS twin, for the pins. */
export function fanCut(c00, c10, c01, c11, centreCut, fractionX, fractionY) {
  const dx = fractionX - 0.5,
    dy = fractionY - 0.5,
    absX = Math.abs(dx),
    absY = Math.abs(dy);
  if (absX === 0 && absY === 0) return centreCut;
  if (absX >= absY) {
    const along = dy / (2 * absX) + 0.5,
      a = dx < 0 ? c00 : c10,
      b = dx < 0 ? c01 : c11;
    return centreCut + 2 * absX * (a + (b - a) * along - centreCut);
  }
  const along = dx / (2 * absY) + 0.5,
    a = dy < 0 ? c00 : c01,
    b = dy < 0 ? c10 : c11;
  return centreCut + 2 * absY * (a + (b - a) * along - centreCut);
}

/** A tile's water corners (the draw's table) - all four for a Deep Waters clip, the open sea. */
const bitsOf = (b, table) => (b === CLIP_SENTINEL ? 15 : table[b]);

/** The sea's law as a level source: the sea's level where the uncarved ground stands at it (the kernel clamps the sea's
 *  ground up to it). */
export const seaLevelAt = (y) => (y <= SEA_LEVEL_Y + SEA_GROUND_EPSILON ? SEA_LEVEL_Y : NaN);

/** The buffers a sheet holds, for a worker's transfer list. */
export const sheetBuffers = (sheet) =>
  sheet
    ? [
        sheet.positions.buffer,
        sheet.depths.buffer,
        sheet.cut.buffer,
        sheet.sea.buffer,
        ...(sheet.shore ? [sheet.shore.data.buffer] : []),
        sheet.indices.buffer,
      ]
    : [];
