// @ts-check
// The land past the Bay as the game reads it: the installed trace (loreTrace.js builds it from the lore land and the
// player's Bay), a land mask and a province mask on its map-square grid with the fine cells' labels beside them, a
// distance-to-sea field over the land, and the land law every reader asks. Where no trace is set (node, the pins, a
// data-free probe, `?tamrieltrace=off`) the authored shape answers. PURE: typed arrays in, answers out.
import { provinceAt, coastDistance, WATERFRONT_CANAL } from './tamrielGeography.js';
import { BAY_W, BAY_H, PICTURE_W, PICTURE_H, bayToPicture, pictureToBay, inBay, tamrielFit } from './tamrielFrame.js';
import { fineLandLaw } from './fineLandLaw.js';

/** The picker's palette index is the race id (CreateCharRaceSelect.cs:30-31,64; systems/races.js RACE_TEMPLATES) and
 *  the race names the province; 9 is the Imperial Province, the picker's inert ninth (ui/provinceMap.js
 *  INERT_REGION), which the trace finds as the inland remainder. */
export const PROVINCE_OF_ID = Object.freeze({
  1: 'HighRock', 2: 'Hammerfell', 3: 'Skyrim', 4: 'Morrowind', 5: 'Sumurset', 6: 'Valenwood', 7: 'Elsweyr', 8: 'BlackMarsh', 9: 'Imperial',
});
export const IMPERIAL_ID = 9;

/**
 * @typedef {{ w: number, h: number, land: Uint8Array, province: Uint8Array, dist?: Float32Array, relief?: Uint8Array|null,
 *   cellsPerUnit?: number, labels?: Uint8Array|null }} TamrielTrace - `land` and `province` a cell a map square; a lore
 *   trace's `labels` (a province id a cell, 0 at sea) and `relief` are `cellsPerUnit` cells a map square each way
 */

/** @type {TamrielTrace|null} */
let _trace = null;
let _version = 0;

/** The chamfer distance (3-4, over 3) from every land pixel to the nearest sea, picture units; 0 at sea. */
export function seaDistanceField(land, w, h) {
  const BIG = 1e9;
  const d = new Float32Array(w * h);
  for (let i = 0; i < d.length; i++) d[i] = land[i] ? BIG : 0;
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const i = y * w + x;
      if (!d[i]) continue;
      let b = d[i];
      if (x > 0) b = Math.min(b, d[i - 1] + 3);
      if (y > 0) { b = Math.min(b, d[i - w] + 3); if (x > 0) b = Math.min(b, d[i - w - 1] + 4); if (x < w - 1) b = Math.min(b, d[i - w + 1] + 4); }
      d[i] = b;
    }
  }
  for (let y = h - 1; y >= 0; y--) {
    for (let x = w - 1; x >= 0; x--) {
      const i = y * w + x;
      if (!d[i]) continue;
      let b = d[i];
      if (x < w - 1) b = Math.min(b, d[i + 1] + 3);
      if (y < h - 1) { b = Math.min(b, d[i + w] + 3); if (x < w - 1) b = Math.min(b, d[i + w + 1] + 4); if (x > 0) b = Math.min(b, d[i + w - 1] + 4); }
      d[i] = b;
    }
  }
  for (let i = 0; i < d.length; i++) d[i] = d[i] >= BIG ? 0 : d[i] / 3;
  return d;
}

/** Install a trace (or null: the authored shape again). Keeps its own distance field. */
export function setTamrielTrace(trace) {
  if (!trace || !trace.land || !trace.province || trace.w * trace.h !== trace.land.length) { _trace = null; _version++; for (const fn of _heard) fn(null); return; }
  _trace = { w: trace.w, h: trace.h, land: trace.land, province: trace.province, dist: trace.dist ?? seaDistanceField(trace.land, trace.w, trace.h), relief: trace.relief ?? null };   // TAMRIEL-RELIEF: the heightmap's cells ride on the trace (world/tamriel/tamrielRelief.js)
  if (trace.labels) Object.assign(_trace, { cellsPerUnit: trace.cellsPerUnit, labels: trace.labels });
  _version++;
  for (const fn of _heard) fn(_trace);
}
/** AUDIT RELEASE R4-7: who hears a trace land (or go) - the held map's idle job (ui/tamrielInk.js startTracedJob). */
const _heard = new Set();
/** @param {(trace: any) => void} fn @returns {() => boolean} its removal */
export function onTamrielTrace(fn) { _heard.add(fn); return () => _heard.delete(fn); }
export const tamrielTrace = () => _trace;
/** Moves on every install - the ink and the ground's cache key on it. */
export const tamrielLandVersion = () => _version;

/** The province key under a picture-grid point - the trace's where one is set (SMOOTH-LAND: its smooth law, landLabelAt),
 *  the authored rings' else; null at sea. NIBEN-SEA: and null on the Waterfront canal (waterfrontCanal), the trace's own
 *  water at the Bay's scale. */
