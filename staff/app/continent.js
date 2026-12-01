// The land past the Bay as the player's game draws it. The game traces Tamriel from the player's own map pictures
// and keeps the trace in its site's browser store (world/tamriel/tamrielBootCache.js). The staff site stands on its
// own address and cannot read that store, so there it traces the same pictures from the ARENA2 folder an Admin chose
// (arena2Pick.js), with the game's own tracer. It draws the coast, the province borders and the names with the held
// map's own functions (ui/tamrielTracedLines.js). With neither, it draws the authored shape and says it is a sketch.
import { BOOT_DB, BOOT_STORE, TRACE_KEY_PATTERN, traceOfRecord } from '../../src/world/tamriel/tamrielBootRecord.js';
import { setTamrielTrace, provinceKeyAt } from '../../src/world/tamriel/tamrielLand.js';
import { bayToPicture, BAY_W, BAY_H } from '../../src/world/tamriel/tamrielFrame.js';
import { provinceByKey, CITIES, SEAS } from '../../src/world/tamriel/tamrielGeography.js';
import { tracedLineSteps, clipOutsideRect, dropEdgeRuns, placeCity } from '../../src/ui/tamrielTracedLines.js';
import { traceTamrielPicture, paletteReader } from '../../src/ui/tamrielTrace.js';
import { ImgFile } from '../../src/formats/imgFile.js';
import { DFPalette } from '../../src/formats/dfPalette.js';
import { bayRect } from './worldFrame.js';
import { browserFiles } from './bayLand.js';
import { CONTINENT_FILES } from './arena2Pick.js';
import { isLocalHost } from './session.js';

/** The Bay's own map in map pixels: the continent's lines stop at its edge, where the Bay's own data takes over. */
const BAY_BOX = Object.freeze({ x0: 0, y0: 0, x1: BAY_W, y1: BAY_H });

/** A kept trace's version, from its key: the newest the page finds is the one it draws. @param {string} key */
const versionOf = (key) => Number(TRACE_KEY_PATTERN.exec(key)?.[1] ?? -1);

/**
 * The newest whole trace the game kept in this browser, or null. Read only: a database that is not there is never
 * made (its upgrade is aborted), and it is let go at once so the game's own opening never waits on the page.
 * @param {IDBFactory|null|undefined} idb
 * @returns {Promise<{ w: number, h: number, land: Uint8Array, province: Uint8Array, relief: Uint8Array|null }|null>}
 */
export function readKeptTrace(idb = globalThis.indexedDB) {
  if (!idb) return Promise.resolve(null);
  return new Promise((resolve) => {
    let request;
    try {
      request = idb.open(BOOT_DB);
    } catch {
      resolve(null);
      return;
    }
    request.onupgradeneeded = () => request.transaction?.abort();
    request.onerror = () => resolve(null);
    request.onblocked = () => resolve(null);
    request.onsuccess = () => {
      const db = request.result;
      db.onversionchange = () => db.close();
      const done = (trace) => {
        db.close();
        resolve(trace);
      };
      try {
        const store = db.transaction(BOOT_STORE).objectStore(BOOT_STORE);
        const keysRead = store.getAllKeys();
        keysRead.onerror = () => done(null);
        keysRead.onsuccess = () => {
          const keys = (keysRead.result ?? [])
            .filter((key) => typeof key === 'string' && TRACE_KEY_PATTERN.test(key))
            .sort((first, second) => versionOf(second) - versionOf(first));
          // each kept trace in turn, newest first, until one passes the record's own check
          const tryKey = (index) => {
            if (index >= keys.length) return done(null);
            const recordRead = store.get(keys[index]);
            recordRead.onerror = () => tryKey(index + 1);
            recordRead.onsuccess = () => {
              const trace = traceOfRecord(recordRead.result, keys[index]);
              if (trace) done(trace);
              else tryKey(index + 1);
            };
          };
          tryKey(0);
        };
      } catch {
        done(null);
      }
    };
  });
}

/**
 * Tamriel traced from the game's own pictures, as the game traces it (ui/tamrielTrace.js preloadTamrielTrace): the
 * painting read on its own palette, the provinces from the picker, the Niben opened to the sea. The game's relief and
 * fit are left off: the map draws only the land and the provinces. Null when a file is missing or the two pictures
 * do not share a grid. @param {Map<string, Uint8Array|null>} files
 */
export function traceOfPictures(files) {
  const [paintingName, pickerName, paletteName] = CONTINENT_FILES;
  const paintingBytes = files.get(paintingName);
  const pickerBytes = files.get(pickerName);
  const paletteBytes = files.get(paletteName);
  if (!paintingBytes || !pickerBytes || !paletteBytes) return null;
  try {
    const painting = new ImgFile();
    const picker = new ImgFile();
    const palette = new DFPalette();
    if (!painting.load(paintingBytes, paintingName) || !picker.load(pickerBytes, pickerName) || !palette.load(paletteBytes, paletteName)) return null;
    return traceTamrielPicture(picker.getDFBitmap(), painting.getDFBitmap(), paletteReader(palette), { niben: true });
  } catch {
    return null;
  }
}

