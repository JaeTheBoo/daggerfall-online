// @ts-check
// WG2 THE CONTINENT'S DRAINAGE: the whole of Tamriel at the relief's own grain
// (two cells a picture unit, some 6 km), its rain run to the sea - so a region knows the rivers that enter it from beyond
// its edge (`regionInflow`), and an edit knows how far downstream its water can reach (`downstreamOf`, the stages' basin).
// Made once from the canon alone (the authored land and ranges, the owner's relief, the profiles), exact arithmetic.
import { Field } from './field.js';
import { routeFlow } from './drainage.js';
import { canonTheatre, canonRelief, canonRange, pictureToWorld, worldToPicture } from './canon.js';
import { byteMetres } from './geology.js';
import { runoff, evaporation } from './hydrology.js';
import { LAPSE } from './climate.js';
import { provinceProfile } from './tables.js';

/** Cells a picture unit, each way (the relief's). */
export const CONTINENT_RES = 2;
const YEAR_S = 31557600;

/** @type {Map<string, any>} */
const _made = new Map();

/**
 * The continent's drainage for a fit: its grid (picture units x CONTINENT_RES), each cell's receiver, its discharge
 * (m3/s) and its height (m). Kept for the fit.
 * @param {import('./canon.js').Fit} fit
 */
export function continent(fit) {
  const key = `${fit.ox}:${fit.oy}:${fit.ppu}`;
  if (_made.has(key)) return _made.get(key);
  const columns = 320 * CONTINENT_RES, rows = 200 * CONTINENT_RES, n = columns * rows, cellM = (819.2 * fit.ppu) / CONTINENT_RES;
  const elev = new Field(columns, rows, { x0: 0, y0: 0, res: 1 }), theatre = new Uint8Array(n), own = new Float64Array(n);
  for (let j = 0; j < rows; j++) for (let i = 0; i < columns; i++) {
    const px = (i + 0.5) / CONTINENT_RES, py = (j + 0.5) / CONTINENT_RES, k = j * columns + i, theatreId = canonTheatre(px, py);
    theatre[k] = theatreId;
    if (!theatreId) { elev.data[k] = -10; continue; }
    const prof = provinceProfile(theatreId), mountainRange = canonRange(px, py), e = byteMetres(canonRelief(px, py)) + prof.range * mountainRange.lift * 0.7;
    elev.data[k] = e;
    const temp = prof.temp - LAPSE * e, precip = Math.max(40, prof.precip) / 1000;
    own[k] = (runoff(precip, evaporation(temp)) * cellM * cellM) / YEAR_S;
  }
  const routes = routeFlow(elev, cellM, (k) => theatre[k] === 0);
  const discharge = Float64Array.from(own);
  for (let orderIndex = n - 1; orderIndex >= 0; orderIndex--) { const k = routes.order[orderIndex], receiver = routes.rcv[k]; if (receiver >= 0) discharge[receiver] += discharge[k]; }
  const made = { W: columns, H: rows, cellM, fit, rcv: routes.rcv, Q: discharge, elev, theatre };
  _made.set(key, made);
  return made;
}

/** The continental cell a world point stands in. @param {any} drainage @param {number} x @param {number} y */
export function continentCell(drainage, x, y) {
  const [px, py] = worldToPicture(drainage.fit, x, y), i = Math.floor(px * CONTINENT_RES), j = Math.floor(py * CONTINENT_RES);
  return i < 0 || j < 0 || i >= drainage.W || j >= drainage.H ? -1 : j * drainage.W + i;
}
/** A continental cell's centre in world pixels. @param {any} drainage @param {number} k @returns {[number, number]} */
export const cellWorld = (drainage, k) => pictureToWorld(drainage.fit, ((k % drainage.W) + 0.5) / CONTINENT_RES, (((k / drainage.W) | 0) + 0.5) / CONTINENT_RES);

/**
 * The water that enters a region from beyond its edge: for each continental cell outside the region whose receiver lies
 * inside it, its discharge, laid on the region cell one in from the edge nearest where it crosses. Answers m3/s a cell of
 * the region's grid. @param {import('./geology.js').RegionSpec} spec
 */
export function regionInflow(spec) {
  const drainage = continent(spec.fit), rect = spec.rect, w = rect.w * spec.res, height = rect.h * spec.res, out = new Float64Array(w * height);
  const inside = (x, y) => x >= rect.x && y >= rect.y && x < rect.x + rect.w && y < rect.y + rect.h;
  const reach = Math.ceil(spec.fit.ppu / CONTINENT_RES) + 2;
  const firstCell = continentCell(drainage, rect.x - reach, rect.y - reach), lastCell = continentCell(drainage, rect.x + rect.w + reach, rect.y + rect.h + reach);
  if (firstCell < 0 || lastCell < 0) return out;
  for (let j = (firstCell / drainage.W) | 0; j <= ((lastCell / drainage.W) | 0); j++) for (let i = firstCell % drainage.W; i <= lastCell % drainage.W; i++) {
    const k = j * drainage.W + i, receiver = drainage.rcv[k];
    if (receiver < 0) continue;
    const [x, y] = cellWorld(drainage, k), [receiverX, receiverY] = cellWorld(drainage, receiver);
    if (inside(x, y) || !inside(receiverX, receiverY)) continue;
    // the crossing: the outside cell's centre brought to the region, one cell inside its edge
    const cxw = Math.min(rect.x + rect.w - 1.5 / spec.res, Math.max(rect.x + 1.5 / spec.res, x)), cyw = Math.min(rect.y + rect.h - 1.5 / spec.res, Math.max(rect.y + 1.5 / spec.res, y));
    const crossColumn = Math.floor((cxw - rect.x) * spec.res), crossRow = Math.floor((cyw - rect.y) * spec.res);
    out[crossRow * w + crossColumn] += drainage.Q[k];
  }
  return out;
}

/** The rectangle of world pixels a change in `rect` can reach by water: the rectangle and every continental cell
 *  downstream of it to the sea. The stages' hydrology reach (stageGraph.js staleAfter's `basinOf`).
 *  @param {import('./canon.js').Fit} fit @param {{ x: number, y: number, w: number, h: number }} rect */
export function downstreamOf(fit, rect) {
  const drainage = continent(fit);
  let x0 = rect.x, y0 = rect.y, x1 = rect.x + rect.w, y1 = rect.y + rect.h;
  const seen = new Set();
  for (const [x, y] of [[rect.x, rect.y], [rect.x + rect.w, rect.y], [rect.x, rect.y + rect.h], [rect.x + rect.w, rect.y + rect.h], [rect.x + rect.w / 2, rect.y + rect.h / 2]]) {
    for (let k = continentCell(drainage, x, y); k >= 0 && !seen.has(k); k = drainage.rcv[k]) {
      seen.add(k);
      const [worldX, worldY] = cellWorld(drainage, k), half = spec2(drainage);
      x0 = Math.min(x0, Math.floor(worldX - half)); y0 = Math.min(y0, Math.floor(worldY - half)); x1 = Math.max(x1, Math.ceil(worldX + half)); y1 = Math.max(y1, Math.ceil(worldY + half));
    }
  }
  return { x: x0, y: y0, w: x1 - x0, h: y1 - y0 };
}
const spec2 = (drainage) => drainage.fit.ppu / CONTINENT_RES / 2;