export function provinceKeyAt(px, py) {
  if (_trace) {
    const c = waterfrontCanal();
    if (c && px >= c.p0 && px < c.p1 && py >= c.q0 && py < c.q1) return null;
    const l = landLabelAt(landLaw(_trace), px, py);
    return PROVINCE_OF_ID[/** @type {1} */ (l)] ?? null;
  }
  return provinceAt(px, py)?.key ?? null;
}

/** @type {{ trace: object|null, fit: object|null, canal: ?{ x0: number, x1: number, y0: number, y1: number, p0: number, p1: number, q0: number, q1: number, cx: number, cy: number } }} */
const _canal = { trace: null, fit: null, canal: null };
/**
 * NIBEN-SEA: THE WATERFRONT CANAL (world/tamriel/tamrielGeography.js WATERFRONT_CANAL) on the installed trace and fit - the
 * Bay pixels x0..x1, y0..y1 (inclusive) from the row past the city's span's south edge to the last before the trace's
 * water, its middle column and `half` either side, and the same box on the picture (p0..p1, q0..q1: a point inside it is
 * the canal's), and the city's centre pixel it is cut from (`cx`, `cy` - RUMARE-WATER: world/rumareWaters.js stands the
 * city's own water on it) - or null: no trace, the city's span at its point not all its province's land (the capitals' own law would
 * stand it elsewhere, world/tamrielCapitals.js capitalPixel), or no row of the water within `reach`. Read off the trace's
 * own law (SMOOTH-LAND landLabelAt - never provinceKeyAt, which reads the canal), so it ends where every reader's water
 * begins; kept a trace and a fit.
 */
export function waterfrontCanal() {
  const fit = tamrielFit();
  if (_canal.trace === _trace && _canal.fit === fit) return _canal.canal;
  _canal.trace = _trace; _canal.fit = fit; _canal.canal = null;
  const city = WATERFRONT_CANAL.city;
  if (!_trace || !city) return null;
  const L = landLaw(_trace), { span, half, reach } = WATERFRONT_CANAL, r = (span - 1) / 2;
  const id = Number(Object.keys(PROVINCE_OF_ID).find((k) => PROVINCE_OF_ID[k] === city.province));
  const idAt = (bx, by) => { if (inBay(bx, by)) return -1; const [qx, qy] = bayToPicture(bx + 0.5, by + 0.5); return landLabelAt(L, qx, qy); };
  const [ax, ay] = pictureToBay(city.at[0] + 0.5, city.at[1] + 0.5), cx = Math.floor(ax), cy = Math.floor(ay);
  for (let dy = -r; dy <= r; dy++) for (let dx = -r; dx <= r; dx++) if (idAt(cx + dx, cy + dy) !== id) return null;
  for (let y = cy + r + 1; y <= cy + r + reach; y++) {
    let wet = true;
    for (let dx = -half; dx <= half; dx++) if (idAt(cx + dx, y) !== 0) wet = false;
    if (!wet) continue;
    if (y === cy + r + 1) return null;   // the water at the city's edge: no canal to cut
    const x0 = cx - half, x1 = cx + half, y0 = cy + r + 1, y1 = y - 1;
    const [p0, q0] = bayToPicture(x0, y0), [p1, q1] = bayToPicture(x1 + 1, y1 + 1);
    return (_canal.canal = Object.freeze({ x0, x1, y0, y1, p0, p1, q0, q1, cx, cy }));
  }
  return null;
}
/** AUDIT TESA II P12: THE PICTURE'S LAKES - its water no way of water joins to its border (the open sea: the picture's
 *  edge is the sea's, world/arenaPlaces.js pictureSea's own reading), eight ways round as the Bay's open sea is flooded
 *  (world/portSites.js openSeaOf): the lakes the trace encloses, kept a trace. A mask over the picture's pixels, 1 a
 *  lake's. TAMRIEL-DEEP: its one home here, where the Deep Waters worker reads it (world/tamrielWatersBake.js).
 *  A trace with fine labels is flooded through its cells, so a strait narrower than a square (Lake Rumare's ring
 *  round the city's isle) still joins its water to the sea.
 *  @param {TamrielTrace} trace */
