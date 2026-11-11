// @ts-check
// A ROAD DRAWN BY ITS OWN LINE, NOT ITS TILES. Every road, track, gate road and worn way is laid in whole 6.4 m tiles,
// whose picture would be a staircase: a curve stepped, a gate road a run of squares. So the shapes its painted tiles
// draw are rasterised half a tile at a time, their signed distance taken and smoothed, and kept every half tile. The
// pixel's tilemap texture carries it beside the tile's byte, with the ground the road was laid on, and the terrain
// programs draw the road where that distance says (render/roadEdgeGlsl.js). The tile bytes never move: the Bay's stay
// Basic Roads' to the byte. Pure and worker-safe.
import { GROUND_KIND, groundKindsOf, cornerShare } from '../terrain/groundEdge.js';
import { roadEdgeNoise } from './roadEdge.js';
import { marchTile, WATER } from '../terrain/terrainTiles.js';
import { convertTile } from '../terrain/terrainSurface.js';
import { pointInRing, edgeDistance } from '../settlement/settlementGeometry.js';
import { ROAD_LINE, LINE_PAVING, LINE_DIRT, lineByte, LINE_FAR } from './roadLineLaw.js';
export { ROAD_LINE, LINE_PAVING, LINE_DIRT, lineByte, LINE_FAR };

const DIM = 128, CORNERS = DIM + 1, INF = 1e9, SUB = ROAD_LINE.sub, SAMPLES = DIM * SUB;
/** The track tiles over stone (roadPainter.js TRACK_TILES' stone column) by their grass twins', whose corners they share. */
const STONE_TRACK = new Map([[26, 11], [52, 51], [27, 12], [25, 10]]);
/** A byte's ground kinds, a track over stone read as its grass twin. @param {number} byte */
const kindsOf = (byte) => groundKindsOf(STONE_TRACK.has(byte >> 2) ? (/** @type {number} */ (STONE_TRACK.get(byte >> 2)) << 2) | (byte & 3) : byte);

/** What a painted tile draws: 'paved' (the paving), 'flank' (a diagonal's edge, half paving), 'dirt' (a track or a worn
 *  way: its dirt corners'), or null - water, the land's own, a tile no road painted. @param {number} byte converted
 *  @param {boolean} path the painters' mask */
export function paintedKind(byte, path) {
  const record = byte >> 2;
  if (record === LINE_PAVING) return 'paved';
  if (record === 47 || record === 55) return 'flank';
  if (!path) return null;
  if (record === LINE_DIRT) return 'dirt';
  const kinds = kindsOf(byte);
  return kinds && kinds.a !== GROUND_KIND.water && kinds.b !== GROUND_KIND.water && (kinds.a === GROUND_KIND.dirt || kinds.b === GROUND_KIND.dirt) ? 'dirt' : null;
}

/** A dirt tile's dirt at (east, north) inside it, 0 or 1: a worn tile whole, a transition by its dirt corners.
 *  @param {number} byte @param {number} east @param {number} north */
function dirtAt(byte, east, north) {
  if (byte >> 2 === LINE_DIRT) return 1;
  const kinds = /** @type {{ a: number, b: number, mask: number }} */ (kindsOf(byte)), share = cornerShare(kinds.mask, east, north);
  return (kinds.b === GROUND_KIND.dirt ? share : 1 - share) >= 0.5 ? 1 : 0;
}

/** A flank's paving: the half of it toward the corner its two paved neighbours share (a diagonal's step filled), whole
 *  where no one corner is theirs. @param {(x: number, y: number) => boolean} paved */
function flankCorner(paved, x, y) {
  const west = paved(x - 1, y), east = paved(x + 1, y), south = paved(x, y - 1), north = paved(x, y + 1);
  const at = [west && south ? [0, 0] : null, east && south ? [1, 0] : null, west && north ? [0, 1] : null, east && north ? [1, 1] : null].filter(Boolean);
  return at.length === 1 ? /** @type {number[]} */ (at[0]) : null;
}

