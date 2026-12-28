// @ts-check
// The land past the Bay in a view: its waters, its roads and tracks, their bridges and the places' marks, under the
// Bay's own pens and bands. The one painter of them, run on the page or on a map worker (mapInkWorker.js) off that
// thread's own road tiles and waters; the places are handed in, for the law of what a mark shows is the page's.
import { DIR, DIR_DELTA } from '../../world/road/roadNetwork.js';
import { arenaRoadTiles, arenaRoadTileBytes, roadTileByte, roadTileKey, ROAD_TILE } from '../../world/arenaRoads.js';
import { watersInk } from '../../world/tamriel/watersInk.js';
import { bridgesOf, inkBridgeLaw } from '../../world/road/roadBridges.js';
import { pathChains, simplifyChain } from './mapLines.js';
import { PEN, PATH_KINDS, pathPen, penOf, penSolid, strokePaths, toPaper, paintGlyph, zoomBand } from './pen.js';
import { stampSquare, coveragePixels, clearCoverage, penRgb } from '../inkRaster.js';

/** @typedef {import('./pen.js').Point} Point */
/** @typedef {import('./pen.js').View} View */
/** @typedef {{ roads: Point[][], tracks: Point[][] }} RoadChains */
/** @typedef {{ kind: string, x: number, y: number }} PlaceMark a place's glyph and its pixel's centre */
/** @typedef {import('../../world/arenaRoads.js').RoadTileBytes} RoadTileBytes */

/** How many road tiles' walked chains are kept: three times what a mid view reads. */
export const ROAD_INK_KEPT = 512;
/** How many road tiles' dots are kept: past the whole continent's, so the view that holds it all walks it once. */
export const ROAD_KEPT_TILES = 2048;
/** How many road tiles' runs are kept: dearer than the dots (two points a step), and read at the far band alone. */
export const ROAD_RUNS_KEPT = 768;

/**
 * Values made off a road tile, each kept while the install that last moved the tile stands, the one read longest ago
 * let go first past `cap`.
 * @param {number} cap
 */
function createTileKeep(cap) {
  /** @type {Map<number, { stamp: number, value: any }>} */
  const kept = new Map();
  return {
    get size() {
      return kept.size;
    },
    clear: () => kept.clear(),
    /** The tile's value, made again where its stamp moved. */
    read(/** @type {number} */ tile, /** @type {number} */ stamp, /** @type {() => any} */ make) {
      const had = kept.get(tile);
      kept.delete(tile);
      const entry = had?.stamp === stamp ? had : { stamp, value: make() };
      kept.set(tile, entry);
      while (kept.size > cap) kept.delete(/** @type {number} */ (kept.keys().next().value));
      return entry.value;
    },
  };
}
const _roadInk = createTileKeep(ROAD_INK_KEPT);
const _roadRuns = createTileKeep(ROAD_RUNS_KEPT);
const _roadDots = createTileKeep(ROAD_KEPT_TILES);

/** How many road tiles past a view its paint reads at the most: a run reaches a tile over the view's edge, and reads the
 *  pixels a step past its own tile. */
export const ROAD_READ_RIM = 2;

/** What the roads' ink keeps let go: the window shut. It is walked again off the installed tiles at the next open. */
export function releasePastBayInk() {
  _roadInk.clear();
  _roadRuns.clear();
  _roadDots.clear();
}
/** How many road tiles are kept now, each kind of value. */
export const roadKeptCounts = () => ({ steps: _roadRuns.size, dots: _roadDots.size, ink: _roadInk.size });

/** @type {Readonly<{ roads: readonly Point[][], tracks: readonly Point[][] }>} */
const NO_CHAINS = Object.freeze({ roads: Object.freeze([]), tracks: Object.freeze([]) });
const NO_DOTS = Object.freeze({ roads: new Float32Array(0), tracks: new Float32Array(0) });
/** The tile a coordinate is in, along either axis. @param {number} v */
const tileOf = (v) => Math.floor(v / ROAD_TILE);

