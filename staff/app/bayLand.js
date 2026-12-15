// The Iliac Bay's own land for the staff's map. The Bay's ground is the game's data, which never ships in a build,
// so the page reads it from this browser: the game's own store where the page shares the game's address, else the
// files an Admin chose for this site (arena2Pick.js). With none it draws the Bay's authored shape, a sketch.
import { WoodsFile, MAP_WIDTH, MAP_HEIGHT } from '../../src/formats/woodsFile.js';
import { PakFile } from '../../src/formats/pakFile.js';
import { CLIMATES, REGION_NAMES, BAY_REGION_COUNT } from '../../src/formats/mapsTables.js';
import { regionOfPolitic } from '../../src/formats/politicRegion.js';
import { borderChains, regionCentroids } from '../../src/ui/ink/mapLines.js';
import { seaDistance } from '../../src/ui/intro/introMap.js';
import { isLocalHost } from './session.js';
import { STAFF_DB, STAFF_FILE_STORE } from './arena2Pick.js';

/** Where the game keeps a player's files in the browser (scenes/dataSource.js), and the files that hold the land. */
export const GAME_DB = 'project-dagger';
export const GAME_STORE = 'arena2';
export const LAND_FILE = 'WOODS.WLD';
export const CLIMATE_FILE = 'CLIMATE.PAK';
export const POLITIC_FILE = 'POLITIC.PAK';
/** A height at or under this is sea: the terrain's ocean line in the file's own bytes. */
export const SEA_BYTE_MOST = 3;
/** A pixel of no region on a map's region grid: the sea, or land no region's data names. */
export const NO_REGION = 255;

/** A PAK file's reader, or null when the bytes are no such file. @param {Uint8Array|null} bytes */
function pakOf(bytes) {
  if (!bytes) return null;
  const pak = new PakFile();
  try {
    return pak.load(bytes) ? pak : null;
  } catch {
    return null;
  }
}

/**
 * The Bay's land from the files' bytes, a cell a map pixel (1 land, 0 sea), or null when the height bytes are no
 * such file. Water is the game's one rule (overworldModel.js isWaterPixel): a height at the ocean line, or a pixel
 * CLIMATE.PAK calls ocean where that file is here. The PAK files are read one column on, as MapsFile reads them.
 * @param {Uint8Array|null} bytes @param {Uint8Array|null} [climateBytes]
 */
export function landOfWoods(bytes, climateBytes = null) {
  const woods = new WoodsFile();
  if (!bytes || !woods.load(bytes) || woods.heightMapBuffer?.length !== MAP_WIDTH * MAP_HEIGHT) return null;
  const climate = pakOf(climateBytes);
  const land = new Uint8Array(MAP_WIDTH * MAP_HEIGHT);
  // BAY-OWN: WOODS.WLD and CLIMATE.PAK are the Bay's own grid, a cell a map pixel
  for (let y = 0; y < MAP_HEIGHT; y++) {
    // BAY-OWN: the same grid
    for (let x = 0; x < MAP_WIDTH; x++) {
      // BAY-OWN: a cell of that grid
      const i = y * MAP_WIDTH + x;
      const ocean = climate ? climate.getValue(x + 1, y) === CLIMATES.Ocean : false;
      land[i] = woods.heightMapBuffer[i] > SEA_BYTE_MOST && !ocean ? 1 : 0;
    }
  }
  return { w: MAP_WIDTH, h: MAP_HEIGHT, land, real: true, oceanFromClimate: !!climate };
}

/**
 * The Bay's regions as the held map draws them: a border wherever two land pixels' regions differ (POLITIC.PAK, read
 * as MapsFile.getRegionIndexAt reads it), each region's name at the mean of its land, and `regionOf` each land pixel's
 * region (NO_REGION at sea), a cell a map pixel. Map pixels; null with no file.
 * @param {{ w: number, h: number, land: Uint8Array }} bay @param {Uint8Array|null} politicBytes
 */
export function bayRegions(bay, politicBytes) {
  const politic = pakOf(politicBytes);
  if (!politic) return null;
  const { w: width, h: height, land } = bay;
  const isLand = (x, y) => land[y * width + x] === 1;
  const regionAt = (x, y) => {
    const region = regionOfPolitic(politic.getValue(x + 1, y));
    return region >= 0 && region < BAY_REGION_COUNT ? region : -1;
  };
  const borders = borderChains({ width, height, regionAt, isLand });
  const names = regionCentroids({ width, height, regionAt, isLand, regionCount: BAY_REGION_COUNT })
    .map((centre) => ({ name: REGION_NAMES[centre.region], x: centre.x, y: centre.y }))
    .filter((region) => region.name);
  const regionOf = new Uint8Array(width * height).fill(NO_REGION);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const region = isLand(x, y) ? regionAt(x, y) : -1;
      if (region >= 0) regionOf[y * width + x] = region;
    }
  }
  return { borders, names, regionOf };
}

/**
 * The climates each Bay region's land stands on (CLIMATE.PAK, read one column on as MapsFile reads it), by region, each
 * list in climate order; null with no file. @param {{ w: number, h: number, regionOf: Uint8Array }} grid
 * @param {Uint8Array|null} climateBytes
 */