/** The lower envelope's scratch, one line long (Felzenszwalb and Huttenlocher's exact distance transform). */
const LINE_COST = new Float64Array(SAMPLES), LINE_OUT = new Float64Array(SAMPLES), LINE_ROOTS = new Int32Array(SAMPLES), LINE_BREAKS = new Float64Array(SAMPLES + 1);
/** The squared distance to the nearest zero of LINE_COST along one line, into LINE_OUT. */
function envelope() {
  const cost = LINE_COST, roots = LINE_ROOTS, breaks = LINE_BREAKS;
  const meet = (/** @type {number} */ at, /** @type {number} */ root) => (cost[at] + at * at - (cost[root] + root * root)) / (2 * at - 2 * root);
  let k = 0;
  roots[0] = 0; breaks[0] = -INF; breaks[1] = INF;
  for (let at = 1; at < SAMPLES; at++) {
    let cross = meet(at, roots[k]);
    while (cross <= breaks[k]) { k--; cross = meet(at, roots[k]); }
    k++; roots[k] = at; breaks[k] = cross; breaks[k + 1] = INF;
  }
  k = 0;
  for (let at = 0; at < SAMPLES; at++) { while (breaks[k + 1] < at) k++; LINE_OUT[at] = (at - roots[k]) * (at - roots[k]) + cost[roots[k]]; }
}

/** Each sample's distance (samples) to the nearest one where `on` is `want`. @param {Uint8Array} on @param {number} want */
function distanceTo(on, want) {
  const out = new Float32Array(SAMPLES * SAMPLES);
  for (let x = 0; x < SAMPLES; x++) {
    for (let y = 0; y < SAMPLES; y++) LINE_COST[y] = on[y * SAMPLES + x] === want ? 0 : INF;
    envelope();
    for (let y = 0; y < SAMPLES; y++) out[y * SAMPLES + x] = LINE_OUT[y];
  }
  for (let y = 0; y < SAMPLES; y++) {
    for (let x = 0; x < SAMPLES; x++) LINE_COST[x] = out[y * SAMPLES + x];
    envelope();
    for (let x = 0; x < SAMPLES; x++) out[y * SAMPLES + x] = Math.sqrt(LINE_OUT[x]);
  }
  return out;
}

/** A mask's signed distance (tiles: in it below 0), smoothed by `sigmaTiles`, at every sample; at the samples `ends`
 *  marks (a strip's end tiles) never more than ROAD_LINE.keep past the distance unsmoothed. @param {Uint8Array} on
 *  @param {number} sigmaTiles @param {?Uint8Array} [ends] */
function lineField(on, sigmaTiles, ends = null) {
  const toIn = distanceTo(on, 0), toOut = distanceTo(on, 1), signed = new Float32Array(SAMPLES * SAMPLES);
  for (let i = 0; i < SAMPLES * SAMPLES; i++) signed[i] = (on[i] ? 0.5 - toIn[i] : toOut[i] - 0.5) / SUB;
  const sigma = sigmaTiles * SUB, reach = Math.ceil(3 * sigma), kernel = new Float32Array(2 * reach + 1);
  let sum = 0;
  for (let k = -reach; k <= reach; k++) sum += kernel[k + reach] = Math.exp(-(k * k) / (2 * sigma * sigma));
  for (let k = 0; k < kernel.length; k++) kernel[k] /= sum;
  const clamp = (/** @type {number} */ at) => (at < 0 ? 0 : at >= SAMPLES ? SAMPLES - 1 : at);
  const across = new Float32Array(SAMPLES * SAMPLES), out = new Float32Array(SAMPLES * SAMPLES);
  for (let y = 0; y < SAMPLES; y++) for (let x = 0; x < SAMPLES; x++) {
    let acc = 0;
    for (let k = -reach; k <= reach; k++) acc += kernel[k + reach] * signed[y * SAMPLES + clamp(x + k)];
    across[y * SAMPLES + x] = acc;
  }
  for (let y = 0; y < SAMPLES; y++) for (let x = 0; x < SAMPLES; x++) {
    let acc = 0;
    for (let k = -reach; k <= reach; k++) acc += kernel[k + reach] * across[clamp(y + k) * SAMPLES + x];
    out[y * SAMPLES + x] = ends?.[y * SAMPLES + x] ? Math.min(acc, signed[y * SAMPLES + x] + ROAD_LINE.keep) : acc;
  }
  return out;
}