/** How many road pixels the painters have walked: a step of the sliced paint counts a cold tile's walk as its work. */
let _walked = 0;
/** @param {RoadTileBytes} bytes */
function countWalked({ roads, tracks }) {
  for (let i = 0; i < roads.length; i++) if (roads[i] || tracks[i]) _walked++;
}

/**
 * A road tile's chains, walked and softened as the Bay's roads are. Its mask has a pixel's margin round it: the walk
 * takes a pixel's last step over the tile's edge into it, so the tiles either side both draw that step and meet.
 * @param {RoadTileBytes} bytes @param {number} tx @param {number} ty
 * @returns {RoadChains}
 */
function walkTile(bytes, tx, ty) {
  const side = ROAD_TILE + 2,
    ox = tx * ROAD_TILE - 1,
    oy = ty * ROAD_TILE - 1;
  const chainsOf = (/** @type {'roads' | 'tracks'} */ kind) => {
    const mask = new Uint8Array(side * side);
    for (let row = 0; row < ROAD_TILE; row++)
      mask.set(bytes[kind].subarray(row * ROAD_TILE, (row + 1) * ROAD_TILE), (row + 1) * side + 1);
    return pathChains(mask, side, side).map((chain) => chain.map(({ x, y }) => ({ x: x + ox, y: y + oy })));
  };
  return { roads: chainsOf('roads'), tracks: chainsOf('tracks') };
}
/**
 * The installed roads' chains on one tile, kept: a region landing walks again the tiles it reaches and no others.
 * @param {number} tx @param {number} ty @returns {RoadChains}
 */
export function arenaRoadInkAt(tx, ty) {
  const bytes = arenaRoadTileBytes(tx, ty);
  if (!bytes) return /** @type {any} */ (NO_CHAINS);
  const tile = roadTileKey(tx, ty);
  return _roadInk.read(tile, arenaRoadTiles().get(tile) ?? 0, () => walkTile(bytes, tx, ty));
}
/**
 * What `read` answers of every tile a rectangle of map pixels reaches and one tile round it, as one: a chain's last
 * step reaches over its tile's edge.
 * @param {(tx: number, ty: number) => RoadChains} read
 * @param {number} x0 @param {number} y0 @param {number} x1 @param {number} y1
 * @returns {RoadChains}
 */
function gatherTiles(read, x0, y0, x1, y1) {
  /** @type {RoadChains} */
  const out = { roads: [], tracks: [] };
  for (let ty = tileOf(y0) - 1; ty <= tileOf(y1) + 1; ty++) {
    for (let tx = tileOf(x0) - 1; tx <= tileOf(x1) + 1; tx++) {
      const chains = read(tx, ty);
      for (const chain of chains.roads) out.roads.push(chain);
      for (const chain of chains.tracks) out.tracks.push(chain);
    }
  }
  return out;
}
/**
 * The walked chains a rectangle of map pixels reaches.
 * @param {number} x0 @param {number} y0 @param {number} x1 @param {number} y1
 */
export const arenaRoadsIn = (x0, y0, x1, y1) => gatherTiles(arenaRoadInkAt, x0, y0, x1, y1);

/** The steps drawn from the end they leave: each step's bit stands on both its ends. @type {Set<number>} */
const FORWARD = new Set([DIR.E, DIR.SE, DIR.S, DIR.SW]);
const OPPOSITE_BIT = new Map(DIR_DELTA.map(([bit], k) => [bit, DIR_DELTA[(k + 4) % 8][0]]));
/**
 * A road tile's steps as two-point chains from a pixel's centre, a straight run of them one chain: the far view's
 * paint, where a walked chain and its pixels' own run are the same stroke. Each step is drawn from the end it leaves
 * east or south of, or from the one end that holds it (a gate's step into its city). A run is cut where it leaves its
 * tile, so a view that reads its tiles and their one-tile rim strokes every step that crosses it.
 * @param {RoadTileBytes} bytes @param {number} tx @param {number} ty
 * @returns {RoadChains}
 */