export function pictureLakes(trace) {
  let lakes = _lakes.get(trace);
  if (lakes) return lakes;
  const { w, h, land } = trace;
  let open;
  if (trace.labels && trace.cellsPerUnit) {
    const C = trace.cellsPerUnit, W = w * C, labels = trace.labels;
    const cells = openFromBorder(W, h * C, (i) => !labels[i]);
    open = new Uint8Array(w * h);
    for (let i = 0; i < cells.length; i++) if (cells[i]) { const x = i % W, y = (i - x) / W; open[Math.floor(y / C) * w + Math.floor(x / C)] = 1; }
  } else open = openFromBorder(w, h, (i) => !land[i]);
  lakes = new Uint8Array(w * h);
  for (let i = 0; i < lakes.length; i++) if (!land[i] && !open[i]) lakes[i] = 1;
  _lakes.set(trace, lakes);
  return lakes;
}
/**
 * The cells of a w x h grid its border reaches through wet cells, eight ways round, or four with `fourWays`.
 * @param {number} w @param {number} h @param {(i: number) => boolean} wet @param {boolean} [fourWays]
 * @returns {Uint8Array}
 */
function openFromBorder(w, h, wet, fourWays = false) {
  const open = new Uint8Array(w * h), stack = [];
  const reach = (x, y) => { const i = y * w + x; if (!open[i] && wet(i)) { open[i] = 1; stack.push(i); } };
  for (let x = 0; x < w; x++) { reach(x, 0); reach(x, h - 1); }
  for (let y = 0; y < h; y++) { reach(0, y); reach(w - 1, y); }
  while (stack.length) {
    const i = /** @type {number} */ (stack.pop()), x = i % w, y = (i - x) / w;
    for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) { const nx = x + dx, ny = y + dy; if ((dx || dy) && !(fourWays && dx && dy) && nx >= 0 && ny >= 0 && nx < w && ny < h) reach(nx, ny); }
  }
  return open;
}
/** @type {WeakMap<object, Uint8Array>} */
const _lakes = new WeakMap();

/** The grid harbour water is kept on: a lore trace's fine cells, else its squares. @param {TamrielTrace} trace */
const harbourGrid = (trace) => {
  const C = trace.labels && trace.cellsPerUnit ? trace.cellsPerUnit : 1;
  return { C, W: trace.w * C, H: trace.h * C };
};

/**
 * HARBOUR WATER: the trace's water a ship reaches from the open sea, a mask over harbourGrid's cells. A hull needs a
 * pixel's whole square at sea (lane water), and a fine cell is about two pixels, so a channel must be two cells wide.
 * The flood from the border passes only cells of an all-water two-by-two block, four ways round, and the water beside
 * what it reaches is the harbour's too. A pond in the land, or an inlet whose mouth is one cell wide, is none. A trace
 * with no fine cells answers its open sea squares: water, and no lake. Kept a trace.
 * @param {TamrielTrace} trace @returns {Uint8Array}
 */
export function pictureHarbours(trace) {
  let mask = _harbours.get(trace);
  if (mask) return mask;
  const { C, W, H } = harbourGrid(trace);
  if (C === 1) {
    const lakes = pictureLakes(trace);
    mask = new Uint8Array(W * H);
    for (let i = 0; i < mask.length; i++) if (!trace.land[i] && !lakes[i]) mask[i] = 1;
  } else {
    const labels = /** @type {Uint8Array} */ (trace.labels);
    const wet = (x, y) => x < 0 || y < 0 || x >= W || y >= H || !labels[y * W + x];   // off the grid is the sea's
    const roomy = new Uint8Array(W * H);
    for (let y = -1; y < H; y++)
      for (let x = -1; x < W; x++) {
        if (!wet(x, y) || !wet(x + 1, y) || !wet(x, y + 1) || !wet(x + 1, y + 1)) continue;
        for (let cy = Math.max(0, y); cy <= Math.min(H - 1, y + 1); cy++)
          for (let cx = Math.max(0, x); cx <= Math.min(W - 1, x + 1); cx++) roomy[cy * W + cx] = 1;
      }
    const reached = openFromBorder(W, H, (i) => roomy[i] === 1, true);
    mask = new Uint8Array(W * H);
    for (let i = 0; i < reached.length; i++) {
      if (!reached[i]) continue;
      const x = i % W, y = (i - x) / W;
      for (let cy = Math.max(0, y - 1); cy <= Math.min(H - 1, y + 1); cy++)
        for (let cx = Math.max(0, x - 1); cx <= Math.min(W - 1, x + 1); cx++) if (wet(cx, cy)) mask[cy * W + cx] = 1;
    }
  }
  _harbours.set(trace, mask);
  return mask;
}
/** @type {WeakMap<object, Uint8Array>} */
const _harbours = new WeakMap();

/**
 * Is a picture point harbour water (pictureHarbours): its cell is, or its cell is land (the smooth law's shore runs
 * across the cell) and a cell beside it is. Off the picture is the sea's.
 * @param {TamrielTrace} trace @param {number} px @param {number} py
 */