/** A field's four samples in a tile, a byte each in one word: sample (east, north) at bit 8 * (east + 2 * north).
 *  @param {Float32Array|null} field @param {number} x @param {number} y */
function packed(field, x, y) {
  if (!field) return 0;
  let word = 0;
  for (let north = 0; north < 2; north++) for (let east = 0; east < 2; east++) word |= lineByte(field[(y * 2 + north) * SAMPLES + x * 2 + east]) << (8 * (east + 2 * north));
  return word >>> 0;
}

/**
 * The pixel's road lines, or null where nothing is painted: three words a tile (x east, y north, `y * 128 + x`) - the
 * ground's byte under a painted tile plus one (0: the tile is its own ground), then the paving's and the dirt's
 * distances at the tile's four half-tile samples (packed, lineByte). The ground under a painted tile is the march of the
 * corners the land had before any road wore them, its water as it stands. A World 2.0 town's ways (`ways`, the tiles they
 * wore `wayCells`) are stamped by their own shapes (stampWays).
 * @param {{ tiles: Uint8Array, paths?: Uint8Array|null, natural: Uint8Array, corners: Uint8Array, ways?: any, wayCells?: Uint8Array|null }} pixel
 */
export function roadLineBytes({ tiles, paths = null, natural, corners, ways = null, wayCells = null }) {
  const kinds = new Array(DIM * DIM);
  let any = false;
  for (let i = 0; i < DIM * DIM; i++) { kinds[i] = wayCells?.[i] ? 'way' : paintedKind(tiles[i], !!paths?.[i]); any ||= kinds[i] !== null; }
  if (!any) return null;
  const paved = new Uint8Array(SAMPLES * SAMPLES), dirt = new Uint8Array(SAMPLES * SAMPLES), out = new Uint32Array(DIM * DIM * 3);
  const isPaved = (x, y) => x >= 0 && y >= 0 && x < DIM && y < DIM && kinds[y * DIM + x] === 'paved';
  // a strip's end tile: one painted side of its own kind alone, its samples kept from the smoothing's worst
  const pavedEnds = new Uint8Array(SAMPLES * SAMPLES), dirtEnds = new Uint8Array(SAMPLES * SAMPLES);
  const channel = (/** @type {any} */ kind) => (kind === 'paved' || kind === 'flank' ? 1 : kind === 'dirt' ? 2 : 0);
  const sides = (/** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ want) => [[1, 0], [-1, 0], [0, 1], [0, -1]].filter(([dx, dy]) => x + dx >= 0 && y + dy >= 0 && x + dx < DIM && y + dy < DIM && channel(kinds[(y + dy) * DIM + x + dx]) === want).length;
  const corner = (/** @type {number} */ k) => (corners[k] === WATER ? WATER : natural[k]);
  let anyPaved = false, anyDirt = false;
  for (let y = 0; y < DIM; y++) for (let x = 0; x < DIM; x++) {
    const i = y * DIM + x, kind = kinds[i];
    if (!kind) continue;
    const half = kind === 'flank' ? flankCorner(isPaved, x, y) : null, end = channel(kind) && sides(x, y, channel(kind)) === 1;
    for (let north = 0; north < SUB; north++) for (let east = 0; east < SUB; east++) {
      const along = (east + 0.5) / SUB, up = (north + 0.5) / SUB, at = (y * SUB + north) * SAMPLES + x * SUB + east;
      if (end) (channel(kind) === 1 ? pavedEnds : dirtEnds)[at] = 1;
      if (kind === 'paved' || (kind === 'flank' && (!half || Math.abs(along - half[0]) + Math.abs(up - half[1]) <= 1))) { paved[at] = 1; anyPaved = true; }
      else if (kind === 'dirt' && dirtAt(tiles[i], along, up)) { dirt[at] = 1; anyDirt = true; }
    }
    const southWest = y * CORNERS + x;
    out[i * 3] = convertTile(marchTile(corner(southWest), corner(southWest + 1), corner(southWest + CORNERS), corner(southWest + CORNERS + 1))) + 1;
  }
  const pavedField = anyPaved ? lineField(paved, ROAD_LINE.sigma.paved, pavedEnds) : null, dirtField = anyDirt ? lineField(dirt, ROAD_LINE.sigma.dirt, dirtEnds) : null;
  for (let y = 0; y < DIM; y++) for (let x = 0; x < DIM; x++) { const i = y * DIM + x; out[i * 3 + 1] = packed(pavedField, x, y); out[i * 3 + 2] = packed(dirtField, x, y); }
  // the skeleton: a thin strip's points joined, so a one-wide street or a diagonal track is one line, never beads
  if (anyPaved) stampSkeleton(out, 1, DIM, (x, y) => kinds[y * DIM + x] === 'paved', 0.5, ROAD_LINE.skeleton.paved);
  if (anyDirt) {
    // a track the painter laid through the tiles' corners joined there; a worn way of whole dirt tiles by its middles
    const corners = dirtCorners(tiles, kinds);
    stampSkeleton(out, 2, CORNERS, (x, y) => corners[y * CORNERS + x] === 1, 0, ROAD_LINE.skeleton.dirt);
    const worn = (/** @type {number} */ x, /** @type {number} */ y) => kinds[y * DIM + x] === 'dirt' && tiles[y * DIM + x] >> 2 === LINE_DIRT;
    stampSkeleton(out, 2, DIM, worn, 0.5, ROAD_LINE.skeleton.paved);
  }
  if (ways) stampWays(out, ways);
  return out;
}