function walkRuns(bytes, tx, ty) {
  countWalked(bytes);
  /** @type {RoadChains} */
  const out = { roads: [], tracks: [] };
  const isHome = (/** @type {number} */ x, /** @type {number} */ y) => tileOf(x) === tx && tileOf(y) === ty;
  for (const kind of PATH_KINDS) {
    const leaves = (/** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ bit) =>
      (roadTileByte(kind, x, y) & bit) !== 0;
    bytes[kind].forEach((bits, i) => {
      if (!bits) return;
      const x = tx * ROAD_TILE + (i % ROAD_TILE),
        y = ty * ROAD_TILE + tileOf(i);
      for (const [bit, dx, dy] of DIR_DELTA) {
        if (!(bits & bit)) continue;
        const isForward = FORWARD.has(bit);
        // the step's other end draws it, or the pixel this run starts from does
        if (!isForward && leaves(x + dx, y + dy, /** @type {number} */ (OPPOSITE_BIT.get(bit)))) continue;
        if (isForward && isHome(x - dx, y - dy) && leaves(x - dx, y - dy, bit)) continue;
        let steps = 1;
        while (isForward && isHome(x + steps * dx, y + steps * dy) && leaves(x + steps * dx, y + steps * dy, bit))
          steps++;
        out[kind].push([
          { x: x + 0.5, y: y + 0.5 },
          { x: x + steps * dx + 0.5, y: y + steps * dy + 0.5 },
        ]);
      }
    });
  }
  return out;
}
/** @param {number} tx @param {number} ty @returns {RoadChains} */
function tileRuns(tx, ty) {
  const bytes = arenaRoadTileBytes(tx, ty);
  if (!bytes) return /** @type {any} */ (NO_CHAINS);
  // a run reads the pixels round its tile, so it stands while its neighbours do too
  const stamps = arenaRoadTiles();
  let stamp = 0;
  for (let dy = -1; dy <= 1; dy++)
    for (let dx = -1; dx <= 1; dx++) stamp = Math.max(stamp, stamps.get(roadTileKey(tx + dx, ty + dy)) ?? 0);
  return _roadRuns.read(roadTileKey(tx, ty), stamp, () => walkRuns(bytes, tx, ty));
}
/**
 * The runs of steps a rectangle of map pixels reaches.
 * @param {number} x0 @param {number} y0 @param {number} x1 @param {number} y1
 */
export const arenaRoadSteps = (x0, y0, x1, y1) => gatherTiles(tileRuns, x0, y0, x1, y1);

/**
 * A road tile's pixels of each kind, as centres (x, y, x, y, ...).
 * @param {number} tx @param {number} ty @returns {{ roads: Float32Array, tracks: Float32Array }}
 */
function tileDots(tx, ty) {
  const bytes = arenaRoadTileBytes(tx, ty);
  if (!bytes) return NO_DOTS;
  const tile = roadTileKey(tx, ty);
  return _roadDots.read(tile, arenaRoadTiles().get(tile) ?? 0, () => {
    countWalked(bytes);
    const centresOf = (/** @type {'roads' | 'tracks'} */ kind) => {
      /** @type {number[]} */
      const centres = [];
      bytes[kind].forEach((bits, i) => {
        if (bits) centres.push(tx * ROAD_TILE + (i % ROAD_TILE) + 0.5, ty * ROAD_TILE + tileOf(i) + 0.5);
      });
      return Float32Array.from(centres);
    };
    return { roads: centresOf('roads'), tracks: centresOf('tracks') };
  });
}

/**
 * Below this scale (paper pixels a map pixel) each road's and track's pixel is laid as a dot of the far pen's width.
 * The dots of a run stand under a paper pixel apart there, so they and the stroke are the same ink, and a tile's sixty
 * thousand steps would be a frame's time to stroke.
 */
export const DOTS_BELOW = 0.7;
/** How far a mark's glyph and halo reach from its pixel's centre, paper pixels: a mark just outside a view is painted
 *  too, so a tile's edge cuts no glyph. */
