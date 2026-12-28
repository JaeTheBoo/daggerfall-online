// @ts-check
// The continent's relief: a height for every cell of the installed trace (its `relief`, in WOODS bytes, 0 at sea),
// read bilinear between the cells' centres. The trace carries the cells, so the terrain and roads workers read the same
// heights. With no trace (`?tamrieltrace=off`) the authored law stands (tamrielGround.js authoredHeightByte).
// A province's peaks zone is its highest PEAKS_SHARE of land past the Bay, never under PEAKS_FLOOR; a named range stands
// at the summit nearest its authored place.
import { tamrielTrace, tamrielLandVersion, provinceKeyAt, PROVINCE_OF_ID } from './tamrielLand.js';
import { tamrielFit, bayPictureRect } from './tamrielFrame.js';

/** How far inland (map squares) the land takes to rise from the shore to its relief, where the trace's heights and its
 *  coast are not one map (tamrielGround.js authoredHeightByte, from the waterline). */
export const RELIEF_COAST_REACH = 1;
/** The same reach on a lore trace, map squares: its heights and its coast are one map, so only the beach is eased. */
export const LORE_COAST_REACH = 0.25;
/** The least the relief's land stands inland (WOODS bytes, eased up from SHORE_BYTE as the height is), over the kernel's
 *  dips, so no sea-level pond stands inside the land. */
export const RELIEF_FLOOR = 8;
/** A province's peaks: its highest share of land (by the relief), and never land under this byte. */
export const PEAKS_SHARE = 0.08;
export const PEAKS_FLOOR = 40;
/** A named range's summit is sought this far (map squares) from its authored spine; its zone is the peaks within
 *  NAMED_REACH of the summit. */
export const NAMED_SEEK = 30;
export const NAMED_REACH = 10;

/** Relief cells a map square, each way, for a trace that does not say (`cellsPerUnit`). */
export const RELIEF_SCALE = 2;
/** A trace's relief cells a map square, each way. @param {any} trace */
const reliefScale = (trace) => trace.cellsPerUnit ?? RELIEF_SCALE;
/**
 * The province key of a relief cell: a lore trace's own label, else the land law's at the cell's centre.
 * @param {any} trace the trace @param {number} index the cell @param {number} px @param {number} py its centre, map squares
 */
const cellProvince = (trace, index, px, py) => (trace.labels ? (PROVINCE_OF_ID[/** @type {1} */ (trace.labels[index])] ?? null) : provinceKeyAt(px, py));
/** How far inland the land takes to rise from the shore to its relief, map squares (tamrielGround.js authoredHeightByte). */
export const reliefCoastReach = () => (tamrielTrace()?.labels ? LORE_COAST_REACH : RELIEF_COAST_REACH);

/** The installed trace's cells, or null. */
const reliefCells = () => /** @type {Uint8Array|null} */ (tamrielTrace()?.relief ?? null);
/** Whether the relief stands: the installed trace carries cells of its own size. */
export function reliefStands() {
  const t = tamrielTrace();
  const s = t ? reliefScale(t) : 0;
  return !!t?.relief && t.relief.length === t.w * s * t.h * s;
}

/** THE RELIEF at a picture point (units), in WOODS bytes - bilinear between the cells' centres, a cell at sea 0 (so the
 *  height falls toward a coast between its last two cells), 0 off the grid or with no relief standing. */
export function reliefAt(px, py) {
  const t = tamrielTrace(), cells = reliefCells();
  if (!t || !cells) return 0;
  const s = reliefScale(t), w = t.w * s, h = t.h * s;
  const fx = px * s - 0.5, fy = py * s - 0.5;
  const x0 = Math.floor(fx), y0 = Math.floor(fy), tx = fx - x0, ty = fy - y0;
  const at = (x, y) => (x < 0 || y < 0 || x >= w || y >= h ? 0 : cells[y * w + x]);
  return (at(x0, y0) * (1 - tx) + at(x0 + 1, y0) * tx) * (1 - ty) + (at(x0, y0 + 1) * (1 - tx) + at(x0 + 1, y0 + 1) * tx) * ty;
}