/** The track's dirt on the tile corners (CORNERS a side, `y * CORNERS + x`): 1 where a dirt tile wears dirt at it - the
 *  points a painter laid the track through, and a worn tile's four, so a track runs on into a worn way.
 *  @param {Uint8Array} tiles @param {any[]} kinds */
function dirtCorners(tiles, kinds) {
  const out = new Uint8Array(CORNERS * CORNERS);
  for (let y = 0; y < DIM; y++) for (let x = 0; x < DIM; x++) {
    if (kinds[y * DIM + x] !== 'dirt') continue;
    for (const [east, north] of [[0, 0], [1, 0], [0, 1], [1, 1]]) if (dirtAt(tiles[y * DIM + x], east, north)) out[(y + north) * CORNERS + x + east] = 1;
  }
  return out;
}

/** A strip's skeleton stamped into `channel`: each point `on` (a `side`-wide lattice, its points at `offset` tiles in)
 *  joined to each of its eight neighbours that is on by a capsule `half` tiles wide, where the strip is thin - a pair is
 *  left to the smoothed field when both stand in a whole 2 x 2 of points; a point alone a disc. Answers the samples
 *  it moved. @param {Uint32Array} line @param {number} channel @param {number} side
 *  @param {(x: number, y: number) => boolean} on @param {number} offset @param {number} half */