export const MARK_REACH_PX = 10;
/** How much of a tile's paint is one step of it: rects or segments a pass. A frame's budget is read between steps. */
export const PAST_BAY_STEP = 2048;
/** How many of the marks' glyphs are one step. */
export const PAST_BAY_MARKS_STEP = 512;
/** A rasterised dot's share of a step against a path's rect: a few typed-array writes where the canvas walks a path. */
export const RASTER_STEP_SHARE = 1 / 8;

/**
 * What a sliced paint may borrow: a cleared canvas of the tile's size to lay a translucent pass on, a coverage mask and
 * the pixels it is turned into.
 * @typedef {{ scratch: () => any, coverage?: () => any, pixels?: () => Uint8ClampedArray }} PaintJob
 */
/** A translucent pass laid down: the scratch it was laid on solid, at the pen's alpha, whole. */
function layDown(ctx, target, alpha) {
  ctx.save();
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.globalAlpha = alpha;
  ctx.drawImage(target.canvas, 0, 0);
  ctx.restore();
}
/** Where a translucent pass is laid: the job's scratch, solid (layDown lays it at the pen's alpha once, so a pass cut in
 *  steps reads as one fill or stroke), or, painting whole, the canvas itself in the pen. */
function passOf(ctx, job, style) {
  if (!job) return { target: ctx, style, alpha: 1 };
  const { solid, alpha } = penSolid(style),
    target = job.scratch();
  target.lineCap = 'round';
  target.lineJoin = 'round';
  return { target, style: solid, alpha };
}
/**
 * A dots pass rasterised by hand (inkRaster.js) where the job has a mask and its canvas takes pixels, or null. `dot`
 * lays a square in paper pixels; `lay` puts the mask on the scratch in the pen's colour and lays it down at its alpha.
 */
function rasterPass(ctx, job, style, paperW) {
  const cov = job?.coverage?.();
  if (!cov) return null;
  const target = job.scratch();
  if (typeof target?.putImageData !== 'function' || typeof ImageData === 'undefined' || !(target.canvas?.width > 0))
    return null;
  clearCoverage(cov);
  const dpr = target.canvas.width / paperW,
    { alpha } = penSolid(style),
    rgb = penRgb(style);
  return {
    dot: (/** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ side) =>
      stampSquare(cov, x * dpr, y * dpr, side * dpr),
    lay: () => {
      if (cov.any) {
        const pixels = /** @type {Uint8ClampedArray<ArrayBuffer>} */ (coveragePixels(cov, rgb, job.pixels?.()));
        target.putImageData(new ImageData(pixels, cov.w, cov.h), 0, 0);
      }
      layDown(ctx, target, alpha);
    },
  };
}

/**
 * The paint as steps: the waters, the roads and the tracks a pass a kind, then the marks' halos and their glyphs. With
 * a tile's `job` each translucent pass is laid on its scratch and down whole; with none, straight onto the canvas.
 * @param {any} ctx @param {View} view
 * @param {{ paperW: number, paperH: number, band?: string, filters?: any, inks?: any,
 *   marks?: () => PlaceMark[] }} opts `marks` asked once, in to the Bay's own scale
 * @param {?PaintJob} job @returns {Generator<undefined, void, unknown>}
 */
