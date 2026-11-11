// @ts-check
// A GROWN TOWN ALONG ITS ROADS, a departure from DFU, whose towns end at their RMB blocks. A grown town's outskirts line
// the roads that leave it: from where each road clears the town's own ground, houses stand along both its sides, each
// fronting the road over its own yard, the road their street, out to a town's size. So a town grows along its roads and
// never round itself, and lays no street of its own to end in a field. Each plot is a pad at its own ground's height
// with its own gate on the road. Deterministic: the settlements' exact sums, products and trigonometry alone.
import { dsin, dcos, datan2, dhypot } from './exactMath.js';
import { ringsOverlap, ringWithin } from './settlementGeometry.js';
import { districtDraw, rectEdge, cellBarred, cm, clampWithin, KEEP_HALF, SETTLEMENT_GENERATOR_VERSION, ringCentroid } from './settlementLayout.js';
import { SETTLEMENT_STYLES } from './settlementStyles.js';
import { TREE_CLEAR, FEATURE_CLEAR, STEP_MAX } from './settlementLimits.js';
import { hull } from './settlementTree.js';

/** The ribbon's measures, metres: the trace's step and its reach across a road, a yard's verge between the road's edge
 *  and its plot, the gap between two plots' pads, a house's set back from its plot's front, how far past the core's edge
 *  a road is first looked for, how far along it a side looks for open ground, how many slots a side may miss after its
 *  first plot before it ends, its plots a side for each band, how far out it is traced, the front yard its own road's
 *  tile steps reach into (2.4 m at most on the Bay's towns), past which a road under a plot bars it, how far a
 *  house's front wall stands past its road's last tile there, and the widest half a road is read at. */
export const RIBBON = Object.freeze({ step: 3, scan: 16, verge: 1.5, padGap: 0.8, set: Object.freeze([1.6, 3.4]), look: 30, clear: 120, misses: 2, perBand: 2, length: 300, frontYard: 3, wallClear: 0.25, halfMost: 9.6 });

/** The pixel's ground, metres a side: no plot within a step of its edge. */
const PIXEL_M = 819.2;
/** @typedef {[number, number]} Pt */
const unit = (/** @type {number[]} */ vector) => { const length = dhypot(vector[0], vector[1]) || 1; return [vector[0] / length, vector[1] / length]; };
const degrees = (/** @type {number} */ rad) => cm((((rad * 180) / Math.PI) % 360 + 360) % 360);
const inPixel = (/** @type {number[]} */ point) => point[0] > RIBBON.step && point[1] > RIBBON.step && point[0] < PIXEL_M - RIBBON.step && point[1] < PIXEL_M - RIBBON.step;

/** The run of road tiles across a point, square to `across`, nearest it: its two ends, metres along `across`; null
 *  where none is within the scan. @param {(e: number, n: number) => boolean} roadAt */
function nearestRun(roadAt, /** @type {number[]} */ at, /** @type {number[]} */ across) {
  /** @type {number[][]} */ const runs = [];
  let from = null;
  for (let offset = -RIBBON.scan; offset <= RIBBON.scan + 1e-9; offset += 0.8) {
    const point = [at[0] + across[0] * offset, at[1] + across[1] * offset], on = inPixel(point) && roadAt(point[0], point[1]);
    if (on && from === null) from = offset;
    if (!on && from !== null) { runs.push([from, offset - 0.8]); from = null; }
  }
  if (from !== null) runs.push([from, RIBBON.scan]);
  return runs.sort((x, y) => Math.abs((x[0] + x[1]) / 2) - Math.abs((y[0] + y[1]) / 2))[0] ?? null;
}
/** A run's half width, metres: half its tiles and a margin, a lane's at least and a tile and a half at most, so a run
 *  read along a town's edge or across a fork is never taken for the road's width. */
const runHalf = (/** @type {number[]} */ run) => Math.min(RIBBON.halfMost, Math.max(3.2, (run[1] - run[0]) / 2 + 0.4));