export function harbourWaterAt(trace, px, py) {
  const { C, W, H } = harbourGrid(trace);
  const cx = Math.floor(px * C), cy = Math.floor(py * C);
  if (cx < 0 || cy < 0 || cx >= W || cy >= H) return true;
  const mask = pictureHarbours(trace), own = cy * W + cx;
  if (mask[own]) return true;
  if (C === 1 ? !trace.land[own] : !trace.labels?.[own]) return false;
  for (let y = Math.max(0, cy - 1); y <= Math.min(H - 1, cy + 1); y++)
    for (let x = Math.max(0, cx - 1); x <= Math.min(W - 1, cx + 1); x++) if (mask[y * W + x]) return true;
  return false;
}
/** NIBEN-SEA: is a Bay pixel the Waterfront canal's. */
export const canalAt = (bx, by) => { const c = waterfrontCanal(); return !!c && bx >= c.x0 && bx <= c.x1 && by >= c.y0 && by <= c.y1; };
// ── SMOOTH-LAND (2026-10-26, bible/03-World/Tamriel.md SMOOTH-LAND; the owner, asked whether to smooth the coasts and the
// borders: "Whatever is most detailed") ─────────────────────────────────────────────────────────────────────────────
/**
 * THE LAND'S LAW, SMOOTH. The trace is the picture's 320 x 200 grid, a pixel of it fifteen and more of the map's: read a
 * pixel at a time, every coast and every border past the Bay was a staircase of 12.7 km steps - on the ground, on the
 * maps, in the zone's line. Now the land and each province is a mask of the picture's pixel centres, and its OUTLINE is
 * the mask's own contour made smooth:
 *   - the marching squares' contour over the centres (an edge between a centre of the mask and one off it crossed at its
 *     middle, a saddle's two of the mask kept apart - the trace's land is 4-connected, and a strait on the diagonal so
 *     stays open): a staircase's diagonal one straight line, a corner cut;
 *   - linked into its rings and cut at its corners by Chaikin's rule `passes` times (each pass a quarter of every
 *     segment) - a curve through the middle of every edge it crossed;
 *   - and stood as a SIGNED DISTANCE on the centres within `reach` of it (+ on the mask's side), held to `clamp`, read
 *     between the centres by Catmull-Rom's cubic (a saddle's two centres off the mask held at the clamp, so the cubic
 *     never joins the two across it) - so every picture centre keeps its own side, a square of four centres all one
 *     label is that label whole, and the line between two labels is the smooth outline, its slope continuous from one
 *     square to the next.
 * A point is LAND where the land's distance stands over 0; its PROVINCE the one whose own distance stands highest there,
 * of those its four centres hold - the border between two the line where theirs are equal. Every reader of the land asks
 * this (provinceKeyAt, provinceKeyBeyondBay, theatreAt, the ground's bytes, the places, the ports, the lanes, the zone),
 * and every line the maps draw is its edges (world/tamriel/tamrielLines.js).
 */
export const SMOOTH_LAND = Object.freeze({ reach: 2, clamp: 1, passes: 3 });
/** The padding round the picture (sea), pixels - the reach and a square at the edge. */
const PAD = SMOOTH_LAND.reach + 2;
/** A square of more than one label. */
const MIXED = 255;
/** AUDIT RELEASE R4-7: the law's fields are made a tile of LAW_TILE x LAW_TILE centres at a time, as reads first need
 *  them - so the law's build is its labels alone, and no one read makes more than four tiles of a field. */
export const LAW_TILE = 16;
/** The label of the trace's land that names no province (a picture made by hand without them): land to the coast's law,
 *  the picture's sea to none, no province's - provinceKeyAt's null, as it always was. */
export const NO_PROVINCE = 10;
/** @type {WeakMap<object, any>} */
const _laws = new WeakMap();

/** A contour's rings, smoothed: the marching squares' segments over a padded mask (`m`, W wide), linked at their shared
 *  ends into closed rings (the padding's sea closes every one), each cut `passes` times. Rings as flat [x, y, ...] arrays
 *  in padded centre units, the first point not repeated. @param {Uint8Array} m */