function stampSkeleton(line, channel, side, on, offset, half) {
  const at = (/** @type {number} */ x, /** @type {number} */ y) => x >= 0 && y >= 0 && x < side && y < side && on(x, y);
  const square = (/** @type {number} */ x, /** @type {number} */ y) => at(x, y) && at(x + 1, y) && at(x, y + 1) && at(x + 1, y + 1);
  const thick = (/** @type {number} */ x, /** @type {number} */ y) => square(x, y) || square(x - 1, y) || square(x, y - 1) || square(x - 1, y - 1);
  let moved = 0;
  for (let y = 0; y < side; y++) for (let x = 0; x < side; x++) {
    if (!at(x, y)) continue;
    const x0 = x + offset, y0 = y + offset;
    let joined = false;
    for (const [dx, dy] of [[1, 0], [0, 1], [1, 1], [1, -1], [-1, 0], [0, -1], [-1, -1], [-1, 1]]) {
      if (!at(x + dx, y + dy)) continue;
      joined = true;
      if (dx < 0 || (dx === 0 && dy < 0) || (thick(x, y) && thick(x + dx, y + dy))) continue;   // each pair once; a thick pair the field's
      const x1 = x0 + dx, y1 = y0 + dy;
      moved += stampShape(line, channel, segmentBox(x0, y0, x1, y1, half), (px, py) => segmentDistance(px, py, x0, y0, x1, y1) - half);
    }
    if (!joined) moved += stampShape(line, channel, segmentBox(x0, y0, x0, y0, half), (px, py) => Math.hypot(px - x0, py - y0) - half);
  }
  return moved;
}

/** Stamp a shape's distance into a line's channel where it is the nearer: `distance(x, y)` in tiles at each half-tile
 *  sample of its box (tiles: west, south, east, north) and ROAD_LINE.near round it. Answers how many samples it moved.
 *  @param {Uint32Array} line @param {number} channel @param {number[]} box @param {(x: number, y: number) => number} distance */
function stampShape(line, channel, box, distance) {
  const reach = ROAD_LINE.near, clampSample = (/** @type {number} */ at) => Math.max(0, Math.min(SAMPLES - 1, at));
  let moved = 0;
  for (let row = clampSample(Math.floor((box[1] - reach) * SUB)); row <= clampSample(Math.ceil((box[3] + reach) * SUB)); row++) {
    for (let col = clampSample(Math.floor((box[0] - reach) * SUB)); col <= clampSample(Math.ceil((box[2] + reach) * SUB)); col++) {
      const byte = lineByte(distance((col + 0.5) / SUB, (row + 0.5) / SUB));
      const word = ((row >> 1) * DIM + (col >> 1)) * 3 + channel, shift = 8 * ((col & 1) + 2 * (row & 1)), was = (line[word] >>> shift) & 255;
      if (byte > was) { line[word] = ((line[word] & ~(255 << shift)) | (byte << shift)) >>> 0; moved++; }
    }
  }
  return moved;
}

/** A point's distance to a segment, tiles. */
const segmentDistance = (/** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ x0, /** @type {number} */ y0, /** @type {number} */ x1, /** @type {number} */ y1) => {
  const dx = x1 - x0, dy = y1 - y0, length2 = dx * dx + dy * dy, along = length2 > 0 ? Math.max(0, Math.min(1, ((x - x0) * dx + (y - y0) * dy) / length2)) : 0;
  return Math.hypot(x - x0 - along * dx, y - y0 - along * dy);
};

/** A segment's box grown by `half`, tiles. */
const segmentBox = (/** @type {number} */ x0, /** @type {number} */ y0, /** @type {number} */ x1, /** @type {number} */ y1, /** @type {number} */ half) =>
  [Math.min(x0, x1) - half, Math.min(y0, y1) - half, Math.max(x0, x1) + half, Math.max(y0, y1) + half];

/** The least half width a World 2.0 town's way is drawn, tiles: ROAD_LINE.least's. */
export const WAY_HALF_LEAST = ROAD_LINE.least / 2 / 6.4;

/**
 * A World 2.0 town's ways stamped into its pixel's lines by their own shapes (world/road/townWays.js's `ways`, tiles):
 * each street and lane a capsule at its own half width (no narrower than WAY_HALF_LEAST) and each field its quad, the
 * dirt's; the plaza its disc, a town's paved and a village's earth. The tiles they wore are left out of the raster (`wayCells`),
 * so a way is drawn as it was laid out, never as the corners it wore. Answers how many samples it moved.
 * @param {Uint32Array} line @param {{ streets?: number[][], lanes?: number[][], squares?: number[][], fields?: number[][] }} ways
 */