/**
 * A road's middle line out of a town, from its core's edge along a bearing: each step the middle of the run of the road's
 * tiles across it nearest the line so far; it ends where the road does, leaves the pixel or runs `RIBBON.length` out.
 * Its line's jitter smoothed, each point's half width is its run's read square to the smoothed line.
 * The road as painted (`roadOutAt`) where the env has it, so a way laid on into the town pulls no line off its road.
 * @param {{ roadAt?: (e: number, n: number) => boolean, roadOutAt?: (e: number, n: number) => boolean }} env
 * @param {number[]} centre @param {number[]} half @param {number} bearing radians @returns {{ points: number[][], halves: number[] }}
 */
export function traceRoad(env, centre, half, bearing) {
  const points = [], halves = [], roadAt = env.roadOutAt ?? env.roadAt;
  if (!roadAt) return { points, halves };
  let dir = [dsin(bearing), dcos(bearing)], at = [centre[0] + dir[0] * rectEdge(half, bearing), centre[1] + dir[1] * rectEdge(half, bearing)];
  let missed = 0;
  for (let walked = 0; walked <= RIBBON.length; walked += RIBBON.step) {
    const across = [dir[1], -dir[0]], run = nearestRun(roadAt, at, across);
    if (!run) {
      if (points.length || ++missed * RIBBON.step > RIBBON.look) { if (points.length) break; else return { points, halves }; }
      at = [at[0] + dir[0] * RIBBON.step, at[1] + dir[1] * RIBBON.step];
      continue;
    }
    const mid = (run[0] + run[1]) / 2, middle = [at[0] + across[0] * mid, at[1] + across[1] * mid];
    if (points.length) { const last = points[points.length - 1]; dir = unit([dir[0] + unit([middle[0] - last[0], middle[1] - last[1]])[0], dir[1] + unit([middle[0] - last[0], middle[1] - last[1]])[1]]); }
    points.push(middle);
    halves.push(runHalf(run));
    if (!inPixel(middle)) break;
    at = [middle[0] + dir[0] * RIBBON.step, middle[1] + dir[1] * RIBBON.step];
  }
  // its jitter of a tile's step smoothed out, its ends kept; each half read again square to the smoothed line, where the
  // walk's own scan ran slant across it (round a bend, or along the town's edge where the road leaves it)
  const smooth = points.map((point, i) => (i === 0 || i === points.length - 1 ? point : [(points[i - 1][0] + 2 * point[0] + points[i + 1][0]) / 4, (points[i - 1][1] + 2 * point[1] + points[i + 1][1]) / 4]));
  const widths = smooth.map((point, i) => {
    const before = smooth[Math.max(0, i - 1)], after = smooth[Math.min(smooth.length - 1, i + 1)], tangent = unit([after[0] - before[0], after[1] - before[1]]);
    const run = smooth.length > 1 ? nearestRun(roadAt, point, [tangent[1], -tangent[0]]) : null;
    return run ? runHalf(run) : halves[i];
  });
  return { points: smooth, halves: widths };
}

/** A point along a traced line `distance` metres from its start, the line's way there and its half width. */
function along(line, distance) {
  const { points, halves } = line;
  let walked = 0;
  for (let i = 1; i < points.length; i++) {
    const a = points[i - 1], b = points[i], len = dhypot(b[0] - a[0], b[1] - a[1]);
    if (walked + len >= distance || i === points.length - 1) {
      const share = len > 0 ? Math.min(1, Math.max(0, (distance - walked) / len)) : 0, way = unit([b[0] - a[0], b[1] - a[1]]);
      return { at: [a[0] + (b[0] - a[0]) * share, a[1] + (b[1] - a[1]) * share], way, half: halves[i - 1] + (halves[i] - halves[i - 1]) * share };
    }
    walked += len;
  }
  return null;
}
/** The chord of a traced line between two distances along it: its middle, its way and the road's half width at its
 *  middle, where the plot's gate stands, so a plot's front runs straight along the road its whole frontage and its gate
 *  meets the road; a wider stretch at one end lies in its front yard. */