function smoothRings(m, W, H, passes) {
  /** @type {Map<number, number[]>} each end (a doubled coordinate's key): the segments that touch it */
  const at = new Map();
  /** @type {number[]} */
  const segs = [];
  const key = (/** @type {number} */ x2, /** @type {number} */ y2) => x2 * 8192 + y2;
  const add = (/** @type {number} */ ax2, /** @type {number} */ ay2, /** @type {number} */ bx2, /** @type {number} */ by2) => {
    const n = segs.length / 4;
    segs.push(ax2, ay2, bx2, by2);
    for (const k of [key(ax2, ay2), key(bx2, by2)]) { const l = at.get(k); if (l) l.push(n); else at.set(k, [n]); }
  };
  for (let y = 0; y + 1 < H; y++) {
    for (let x = 0; x + 1 < W; x++) {
      const a = m[y * W + x], b = m[y * W + x + 1], c = m[(y + 1) * W + x + 1], d = m[(y + 1) * W + x];
      const k = a * 8 + b * 4 + c * 2 + d;
      if (k === 0 || k === 15) continue;
      // the edges' middles, doubled: top, right, bottom, left
      const T = [2 * x + 1, 2 * y], R = [2 * x + 2, 2 * y + 1], B = [2 * x + 1, 2 * y + 2], Lf = [2 * x, 2 * y + 1];
      const seg = (/** @type {number[]} */ p, /** @type {number[]} */ q) => add(p[0], p[1], q[0], q[1]);
      switch (k) {
        case 1: case 14: seg(Lf, B); break;
        case 2: case 13: seg(B, R); break;
        case 3: case 12: seg(Lf, R); break;
        case 4: case 11: seg(T, R); break;
        case 6: case 9: seg(T, B); break;
        case 7: case 8: seg(T, Lf); break;
        case 5: seg(T, R); seg(Lf, B); break;   // b and d of the mask, apart
        case 10: seg(T, Lf); seg(B, R); break;   // a and c of the mask, apart
        default: break;
      }
    }
  }
  const used = new Uint8Array(segs.length / 4), rings = [];
  for (let s0 = 0; s0 < used.length; s0++) {
    if (used[s0]) continue;
    const ring = [];
    let cur = s0, endX = segs[4 * s0], endY = segs[4 * s0 + 1];
    while (cur >= 0 && !used[cur]) {
      used[cur] = 1;
      ring.push(endX / 2, endY / 2);
      const ax = segs[4 * cur], ay = segs[4 * cur + 1], bx = segs[4 * cur + 2], by = segs[4 * cur + 3];
      if (ax === endX && ay === endY) { endX = bx; endY = by; } else { endX = ax; endY = ay; }
      const list = /** @type {number[]} */ (at.get(key(endX, endY)));
      cur = list[0] === cur ? (list[1] ?? -1) : list[0];
    }
    let pts = ring;
    for (let n = 0; n < passes && pts.length >= 6; n++) {
      const out = [], len = pts.length / 2;
      for (let q = 0; q < len; q++) {
        const ax = pts[2 * q], ay = pts[2 * q + 1], bx = pts[(2 * q + 2) % pts.length], by = pts[(2 * q + 3) % pts.length];
        out.push(ax + (bx - ax) * 0.25, ay + (by - ay) * 0.25, ax + (bx - ax) * 0.75, ay + (by - ay) * 0.75);
      }
      pts = out;
    }
    rings.push(pts);
  }
  return rings;
}

/**
 * THE LAW OF A TRACE, made once a trace: each padded pixel's label (0 the sea, else its province's id), the land's
 * distance `S`, each province's own (`T[id]`), and each square's label (MIXED where its four centres differ). AUDIT
 * RELEASE R4-7: the distances are made a tile at a time as reads first need them (`field`, `at`) - the build is the
 * labels alone (some 20-80 ms on the freeware's picture, where it was 0.15-1.6 s), `materialize` makes it whole and
 * `tilesMade` counts.
 * @param {{ w: number, h: number, land: Uint8Array, province: Uint8Array }} trace
 */
