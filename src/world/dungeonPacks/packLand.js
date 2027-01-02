// @ts-check
// An entrance's shaped land: how far each corner of its ground's tiles is raised or lowered, as the pack's maker shaped
// it. The place is levelled first, as every location is, and the shape goes on top, so its models stand on the level
// they were built at. Pure and worker-safe: the terrain worker and the page's thread raise the same ground.
import { HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, STREAMING_TERRAIN_SCALE } from '../terrain/terrainSampler.js';

/** @typedef {{ x: number, y: number, corners: readonly (readonly number[])[] }} PackLand the place's south-west tile, and its corners: column, row, centimetres */

/**
 * The shaped land of a place whose entrance is a pack's, for its pixel's ground, or null for level land.
 * @param {any} location @param {(location: any) => { x: number, y: number }} tileOrigin world/terrain/terrainTiles.js getLocationTerrainTileOrigin
 * @returns {?PackLand}
 */
export function packLandOf(location, tileOrigin) {
  const corners = location?.pack?.land;
  if (!corners?.length) return null;
  const { x, y } = tileOrigin(location);
  return { x, y, corners };
}

/**
 * Raises and lowers a levelled pixel's samples by the shape. The pixel's own edge stays as it is, to meet the next one.
 * @param {Float32Array} samples x * HEIGHTMAP_DIMENSION + y, y north @param {PackLand} land
 */
export function shapePackLand(samples, { x, y, corners }) {
  const last = HEIGHTMAP_DIMENSION - 1;
  for (const [column, row, centimetres] of corners) {
    const [cx, cy] = [x + column, y + row];
    if (cx <= 0 || cy <= 0 || cx >= last || cy >= last) continue;
    const at = cx * HEIGHTMAP_DIMENSION + cy;
    const height = samples[at] + centimetres / 100 / (MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE);
    samples[at] = Math.min(Math.max(height, 0), 1);
  }
}