function chord(line, from, to) {
  const a = along(line, from), b = along(line, to), middle = along(line, (from + to) / 2);
  return a && b && middle ? { at: [(a.at[0] + b.at[0]) / 2, (a.at[1] + b.at[1]) / 2], way: unit([b.at[0] - a.at[0], b.at[1] - a.at[1]]), half: middle.half } : null;
}
const lengthOf = (/** @type {{ points: number[][] }} */ line) => line.points.reduce((sum, point, i) => (i ? sum + dhypot(point[0] - line.points[i - 1][0], point[1] - line.points[i - 1][1]) : 0), 0);

/**
 * A grown town's outskirts along its roads (layoutSettlement's for a core with roads): its core a legacy pad, each
 * road's two sides lined with plots out from where it clears the town's ground. A plot is kept on open ground (no town
 * ground, water, camp or road, in the pixel) over no pad, its fall within the cut; a side ends at its share of plots.
 * @param {import('./settlementLayout.js').SettlementInput} input @param {any} env
 * @param {{ core: any, A: any, st: any, rng: (...ns: number[]) => number, pick: (range: readonly number[], ...ns: number[]) => number, sizeK: number, ws: number, wl: number, plotDepth: number, bands: number }} o
 */
export function layoutRibbon(input, env, { core, A: archetype, st: style, pick, sizeK, ws, wl: lane, plotDepth, bands }) {
  const roads = (input.roads ?? []).map((deg) => (deg * Math.PI) / 180);
  const [midE, midN] = core.centre, [east, north] = core.half;
  const plazaPoly = [[midE - east, midN - north], [midE + east, midN - north], [midE + east, midN + north], [midE - east, midN + north]].map(([e, n]) => /** @type {Pt} */ ([cm(e), cm(n)]));
  /** @type {any[]} */ const cells = [{ id: 'plaza', k: 0, j: -1, a: 0, b: Math.max(east, north), poly: plazaPoly, core: true, natural: core.y, low: core.y, h: core.y, raised: false }];
  // no corner of a plot further off its pad than a terrace step: a yard is one terrace, never a cliff of fill
  const limit = style.terrace, height = (/** @type {Pt} */ point) => env.heightAt(point[0], point[1]);
  // the deepest a road's tiles reach across a house's span, metres past its plot's front, between two depths read a
  // `step` apart; -Infinity where none does
  const roadUnder = (/** @type {{ at: number[], way: number[] }} */ here, /** @type {number[]} */ out, /** @type {number} */ edge, /** @type {number} */ span, /** @type {number[]} */ [from, to], /** @type {number} */ step) => {
    let deepest = -Infinity;
    if (!env.roadAt) return deepest;
    const rows = Math.max(1, Math.ceil((to - from) / step)), cols = Math.max(1, Math.ceil((2 * span) / step));
    for (let row = 0; row <= rows; row++) for (let col = 0; col <= cols; col++) {
      const into = from + ((to - from) * row) / rows, lengthwise = -span + (2 * span * col) / cols, outward = edge + into;
      if (env.roadAt(here.at[0] + here.way[0] * lengthwise + out[0] * outward, here.at[1] + here.way[1] * lengthwise + out[1] * outward)) deepest = Math.max(deepest, into);
    }
    return deepest;
  };
  // a plot's pad meets its road, whose ground the carve keeps: never under the road's edge along its front, nor under
  // any road within a terrain cell of its rim (a bend, a junction), so no road rises over its yard; and within a step
  // of the road straight out from its gate. Null where those roads climb more than a step past it: no flat pad meets them
  const roadTop = (/** @type {{ at: number[], way: number[], half: number }} */ here, /** @type {number[]} */ out, /** @type {number} */ halfFront, /** @type {Pt[]} */ poly, /** @type {number} */ natural) => {
    const edgeAt = (/** @type {number} */ lengthwise) => height([here.at[0] + here.way[0] * lengthwise + out[0] * here.half, here.at[1] + here.way[1] * lengthwise + out[1] * here.half]);
    const beside = roadBeside(poly), gate = edgeAt(0), highest = Math.max(edgeAt(-halfFront), gate, edgeAt(halfFront), ...beside.heights);
    return highest > gate + STEP_MAX ? null : { gate, top: Math.min(gate + STEP_MAX, Math.max(natural, highest)), corner: beside.corner };
  };
  // the road's ground round a plot, out to a terrain cell past its rim, a step and a half apart; and whether a road
  // runs beside its sides or back past its front yard, a plot on a corner where another road meets
  const roadBeside = (/** @type {Pt[]} */ poly) => {
    const heights = [], centre = ringCentroid(poly), [front, frontEnd] = poly, frontLength = dhypot(frontEnd[0] - front[0], frontEnd[1] - front[1]) || 1;
    let corner = false;
    if (!env.roadAt) return { heights, corner };
    for (const [i, from] of poly.entries()) {
      const to = poly[(i + 1) % poly.length], length = dhypot(to[0] - from[0], to[1] - from[1]), steps = Math.max(1, Math.ceil(length / 1.5));
      const away = unit([to[1] - from[1], -(to[0] - from[0])]), outward = away[0] * (from[0] - centre[0]) + away[1] * (from[1] - centre[1]) > 0 ? away : [-away[0], -away[1]];
      for (let step = 0; step <= steps; step++) {
        const base = [from[0] + ((to[0] - from[0]) * step) / steps, from[1] + ((to[1] - from[1]) * step) / steps];
        const pastFront = Math.abs((frontEnd[0] - front[0]) * (base[1] - front[1]) - (frontEnd[1] - front[1]) * (base[0] - front[0])) / frontLength > RIBBON.frontYard;
        for (const offset of [0.75, 2.25, 3.75, 5.25]) {
          const point = /** @type {Pt} */ ([base[0] + outward[0] * offset, base[1] + outward[1] * offset]);
          if (!env.roadAt(point[0], point[1])) continue;
          heights.push(height(point));
          corner ||= i > 0 && pastFront;
        }
      }
    }
    return { heights, corner };
  };
  // a bar under any point of a plot's rim, a step and a half apart: the cells' sweep reads its inside alone
  const rimBarred = (/** @type {Pt[]} */ poly) => !!env.blockedAt && poly.some((from, i) => {
    const to = poly[(i + 1) % poly.length], steps = Math.max(1, Math.ceil(dhypot(to[0] - from[0], to[1] - from[1]) / 1.5));
    for (let k = 0; k <= steps; k++) if (env.blockedAt(from[0] + ((to[0] - from[0]) * k) / steps, from[1] + ((to[1] - from[1]) * k) / steps)) return true;
    return false;
  });
  // a road under a plot's back corners or middle, or anywhere on its face past its front yard, a step and a half apart:
  // the corners and middle alone miss a second road crossing between them. Its front corners stand in its front yard,
  // where its own road's tile steps reach and its house stands back past them
  const roadIn = (/** @type {Pt[]} */ poly) => {
    if (!env.roadAt) return false;
    if ([poly[2], poly[3], ringCentroid(poly)].some((point) => env.roadAt?.(point[0], point[1]))) return true;
    const [front, frontEnd, backEnd, back] = poly, deep = dhypot(back[0] - front[0], back[1] - front[1]), along = Math.max(1, Math.ceil(dhypot(frontEnd[0] - front[0], frontEnd[1] - front[1]) / 1.5)), across = Math.max(1, Math.ceil(deep / 1.5));
    for (let step = 0; step <= along; step++) for (let row = 0; row <= across; row++) {
      if ((row / across) * deep < RIBBON.frontYard) continue;
      const lengthwise = step / along, outward = row / across, nearE = front[0] + (frontEnd[0] - front[0]) * lengthwise, nearN = front[1] + (frontEnd[1] - front[1]) * lengthwise;
      const farE = back[0] + (backEnd[0] - back[0]) * lengthwise, farN = back[1] + (backEnd[1] - back[1]) * lengthwise;
      if (env.roadAt(nearE + (farE - nearE) * outward, nearN + (farN - nearN) * outward)) return true;
    }
    return false;
  };
  let made = 0;
  roads.forEach((bearing, j) => {
    const line = traceRoad(env, core.centre, core.half, bearing), total = lengthOf(line);
    if (line.points.length < 2) return;
    const draw = districtDraw(input)(j);
    for (const side of [1, -1]) {
      // its plots in slots along the road, each slot's front its own draw, so a slot a barrier drops renames none after it
      const want = Math.max(1, Math.round(bands * RIBBON.perBand * sizeK - draw(31, side) * 2));
      for (let slot = 0, walked = 0, kept = 0, missed = 0; kept < want; slot++) {
        const house = plotFromHouse(style, draw, slot + 1, side, pick(style.frontage, 8, j, side, slot)), { front } = house, here = chord(line, walked, walked + front);
        if (walked + front > total || !here) break;
        walked += front;
        const out = [here.way[1] * side, -here.way[0] * side], edge = here.half + RIBBON.verge, halfFront = front / 2 - RIBBON.padGap / 2;
        const corner = (/** @type {number} */ lengthwise, /** @type {number} */ outward) => /** @type {Pt} */ ([cm(here.at[0] + here.way[0] * lengthwise + out[0] * outward), cm(here.at[1] + here.way[1] * lengthwise + out[1] * outward)]);
        // its house set back past its own road's tiles in its front yard, so no wall stands on them, and its plot deeper by it;
        // read out to the face check's first row past the yard, so a road reaching past the yard bars the plot
        const span = halfFront - 0.05 - sideGap(style), deepestRoad = roadUnder(here, out, edge, span + RIBBON.wallClear, [0, RIBBON.frontYard + 1.5], RIBBON.wallClear);
        const set = Math.max(house.set, deepestRoad + RIBBON.wallClear + 0.05), depth = set + house.deep + house.behind + 0.05;
        const poly = side > 0 ? [corner(-halfFront, edge), corner(halfFront, edge), corner(halfFront, edge + depth), corner(-halfFront, edge + depth)] : [corner(halfFront, edge), corner(-halfFront, edge), corner(-halfFront, edge + depth), corner(halfFront, edge + depth)];
        made++;
        const heights = [...poly, ringCentroid(poly)].map(height), dry = poly.every((point) => !env.waterAt?.(point[0], point[1]));
        const natural = heights.reduce((sum, value) => sum + value, 0) / heights.length, top = roadTop(here, out, halfFront, poly, natural);
        const open = top !== null && deepestRoad <= RIBBON.frontYard && poly.every(inPixel) && dry && !cellBarred(poly, env, input.bounds) && !rimBarred(poly) && !roadIn(poly) && heights.every((value) => Math.abs(value - top.top) <= limit) && !cells.some((cell) => ringsOverlap(poly, cell.poly));
        if (!open) {
          if (kept ? ++missed > RIBBON.misses : walked > RIBBON.clear) break;
          continue;
        }
        cells.push({ id: `r${j}${side > 0 ? 'e' : 'w'}${slot}`, k: slot + 1, j, a: edge, b: edge + depth, poly, natural, low: Math.min(...heights), h: top.top, raised: false, road: [cm(bearing)],
          frame: { side, at: here.at.map(cm), way: here.way, out, front: cm(front), edge: cm(edge), depth: cm(depth), ground: cm(top.gate), set: cm(set), house: cm(house.deep), ...(top.corner ? { corner: true } : {}) } });
        kept++;
        missed = 0;
      }
    }
  });
  const datum = cm(core.y);
  const pads = cells.map((cell) => ({ id: cell.id, poly: cell.poly, y: cm(cell.h - datum), rim: Math.abs(cell.h - cell.natural) > 1 ? 'wall' : 'grade', base: 'cut', ...(cell.core ? { legacy: true } : {}) }));
  return {
    version: SETTLEMENT_GENERATOR_VERSION, layout: 'ribbon', c: core.centre, shore: null, ring: false, inner: 0, uStart: 0, uSpan: 0, vOut: 0,
    edges: [], radii: [], reachOf: [], grids: [], gateSectors: [], gateBand: 1, islands: false, gap: 0, ws, wl: lane, plotDepth, bands, sectors: roads.length,
    size: 0, keepHalf: KEEP_HALF, made, keptCount: cells.length - 1, datum, pads, links: [], walls: [], towers: [], docks: [], core: { centre: core.centre, half: core.half },
    cells: cells.map((cell) => ({ ...(cell.road ? { road: cell.road } : {}), id: cell.id, k: cell.k, j: cell.j, a: cell.a, b: cell.b, poly: cell.poly, natural: cell.natural, low: cell.low, h: cell.h, raised: false, ...(cell.core ? { core: true } : { frame: cell.frame }) })),
    archetype: archetype.frame,
  };
}