export function stampWays(line, ways) {
  let moved = 0;
  for (const [x0, y0, x1, y1, half] of [...(ways.streets ?? []), ...(ways.lanes ?? [])]) {
    const width = Math.max(half, WAY_HALF_LEAST);
    moved += stampShape(line, 2, segmentBox(x0, y0, x1, y1, width), (x, y) => segmentDistance(x, y, x0, y0, x1, y1) - width);
  }
  for (const quad of ways.fields ?? []) {
    const ring = [0, 2, 4, 6].map((k) => /** @type {[number, number]} */ ([quad[k], quad[k + 1]]));
    const easts = ring.map((corner) => corner[0]), norths = ring.map((corner) => corner[1]);
    moved += stampShape(line, 2, [Math.min(...easts), Math.min(...norths), Math.max(...easts), Math.max(...norths)], (x, y) => (pointInRing([x, y], ring) ? -1 : 1) * edgeDistance([x, y], ring));
  }
  for (const [midX, midY, radius, paved = 1] of ways.squares ?? []) moved += stampShape(line, paved ? 1 : 2, segmentBox(midX, midY, midX, midY, radius), (x, y) => Math.hypot(x - midX, y - midY) - radius);
  return moved;
}

/** The line's wander at a pixel-local point (tiles): the edge moved by up to the amplitudes' sum. */
export function roadLineWander(/** @type {number} */ x, /** @type {number} */ y) {
  let w = 0;
  ROAD_LINE.wander.forEach((octave, k) => { w += octave.amp * (2 * roadEdgeNoise(x, y, octave.cells, ROAD_LINE.salt + k) - 1); });
  return w;
}

const smoothstep = (lo, hi, value) => { const share = Math.min(1, Math.max(0, (value - lo) / (hi - lo))); return share * share * (3 - 2 * share); };

/** The paving's and the dirt's distances at a pixel-local point (tiles), each read off the half-tile samples about it -
 *  the terrain programs' read (render/roadEdgeGlsl.js rlField). The bilinear of the samples is exact across a straight
 *  edge, but between two samples astride a narrow strip's middle it rises almost to the edge; the distance moves at most a
 *  tile a tile, so each sample also bounds it from below (its distance less how far off it stands), and the read is the
 *  lesser of the bilinear and that bound and ROAD_LINE.bound - a narrow lane's middle stays well inside it, and a
 *  straight edge moves by less than a hundredth of a tile. @param {Uint32Array} line roadLineBytes' */
export function roadLineField(line, x, y) {
  const east = x * 2 - 0.5, north = y * 2 - 0.5, x0 = Math.floor(east), y0 = Math.floor(north), fromWest = east - x0, fromSouth = north - y0;
  const sample = (atEast, atNorth, channel) => {
    const col = Math.max(0, Math.min(SAMPLES - 1, atEast)), row = Math.max(0, Math.min(SAMPLES - 1, atNorth));
    return (128 - ((line[((row >> 1) * DIM + (col >> 1)) * 3 + channel] >>> (8 * ((col & 1) + 2 * (row & 1)))) & 255)) / ROAD_LINE.scale;
  };
  const read = (channel) => {
    const atSW = sample(x0, y0, channel), atSE = sample(x0 + 1, y0, channel), atNW = sample(x0, y0 + 1, channel), atNE = sample(x0 + 1, y0 + 1, channel);
    const south = atSW + (atSE - atSW) * fromWest, northEdge = atNW + (atNE - atNW) * fromWest, bilinear = south + (northEdge - south) * fromSouth;
    const off = (along, up) => Math.hypot(along, up) / SUB;   // a sample's distance, tiles
    const bound = Math.max(atSW - off(fromWest, fromSouth), atSE - off(1 - fromWest, fromSouth), atNW - off(fromWest, 1 - fromSouth), atNE - off(1 - fromWest, 1 - fromSouth));
    return Math.min(bilinear, bound + ROAD_LINE.bound);
  };
  return { paved: read(1), dirt: read(2) };
}