let _linesFor = -1, _linesFit = /** @type {any} */ (null);
/** @type {Map<string, number>} */
const _lines = new Map();
/** @type {Map<string, [number, number]|null>} */
const _summits = new Map();
/** The lines and summits are the land's and the fit's (AUDIT TESA II G11: the line reads the Bay's rectangle, the fit's). */
const fresh = () => {
  const v = tamrielLandVersion(), f = tamrielFit();
  if (v === _linesFor && f === _linesFit) return;
  _linesFor = v; _linesFit = f; _lines.clear(); _summits.clear();
};

/** THE PEAKS' LINE of a province (its key): the relief its highest PEAKS_SHARE of land PAST THE BAY stands at or over (AUDIT
 *  TESA II G11: a cell inside the Bay's rectangle is WOODS' ground, where no zone stands - High Rock's and Hammerfell's
 *  share was of land mostly the Bay's), never under PEAKS_FLOOR - every province's made in one pass over the trace's
 *  cells, once a trace and a fit; 256 (none) with no relief. */
export function peaksLine(province) {
  fresh();
  if (!_lines.size) {
    const t = tamrielTrace(), cells = reliefCells();
    if (!t || !cells) return 256;
    const s = reliefScale(t), w = t.w * s, bay = bayPictureRect();
    /** @type {Map<string, Uint32Array>} */ const counts = new Map();
    for (let i = 0; i < cells.length; i++) {
      if (!cells[i]) continue;
      const x = i % w, y = (i - x) / w, px = (x + 0.5) / s, py = (y + 0.5) / s;
      if (px >= bay.x0 && px < bay.x1 && py >= bay.y0 && py < bay.y1) continue;
      const key = cellProvince(t, i, px, py);
      if (!key) continue;
      let c = counts.get(key);
      if (!c) counts.set(key, (c = new Uint32Array(257)));
      c[cells[i]]++; c[256]++;
    }
    for (const [key, c] of counts) {
      let line = 256;
      for (let v = 255, above = 0; v >= 0; v--) { above += c[v]; if (above > c[256] * PEAKS_SHARE) { line = v; break; } }
      _lines.set(key, Math.max(PEAKS_FLOOR, line));
    }
  }
  return _lines.get(province) ?? 256;
}

/** Every province's peaks' line (peaksLine) on the installed trace and fit, by the province's key. */
export function peaksLines() {
  peaksLine('');
  return new Map(_lines);
}
/** The peaks' lines as another thread found them on the same trace and fit. @param {Map<string, number>} lines */
export function adoptPeaksLines(lines) {
  fresh();
  for (const [province, line] of lines) _lines.set(province, line);
}

/** THE SUMMIT OF A NAMED RANGE: the highest cell of `province` within `seek` (NAMED_SEEK unless a peak's own) of the
 *  range's authored spine (`pts`, picture units), [px, py] - or null where the province holds none there. Only the
 *  cells in the box `seek` round the spine are read. Made once a trace and a range. */
export function namedSummit(province, name, pts, seek = NAMED_SEEK) {
  fresh();
  const key = `${province}|${name}`;
  if (_summits.has(key)) return _summits.get(key) ?? null;
  const t = tamrielTrace(), cells = reliefCells();
  if (!t || !cells) return null;
  const s = reliefScale(t), w = t.w * s, h = t.h * s;
  const us = pts.map((p) => p[0]), vs = pts.map((p) => p[1]);
  const x0 = Math.max(0, Math.floor((Math.min(...us) - seek) * s)), x1 = Math.min(w - 1, Math.ceil((Math.max(...us) + seek) * s));
  const y0 = Math.max(0, Math.floor((Math.min(...vs) - seek) * s)), y1 = Math.min(h - 1, Math.ceil((Math.max(...vs) + seek) * s));
  let best = 0, at = /** @type {[number, number]|null} */ (null);
  for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) {
    const v = cells[y * w + x];
    if (v <= best) continue;
    const px = (x + 0.5) / s, py = (y + 0.5) / s;
    // AUDIT RED-MOUNTAIN L6: squared - the volcano's centre is this summit, a ground source (one float in every engine, A8)
    if (!pts.some(([qx, qy]) => (px - qx) * (px - qx) + (py - qy) * (py - qy) <= seek * seek) || cellProvince(t, y * w + x, px, py) !== province) continue;
    best = v; at = [px, py];
  }
  _summits.set(key, at);
  return at;
}