/**
 * Stages D to F of a ribbon: on each plot's pad its plot, a house set back from the road with its door to it - or, too
 * small or left open, a garden - and its gate on the road; a district a road; the outline round every pad.
 * @param {import('./settlementLayout.js').SettlementInput} input @param {any} layout @param {{ density: number, openShare: number }} options
 */
export function dressRibbon(input, layout, { openShare }) {
  const style = SETTLEMENT_STYLES[input.style], drawOf = districtDraw(input);
  const plots = [], features = [], proposed = [], districts = [], gates = [];
  // a house's prestige its own slot's and its town's, never what other plots stood: its town's planned slots a side
  const cells = layout.cells.filter((cell) => !cell.core), slots = Math.max(1, layout.bands * RIBBON.perBand);
  for (const cell of cells) {
    const { side, edge } = cell.frame, draw = drawOf(cell.j), measures = ribbonPlot(cell, style, draw), { point, plot, deep, w, wall, footprint } = measures;
    const id = `${cell.id}.p0`, choose = (/** @type {readonly number[]} */ range, /** @type {number[]} */ ...salt) => range[0] + (range[1] - range[0]) * draw(...salt);
    plots.push({ id, pad: cell.id, poly: plot, district: `d${cell.j}` });
    gates.push({ id: `gate-${cell.id}`, pad: cell.id, at: point(0, edge + 0.4), y: cm(cell.frame.ground - layout.datum) });   // the road's ground it meets
    if (!standsHouse(cell, measures, draw, openShare)) {
      features.push({ id: `g${id}`, kind: 'garden', pad: cell.id, at: ringCentroid(plot) });
      continue;
    }
    const door = point(0, wall), facing = degrees(datan2(-cell.frame.out[0], -cell.frame.out[1]));   // toward its road
    // the first plot by the core and one on a corner where another road meets stand larger and taller (House2, a storey)
    const prestige = (cell.k === 1 || cell.frame.corner ? 0.85 : Math.max(0, 1 - (cell.k - 1) / slots) * 0.6) + draw(11, cell.k, side) * 0.1;
    proposed.push({ id, c: cell, fp: footprint, door, facing, prestige, area: 2 * w * deep, tall: choose(style.storeys, 12, cell.k, side) });
  }
  const roads = [...new Set(cells.map((cell) => cell.j))];
  for (const j of roads) {
    const poly = hull(cells.filter((cell) => cell.j === j).flatMap((cell) => cell.poly));
    if (poly.length >= 3) districts.push({ id: `d${j}`, purpose: j === roads[0] ? 'market' : 'residential', poly });
  }
  return { streets: [], plots, features, proposed, districts, gates, footprint: hull(layout.pads.flatMap((pad) => pad.poly)), centre: null };
}

