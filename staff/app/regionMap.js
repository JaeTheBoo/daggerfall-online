// @ts-check
// Which region a point on the staff's map stands in, and one region lit on the map. On the Bay a pixel's region is the
// Bay's own data (POLITIC.PAK, bayLand.js); past it each province is a region of its own (formats/mapsTables.js
// regionOfTheatre), read from the province the game puts the point in: the map's trace, else the authored shape. The
// world's grid reads a pixel's province the same way (worldGrid.js theatreAt), which the page may not import.
import { inBay, PICTURE_W, PICTURE_H } from '../../src/world/tamriel/tamrielFrame.js';
import { provinceKeyAt, PROVINCE_OF_ID } from '../../src/world/tamriel/tamrielLand.js';
import { provinceByKey } from '../../src/world/tamriel/tamrielGeography.js';
import { regionOfTheatre, BAY_REGION_COUNT, REGION_NAMES } from '../../src/formats/mapsTables.js';
import { pictureToWorld, worldToPicture, bayRect } from './worldFrame.js';
import { NO_REGION } from './bayLand.js';

/** Each province's region by its key: a province's number in the game's picker is its theatre (PROVINCE_OF_ID). */
const REGION_OF_PROVINCE = new Map(Object.entries(PROVINCE_OF_ID).map(([id, key]) => [key, regionOfTheatre(Number(id))]));

/** The region of the province at a picture point, or -1 at sea and off the continent. @param {number} x @param {number} y */
const provinceRegionAt = (x, y) => REGION_OF_PROVINCE.get(provinceKeyAt(x, y) ?? '') ?? -1;

/** How many cells a picture unit is cut into, across and down, when the provinces are read for a region's light. */
export const PROVINCE_CELLS_A_UNIT = 4;

/**
 * The name the map writes on a region: a Bay region's own, a province's as the map names it (Cyrodiil's region is the
 * Imperial Province's label); empty for no region. @param {number} region
 */
export function regionLabel(region) {
  if (region >= 0 && region < BAY_REGION_COUNT) return REGION_NAMES[region] ?? '';
  const province = [...REGION_OF_PROVINCE].find(([, provinceRegion]) => provinceRegion === region)?.[0];
  return province ? (provinceByKey(province)?.name ?? '') : '';
}

/**
 * The Bay's regions a pixel, as the lookup and the light read them, from the land a map loaded (bayLand.js
 * loadBayLand); null where no regions were read. @param {{ w: number, h: number, regions: { regionOf: Uint8Array } | null }} land
 */
export const bayRegionGrid = (land) => (land.regions ? { w: land.w, h: land.h, regionOf: land.regions.regionOf } : null);

/**
 * The region a world pixel stands in: on the Bay its land's region from the Bay's own data, past it its province's;
 * -1 at sea, off the continent, or on the Bay with no data read.
 * @param {number} x @param {number} y @param {{ w: number, regionOf: Uint8Array } | null} bay the Bay's regions
 *   a pixel (bayLand.js bayRegions)
 */
export function worldRegionAt(x, y, bay) {
  if (inBay(x, y)) {
    // BAY-OWN: the Bay's own region grid, a cell a map pixel
    const region = bay ? bay.regionOf[y * bay.w + x] : NO_REGION;
    return region === NO_REGION ? -1 : region;
  }
  const [pictureX, pictureY] = worldToPicture(x, y);
  return provinceRegionAt(pictureX, pictureY);
}

/**
 * The provinces past the Bay on a grid over the whole picture, `cellsAUnit` cells a picture unit: each cell its
 * province's region, else NO_REGION - at sea, off the continent, and on the Bay's own map, whose regions are its data's.
 * @param {number} [cellsAUnit]
 */
export function provinceRegionGrid(cellsAUnit = PROVINCE_CELLS_A_UNIT) {
  const columns = PICTURE_W * cellsAUnit;
  const rows = PICTURE_H * cellsAUnit;
  const regions = new Uint8Array(columns * rows).fill(NO_REGION);
  for (let row = 0; row < rows; row++) {
    for (let column = 0; column < columns; column++) {
      const pictureX = (column + 0.5) / cellsAUnit;
      const pictureY = (row + 0.5) / cellsAUnit;
      const [x, y] = pictureToWorld(pictureX, pictureY);
      if (inBay(x, y)) continue;
      const region = provinceRegionAt(pictureX, pictureY);
      if (region >= 0) regions[row * columns + column] = region;
    }
  }
  return { columns, rows, regions };
}

/**
 * Where a region is lit: the grid that holds it (the Bay's own, or the provinces') and the picture box that grid
 * covers, or null where no grid is read for it.
 * @param {number} region @param {{ w: number, h: number, regionOf: Uint8Array } | null} bay
 * @param {ReturnType<typeof provinceRegionGrid> | null} provinces
 */
export function regionLightGrid(region, bay, provinces) {
  if (region >= 0 && region < BAY_REGION_COUNT) {
    if (!bay) return null;
    const box = bayRect();
    return { grid: { columns: bay.w, rows: bay.h, regions: bay.regionOf }, box };
  }
  if (!provinces) return null;
  return { grid: provinces, box: { x0: 0, y0: 0, x1: PICTURE_W, y1: PICTURE_H } };
}

/**
 * A region lit on its grid as a picture's address: its cells in `rgba`, the rest clear; null where no cell is it. For
 * the map's own layer only, never kept.
 * @param {{ columns: number, rows: number, regions: Uint8Array }} grid @param {number} region @param {number[]} rgba
 */
export function regionLightPicture(grid, region, rgba, doc = globalThis.document) {
  if (!grid.regions.includes(region)) return null;
  const canvas = doc.createElement('canvas');
  canvas.width = grid.columns;
  canvas.height = grid.rows;
  const context = /** @type {CanvasRenderingContext2D} */ (canvas.getContext('2d'));
  const image = context.createImageData(grid.columns, grid.rows);
  grid.regions.forEach((cell, index) => {
    if (cell === region) image.data.set(rgba, index * 4);
  });
  context.putImageData(image, 0, 0);
  return canvas.toDataURL('image/png');
}