export function* pastBayJob(ctx, view, opts, job) {
  const { paperW, paperH } = opts;
  const band = opts.band ?? zoomBand(view.scale),
    filters = opts.filters ?? {};
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';
  // under the roads: a bridge's road lies over its river
  const waters = watersInk();
  if (waters) {
    paintWaters(ctx, view, paperW, paperH, waters);
    if (job) yield;
  }
  if (band === 'far' && view.scale < DOTS_BELOW) yield* dotRoads(ctx, view, paperW, paperH, filters, job);
  else if (band === 'far') yield* strokeRuns(ctx, view, paperW, paperH, filters, job);
  else {
    // a mid or near tile is a few map pixels a side: the walked chains, softened as the Bay's own
    const { x1, y1 } = farCorner(view, paperW, paperH);
    strokePaths(penOf(ctx, view, paperW, paperH).stroke, arenaRoadsIn(view.ox, view.oy, x1, y1), band, filters);
    if (band === 'near' && waters) paintBridges(ctx, view, paperW, paperH, waters, filters);
  }
  yield;
  yield* paintMarks(ctx, view, opts.marks?.() ?? [], opts.inks, job);
}
/** The map point under the paper's far corner. */
const farCorner = (view, paperW, paperH) => ({
  x1: view.ox + paperW / view.scale,
  y1: view.oy + paperH / view.scale,
});
/** Out on the continent: each pixel a dot of the far pen's width, the tracks under the roads. */
function* dotRoads(ctx, view, paperW, paperH, filters, job) {
  const step = job ? PAST_BAY_STEP : Infinity,
    { scale } = view,
    { x1, y1 } = farCorner(view, paperW, paperH);
  for (const kind of /** @type {const} */ (['tracks', 'roads'])) {
    if (filters[kind]) continue;
    const pen = pathPen(kind, 'far'),
      side = pen.width;
    const raster = rasterPass(ctx, job, pen.style, paperW);
    const pass = raster ? null : passOf(ctx, job, pen.style);
    const begin = () => {
      if (!pass) return;
      pass.target.fillStyle = pass.style;
      pass.target.beginPath();
    };
    begin();
    let laid = 0,
      walked = _walked;
    const share = raster ? RASTER_STEP_SHARE : 1;
    for (let ty = tileOf(view.oy); ty <= tileOf(y1); ty++) {
      for (let tx = tileOf(view.ox); tx <= tileOf(x1); tx++) {
        const at = tileDots(tx, ty)[kind];
        for (let i = 0; i < at.length; i += 2) {
          const x = (at[i] - view.ox) * scale,
            y = (at[i + 1] - view.oy) * scale;
          if (raster) raster.dot(x, y, side);
          else pass?.target.rect(x - side / 2, y - side / 2, side, side);
          // a path's rects are cut mid-tile too: one tile's are a frame's time
          if (++laid >= step && pass) {
            pass.target.fill();
            yield;
            begin();
            laid = 0;
            walked = _walked;
          }
        }
        if (laid * share + _walked - walked >= step) {
          pass?.target.fill();
          yield;
          begin();
          laid = 0;
          walked = _walked;
        }
      }
    }
    if (raster) raster.lay();
    else if (pass) {
      pass.target.fill();
      if (job) layDown(ctx, pass.target, pass.alpha);
    }
  }
}
/** At far, in from the continent: each pixel's steps as they lie, the roads under the tracks. */
function* strokeRuns(ctx, view, paperW, paperH, filters, job) {
  const step = job ? PAST_BAY_STEP : Infinity,
    { x1, y1 } = farCorner(view, paperW, paperH);
  for (const kind of PATH_KINDS) {
    if (filters[kind]) continue;
    const pen = pathPen(kind, 'far'),
      pass = passOf(ctx, job, pen.style),
      { stroke } = penOf(pass.target, view, paperW, paperH);
    /** @type {Point[][]} */
    let batch = [];
    let walked = _walked;
    for (let ty = tileOf(view.oy) - 1; ty <= tileOf(y1) + 1; ty++) {
      for (let tx = tileOf(view.ox) - 1; tx <= tileOf(x1) + 1; tx++) {
        for (const run of tileRuns(tx, ty)[kind]) batch.push(run);
        if (batch.length + _walked - walked < step) continue;
        stroke(batch, pen.width, pass.style, pen.dash);
        batch = [];
        walked = _walked;
        yield;
      }
    }
    stroke(batch, pen.width, pass.style, pen.dash);
    if (job) layDown(ctx, pass.target, pass.alpha);
  }
}
/** The places' marks: every halo before every glyph, each its own path, so the steps change nothing of how they lie. */
function* paintMarks(ctx, view, marks, inks, job) {
  const at = marks.map((mark) => toPaper(view, mark.x, mark.y));
  for (const isHalo of [true, false]) {
    for (let i = 0; i < marks.length; i++) {
      const { kind } = marks[i];
      paintGlyph(ctx, kind, at[i][0], at[i][1], isHalo, isHalo ? undefined : inks?.[kind]);
      if ((i + 1) % PAST_BAY_MARKS_STEP === 0 && job) yield;
    }
  }
}