export function landLaw(trace) {
  let L = _laws.get(trace);
  if (L) return L;
  if (/** @type {TamrielTrace} */ (trace).labels) {
    L = fineLandLaw(/** @type {any} */ (trace));
    _laws.set(trace, L);
    return L;
  }
  const { w, h, land, province } = trace, W = w + 2 * PAD, H = h + 2 * PAD, R = SMOOTH_LAND.reach, C = SMOOTH_LAND.clamp;
  const label = new Uint8Array(W * H);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const i = y * w + x;
      if (land[i]) label[(y + PAD) * W + x + PAD] = PROVINCE_OF_ID[/** @type {1} */ (province?.[i])] ? province[i] : NO_PROVINCE;
    }
  }
  // the centres within the reach of a square of mixed labels - the only ones an outline can come within the clamp of
  const near = new Uint8Array(W * H);
  for (let y = 0; y + 1 < H; y++) {
    for (let x = 0; x + 1 < W; x++) {
      const l = label[y * W + x];
      if (label[y * W + x + 1] === l && label[(y + 1) * W + x] === l && label[(y + 1) * W + x + 1] === l) continue;
      for (let qy = Math.max(0, y - R); qy <= Math.min(H - 1, y + 1 + R); qy++) for (let qx = Math.max(0, x - R); qx <= Math.min(W - 1, x + 1 + R); qx++) near[qy * W + qx] = 1;
    }
  }
  /**
   * A mask's FIELD - the signed distance of its smooth outline at every centre, made LAZILY (AUDIT RELEASE R4-7): at the
   * law's build each centre stands at the clamp on its own side (+ on the mask's, - off it - what a centre past the reach
   * is), and a tile of LAW_TILE x LAW_TILE centres is given its true distances the first time a read needs one of them
   * (`cover`). The outline (its rings and their index by square) is made with the field's first tile. A centre's value is
   * the one an eager build gives it, whichever tile or order made it.
   * @param {(l: number) => boolean} is
   */
  const field = (is) => {
    const m = new Uint8Array(W * H);
    for (let i = 0; i < m.length; i++) m[i] = is(label[i]) ? 1 : 0;
    const f = new Float32Array(W * H);
    for (let i = 0; i < f.length; i++) f[i] = m[i] ? C : -C;
    /** @type {{ start: Int32Array, seg: Float64Array }|null} */
    let index = null;
    const outline = () => {
      // the outline's segments, each in every square of centres its box meets (the distance asks a centre's squares
      // about): counted, then laid square by square (start[k] .. start[k + 1], four numbers a segment)
      const rings = smoothRings(m, W, H, SMOOTH_LAND.passes), start = new Int32Array(W * H + 1);
      const each = (/** @type {(k: number, ax: number, ay: number, bx: number, by: number) => void} */ fn) => {
        for (const r of rings) {
          for (let q = 0, n = r.length / 2; q < n; q++) {
            const ax = r[2 * q], ay = r[2 * q + 1], bx = r[(2 * q + 2) % r.length], by = r[(2 * q + 3) % r.length];
            for (let cy = Math.floor(Math.min(ay, by)); cy <= Math.floor(Math.max(ay, by)); cy++) for (let cx = Math.floor(Math.min(ax, bx)); cx <= Math.floor(Math.max(ax, bx)); cx++) fn(cy * W + cx, ax, ay, bx, by);
          }
        }
      };
      each((k) => { start[k + 1]++; });
      for (let k = 0; k < W * H; k++) start[k + 1] += start[k];
      const fillAt = start.slice(0, W * H), seg = new Float64Array(start[W * H] * 4);
      each((k, ax, ay, bx, by) => { const o = fillAt[k]++ * 4; seg[o] = ax; seg[o + 1] = ay; seg[o + 2] = bx; seg[o + 3] = by; });
      return { start, seg };
    };
    // a saddle of the mask (two opposite centres its, the other two not): its two off the mask held at the clamp, so the
    // cubic's reach past the square never joins the two across its middle - the strait stays open
    const held = new Uint8Array(W * H);
    for (let y = 0; y + 1 < H; y++) {
      for (let x = 0; x + 1 < W; x++) {
        const i = y * W + x, a = m[i], b = m[i + 1], c = m[i + W + 1], d = m[i + W];
        if (a !== c || b !== d || a === b) continue;
        if (a) { held[i + 1] = 1; held[i + W] = 1; } else { held[i] = 1; held[i + W + 1] = 1; }
      }
    }
    const done = new Uint8Array(TW * TH);
    const F = { f, done, made: 0, whole: false, tile: (/** @type {number} */ tx, /** @type {number} */ ty) => {
      done[ty * TW + tx] = 1; F.made++;
      if (F.made === done.length) F.whole = true;
      const { start, seg } = (index ??= outline());
      for (let y = ty * LAW_TILE; y < Math.min(H, (ty + 1) * LAW_TILE); y++) {
        for (let x = tx * LAW_TILE; x < Math.min(W, (tx + 1) * LAW_TILE); x++) {
          const i = y * W + x;
          if (!near[i] || held[i]) continue;   // past the reach the clamp's; a saddle's held centre the clamp's too
          let d2 = C * C;
          for (let cy = Math.max(0, y - R); cy < Math.min(H, y + R); cy++) {
            for (let cx = Math.max(0, x - R); cx < Math.min(W, x + R); cx++) {
              const k = cy * W + cx;
              for (let n = start[k] * 4, e4 = start[k + 1] * 4; n < e4; n += 4) {
                const ax = seg[n], ay = seg[n + 1], vx = seg[n + 2] - ax, vy = seg[n + 3] - ay, l2 = vx * vx + vy * vy;
                let t = l2 > 0 ? ((x - ax) * vx + (y - ay) * vy) / l2 : 0;
                t = t < 0 ? 0 : t > 1 ? 1 : t;
                const qx = ax + vx * t - x, qy = ay + vy * t - y, e = qx * qx + qy * qy;
                if (e < d2) d2 = e;
              }
            }
          }
          const d = Math.sqrt(d2);
          f[i] = m[i] ? d : -d;
        }
      }
    } };
    return F;
  };
  const TW = Math.ceil(W / LAW_TILE), TH = Math.ceil(H / LAW_TILE);
  /** @type {Array<ReturnType<typeof field>|null>} */
  const F = Array(NO_PROVINCE + 1).fill(null);
  const FS = field((l) => l !== 0);
  // the sea's own: the land's, turned (a line between the sea and a province's land is the coast) - a tile of it the
  // land's tile negated
  const f0 = new Float32Array(W * H);
  for (let i = 0; i < f0.length; i++) f0[i] = -FS.f[i];
  const done0 = new Uint8Array(TW * TH);
  const F0 = { f: f0, done: done0, made: 0, whole: false, tile: (/** @type {number} */ tx, /** @type {number} */ ty) => {
    done0[ty * TW + tx] = 1; F0.made++;
    if (F0.made === done0.length) F0.whole = true;
    if (!FS.done[ty * TW + tx]) FS.tile(tx, ty);
    for (let y = ty * LAW_TILE; y < Math.min(H, (ty + 1) * LAW_TILE); y++) for (let x = tx * LAW_TILE; x < Math.min(W, (tx + 1) * LAW_TILE); x++) f0[y * W + x] = -FS.f[y * W + x];
  } };
  F[0] = F0;
  for (let id = 1; id <= NO_PROVINCE; id++) if (label.includes(id)) F[id] = field((l) => l === id);
  /** @type {Array<Float32Array|null>} */
  const T = F.map((x) => (x ? x.f : null));
  const S = FS.f;
  // each square's label: its four centres (ix, iy) .. (ix + 1, iy + 1) - one, or MIXED
  const uni = new Uint8Array(W * H).fill(MIXED);
  for (let iy = 0; iy + 1 < H; iy++) {
    for (let ix = 0; ix + 1 < W; ix++) {
      const l = label[iy * W + ix];
      if (label[iy * W + ix + 1] === l && label[(iy + 1) * W + ix] === l && label[(iy + 1) * W + ix + 1] === l) uni[iy * W + ix] = l;
    }
  }
  /** Every tile of every field made - the law whole, as an eager build stands it. */
  const materialize = () => { for (const x of [FS, ...F]) if (x) for (let ty = 0; ty < TH; ty++) for (let tx = 0; tx < TW; tx++) if (!x.done[ty * TW + tx]) x.tile(tx, ty); };
  /** How many tiles the law has made, over its fields (AUDIT RELEASE R4-7's count). */
  const tilesMade = () => [FS, ...F].reduce((n, x) => n + (x ? x.made : 0), 0);
  // the squares the map's lines walk (tamrielLines.js): one a picture pixel, mixed where its four centres differ
  const mixedAt = (/** @type {number} */ sx, /** @type {number} */ sy) => uni[(sy + PAD) * W + sx + PAD] === MIXED;
  L = { fine: false, scale: 1, mixedAt, W, H, w, h, label, S, uni, T, TW, FS, F, materialize, tilesMade, fieldOf: (/** @type {number} */ id) => /** @type {Float32Array} */ (T[id]) };
  _laws.set(trace, L);
  return L;
}