/** The least a house stands wide or deep, metres: a plot that holds no such house is a garden. */
const HOUSE_LEAST = 5;
/** How far a house's walls keep in from its plot's sides: half its style's gap, and never on the pads' own gap. */
const sideGap = (/** @type {any} */ style) => Math.max(style.gap / 2, RIBBON.padGap / 2 + 0.3);
/** Whether a plot's draw stands a yard tree behind its house: about half of them. */
const treeDrawn = (/** @type {(...salt: number[]) => number} */ draw, /** @type {number} */ k, /** @type {number} */ side) => draw(13, k, side) < 0.55;

/**
 * A ribbon plot sized from the house it stands, so a style's narrow, shallow houses still fit their plots: its frontage
 * at least the least house and the gaps either side; its depth the house's set back, its style's depth and behind it
 * the style's reserve, or room for a yard tree where one is drawn. Its draws are its road's, by slot and side.
 * @param {any} style @param {(...salt: number[]) => number} draw @param {number} k its slot, from 1 @param {number} side
 * @param {number} frontage its drawn frontage, metres
 */
function plotFromHouse(style, draw, k, side, frontage) {
  const choose = (/** @type {readonly number[]} */ range, /** @type {number[]} */ ...salt) => range[0] + (range[1] - range[0]) * draw(...salt);
  // the house's width is the frontage less the pads' gap, the plot's inset and both side gaps; a centimetre spare
  const front = Math.max(frontage, HOUSE_LEAST + RIBBON.padGap + 0.1 + 2 * sideGap(style) + 0.01);
  const set = choose(RIBBON.set, 16, k, side), deep = choose(style.depth, 10, k, side);
  const behind = Math.max(1, style.back * 0.75, treeDrawn(draw, k, side) ? 2 * (TREE_CLEAR + FEATURE_CLEAR) : 0);
  return { front, set, deep, behind };
}