/** Metres a map pixel. */
const PIXEL_M = 819.2;
/** A bridge's mark: the road's two parapets either side of it, `gap` paper pixels out, over the river's width and never
 *  under `least`, in the line's own pen. */
export const BRIDGE_MARK = Object.freeze({ gap: 2.5, least: 3, width: 1.2 });
/**
 * The bridges on the sheet, in to the Bay's scale: every crossing wider than a ford the view holds, none of a kind its
 * filter hides. Answers how many.
 * @param {any} ctx @param {View} view @param {number} paperW @param {number} paperH
 * @param {import('../../world/tamriel/watersInk.js').WatersInk} waters @param {{ roads?: boolean, tracks?: boolean }} [filters]
 */
export function paintBridges(ctx, view, paperW, paperH, waters, filters = {}) {
  const law = inkBridgeLaw(waters),
    { stroke } = penOf(ctx, view, paperW, paperH),
    { x1, y1 } = farCorner(view, paperW, paperH);
  /** @type {Point[][]} */
  const parapets = [];
  for (const key of law.index.keys()) {
    // inkBridgeLaw's key, x * 65536 + y: a row north of the Bay's is under nought
    const px = Math.round(key / 65536),
      py = key - px * 65536;
    if (px < view.ox - 1 || px > x1 || py < view.oy - 1 || py > y1) continue;
    for (const bridge of bridgesOf(px, py, roadTileByte, law)) {
      if (filters[bridge.kind === 'road' ? 'roads' : 'tracks']) continue;
      const half = Math.max(bridge.half / PIXEL_M, BRIDGE_MARK.least / view.scale),
        out = BRIDGE_MARK.gap / view.scale;
      for (const side of [-1, 1]) {
        const x = bridge.x - side * bridge.uy * out,
          y = bridge.y + side * bridge.ux * out;
        parapets.push([
          { x: x - bridge.ux * half, y: y - bridge.uy * half },
          { x: x + bridge.ux * half, y: y + bridge.uy * half },
        ]);
      }
    }
  }
  if (parapets.length) stroke(parapets, BRIDGE_MARK.width, PEN.line);
  return parapets.length / 2;
}

/** @typedef {import('../../world/tamriel/watersInk.js').InkRiver} InkRiver */
/** A river's width on the map, paper pixels: its metres at the view's scale, in steps of `step` so its runs are few,
 *  between `min` (a hairline out on the continent) and `max`; `wash` the shore's shade round it. */
export const RIVER_PEN = Object.freeze({ min: 0.9, step: 0.5, max: 14, wash: 2.5 });
/** How far a river's run is thinned, paper pixels: its points stand some 100 m apart. */
const RIVER_THIN = 0.35;
/** @typedef {{ width: number, chain: Point[] }} RiverRun */
/** Each river's runs, a scale at a time. @type {WeakMap<InkRiver, Map<number, RiverRun[]>>} */
const _riverRuns = new WeakMap();
/**
 * A river's runs at a scale: its centre line cut where its width's step changes, the point it changes at in both.
 * @param {InkRiver} river @param {number} scale
 * @returns {RiverRun[]}
 */