/** The paving's and the dirt's shares at a pixel-local point, 0 to 1: the distance, moved by the wander, across the edge.
 *  @param {Uint32Array} line roadLineBytes' */
export function roadLineAt(line, x, y) {
  const field = roadLineField(line, x, y), w = roadLineWander(x, y), soft = ROAD_LINE.soft;
  return { paved: 1 - smoothstep(-soft, soft, field.paved + w), dirt: 1 - smoothstep(-soft, soft, field.dirt + w * ROAD_LINE.dirtWander) };
}

/** The byte a blade of grass reads at a tile: the land under a painted one (its line's), else the tile's own.
 *  @param {{ roadLine?: Uint32Array|null, tilemapBytes: Uint8Array }} pixel a built pixel @param {number} tile */
export const groundByteOf = (pixel, tile) => (pixel.roadLine?.[tile * 3] ? pixel.roadLine[tile * 3] - 1 : pixel.tilemapBytes[tile]);

/** Whether a blade of grass at a pixel-local point (tiles) stands on a road: where the pixel has lines, the line's share
 *  past ROAD_LINE.grass - so the grass meets the road's own edge - and any painted tile the line does not draw (a river's,
 *  a stream's); else the painters' mask. @param {{ roadLine?: Uint32Array|null, paths?: Uint8Array|null }}
 *  pixel @param {number} tile @param {number} x @param {number} y */
export function grassOnRoad(pixel, tile, x, y) {
  const line = pixel.roadLine;
  if (!line) return !!pixel.paths?.[tile];
  if (pixel.paths?.[tile] && !line[tile * 3]) return true;
  let most = 0;
  for (const word of [line[tile * 3 + 1], line[tile * 3 + 2]]) most = Math.max(most, word & 255, (word >>> 8) & 255, (word >>> 16) & 255, word >>> 24);
  if (!line[tile * 3] && most <= LINE_FAR) return false;
  const share = roadLineAt(line, x, y);
  return Math.max(share.paved, share.dirt) > ROAD_LINE.grass;
}

/** A pixel's lines with nothing painted: every word 0, so a settlement's streets have a texture to be stamped into. */
export const emptyRoadLine = () => new Uint32Array(DIM * DIM * 3);

/**
 * A settlement's streets stamped into its pixel's lines, in place: each stretch a capsule down its path at its width (no
 * narrower than ROAD_LINE.least), a street the paving's and a lane or an `earth` street (a village's) the dirt's, its
 * distance written where it is the nearer - within its pad (`within`, a ring: the larger of the two distances), so it
 * ends on the pad's rim, never on the ground below it. Exact, so it needs no smoothing. Answers how many samples moved.
 * @param {Uint32Array} line @param {{ path: number[][], width: number, earth?: boolean, within?: number[][] }[]} streets pixel metres
 * @param {number} [tileM] a tile's metres
 */
export function stampStreets(line, streets, tileM = 6.4) {
  let moved = 0;
  for (const street of streets) {
    const channel = !street.earth && street.width >= ROAD_LINE.paved ? 1 : 2, half = Math.max(street.width, ROAD_LINE.least) / 2 / tileM;
    const points = street.path.map(([e, n]) => [e / tileM, n / tileM]), ring = /** @type {any} */ (street.within);
    const pad = (/** @type {number} */ x, /** @type {number} */ y) => {
      if (!ring) return -Infinity;
      const at = /** @type {[number, number]} */ ([x * tileM, y * tileM]);
      return ((pointInRing(at, ring) ? -1 : 1) * edgeDistance(at, ring)) / tileM;
    };
    for (let k = 1; k < points.length; k++) {
      const [x0, y0] = points[k - 1], [x1, y1] = points[k];
      moved += stampShape(line, channel, segmentBox(x0, y0, x1, y1, half), (x, y) => Math.max(segmentDistance(x, y, x0, y0, x1, y1) - half, pad(x, y)));
    }
  }
  return moved;
}