/** A ribbon plot's measures, from its frame: its points' law, its plot, the house's set back, depth, half width, its front
 *  and back walls (across the plot, metres from the road's middle) and its footprint. */
function ribbonPlot(cell, style, draw) {
  const { side, at, way, out, front, edge, depth, set } = cell.frame;
  const point = (/** @type {number} */ lengthwise, /** @type {number} */ outward) => /** @type {Pt} */ ([cm(at[0] + way[0] * lengthwise + out[0] * outward), cm(at[1] + way[1] * lengthwise + out[1] * outward)]);
  const halfFront = front / 2 - RIBBON.padGap / 2 - 0.05, near = edge + 0.05, far = edge + depth - 0.05;
  const plot = side > 0 ? [point(-halfFront, near), point(halfFront, near), point(halfFront, far), point(-halfFront, far)] : [point(halfFront, near), point(-halfFront, near), point(-halfFront, far), point(halfFront, far)];
  const deep = Math.min(depth - set - 0.05, cell.frame.house), w = halfFront - sideGap(style), wall = edge + set, back = wall + deep;
  const footprint = side > 0 ? [point(-w, wall), point(w, wall), point(w, back), point(-w, back)] : [point(w, wall), point(-w, wall), point(-w, back), point(w, back)];
  return { point, plot, set, deep, w, halfFront, wall, back, footprint };
}