export function bayRegionClimates({ w: width, h: height, regionOf }, climateBytes) {
  const climate = pakOf(climateBytes);
  if (!climate) return null;
  const climatesOf = Array.from({ length: BAY_REGION_COUNT }, () => new Set());
  // BAY-OWN: the region grid is the Bay's own map, a cell a map pixel
  for (let y = 0; y < height; y++) {
    // BAY-OWN: the same grid
    for (let x = 0; x < width; x++) {
      // BAY-OWN: a cell of that grid
      const region = regionOf[y * width + x];
      if (region !== NO_REGION) climatesOf[region].add(climate.getValue(x + 1, y));
    }
  }
  return climatesOf.map((climates) => [...climates].sort((first, second) => first - second));
}

/** The Bay's authored shape on a coarse grid: an evocation of its coast, not its data. */
export function sketchLand(w = 250, h = 125) {
  const land = new Uint8Array(w * h);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) land[y * w + x] = seaDistance((x + 0.5) / w, (y + 0.5) / h) > 0 ? 1 : 0;
  return { w, h, land, real: false };
}

/**
 * The named files' bytes from a store in this browser (the game's, by default), each null where it is not there.
 * Nothing is made: a store that is not there is left not there, and it is let go at once so no opening waits.
 * @param {IDBFactory} idb @param {string[]} names @param {{ db?: string, store?: string }} [where]
 * @returns {Promise<Map<string, Uint8Array|null>>}
 */
export function keptFiles(idb, names, { db: dbName = GAME_DB, store: storeName = GAME_STORE } = {}) {
  const none = () => new Map(names.map((name) => [name, null]));
  return new Promise((resolve) => {
    let request;
    try {
      request = idb.open(dbName);
    } catch {
      resolve(none());
      return;
    }
    request.onupgradeneeded = () => request.transaction?.abort();
    request.onerror = () => resolve(none());
    request.onblocked = () => resolve(none());
    request.onsuccess = () => {
      const db = request.result;
      db.onversionchange = () => db.close();
      const found = none();
      try {
        const store = db.transaction(storeName).objectStore(storeName);
        let waiting = names.length;
        const settle = () => {
          waiting -= 1;
          if (waiting > 0) return;
          db.close();
          resolve(found);
        };
        for (const name of names) {
          const get = store.get(name);
          get.onsuccess = () => {
            if (get.result) found.set(name, new Uint8Array(get.result));
            settle();
          };
          get.onerror = settle;
        }
      } catch {
        db.close();
        resolve(none());
      }
    };
  });
}

/**
 * The named files from the game's store in this browser, else from the files chosen for this site, each null where
 * neither holds it. @param {IDBFactory|null|undefined} idb @param {string[]} names
 */
export async function browserFiles(idb, names) {
  if (!idb) return new Map(names.map((name) => [name, null]));
  const game = await keptFiles(idb, names);
  if (names.every((name) => game.get(name))) return game;
  const chosen = await keptFiles(idb, names, { db: STAFF_DB, store: STAFF_FILE_STORE });
  return new Map(names.map((name) => [name, game.get(name) ?? chosen.get(name) ?? null]));
}

/**
 * The Bay's land, its regions and each region's climates: the player's own data where this browser holds it (a local
 * page may ask its own server), else the sketch with no regions.
 */
export async function loadBayLand({ idb = globalThis.indexedDB, fetch = globalThis.fetch, location = globalThis.location } = {}) {
  const names = [LAND_FILE, CLIMATE_FILE, POLITIC_FILE];
  const files = await browserFiles(idb, names);
  if (!files.get(LAND_FILE) && isLocalHost(location?.hostname)) {
    for (const name of names) {
      try {
        const response = await fetch(`/arena2/${name}`);
        if (response.ok) files.set(name, new Uint8Array(await response.arrayBuffer()));
      } catch {
        files.set(name, null);
      }
    }
  }
  const real = landOfWoods(files.get(LAND_FILE), files.get(CLIMATE_FILE));
  if (!real) return { ...sketchLand(), regions: null, regionClimates: null };
  const regions = bayRegions(real, files.get(POLITIC_FILE));
  const regionClimates = regions ? bayRegionClimates({ w: real.w, h: real.h, regionOf: regions.regionOf }, files.get(CLIMATE_FILE)) : null;
  return { ...real, regions, regionClimates };
}

/** The Bay's land read once a page load, shared by every map on it. */
let landRead = null;
/** The Bay's land and regions for a map: read the first time a map asks, and the same for the next. */
export const bayLandOnce = () => (landRead ??= loadBayLand());

/**
 * The land as a picture's address: land in one colour, its shore in another, sea clear. For the map's own layer
 * only, never kept. @param {{ w: number, h: number, land: Uint8Array }} bay @param {number[]} fill @param {number[]} shore
 */
export function landPicture(bay, fill, shore, doc = globalThis.document) {
  const { w, h, land } = bay;
  const canvas = doc.createElement('canvas');
  canvas.width = w;
  canvas.height = h;
  const context = canvas.getContext('2d');
  const image = context.createImageData(w, h);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const i = y * w + x;
      if (!land[i]) continue;
      const edge = (x > 0 && !land[i - 1]) || (x < w - 1 && !land[i + 1]) || (y > 0 && !land[i - w]) || (y < h - 1 && !land[i + w]);
      const [r, g, b] = edge ? shore : fill;
      image.data[i * 4] = r;
      image.data[i * 4 + 1] = g;
      image.data[i * 4 + 2] = b;
      image.data[i * 4 + 3] = 255;
    }
  }
  context.putImageData(image, 0, 0);
  return canvas.toDataURL('image/png');
}