export function riverRuns(river, scale) {
  let byScale = _riverRuns.get(river);
  if (!byScale) _riverRuns.set(river, (byScale = new Map()));
  const kept = byScale.get(scale);
  if (kept) return kept;
  const penAt = (/** @type {number} */ i) => {
    const steps = Math.round(((river.width[i] / PIXEL_M) * scale) / RIVER_PEN.step);
    return Math.min(RIVER_PEN.max, Math.max(RIVER_PEN.min, steps * RIVER_PEN.step));
  };
  /** @type {RiverRun[]} */
  const runs = [];
  for (let i = 0; i < river.n; i++) {
    const point = { x: river.pts[2 * i], y: river.pts[2 * i + 1] },
      width = penAt(i),
      run = runs.at(-1);
    run?.chain.push(point);
    if (!run || width !== run.width) runs.push({ width, chain: [point] });
  }
  for (const run of runs) if (run.chain.length > 2) run.chain = simplifyChain(run.chain, RIVER_THIN / scale);
  byScale.set(scale, runs);
  return runs;
}
/** The rivers and the lakes in the shore's hand: the wash round each, then its line. */
function paintWaters(ctx, view, paperW, paperH, waters) {
  const { stroke } = penOf(ctx, view, paperW, paperH);
  const { scale } = view,
    seen = watersInView(view, paperW, paperH, waters);
  for (const river of seen.rivers) {
    const runs = riverRuns(river, scale);
    for (const run of runs) stroke([run.chain], Math.max(RIVER_PEN.wash, run.width * 2 + 1), PEN.wash);
    for (const run of runs) stroke([run.chain], run.width, PEN.line);
  }
  const lakes = seen.lakes.map(lakeChain);
  if (!lakes.length) return;
  stroke(lakes, Math.max(3, scale * 1.6), PEN.wash); // the coast's own hand (tamrielInk.js paintTamrielInk)
  stroke(lakes, 1.3, PEN.line);
}
/**
 * The rivers and lakes whose box the view reaches, a pixel's slack round it: the rest are not walked at all.
 * @param {View} view @param {number} paperW @param {number} paperH
 * @param {import('../../world/tamriel/watersInk.js').WatersInk} waters
 */
export function watersInView(view, paperW, paperH, waters) {
  const { x1, y1 } = farCorner(view, paperW, paperH);
  const isNear = (/** @type {Float32Array} */ points, /** @type {number} */ count) => {
    const box = pointsBox(points, count);
    return box.x0 <= x1 + 1 && box.x1 >= view.ox - 1 && box.y0 <= y1 + 1 && box.y1 >= view.oy - 1;
  };
  return {
    rivers: waters.rivers.filter((river) => isNear(river.pts, river.n)),
    lakes: waters.lakes.filter((ring) => isNear(ring, ring.length / 2)),
  };
}
/** Each water's box, by its points. @type {WeakMap<Float32Array, { x0: number, y0: number, x1: number, y1: number }>} */
const _waterBoxes = new WeakMap();
/** @param {Float32Array} points x, y pairs @param {number} count */
function pointsBox(points, count) {
  const kept = _waterBoxes.get(points);
  if (kept) return kept;
  const box = { x0: Infinity, y0: Infinity, x1: -Infinity, y1: -Infinity };
  for (let i = 0; i < count; i++) {
    const x = points[2 * i],
      y = points[2 * i + 1];
    if (x < box.x0) box.x0 = x;
    if (y < box.y0) box.y0 = y;
    if (x > box.x1) box.x1 = x;
    if (y > box.y1) box.y1 = y;
  }
  _waterBoxes.set(points, box);
  return box;
}
/** Each lake's closed chain, by its ring. @type {WeakMap<Float32Array, Point[]>} */
const _lakeChains = new WeakMap();
/** @param {Float32Array} ring */
function lakeChain(ring) {
  let chain = _lakeChains.get(ring);
  if (!chain) _lakeChains.set(ring, (chain = ringChain(ring)));
  return chain;
}
/**
 * A lake's ring (x, y pairs) as a closed chain.
 * @param {ArrayLike<number>} ring @returns {Point[]}
 */
export function ringChain(ring) {
  /** @type {Point[]} */
  const out = [];
  for (let i = 0; i < ring.length; i += 2) out.push({ x: ring[i], y: ring[i + 1] });
  if (out.length) out.push({ ...out[0] });
  return out;
}
