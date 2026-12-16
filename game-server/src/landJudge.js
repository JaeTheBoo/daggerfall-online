// @ts-check
// The judge's land (src/net/realm/landLaw.js): a lattice of the continent's map pixels, read once on this thread's
// first ask, by region and climate. A region's climates are what its Court writs may ask, and the day's Motherlodes
// are picked over the mountains and deserts by their own law (motherlodeLaw.js). The land is read only once this
// thread has installed the continent, so every thread and every boot reads the same land and picks the same sites. A
// thread without it answers that it cannot read the land.
import { landRegionOf, lodeDayOf, REGION_LAND_KIND, LODE_SITES_KIND } from '../../src/net/realm/landLaw.js';
import { GROUND_UNREAD } from '../../src/net/realm/groundLaw.js';
import { MOTHERLODE_CLIMATES, motherlodeSites } from '../../src/net/motherlodeLaw.js';
import { CLIMATES } from '../../src/formats/mapsTables.js';
import { PICTURE_W, PICTURE_H, pictureToBay } from '../../src/world/tamriel/tamrielFrame.js';
import { tamrielInstalled } from './serverTamriel.js';

/** The land is read at every LAND_STEP-th pixel each way, from a corner on the world's own grid: about half a second
 *  for the whole continent. A climate a region holds on only a few dozen pixels is left out of its writs. */
export const LAND_STEP = 8;

/** The climates of land: every climate the maps hold but the sea's. */
const LAND_CLIMATES = new Set(Object.values(CLIMATES).filter((climate) => climate !== CLIMATES.Ocean));

const MALFORMED = Object.freeze({ ok: false, why: 'shape' });
const NOT_READ = Object.freeze({ ok: false, why: GROUND_UNREAD });

/** A pixel of the mountains or deserts, where a Motherlode may rise. @typedef {{ x: number, y: number, climate: number }} LodePixel */
/** The land as read: each region's climates in rising order, and each region's mountain and desert pixels by y, then x.
 *  @typedef {{ climates: Map<number, number[]>, lodeGround: Map<number, LodePixel[]> }} Land */

/** This thread's reader of a pixel's climate and region, or null before the game's files are read.
 *  @type {{ climateAt: (x: number, y: number) => number, regionAt: (x: number, y: number) => number | null } | null} */
let landReader = null;
/** This thread's land, once read. @type {Land | null} */
let landRead = null;

/**
 * Sets this thread's land reader on its composed maps (judgePlaces.js composeMaps). The land is read on the first ask.
 * @param {{ getClimateIndex: (x: number, y: number) => number }} maps
 * @param {(x: number, y: number) => number | null} pixelRegion the region a pixel stands in, null off every region
 */
export function setJudgeLand(maps, pixelRegion) {
  landReader = { climateAt: (x, y) => maps.getClimateIndex(x, y), regionAt: pixelRegion };
  landRead = null;
}

/** The continent's corners on the Bay's grid, the first rounded down onto the lattice so every read starts alike. */
function continentBounds() {
  const [westX, northY] = pictureToBay(0, 0);
  const [eastX, southY] = pictureToBay(PICTURE_W, PICTURE_H);
  const ontoLattice = (/** @type {number} */ value) => Math.floor(value / LAND_STEP) * LAND_STEP;
  return { minX: ontoLattice(westX), maxX: eastX, minY: ontoLattice(northY), maxY: southY };
}

/**
 * The land under `reader`, read once over the continent's lattice.
 * @param {NonNullable<typeof landReader>} reader
 * @returns {Land}
 */
export function readLand(reader) {
  /** @type {Map<number, Set<number>>} */
  const climateSets = new Map();
  /** @type {Map<number, LodePixel[]>} */
  const lodeGround = new Map();
  const { minX, maxX, minY, maxY } = continentBounds();
  for (let y = minY; y < maxY; y += LAND_STEP) {
    for (let x = minX; x < maxX; x += LAND_STEP) {
      const climate = reader.climateAt(x, y);
      if (!LAND_CLIMATES.has(climate)) continue;
      const region = reader.regionAt(x, y);
      if (region === null) continue;
      if (!climateSets.has(region)) climateSets.set(region, new Set());
      /** @type {Set<number>} */ (climateSets.get(region)).add(climate);
      if (!MOTHERLODE_CLIMATES.includes(climate)) continue;
      if (!lodeGround.has(region)) lodeGround.set(region, []);
      /** @type {LodePixel[]} */ (lodeGround.get(region)).push({ x, y, climate });
    }
  }
  const climates = new Map([...climateSets].map(([region, set]) => [region, [...set].sort((a, b) => a - b)]));
  return { climates, lodeGround };
}

/** This thread's land, read on its first ask, or null where it cannot be read: no files, or no continent. */
function threadLand() {
  if (!landReader || !tamrielInstalled()) return null;
  landRead ??= readLand(landReader);
  return landRead;
}

/**
 * The judge's answer to a land request `{ k: 'land', region }`: `{ ok: true, climates }`, the region's climates in
 * rising order (none for a region with no land), or `{ ok: false, why }` when the request is malformed or this thread
 * cannot read the land.
 * @param {unknown} request
 * @returns {{ status: number, body: object, k: string, id: string }}
 */
export function landBody(request) {
  const region = landRegionOf(request);
  if (region === null) return { status: 400, body: MALFORMED, k: REGION_LAND_KIND, id: '-' };
  const land = threadLand();
  if (!land) return { status: 200, body: NOT_READ, k: REGION_LAND_KIND, id: '-' };
  return { status: 200, body: { ok: true, climates: land.climates.get(region) ?? [] }, k: REGION_LAND_KIND, id: '-' };
}

/**
 * The judge's answer to a Motherlode sites request `{ k: 'lodes', day }`: `{ ok: true, sites }`, the day's sites as
 * `{ k, x, y, climate, region }`, or `{ ok: false, why }` when the request is malformed or this thread cannot read the
 * land.
 * @param {unknown} request
 * @returns {{ status: number, body: object, k: string, id: string }}
 */
export function lodeSitesBody(request) {
  const day = lodeDayOf(request);
  if (day === null) return { status: 400, body: MALFORMED, k: LODE_SITES_KIND, id: '-' };
  const land = threadLand();
  if (!land) return { status: 200, body: NOT_READ, k: LODE_SITES_KIND, id: '-' };
  const sites = motherlodeSites(day, land.lodeGround).map(({ k, x, y, climate, region }) => ({ k, x, y, climate, region }));
  return { status: 200, body: { ok: true, sites }, k: LODE_SITES_KIND, id: '-' };
}
