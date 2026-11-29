// @ts-check
// The land past the Bay as the player's own trace draws it: the coast and the province borders (the land's smooth law's
// lines, tamrielLines.js), each province's name at its clearest point, a chain cut to the outside of the Bay's map,
// and an authored city stood on its own province's land. The held map's ink (tamrielInk.js) and the staff's map both
// draw from here; it imports only the light land modules, so a small page can take it whole.
import { BAY_W, BAY_H } from '../world/tamriel/tamrielFrame.js';
import { tamrielTrace, provinceKeyAt, PROVINCE_OF_ID } from '../world/tamriel/tamrielLand.js';
import { lawLines, linkSteps, segKey } from '../world/tamriel/tamrielLines.js';
import { simplifyChain, labelPoint } from './ink/mapLines.js';

/** @typedef {{ x: number, y: number }} Pt */

/** The Bay's rectangle in the sheet's coordinates. */
const BAY_RECT = Object.freeze({ x0: 0, y0: 0, x1: BAY_W, y1: BAY_H });

/** Where a segment a-b crosses the rectangle's boundary, as the parameter t along a-b (0..1) - the first crossing
 *  from a; or null when it never does. Liang-Barsky's clip, kept to the entry/exit parameters. */
function rectCrossings(a, b, r) {
  const dx = b.x - a.x, dy = b.y - a.y;
  let t0 = 0, t1 = 1;
  const edges = [[-dx, a.x - r.x0], [dx, r.x1 - a.x], [-dy, a.y - r.y0], [dy, r.y1 - a.y]];
  for (const [p, q] of edges) {
    if (p === 0) { if (q < 0) return null; continue; }
    const t = q / p;
    if (p < 0) { if (t > t1) return null; if (t > t0) t0 = t; } else { if (t < t0) return null; if (t < t1) t1 = t; }
  }
  return [t0, t1];
}
/** The point a fraction `t` of the way from a to b. @param {Pt} a @param {Pt} b @param {number} t */
export const lerpPt = (a, b, t) => ({ x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t });
const insideRect = (p, r) => p.x > r.x0 && p.x < r.x1 && p.y > r.y0 && p.y < r.y1;

/**
 * A chain cut to the OUTSIDE of a rectangle: the runs that lie outside it, each ending exactly on its edge where
 * it went in. A closed chain (first point repeated last) whose first point is inside is rotated first so no run
 * wraps; one whose first point is outside has its wrapping run joined.
 * @param {Pt[]} chain @param {{x0:number,y0:number,x1:number,y1:number}} r
 * @returns {Pt[][]}
 */
export function clipOutsideRect(chain, r = BAY_RECT) {
  if (chain.length < 2) return chain.length && !insideRect(chain[0], r) ? [chain.slice()] : [];
  const closed = chain[0].x === chain[chain.length - 1].x && chain[0].y === chain[chain.length - 1].y;
  let pts0 = chain;
  if (closed) {
    const open = chain.slice(0, -1);
    let k = open.findIndex((p) => insideRect(p, r));
    if (k < 0) k = 0;
    pts0 = [...open.slice(k), ...open.slice(0, k), open[k]];
  }
  /** @type {Pt[][]} */
  const out = [];
  /** @type {Pt[]} */
  let run = [];
  const flush = () => { if (run.length > 1) out.push(run); run = []; };
  let prevIn = insideRect(pts0[0], r);
  if (!prevIn) run.push(pts0[0]);
  for (let i = 1; i < pts0.length; i++) {
    const a = pts0[i - 1], b = pts0[i];
    const nowIn = insideRect(b, r);
    const cross = rectCrossings(a, b, r);
    if (!prevIn && !nowIn) {
      // both outside: the segment may still pass through the box (a corner clip)
      if (cross && cross[0] > 0 && cross[1] < 1 && cross[0] < cross[1]) {
        run.push(lerpPt(a, b, cross[0])); flush(); run.push(lerpPt(a, b, cross[1]));
      }
      run.push(b);
    } else if (!prevIn && nowIn) {
      run.push(lerpPt(a, b, cross ? cross[0] : 0)); flush();
    } else if (prevIn && !nowIn) {
      run.push(lerpPt(a, b, cross ? cross[1] : 1), b);
    }
    prevIn = nowIn;
  }
  flush();
  // a closed chain that never touched the box is still one closed chain
  if (closed && out.length === 1 && !insideRect(pts0[0], r) && out[0].length === pts0.length) return [out[0]];
  // a closed chain whose first point was outside: the last run and the first are one run
  if (closed && out.length > 1 && !insideRect(pts0[0], r)) {
    const first = out[0], last = out[out.length - 1];
    if (last[last.length - 1].x === pts0[pts0.length - 1].x && last[last.length - 1].y === pts0[pts0.length - 1].y) {
      out.pop(); out[0] = [...last, ...first.slice(1)];
    }
  }
  return out;
}

