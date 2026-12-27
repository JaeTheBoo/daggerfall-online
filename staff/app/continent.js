// The land past the Bay as the player's game draws it: the lore land (world/tamriel/loreLandData.js), which ships with
// the game, so the page needs none of the player's files for it. The page loads it as a chunk of its own and draws the
// coast, the province borders and the names with the held map's own functions (ui/tamrielTracedLines.js). The Bay's
// own coasts are not seamed in: the page draws the Bay from its own files (bayLand.js), and the continent's lines stop
// at the Bay's edge. Until the land loads, or if it fails to, the page draws the authored shape and says it is a sketch.
import { setTamrielTrace, provinceKeyAt } from '../../src/world/tamriel/tamrielLand.js';
import { bayToPicture, BAY_W, BAY_H } from '../../src/world/tamriel/tamrielFrame.js';
import { provinceByKey, CITIES, SEAS } from '../../src/world/tamriel/tamrielGeography.js';
import { tracedLineSteps, clipOutsideRect, dropEdgeRuns, placeCity } from '../../src/ui/tamrielTracedLines.js';
import { loreTraceAlone } from '../../src/world/tamriel/loreTrace.js';
import { bayRect } from './worldFrame.js';

/** The Bay's own map in map pixels: the continent's lines stop at its edge, where the Bay's own data takes over. */
const BAY_BOX = Object.freeze({ x0: 0, y0: 0, x1: BAY_W, y1: BAY_H });

/** The continent's trace for the map: the lore land's own, with no Bay seamed in. */
export async function continentTrace() {
  const { LORE_LAND } = await import('../../src/world/tamriel/loreLandData.js');
  return loreTraceAlone(LORE_LAND);
}

/** The continent inked once a page load, shared by every map on it. */
let drawing = null;
/** The continent's ink for a map: made the first time a map asks, and the same for the next. */
export const continentDrawing = () => (drawing ??= continentTrace().then((trace) => continentInk(trace)));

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