/** Whether a ribbon plot stands its house: one big enough, within its plot, and not left open by its draw.
 *  @param {any} cell @param {ReturnType<typeof ribbonPlot>} measures @param {(...salt: number[]) => number} draw @param {number} openShare */
const standsHouse = (cell, { plot, deep, w, footprint }, draw, openShare) => 2 * w >= HOUSE_LEAST && deep >= HOUSE_LEAST && draw(17, cell.k, cell.frame.side) >= openShare && ringWithin(footprint, plot);

/** A ribbon's yard trees: behind about half its houses, in the middle of the ground behind the house. @param {any} input
 *  @param {any} layout */
export function ribbonYardTrees(input, layout) {
  const style = SETTLEMENT_STYLES[input.style], drawOf = districtDraw(input), out = [], openShare = clampWithin(input.params?.open ?? 0.08, 0, 0.9);
  for (const cell of layout.cells) {
    if (cell.core || !cell.frame) continue;
    const draw = drawOf(cell.j), { side, edge, depth } = cell.frame, measures = ribbonPlot(cell, style, draw), { point, back, halfFront } = measures, yard = edge + depth - back;
    if (!treeDrawn(draw, cell.k, side) || yard < 2 * (TREE_CLEAR + FEATURE_CLEAR) || halfFront < 3 || !standsHouse(cell, measures, draw, openShare)) continue;
    out.push({ id: `t${cell.id}.0`, pad: cell.id, at: point((draw(14, cell.k, side) - 0.5) * (halfFront - 2), back + yard / 2) });
  }
  return out;
}