/** AUDIT RELEASE R4-7: a law's field read at square (ix, iy) - the tiles under its sixteen centres made first. */
function at(L, F, ix, iy, fx, fy) {
  if (!F.whole) {
    const TW = L.TW;
    for (let ty = Math.floor((iy - 1) / LAW_TILE); ty <= Math.floor((iy + 2) / LAW_TILE); ty++) {
      for (let tx = Math.floor((ix - 1) / LAW_TILE); tx <= Math.floor((ix + 2) / LAW_TILE); tx++) if (!F.done[ty * TW + tx]) F.tile(tx, ty);
    }
  }
  return cubic(F.f, L.W, ix, iy, fx, fy);
}

/** Catmull-Rom's four weights at t of a span (the centres before, at its start, at its end, after). */
const crw = (/** @type {number} */ t, /** @type {number[]} */ w) => {
  const t2 = t * t, t3 = t2 * t;
  w[0] = (-t3 + 2 * t2 - t) / 2; w[1] = (3 * t3 - 5 * t2 + 2) / 2; w[2] = (-3 * t3 + 4 * t2 + t) / 2; w[3] = (t3 - t2) / 2;
};
const WX = [0, 0, 0, 0], WY = [0, 0, 0, 0];
/** A field read at padded centre coordinates in square (ix, iy), (fx, fy) into it: Catmull-Rom's cubic over the sixteen
 *  centres about it - through every centre's own value, a straight run's linear distance kept exactly, and smooth (its
 *  slope continuous) across the squares' edges, so a line is a curve with no corner where it passes from one square
 *  to the next. */
function cubic(f, W, ix, iy, fx, fy) {
  crw(fx, WX); crw(fy, WY);
  let v = 0;
  for (let j = 0; j < 4; j++) {
    const r = (iy - 1 + j) * W + ix - 1;
    v += WY[j] * (WX[0] * f[r] + WX[1] * f[r + 1] + WX[2] * f[r + 2] + WX[3] * f[r + 3]);
  }
  return v;
}