/** A clipped chain without the runs that lie ALONG the rectangle's edge - where the picture's own coast
 *  happens to fall on the Bay's frame (the trace's land just outside it, the picture's sea just inside), the line is
 *  the frame's, not a shore's, and the Bay's own data says what is inside. The chain is cut there; a piece of one
 *  point is dropped. */
/** How far (map pixels) off the frame a run still lies along it. The smooth law's lines cross between two pixel
 *  centres, so the frame's own line lies up to half a pixel off the edge, never on it. */
export const EDGE_RUN_PX = 0.5;
/** @param {Pt[]} chain @param {{x0:number,y0:number,x1:number,y1:number}} [r] */
export function dropEdgeRuns(chain, r = BAY_RECT) {
  const near = (u, v, edge) => Math.abs(u - edge) <= EDGE_RUN_PX && Math.abs(v - edge) <= EDGE_RUN_PX;
  const onEdge = (a, b) => near(a.x, b.x, r.x0) || near(a.x, b.x, r.x1) || near(a.y, b.y, r.y0) || near(a.y, b.y, r.y1);
  const out = [];
  let run = [chain[0]];
  for (let i = 1; i < chain.length; i++) {
    if (onEdge(chain[i - 1], chain[i])) { if (run.length > 1) out.push(run); run = [chain[i]]; } else run.push(chain[i]);
  }
  if (run.length > 1) out.push(run);
  return out;
}

/** How far (picture pixels) an authored city is moved to stand on its own province's traced land. Past it the city
 *  is left off the sheet: a town the picture puts in the sea is not drawn in the sea. */
export const CITY_SNAP_PX = 10;

/** How far (map pixels) the ink's own lines are thinned - a quarter of a pixel, so a line stands on the law. */
export const INK_THIN = 0.25;

/** An authored city on the traced land of its own province - where it stands, or the nearest such pixel
 *  within CITY_SNAP_PX, or null (left off). On the authored shape every city already stands in its province. */
export function placeCity(city) {
  const [x, y] = city.at;
  if (provinceKeyAt(x, y) === city.province) return [x, y];
  if (!tamrielTrace()) return null;
  let best = null, bd = CITY_SNAP_PX + 1e-9;
  for (let dy = -CITY_SNAP_PX; dy <= CITY_SNAP_PX; dy++) {
    for (let dx = -CITY_SNAP_PX; dx <= CITY_SNAP_PX; dx++) {
      const d = Math.hypot(dx, dy);
      if (d >= bd) continue;
      if (provinceKeyAt(Math.floor(x) + dx + 0.5, Math.floor(y) + dy + 0.5) === city.province) { bd = d; best = [Math.floor(x) + dx + 0.5, Math.floor(y) + dy + 0.5]; }
    }
  }
  return best;
}

/**
 * The trace's lines as steps, the same chains walked whole or a slice of idle time at a time: the law's walk, the
 * coast's and the borders' pieces linked and thinned by INK_THIN, and each province's name at its land's clearest
 * point. `zoneSteps` (the held map's ink hands it in) walks Cyrodiil's own line, whose pieces replace the province's.
 * @param {{ w: number, h: number, land: Uint8Array, province: Uint8Array }} trace
 * @param {(() => Generator<undefined, { keys: Set<string>, coast: Pt[][], borders: Pt[][] }, unknown>)|null} [zoneSteps]
 * @returns {Generator<undefined, { coast: Pt[][], borders: Pt[][], labels: Array<{ key: string, px: number, py: number }> }, unknown>}
 */
export function* tracedLineSteps(trace, zoneSteps = null) {
  const { w, h, land, province } = trace;
  const lines = lawLines(trace);
  yield* lines.steps();
  const zone = zoneSteps ? yield* zoneSteps() : null;
  const { segs } = lines.all();
  /** @param {'coast'|'border'} kind */
  const own = function* (kind) {
    const chains = yield* linkSteps(segs.filter((s) => s.kind === kind && !zone?.keys.has(segKey(s))), lines.points);
    const out = [];
    for (const c of chains) { out.push(simplifyChain(c, INK_THIN)); if (c.length > 256) yield; }
    return out;
  };
  const coast = yield* own('coast'), borders = yield* own('border');
  const labels = [];
  for (const [id, pkey] of Object.entries(PROVINCE_OF_ID)) {
    const mask = new Uint8Array(w * h);
    let n = 0;
    for (let i = 0; i < mask.length; i++) if (land[i] && province[i] === Number(id)) { mask[i] = 1; n++; }
    if (!n) continue;
    const [lx, ly] = labelPoint(mask, w, h);
    labels.push({ key: pkey, px: lx, py: ly });
    yield;
  }
  return { coast: zone ? coast.concat(zone.coast) : coast, borders: zone ? borders.concat(zone.borders) : borders, labels };
}