/**
 * Tamriel traced from the pictures in this browser: the game's own copy, else the ARENA2 folder chosen for this site,
 * else a developer's own server on their machine. Null where none holds them.
 */
export async function traceOfChosenFiles({ idb = globalThis.indexedDB, fetch = globalThis.fetch, location = globalThis.location } = {}) {
  const files = await browserFiles(idb, [...CONTINENT_FILES]);
  if (CONTINENT_FILES.some((name) => !files.get(name)) && isLocalHost(location?.hostname)) {
    for (const name of CONTINENT_FILES) {
      if (files.get(name)) continue;
      try {
        const response = await fetch(`/arena2/${name}`);
        if (response.ok) files.set(name, new Uint8Array(await response.arrayBuffer()));
      } catch {
        files.set(name, null);
      }
    }
  }
  return traceOfPictures(files);
}

/** The continent's trace for the map: the one the game kept where this page can read it, else one traced here. */
export async function continentTrace(deps = {}) {
  return (await readKeptTrace(deps.idb ?? globalThis.indexedDB)) ?? traceOfChosenFiles(deps);
}

/** The continent inked once a page load, shared by every map on it; null where there is no trace. */
let drawing = null;
/** The continent's ink for a map: made the first time a map asks, and the same for the next. */
export const continentDrawing = () => (drawing ??= continentTrace().then((trace) => (trace ? continentInk(trace) : null)));

/** A slice at a time on the page's timers. The whole walk is some 60 ms of work, but a page that polls and draws is
 *  seldom idle, so slices waiting for the browser's idle time came seconds late. */
const sliceScheduler = (run) => setTimeout(() => run(null), 0);

/** How many of the walk's steps one slice takes at most, as the held map's idle job does. */
export const STEPS_A_SLICE = 24;

/** A generator walked to its end a slice of idle time at a time. @param {Generator<any, any, any>} steps */
function walkIdle(steps, schedule) {
  return new Promise((resolve, reject) => {
    const slice = (deadline) => {
      try {
        for (let taken = 0; taken < STEPS_A_SLICE; taken++) {
          const next = steps.next();
          if (next.done) return resolve(next.value);
          if (typeof deadline?.timeRemaining === 'function' && deadline.timeRemaining() <= 0) break;
        }
        schedule(slice);
      } catch (error) {
        reject(error);
      }
    };
    schedule(slice);
  });
}

/** A picture coordinate to a hundredth of a unit (some 0.15 map pixels, finer than the ink's own thinning), so a
 *  drawn path stays small. @param {number} value */
export const pictureRound = (value) => Math.round(value * 100) / 100;

/** A chain in map pixels as picture points. @param {Array<{ x: number, y: number }>} chain */
export const toPicture = (chain) =>
  chain.map((point) => {
    const [x, y] = bayToPicture(point.x, point.y);
    return [pictureRound(x), pictureRound(y)];
  });

/** Whether a picture point lies on the Bay's own map, where its names are the Bay's to give. */
function onBay([x, y]) {
  const box = bayRect();
  return x >= box.x0 && x <= box.x1 && y >= box.y0 && y <= box.y1;
}

/**
 * The continent as the held map inks it from a trace, in picture points: `land` the coast's closed rings (filled
 * even-odd, so a lake is water), `coast` and `borders` cut to the outside of the Bay's map, each province's name at
 * its clearest point, the authored cities stood on their own province's land, and the seas' names off the land. The
 * trace is installed, so every place the page names past the Bay is named from it too.
 * @param {{ w: number, h: number, land: Uint8Array, province: Uint8Array }} trace
 */
export async function continentInk(trace, { schedule = sliceScheduler } = {}) {
  setTamrielTrace(trace);
  const lines = await walkIdle(tracedLineSteps(trace), schedule);
  const closed = (chain) => chain.length > 2 && chain[0].x === chain[chain.length - 1].x && chain[0].y === chain[chain.length - 1].y;
  const outside = (chains, dropEdges) => {
    const pieces = [];
    for (const chain of chains) for (const piece of clipOutsideRect(chain, BAY_BOX)) pieces.push(...(dropEdges ? dropEdgeRuns(piece, BAY_BOX) : [piece]));
    return pieces.map(toPicture);
  };
  return {
    land: lines.coast.filter(closed).map(toPicture),
    coast: outside(lines.coast, true),
    borders: outside(lines.borders, false),
    provinces: lines.labels.map((label) => ({ name: provinceByKey(label.key)?.name ?? label.key, at: [label.px, label.py] })),
    cities: CITIES.map((city) => {
      const at = placeCity(city);
      return at ? { name: city.name, at, capital: !!city.capital } : null;
    }).filter((city) => city && !onBay(city.at)),
    seas: SEAS.filter((sea) => !provinceKeyAt(sea.at[0], sea.at[1]) && !onBay(sea.at)).map((sea) => ({ name: sea.name, at: sea.at })),
  };
}