/**
 * THE LABEL AT A PICTURE POINT under the smooth law: 0 the sea (and off the picture), else the province's id (PROVINCE_OF_ID;
 * NO_PROVINCE for land that names none).
 * @param {ReturnType<typeof landLaw>} L @param {number} px @param {number} py
 */
export function landLabelAt(L, px, py) {
  if (L.fine) return L.labelAt(px, py);
  if (!(px >= 0 && py >= 0 && px < L.w && py < L.h)) return 0;
  const x = px - 0.5 + PAD, y = py - 0.5 + PAD, ix = Math.floor(x), iy = Math.floor(y), W = L.W;
  const u = L.uni[iy * W + ix];
  if (u !== MIXED) return u;
  const fx = x - ix, fy = y - iy;
  if (!(at(L, L.FS, ix, iy, fx, fy) > 0)) return 0;
  const i = iy * W + ix, ids = [L.label[i], L.label[i + 1], L.label[i + W], L.label[i + W + 1]];
  let one = 0;
  for (const id of ids) if (id && id !== one) { if (one) { one = -1; break; } one = id; }
  if (one > 0) return one;   // the land of one province alone about it: that one's
  let best = 0, bv = -Infinity;
  for (const id of ids) {
    if (!id || id === best) continue;
    const v = at(L, L.F[id], ix, iy, fx, fy);
    if (v > bv || (v === bv && id < best)) { bv = v; best = id; }
  }
  return best;
}

/** SMOOTH-LAND: is a picture point on the land's side of the smooth coast (whatever province)? The law's own first ask -
 *  the lines' coast crossings are found by it (world/tamriel/tamrielLines.js). @param {ReturnType<typeof landLaw>} L */
export function landSideAt(L, px, py) {
  if (L.fine) return L.landSideAt(px, py);
  if (!(px >= 0 && py >= 0 && px < L.w && py < L.h)) return false;
  const x = px - 0.5 + PAD, y = py - 0.5 + PAD, ix = Math.floor(x), iy = Math.floor(y);
  const u = L.uni[iy * L.W + ix];
  if (u !== MIXED) return u !== 0;
  return at(L, L.FS, ix, iy, x - ix, y - iy) > 0;
}
/** SMOOTH-LAND: does province `p`'s distance stand over province `q`'s at a picture point (the border between them, the
 *  law's own second ask - the lines' border crossings are found by it)? @param {ReturnType<typeof landLaw>} L */
export function provinceLeadAt(L, px, py, p, q) {
  if (L.fine) return L.leadAt(px, py, p, q);
  const x = px - 0.5 + PAD, y = py - 0.5 + PAD, ix = Math.floor(x), iy = Math.floor(y), fx = x - ix, fy = y - iy;
  const vp = at(L, L.F[p], ix, iy, fx, fy), vq = at(L, L.F[q], ix, iy, fx, fy);
  return vp > vq || (vp === vq && p < q);
}

/** SMOOTH-LAND: how far a picture point stands inside the land's smooth coast, picture units - the law's own distance, so
 *  its 0 is the waterline; negative at sea, held to `clamp` either way. The trace's own, or null with none. */
export function coastDepthAt(px, py) {
  if (!_trace) return null;
  const L = landLaw(_trace);
  if (L.fine) return L.coastDepthAt(px, py);
  if (!(px >= 0 && py >= 0 && px < L.w && py < L.h)) return -SMOOTH_LAND.clamp;
  const x = px - 0.5 + PAD, y = py - 0.5 + PAD, ix = Math.floor(x), iy = Math.floor(y);
  return at(L, L.FS, ix, iy, x - ix, y - iy);
}
/** TESA3 (bible/03-World/Arena-Provinces.md): the province a Bay pixel past the Bay stands on - its centre's
 *  provinceKeyAt - or null: the Bay's own pixels (Daggerfall's regions answer there), and the sea. */
export function provinceKeyBeyondBay(px, py) {
  if (inBay(px, py)) return null;
  return provinceKeyAt(...bayToPicture(px + 0.5, py + 0.5));
}
/** Distance from a picture-grid point to the nearest coast, picture units - the trace's field (bilinear) or the
 *  authored edges'. */
export function coastDistanceAt(px, py) {
  if (!_trace) return coastDistance(px, py);
  const { w, h, dist } = _trace;
  const cx = Math.min(w - 1, Math.max(0, px - 0.5)), cy = Math.min(h - 1, Math.max(0, py - 0.5));
  const x0 = Math.floor(cx), y0 = Math.floor(cy), x1 = Math.min(w - 1, x0 + 1), y1 = Math.min(h - 1, y0 + 1);
  const fx = cx - x0, fy = cy - y0;
  const d = /** @type {Float32Array} */ (dist);
  return (d[y0 * w + x0] * (1 - fx) + d[y0 * w + x1] * fx) * (1 - fy) + (d[y1 * w + x0] * (1 - fx) + d[y1 * w + x1] * fx) * fy;
}

