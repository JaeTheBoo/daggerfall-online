// @ts-check
// ═══════════════════════════════════════════════════════════════════
// TAMRIEL1 (2026-10-08, bible/03-World/Tamriel.md) - TAMRIEL ON THE HELD MAP: the continent inked round the Bay.
//
// Mac: "the entirety of tamriel that connects accurately to Daggerfall. Not actually traversalable but used and
// connected as a gigantic map ... seen by players ingame", and "Performance should also not be affected".
//
// The held map's world sheet (ui/heldMap.js) draws the Iliac Bay from the data; this layer draws the rest of Tamriel
// round it from the authored geography (world/tamriel/tamrielGeography.js), in the same hand - the pen, the wash, the carets
// for the high ground, the dashed borders, the letter-spaced province names - so the sheet reads as one map.
//
// HOW IT JOINS THE BAY. The Bay's own ground is a HOLE in this layer: every authored chain is CLIPPED to the outside
// of the Bay's rectangle (the data's own 1000 x 500, in the sheet's coordinates 0..1000, 0..500), cut exactly at the
// edge, and its cut ends are STITCHED to the Bay's own coast where the data's coast runs off its edge - the Bay's open
// chains end on that edge (inkMap boundarySegments: the edge of the data is not a shore), and a continent chain
// ending on the same edge within STITCH_REACH is moved onto the nearest such end. So the shoreline the player
// follows out of the Bay is the data's where there is data and ours past it, with no step at the join.
//
// WHAT IT COSTS, AND WHEN. Built ONCE a data set (`tamrielInkFor`, keyed by the Bay model's own coast array), a few
// thousand points. Painted only onto the sheet's KEPT static layer (the window repaints that on a change of view, not
// per frame), and only when the view reaches past the Bay's rectangle - `viewLeavesBay` is one rectangle test, and
// inside the Bay, which is where every map opens and most stay, this layer costs that test and nothing else. Past it,
// its chains are culled per segment as the Bay's are (inkMap penOf).
//
// Pure canvas 2D over the view's own transform (inkMap toPaper); no game data read here - the Bay's coast chains are
// handed in by the window.
// ═══════════════════════════════════════════════════════════════════
import {
  PROVINCES, MOUNTAIN_RANGES, RIVERS, SEAS, CITIES, COAST, ISLANDS, BORDERS, closedRing, pts, seaAt, provinceByKey,
} from '../world/tamriel/tamrielGeography.js';
import { pictureToBay, bayToPicture, inBay, BAY_W, BAY_H, tamrielFit, tamrielFrameInBay } from '../world/tamriel/tamrielFrame.js';
// TAMRIEL3: the picture's own land where the world host traced it (world/tamriel/tamrielLand.js) - the coast, the borders and
// the provinces' places come off the trace, the authored shape stands where there is none
import { tamrielTrace, tamrielLandVersion, provinceKeyAt, PROVINCE_OF_ID, onTamrielTrace } from '../world/tamriel/tamrielLand.js';
// TESA1: the places past the Bay where the trace stands them (world/arenaPlaces.js; TESA12: the port's own)
import { arenaPlaces, arenaPlacesVersion, arenaPixels, arenaStanding } from '../world/arenaPlaces.js';
import { capitalPin, capitalsStanding, capitalsVersion, capitalPlaceId, capitalCanalOpen, capitalSpanPixels, capitalSliceName, capitalHarbourSlice, CAPITALS } from '../world/tamrielCapitals.js';   // TESA10d: a capital's pixel on the map, Arena or none; WW7-6: its seat's key; BAY-LEFT-MAPS: a capital's harbour, as the registry reads it
import { arenaPlaceId } from '../world/arenaLocations.js';   // WW7-6: a place's seat's key
import { countryPixelOfId } from '../world/tamrielCountry.js';   // FIND-FOUND: a found country place's pixel off its id
import { lairPixelOfId } from '../world/tamrielDungeons.js';   // FIND-FOUND: and a found lair's
import { seatMapMark } from '../net/townSeatLaw.js';   // WW7-6: how a seat is marked, the Bay's own law
import { arenaRoadTiles, arenaRoadsVersion, ROAD_TILE, roadTileKey } from '../world/arenaRoads.js';   // TESA13: the roads past the Bay, as the kernels paint them; TESA15: a tile at a time
import { pastBayPlacesStamp, pastBayPlacesVersion } from '../world/pastBayPlaces.js';   // TESA15: the places the roads' regions laid, a bin at a time
import { getPixelColorIndex } from './travel/travelMapWindow.js';   // TESA13: a place's classic bucket, under the map's filters
import { LOCATION_TYPES } from '../formats/mapsFile.js';   // AUDIT TESA II M7: a place past the Bay's type, the Bay's own
import { REGION_NAMES, regionOfTheatre } from '../formats/mapsTables.js';   // BAY-LEFT-MAPS C9: a place's province by its region's name (WW-R)
import { THEATRE_KEYS } from '../world/worldWide/worldGrid.js';   // BAY-LEFT-MAPS C9: a province's theatre by its key
import { locationTypeName } from '../systems/travel/travelOptions.js';   // TESA13: MacroHelper.LocationTypeName - a place's kind in words
import { makeNoise, octaveNoise } from './intro/introMap.js';   // the intro's own seeded value noise - ONE home for it
import { PEN, NAME_FACE, HALO_PEN, penOf, toPaper, paintGlyph, paintSeatRing, paintHarbour, markReach, roundCorners, spacedName, zoomBand, BAND_MARKS, markKind } from './ink/inkMap.js';   // BAY-LEFT-MAPS: a port's anchor, the Bay's own
import { HUB_CAPITALS } from '../systems/region/regionHubs.js';   // REGION-LINES: the Bay's three kingdoms' capitals, with every province's
import { watersInkVersion } from '../world/tamriel/watersInk.js';   // MAP-WATERS: stream G's rivers and lakes past the Bay, inked
import { mapInkClient, mapInkLanded } from './ink/mapInkClient.js';
import { unpackTracedLines } from './ink/mapInkJobs.js';
import { pastBayJob, MARK_REACH_PX } from './ink/pastBayPaint.js';   // the land past the Bay's paint, the map workers' too
import { drain } from '../world/tamriel/tamrielLines.js';   // SMOOTH-LAND: the land's own lines
import { cyrodiilMaskSteps } from '../systems/wild/cyrodiilZone.js';   // Cyrodiil's tiers' mask, made in the same idle time
import { clipOutsideRect, dropEdgeRuns, EDGE_RUN_PX, CITY_SNAP_PX, INK_THIN, placeCity, lerpPt, tracedLineSteps } from './tamrielTracedLines.js';

export { clipOutsideRect, dropEdgeRuns, EDGE_RUN_PX, CITY_SNAP_PX, INK_THIN, placeCity };
export { MARK_REACH_PX, ROAD_TILE };
export {
  arenaRoadInkAt, arenaRoadsIn, arenaRoadSteps, releasePastBayInk, roadKeptCounts, ROAD_INK_KEPT, ROAD_KEPT_TILES, ROAD_RUNS_KEPT, DOTS_BELOW,
  PAST_BAY_STEP, PAST_BAY_MARKS_STEP, RASTER_STEP_SHARE, paintBridges, BRIDGE_MARK, riverRuns, RIVER_PEN, watersInView, ringChain,
} from './ink/pastBayPaint.js';
import { discoveryGeneration } from '../systems/discovery.js';   // AUDIT TAMRIEL-WIDE D2: a find moves the tiles' stamp
import { t } from '../systems/textManager.js';   // AUDIT TAMRIEL-WIDE D3: the hover in the player's language
import { landmarkNames, paintLandmarkNames, landmarkNameAt } from './tamrielLandmarkInk.js';   // the landmarks', lakes' and rivers' names

/** @typedef {{ x: number, y: number }} Pt */
/** TESA13: the host's atlas's answer (world/tamrielAtlas.js placesIn) - the places on a rectangle's pixels. */
/** @typedef {(x0: number, y0: number, x1: number, y1: number) => Array<{ x: number, y: number, type: number, name?: string }>} PlacesIn */

/** How far along the Bay's edge a continent chain's cut end may be moved to meet the data's own coast end, Bay
 *  pixels (52 km). Past it the authored shape and the data disagree, and the chain ends where it was cut. TAMRIEL4: 64,
 *  four of the picture's own pixels at the fit's scale, where it was 40 - the picture cannot place a coast nearer than
 *  its pixels, and on the freeware data Hammerfell's met the Bay's 49 pixels along the south edge and was left there. */
export const STITCH_REACH = 64;
/** The coast's fret: one point every FRET_STEP picture units, displaced across the line by up to FRET_AMP units of
 *  seeded noise, so an authored polygon reads as a shore and not a survey. Nothing within FRET_CALM units of the
 *  Bay's rectangle is displaced, so the cut and the stitch meet a straight line. */
export const FRET_STEP = 1;
export const FRET_AMP = 0.7;
export const FRET_CALM = 3;
export const FRET_SEED = 0x7a3e1;
/** The high ground's carets: one lattice point every CARET_LATTICE picture units across a range's band. */
export const CARET_LATTICE = 1;
/** The sheet is on the continent when it is zoomed out past this fraction of the Bay's own fit. */
export const CONTINENT_BELOW = 0.85;
/** A city beyond the Bay answers a hover within this many paper pixels. */
export const CITY_HIT_PX = 9;
/** TESA1: a place's kind, as the hover says it. */
export const ARENA_KIND_WORDS = Object.freeze({ 'city-state': 'city-state', town: 'town', village: 'village' });
/** TESA1: a place's glyph, the Bay's own kinds - a capital is the city glyph whatever its kind. REGION-LINES (2026-10-25,
 *  the owner: "daggerfall's clustered icons need to be fixed amd standardized across tamriel"): one glyph a kind across
 *  Tamriel - Arena's city-state is a city as the Bay's TownCity is, its town a hamlet, its village a village. AUDIT TESA II
 *  M7: the kind's location type, the Bay's own - its classic bucket is its glyph, its filter and its hue (travelMapWindow
 *  getPixelColorIndex, inkMap markKind); the map's filters hid the Bay's towns and the countryside's past it, and not these. */
export const ARENA_KIND_TYPES = Object.freeze({ 'city-state': LOCATION_TYPES.TownCity, town: LOCATION_TYPES.TownHamlet, village: LOCATION_TYPES.TownVillage });
/** A city of the ink's bucket under the map's filters (-1: hidden) - an authored city of no kind the hamlet's, as it was. */
export const tamrielCityBucket = (c, filters = {}) => getPixelColorIndex(c.capital ? LOCATION_TYPES.TownCity : ARENA_KIND_TYPES[/** @type {keyof typeof ARENA_KIND_TYPES} */ (c.kind)] ?? LOCATION_TYPES.TownHamlet, filters);
/** The glyph each kind is drawn with - its bucket's (markKind). */
export const ARENA_KIND_GLYPHS = Object.freeze(Object.fromEntries(Object.entries(ARENA_KIND_TYPES).map(([k, type]) => [k, markKind(getPixelColorIndex(type))])));
/** REGION-LINES: THE PROVINCES' LINE - a solid stroke in the shore's own ink on a halo of the parchment (paper px), over the
 *  roads' web, so each province reads distinctly from the next at every zoom (the owner's reference: a map of Tamriel each
 *  province of it cleanly parted from its neighbours). */
export const PROVINCE_PEN = Object.freeze({ halo: 8, line: 2.6 });
/** The words. AUDIT TAMRIEL-WIDE D3: the province and the place, as the Bay's own hover names them - the land past the Bay
 *  is the world's, not an aside to the Bay ("(beyond the Bay)" was every hover's). A place of no province is Tamriel's. */
export const TAMRIEL_TEXT = Object.freeze({
  get beyond() { return t('map.sheet.tamriel', 'Tamriel'); },
  sea: (name) => name,
  land: (province) => province,
  city: (province, city, kind = null) => (kind
    ? t('map.tamriel.placeKind', '{province} : {place} ({kind})', { province, place: city, kind: ARENA_KIND_WORDS[kind] ?? kind })
    : t('map.tamriel.place', '{province} : {place}', { province, place: city })),
});

// ── THE MODEL ───────────────────────────────────────────────────


/** Distance from a point to the rectangle's boundary (0 inside the band, positive outside), picture units. */
function distToRectEdge(x, y, r) {
  const dx = Math.max(r.x0 - x, 0, x - r.x1), dy = Math.max(r.y0 - y, 0, y - r.y1);
  if (dx > 0 || dy > 0) return Math.hypot(dx, dy);
  return Math.min(x - r.x0, r.x1 - x, y - r.y0, r.y1 - y);
}

/**
 * The coast's fret: a ring subdivided and displaced across itself by seeded noise, calm near the Bay's rectangle
 * (picture units in, picture units out).
 * @param {Pt[]} ring closed @param {{x0:number,y0:number,x1:number,y1:number}} calmRect
 */
export function fretRing(ring, calmRect, noise = makeNoise(FRET_SEED)) {
  const out = [];
  for (let i = 0; i < ring.length - 1; i++) {
    const a = ring[i], b = ring[i + 1];
    const len = Math.hypot(b.x - a.x, b.y - a.y);
    const n = Math.max(1, Math.round(len / FRET_STEP));
    const nx = -(b.y - a.y) / (len || 1), ny = (b.x - a.x) / (len || 1);
    for (let k = 0; k < n; k++) {
      const t = k / n;
      const p = lerpPt(a, b, t);
      const calm = Math.min(1, Math.max(0, (distToRectEdge(p.x, p.y, calmRect) - 1) / FRET_CALM));
      const corner = Math.min(t, 1 - t) * 2;   // the authored vertices themselves are kept: k = 0 is the vertex, untouched
      const d = k === 0 ? 0 : (octaveNoise(noise, p.x * 0.9, p.y * 0.9, 3) - 0.5) * 2 * FRET_AMP * calm * Math.min(1, corner * 2 + 0.15);
      out.push({ x: p.x + nx * d, y: p.y + ny * d });
    }
  }
  out.push({ ...out[0] });
  return out;
}

const toBay = (p) => { const [x, y] = pictureToBay(p.x, p.y); return { x, y }; };
const chainToBay = (c) => c.map(toBay);

/** The Bay's open coast ends: every first or last point of a chain that lies on the data's edge. */
export function bayCoastEnds(bayCoast) {
  const onEdge = (p) => p.x === 0 || p.x === BAY_W || p.y === 0 || p.y === BAY_H;
  const ends = [];
  for (const c of bayCoast ?? []) {
    if (c.length < 2) continue;
    const a = c[0], b = c[c.length - 1];
    if (onEdge(a)) ends.push({ x: a.x, y: a.y });
    if (onEdge(b) && (b.x !== a.x || b.y !== a.y)) ends.push({ x: b.x, y: b.y });
  }
  return ends;
}
const edgeOf = (p) => (p.x <= 0 ? 'w' : p.x >= BAY_W ? 'e' : p.y <= 0 ? 'n' : p.y >= BAY_H ? 's' : null);

/**
 * Join the continent's cut coast ends to the Bay's own: a cut end on an edge of the rectangle is moved onto the
 * nearest unclaimed Bay end on the SAME edge within STITCH_REACH. Answers the stitched chains and the count joined.
 * @param {Pt[][]} chains Bay coordinates @param {Pt[]} ends
 */
export function stitchToBay(chains, ends, reach = STITCH_REACH) {
  const free = ends.map((e) => ({ ...e, used: false }));
  let joined = 0;
  const snap = (p) => {
    const e = edgeOf(p);
    if (!e) return p;
    let best = null, bd = reach;
    for (const f of free) {
      if (f.used || edgeOf(f) !== e) continue;
      const d = Math.hypot(f.x - p.x, f.y - p.y);
      if (d < bd) { bd = d; best = f; }
    }
    if (!best) return p;
    best.used = true; joined++;
    return { x: best.x, y: best.y };
  };
  const out = chains.map((c) => {
    if (c.length < 2) return c;
    const r = c.slice();
    r[0] = snap(r[0]);
    r[r.length - 1] = snap(r[r.length - 1]);
    return r;
  });
  return { chains: out, joined };
}

/** A range's carets: lattice points across its band, each with its lattice index for thinning by zoom. */
function rangeCarets(range, noise) {
  const out = [];
  const seen = new Set();
  const P = range.pts.map(([x, y]) => ({ x, y }));
  for (let i = 0; i < P.length - 1; i++) {
    const a = P[i], b = P[i + 1];
    const len = Math.hypot(b.x - a.x, b.y - a.y);
    const nx = -(b.y - a.y) / (len || 1), ny = (b.x - a.x) / (len || 1);
    const n = Math.max(1, Math.round(len / CARET_LATTICE));
    const rows = Math.round(range.w / CARET_LATTICE);
    for (let k = 0; k <= n; k++) {
      const p = lerpPt(a, b, k / n);
      for (let r = -rows; r <= rows; r++) {
        const taper = 1 - Math.abs(r) / (rows + 1);   // the band thins toward its edge
        if (noise(p.x * 3 + r, p.y * 3 - r) > taper + 0.1) continue;
        const x = p.x + nx * r * CARET_LATTICE, y = p.y + ny * r * CARET_LATTICE;
        const ix = Math.round(x / CARET_LATTICE), iy = Math.round(y / CARET_LATTICE);
        const key = `${ix},${iy}`;
        if (seen.has(key)) continue;
        seen.add(key);
        out.push({ x, y, ix, iy, peak: Math.abs(r) <= rows / 3 && range.gain >= 0.9 });
      }
    }
  }
  return out;
}


/** TAMRIEL4: the smoothing's passes - Chaikin's corner cut, each quartering every corner - so the contour's steps round
 *  to the painted shore they quantise. */
export const SMOOTH_PASSES = 3;
/** TAMRIEL4: a chain's own steps straightened before the cut (picture pixels), and the most a corner is cut - the shore
 *  and the border stay within about half a picture pixel of the traced land (one pixel is 15 km). */
export const COAST_SIMPLIFY_PX = 0.4;
export const COAST_CUT_PX = 0.75;
/** TAMRIEL4: how far a border's end is moved onto the coast, picture pixels. (SMOOTH-LAND: the ink draws the land's own
 *  smooth law's lines now - tracedChains - so the picture contour below, its cut and this snap draw nothing; kept, with
 *  their pins, as TAMRIEL4's reading of the picture.) */
export const BORDER_SNAP_PX = 1.5;

/**
 * TAMRIEL4 - THE COAST AT THE PICTURE'S OWN RESOLUTION, NOT ITS STAIRCASE. The land mask's 0.5 contour over its pixel
 * centres (marching squares, the sea round the picture's edge): every edge between a land and a sea centre crossed at
 * its middle, a saddle's two lands kept apart (the trace's land is 4-connected - its pieces are). Segments in picture
 * units, for linkSegments. TAMRIEL3 linked the pixels' own edges and simplified the staircase at three quarters of a
 * pixel: a 15 km tooth on every diagonal shore, and a cape of one pixel a square.
 * @param {(x: number, y: number) => boolean} inside @returns {number[][]}
 */
export function contourSegments(inside, w, h) {
  const v = (x, y) => (x >= 0 && y >= 0 && x < w && y < h && inside(x, y) ? 1 : 0);
  const segs = [];
  for (let y = -1; y < h; y++) {
    for (let x = -1; x < w; x++) {
      const a = v(x, y), b = v(x + 1, y), c = v(x + 1, y + 1), d = v(x, y + 1);
      const k = a * 8 + b * 4 + c * 2 + d;
      if (k === 0 || k === 15) continue;
      const T = [x + 1, y + 0.5], R = [x + 1.5, y + 1], B = [x + 1, y + 1.5], L = [x + 0.5, y + 1];
      const seg = (p, q) => segs.push([p[0], p[1], q[0], q[1]]);
      switch (k) {
        case 1: case 14: seg(L, B); break;
        case 2: case 13: seg(B, R); break;
        case 3: case 12: seg(L, R); break;
        case 4: case 11: seg(T, R); break;
        case 6: case 9: seg(T, B); break;
        case 7: case 8: seg(T, L); break;
        case 5: seg(T, R); seg(L, B); break;   // b and d land, a saddle: each its own
        case 10: seg(T, L); seg(B, R); break;   // a and c land
        default: break;
      }
    }
  }
  return segs;
}

/** Chaikin's corner cut, `passes` times: a closed chain (its first point repeated last) all round, an open one with
 *  its two ends kept where they are (a border's ends meet the coast and each other). Each cut a quarter of its segment,
 *  never more than `maxCut` along it (a simplified chain's long run would otherwise lose a corner by a quarter of it). */
export function chaikinCapped(chain, passes = SMOOTH_PASSES, maxCut = Infinity) {
  let pts = chain;
  for (let n = 0; n < passes && pts.length > 2; n++) {
    const closed = pts[0].x === pts[pts.length - 1].x && pts[0].y === pts[pts.length - 1].y;
    const src = closed ? pts.slice(0, -1) : pts;
    const m = src.length;
    const q = (a, b) => { const len = Math.hypot(b.x - a.x, b.y - a.y), t = len > 0 ? Math.min(0.25, maxCut / len) : 0.25; return { x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t }; };
    const out = [];
    if (closed) {
      for (let i = 0; i < m; i++) { const a = src[i], b = src[(i + 1) % m]; out.push(q(a, b), q(b, a)); }
      out.push({ ...out[0] });
    } else {
      out.push(src[0]);
      for (let i = 0; i < m - 1; i++) {
        const a = src[i], b = src[i + 1];
        if (i > 0) out.push(q(a, b));
        if (i < m - 2) out.push(q(b, a));
      }
      out.push(src[m - 1]);
    }
    pts = out;
  }
  return pts;
}

/** TAMRIEL3: the picture's coast and borders as chains in Bay coordinates, and each province's name at its clearest
 *  point (mapLines labelPoint). SMOOTH-LAND (2026-10-26, bible/03-World/Tamriel.md SMOOTH-LAND; the owner: "Whatever is
 *  most detailed"): the coast and the borders are the land's own smooth law's lines (world/tamriel/tamrielLines.js
 *  lawLines - where its label changes between two map pixels' centres, at the map's own pixel), thinned by INK_THIN map
 *  pixels with their ends kept. TAMRIEL4's picture contour (contourSegments, chaikinCapped) and its staircase borders are no longer drawn.
 *  @param {{ w: number, h: number, land: Uint8Array, province: Uint8Array }} trace */
export function tracedChains(trace) {
  return drain(keptLineSteps(trace));
}
/** The traced chains by the trace, its fit and its land's version: one set, so the held map's open takes what the
 *  worker or the idle job made. @type {WeakMap<object, { key: string, value: any }>} */
const _traced = new WeakMap();
/** What the traced chains are made for besides the trace itself: its fit and its land's version. */
const tracedKey = () => { const { ox, oy, ppu } = tamrielFit(); return `${ox}:${oy}:${ppu}:${tamrielLandVersion()}`; };
/** @typedef {{ coast: Pt[][], borders: Pt[][], labels: Array<{ key: string, px: number, py: number }> }} TracedLines */
/**
 * What the idle job makes where no worker does: Cyrodiil's tiers' mask (cyrodiilZone.js cyrodiilMaskSteps), then the
 * lines. The map draws the lines alone, so its open takes keptLineSteps and never waits on the mask.
 * @param {{ w: number, h: number, land: Uint8Array, province: Uint8Array }} trace
 * @returns {Generator<undefined, TracedLines, unknown>}
 */
export function* tracedSteps(trace) {
  yield* cyrodiilMaskSteps();
  return yield* keptLineSteps(trace);
}
/**
 * tracedChains as steps: the law's walk a square a step, the linking, a chain's thinning and a province's label a step
 * each - kept for the trace (`_traced`).
 * @param {{ w: number, h: number, land: Uint8Array, province: Uint8Array }} trace
 * @returns {Generator<undefined, TracedLines, unknown>}
 */
function* keptLineSteps(trace) {
  const key = tracedKey();
  const kept = _traced.get(trace);
  if (kept && kept.key === key) return kept.value;
  const value = yield* tracedLineSteps(trace);
  _traced.set(trace, { key, value });
  return value;
}

/** AUDIT RELEASE R4-7: how many steps of tracedSteps the idle job takes in one slice of the page's idle time - each step
 *  a picture square's map squares, LINK_STEP pieces, a chain's thinning or a province's label (some milliseconds at
 *  most), so a slice stays well under a frame's worth of 100 ms. A slice stops sooner where the idle period is spent
 *  (its deadline's `timeRemaining`): the next one takes the rest. */
export const TRACED_SLICE_STEPS = 24;
/** The idle job's scheduler: `requestIdleCallback` on a page, its deadline handed on; none in node (a test sets its own;
 *  null stops it). */
let _schedule = /** @type {((run: (deadline?: { timeRemaining?: () => number }) => void) => void)|null} */ (typeof globalThis.requestIdleCallback === 'function' ? (run) => globalThis.requestIdleCallback((deadline) => run(deadline)) : null);
export function setTracedScheduler(fn) { _schedule = fn; }
/**
 * AUDIT RELEASE R4-7: THE HELD MAP'S LINES MADE IN IDLE TIME. When a trace lands on the page (tamrielLand.js
 * onTamrielTrace), its traced chains - the continent's walk, the linking and thinning - are made up to
 * TRACED_SLICE_STEPS steps a slice of idle time, fewer where the period is spent, into the one keep tracedChains reads;
 * the map's first open then takes them made. A trace that moves on stops the job (the
 * next one starts its own). Returns the job's state for its pins.
 * @param {{ w: number, h: number, land: Uint8Array, province: Uint8Array }} trace
 * @param {(trace: any) => Generator<undefined, any, unknown>} [stepsOf] what the job makes: the tiers' mask alone where
 *   the map worker makes the lines
 */
export function startTracedJob(trace, stepsOf = tracedSteps) {
  const job = { slices: 0, steps: 0, done: false };
  if (!_schedule || !trace) return job;
  /** @type {Generator<undefined, any, unknown>|null} */
  let gen = null;
  const slice = (/** @type {{ timeRemaining?: () => number }|undefined} */ deadline) => {
    if (tamrielTrace() !== trace) return;   // another trace landed: its own job makes its chains
    gen ??= stepsOf(trace);
    job.slices++;
    for (let n = 0; n < TRACED_SLICE_STEPS; n++) {
      job.steps++;
      if (gen.next().done) { job.done = true; return; }
      if (typeof deadline?.timeRemaining === 'function' && deadline.timeRemaining() <= 0) break;
    }
    _schedule?.(slice);
  };
  _schedule(slice);
  return job;
}
/** The lines the map worker is out for: the trace, and what tracedKey was at the ask. @type {?{ trace: object, key: string }} */
let _tracedAsk = null;
/** Is the worker making the lines of the land as it stands? */
const isTracedOut = () => _tracedAsk !== null && _tracedAsk.trace === tamrielTrace() && _tracedAsk.key === tracedKey();
/**
 * Ask the map worker for a trace's lines, into the keep the ink is built off. A land that moved while it worked is asked
 * for again; one it could not trace is traced here at the ink's next build.
 * @param {object} trace
 */
async function askTracedLines(trace) {
  if (tamrielTrace() !== trace) return;
  const ask = { trace, key: tracedKey() };
  _tracedAsk = ask;
  let lines = null;
  try {
    lines = unpackTracedLines(await mapInkClient().run('tracedLines', { trace, fit: tamrielFit() }));
  } catch (e) { console.warn("[heldmap] the continent's lines would not be made", e); }
  if (_tracedAsk !== ask) return;
  const isMoved = !isTracedOut();
  _tracedAsk = null;
  if (isMoved) return void askTracedLines(trace);
  if (lines) _traced.set(trace, { key: ask.key, value: lines });
  mapInkLanded();
}
onTamrielTrace((trace) => {
  if (!trace) return;
  if (!mapInkClient().onWorker) { startTracedJob(trace); return; }
  startTracedJob(trace, cyrodiilMaskSteps);
  // the trace's fit is set right after it: both are read once the call that sets them is through
  queueMicrotask(() => askTracedLines(trace));
});


/** TESA1: the ink's cities off the places past the Bay (TESA12: the port's own) - every named place beyond the Bay's
 *  rectangle (the Bay's own are Daggerfall's, inked by the Bay's painter), each a capital where TAMRIEL1 named it one, by
 *  name in its province. TESA2: where a host stands the places
 *  (arenaStanding), each carries the Bay pixel it stands on (`pixel`, world/arenaPlaces.js standArenaPixels) - a portal's
 *  end on the teleport map and a place's journey on the travel map (TRAVEL-EVERYWHERE); else `pixel` is null and a press picks nothing, as TESA1's did.
 *  @param {NonNullable<ReturnType<typeof arenaPlaces>>} model */
export function arenaInkCities(model) {
  const capital = new Set(CITIES.filter((c) => c.capital).map((c) => `${c.province}|${c.name}`));
  const stood = new Map();
  if (arenaStanding()) for (const p of arenaPixels()?.stood ?? []) stood.set(`${p.provinceIndex}|${p.id}`, { x: p.bx, y: p.by, port: !!p.port });   // BAY-LEFT-MAPS C11: a port where it stands on its shore (TESA6)
  const out = [];
  for (const p of model.places) {
    if (!p.name) continue;
    const [x, y] = pictureToBay(p.px, p.py);
    if (inBay(x, y)) continue;
    const standing = stood.get(`${p.provinceIndex}|${p.id}`), pixel = standing ? { x: standing.x, y: standing.y } : capitalStandsAt(p);
    // A place with a pixel is inked on it: a press on the mark picks that pixel and the journey goes there. Its own point
    // can lie a few pixels off, out at sea, and a port's up to SHORE_REACH pixels off, where its shore is.
    const inkPoint = pixel ? [pixel.x + 0.5, pixel.y + 0.5] : [x, y];
    const isCapital = capital.has(`${p.province}|${p.name}`), k = isCapital ? CAPITALS.findIndex((cap) => cap.name === p.name) : -1;
    // WW7-6: its map id - the seat's key (scenes/tamrielPlacesHost.js seatPlaces: a capital's its centre's, a city's its own).
    // BAY-LEFT-MAPS (C11): whether it is a port, by its provider's word as the registry reads it (world/pastBayRows.js): the
    // place as it stands - the lore's port a port only on its shore (TESA6, world/arenaPlaces.js standArenaPixels), the lore's
    // word where no host stands the places - and a capital's whose own place is one, or whose harbour's canal is open
    // (NIBEN-SEA)
    const port = (standing ? standing.port : !!p.port) || (k >= 0 && capitalCanalOpen(k));
    out.push({ name: p.name, province: p.province, capital: isCapital, kind: p.kind, x: inkPoint[0], y: inkPoint[1], pixel, mapId: k >= 0 ? capitalPlaceId(k, 0) : arenaPlaceId(p), port });
  }
  return out;
}

/** BAY-LEFT-MAPS (AUDIT LEFT IN THE BAY C9): THE FIND BOX'S PLACES PAST THE BAY - the ink's cities (every named place the
 *  continent's sheet inks: Arena's and the capitals), each on the pixel the world stands it on (`pixel`, else its ink
 *  point's), and a standing capital's slices by their names: the registry's listed rows (world/pastBayRows.js - a capital's
 *  every slice a place of its own), one row a name a capital, the slice of it nearest the centre - its harbour's slice for
 *  its own name (the Imperial City is 625 slices on 14 names; the Waterfront District's is many). Each `{ name, regionName, x, y, port }` - its province's region's name (WW-R's, as the Bay's rows
 *  name theirs: Cyrodiil, not the painting's Imperial Province), and whether it is a port (the city's own word,
 *  arenaInkCities; a capital's harbour slice its capital's). The find box's index read MAPS.BSA's 62 regions alone.
 *  @param {?{ cities: any[] }} ink */
export function tamrielFindRows(ink) {
  const out = [];
  for (const c of ink?.cities ?? []) {
    const x = c.pixel ? c.pixel.x : Math.floor(c.x), y = c.pixel ? c.pixel.y : Math.floor(c.y);
    const regionName = REGION_NAMES[regionOfTheatre(THEATRE_KEYS.indexOf(c.province))] ?? provinceByKey(c.province)?.name ?? '';
    out.push({ name: c.name, regionName, x, y, port: !!c.port });
    const k = c.capital && c.pixel ? CAPITALS.findIndex((cap) => cap.name === c.name && cap.province === c.province) : -1;
    if (k < 0) continue;
    const cap = CAPITALS[k], seen = new Set([c.name]), harbour = capitalHarbourSlice(cap);
    // the harbour's slice first - its name's row its own, a port where its capital is (the registry's) - then nearest the centre
    const slices = capitalSpanPixels(k).map((p, s) => ({ p, s, d: s === harbour ? -1 : Math.hypot(p.x - x, p.y - y) })).sort((a, b) => a.d - b.d || a.s - b.s);
    for (const { p, s } of slices) {
      const name = capitalSliceName(cap, s);
      if (!name || seen.has(name)) continue;
      seen.add(name);
      out.push({ name, regionName, x: p.x, y: p.y, port: s === harbour && !!c.port });
    }
  }
  return out;
}

/** FIND-FOUND (Discord, 2026-10-31: a quest's town "Helbenar" not in the find box): THE FIND BOX'S FOUND PLACES PAST THE
 *  BAY - the countryside's and the lairs' (TESA7, TESA8) are a pixel's roll and no list, so the box finds one once the
 *  player has found it, as the Bay's box finds a discovered place. `found` is the store's rows (systems/discovery.js
 *  foundMadePlaces); each row its pixel read back off its map id, the Bay's own ids and any other lane left out. The
 *  store keeps the name a place was found under, and online a lair has another each day: `nameNow` answers a pixel's
 *  place's name as it stands now, so the box never sends a player to a dungeon that goes by another name.
 *  @param {ReadonlyArray<{ mapId: number, regionName: string, locationName: string }>} found
 *  @param {?((x: number, y: number) => string)} [nameNow] */
export function tamrielFoundRows(found, nameNow = null) {
  const out = [];
  for (const f of found ?? []) {
    const p = countryPixelOfId(f.mapId) ?? lairPixelOfId(f.mapId);
    if (!p || inBay(p.x, p.y)) continue;
    const lairNameNow = lairPixelOfId(f.mapId) ? nameNow?.(p.x, p.y) : '';
    out.push({ name: lairNameNow || f.locationName, regionName: f.regionName ?? '', x: p.x, y: p.y, port: false });
  }
  return out;
}

/** The find box's quest places past the Bay. A quest's remote site there (a person's home, a dungeon) may be a
 *  countryside place or a lair the player has never found, and the box otherwise lists only found ones, so the place
 *  the journal names could not be looked up. In the Bay such places are baked discovered and findable by name; past it
 *  the quest's own site, which carries its pixel, is the row. `sites` the quests' site details; one name per pixel.
 *  @param {Iterable<{ locationName?: string, regionName?: string, worldPixel?: { x: number, y: number } }>} sites */
export function tamrielQuestRows(sites) {
  const out = [], seen = new Set();
  for (const site of sites ?? []) {
    const pixel = site?.worldPixel, name = site?.locationName;
    if (!name || !pixel || !Number.isInteger(pixel.x) || !Number.isInteger(pixel.y) || inBay(pixel.x, pixel.y)) continue;
    const key = `${name}\n${pixel.x},${pixel.y}`;
    if (seen.has(key)) continue;
    seen.add(key);
    out.push({ name, regionName: site.regionName ?? '', x: pixel.x, y: pixel.y, port: false });
  }
  return out;
}

/** TESA15: what a rectangle's paint past the Bay reads, as a word - each tile's roads' install and places' add, the
 *  greatest of each over the tiles it and its rim reach: the same word, the same paint (ui/tamrielTiles.js keeps it). */
export function pastBayStamp(x0, y0, x1, y1) {
  const tiles = arenaRoadTiles();
  let r = 0, p = 0;
  for (let ty = Math.floor(y0 / ROAD_TILE) - 1; ty <= Math.floor(y1 / ROAD_TILE) + 1; ty++) {
    for (let tx = Math.floor(x0 / ROAD_TILE) - 1; tx <= Math.floor(x1 / ROAD_TILE) + 1; tx++) {
      r = Math.max(r, tiles.get(roadTileKey(tx, ty)) ?? 0);
      p = Math.max(p, pastBayPlacesStamp(tx, ty));
    }
  }
  return `${r}|${p}|${watersInkVersion()}|${discoveryGeneration()}`;   // MAP-WATERS: and the waters' install - AUDIT TAMRIEL-WIDE D2: and a find, which inks its place
}

/** TESA13: THE COUNTRYSIDE'S AND THE LAIRS' MARKS IN A VIEW - each place the host's atlas holds on the view's pixels
 *  (world/tamrielAtlas.js placesIn, within the continent's frame) that the band inks and no filter hides - the Bay's own
 *  laws for its marks (travelMapWindow getPixelColorIndex, inkMap BAND_MARKS and markKind) - as `{ place, kind, x, y }`
 *  on the pixel's centre, in the sheet's coordinates. None at far: far inks the cities alone, and none is the
 *  countryside's. No discovery law: every place past the Bay is inked, as TESA1's are. BAY-LEFT-MAPS (C11): none under
 *  the Ports filter (`portsOnly`, the travel map's Ports button) - the countryside and the lairs stand no harbour (TESA7),
 *  and on the Bay the filter keeps a port's mark alone.
 *  @param {{ox:number,oy:number,scale:number}} view @param {?PlacesIn} placesIn
 *  @param {{ paperW: number, paperH: number, band?: string, filters?: any, portsOnly?: boolean, frame?: ?{ x0: number, y0: number, w: number, h: number } }} opts */
export function tamrielMarksIn(view, placesIn, opts) {
  const { paperW, paperH, band = zoomBand(view.scale), filters = {}, frame = null } = opts;
  if (!placesIn || band === 'far' || opts.portsOnly) return [];
  const shown = BAND_MARKS[band] ?? BAND_MARKS.near;
  let x0 = Math.floor(view.ox), y0 = Math.floor(view.oy);
  let x1 = Math.ceil(view.ox + paperW / view.scale), y1 = Math.ceil(view.oy + paperH / view.scale);
  if (frame) {
    x0 = Math.max(x0, Math.floor(frame.x0)); y0 = Math.max(y0, Math.floor(frame.y0));
    x1 = Math.min(x1, Math.ceil(frame.x0 + frame.w)); y1 = Math.min(y1, Math.ceil(frame.y0 + frame.h));
  }
  const out = [];
  for (const place of placesIn(x0, y0, x1, y1)) {
    const colorIndex = getPixelColorIndex(place.type, filters);
    if (colorIndex < 0 || !shown.has(colorIndex)) continue;
    out.push({ place, kind: markKind(colorIndex), x: place.x + 0.5, y: place.y + 0.5 });
  }
  return out;
}

/** TESA13: the countryside's or a lair's mark within CITY_HIT_PX of a sheet point, among the ones the view inks - or
 *  null. @param {{ox:number,oy:number,scale:number}} view @param {?PlacesIn} placesIn
 *  @param {{ band?: string, filters?: any, portsOnly?: boolean, frame?: any }} [opts] */
export function tamrielMarkAt(mx, my, view, placesIn, opts = {}) {
  const reach = CITY_HIT_PX / view.scale;
  if (!placesIn || farInBay(mx, my, reach)) return null;   // AUDIT TESA II M14: a mark on the seam answers from the Bay's side too
  const near = { ox: mx - reach, oy: my - reach, scale: view.scale };
  let best = null, bd = reach;
  for (const m of tamrielMarksIn(near, placesIn, { ...opts, paperW: 2 * CITY_HIT_PX, paperH: 2 * CITY_HIT_PX, band: opts.band ?? zoomBand(view.scale) })) {
    const d = Math.hypot(m.x - mx, m.y - my);
    if (d < bd) { bd = d; best = m; }
  }
  return best;
}

/** TESA10d: the pixel a city of a capital's name and province stands on - a portal's end there and a journey's (TRAVEL-EVERYWHERE) - the capital's, where a host stands the
 *  capitals (world/tamrielCapitals.js capitalsStanding) - or null. */
function capitalStandsAt(city) {
  const at = capitalsStanding() ? capitalPin(city) : null;
  return at ? { x: at.px, y: at.py } : null;
}

/** The continent's city within CITY_HIT_PX of a sheet point (paper pixels at the view's scale), or null - the hover's
 *  read and, TESA2, the press's. */
export function tamrielCityAt(mx, my, view, ink, { filters = {}, continent = false, portsOnly = false } = {}) {
  const reach = CITY_HIT_PX / view.scale;
  if (!ink || farInBay(mx, my, reach)) return null;   // AUDIT TESA II M14: a city on the seam answers from the Bay's side too
  let best = null, bd = reach;
  for (const c of ink.cities) {
    // AUDIT TESA II M7: only a city the sheet inks - under the map's filters, and on the continent the capitals alone
    // (BAY-LEFT-MAPS C11: and under the Ports filter a port alone, as paintTamrielInk inks them)
    if ((continent && !c.capital) || tamrielCityBucket(c, filters) < 0 || (portsOnly && !c.port)) continue;
    const d = Math.hypot(c.x - mx, c.y - my);
    if (d < bd) { bd = d; best = c; }
  }
  return best;
}

/**
 * THE INK MODEL: everything the painter strokes, in the sheet's (Bay) coordinates, clipped to the outside of the
 * Bay's rectangle and stitched to the Bay's own coast ends. Pure over its inputs and the land module's state.
 * @param {{ bayCoast?: Pt[][] }} [deps]
 */
export function buildTamrielInk({ bayCoast = [] } = {}) {
  const rect = { x0: 0, y0: 0, x1: BAY_W, y1: BAY_H };
  const calm = (() => { const [x0, y0] = bayToPicture(0, 0), [x1, y1] = bayToPicture(BAY_W, BAY_H); return { x0, y0, x1, y1 }; })();
  const noise = makeNoise(FRET_SEED);
  const trace = tamrielTrace();
  const traced = trace ? tracedChains(trace) : null;
  /** @type {Pt[][]} */
  let coast = [];
  if (traced) {
    for (const c of traced.coast) for (const piece of clipOutsideRect(c, rect)) coast.push(...dropEdgeRuns(piece, rect));
  } else {
    const rings = [closedRing(COAST), ...Object.values(ISLANDS).map((r) => closedRing(r))];
    for (const r of rings) for (const c of clipOutsideRect(chainToBay(fretRing(r, calm, noise)), rect)) coast.push(roundCorners(c, 6));
  }
  const ends = bayCoastEnds(bayCoast);
  const stitched = stitchToBay(coast, ends);
  coast = stitched.chains;
  const borders = [];
  if (traced) for (const c of traced.borders) for (const piece of clipOutsideRect(c, rect)) borders.push(piece);
  else for (const b of Object.values(BORDERS)) for (const c of clipOutsideRect(chainToBay(pts(b.run)), rect)) borders.push(roundCorners(c, 12));
  const rivers = [];
  // TAMRIEL4: on the trace the rivers are the picture's own - the Niben, Lake Rumare and the rest it paints are its
  // water, inked as its coast. The lore map's six (TAMRIEL1) were drawn from memory as straight runs, and on the
  // picture half of them ran out across the sea; they stand on the authored shape alone.
  if (!traced) for (const rv of RIVERS) for (const c of clipOutsideRect(chainToBay(rv.pts.map(([x, y]) => ({ x, y }))), rect)) rivers.push(roundCorners(c, 12));
  const carets = [];
  // the ranges are authored; on the trace a caret stands only where the picture has land
  for (const rg of MOUNTAIN_RANGES) for (const c of rangeCarets(rg, noise)) { if (traced && !provinceKeyAt(c.x, c.y)) continue; const q = toBay(c); if (!inBay(q.x, q.y)) carets.push({ ...c, x: q.x, y: q.y }); }
  const provinces = traced
    ? traced.labels.map((l) => { const p = provinceByKey(l.key); const [x, y] = pictureToBay(l.px, l.py); return { key: l.key, name: p?.name ?? l.key, x, y }; })
    : PROVINCES.map((p) => { const [x, y] = pictureToBay(p.label[0], p.label[1]); return { key: p.key, name: p.name, x, y }; });
  const seas = SEAS.map((s) => { const [x, y] = pictureToBay(s.at[0], s.at[1]); return { name: s.name, x, y }; })
    .filter((s) => !traced || !provinceKeyAt(...bayToPicture(s.x, s.y)));   // a sea's name on the picture's land is left off
  // TESA1: the places past the Bay where the trace stands them (TESA12: the port's own); TAMRIEL1's authored cities else
  const arena = traced ? arenaPlaces() : null;
  const cities = arena ? arenaInkCities(arena) : CITIES.map((c) => {
    const pixel = capitalStandsAt(c);   // TESA10d: a capital the world stands is inked on its pixel - on the teleport map a portal's end, on the travel map a journey's (TRAVEL-EVERYWHERE)
    if (pixel) return { name: c.name, province: c.province, capital: !!c.capital, kind: null, x: pixel.x + 0.5, y: pixel.y + 0.5, pixel };
    const at = placeCity(c); if (!at) return null; const [x, y] = pictureToBay(at[0], at[1]); return { name: c.name, province: c.province, capital: !!c.capital, kind: null, x, y };
  })
    .filter((c) => c && !inBay(c.x, c.y));
  const frame = tamrielFrameInBay();
  // the landmarks' and the waters' names stand where the lore land puts them, so only on its trace
  const landmarks = traced ? landmarkNames() : [];
  // TESA15: the roads past the Bay are no part of it - they are inked a tile at a time as they land (arenaRoadInkAt)
  return { coast, borders, rivers, carets, provinces, seas, cities, landmarks, frame, joined: stitched.joined, bayEnds: ends.length, traced: !!traced, arena: !!arena, version: tamrielLandVersion(), arenaVersion: arenaPlacesVersion(), capitalsVersion: capitalsVersion() };
}

/** ONE model a data set and a trace: keyed by the Bay model's own coast array (the window mints one per WOODS
 *  buffer), rebuilt when the land module's version moves (TAMRIEL3: the trace lands after the boot, the fit with it). */
const _inks = new WeakMap();
const _noBay = { ink: null };
/**
 * The continent's ink for a Bay model, or null while a map worker still makes the Bay's lines or the continent's.
 * @param {any} bayModel
 */
export function tamrielInkFor(bayModel) {
  if (bayModel?.isPending || isTracedOut()) return null;
  const key = bayModel?.coast;
  const v = tamrielLandVersion(), a = arenaPlacesVersion(), c = capitalsVersion();   // TESA1: the places' standing moved rebuilds it too; TESA10d: the capitals standing (TESA15: the roads are their own tiles')
  const stale = (ink) => !ink || ink.version !== v || ink.arenaVersion !== a || ink.capitalsVersion !== c;
  if (!key) { if (stale(_noBay.ink)) _noBay.ink = buildTamrielInk(); return _noBay.ink; }
  let ink = _inks.get(key);
  if (stale(ink)) { ink = { ...buildTamrielInk({ bayCoast: key }), bayCapitals: bayCapitals(bayModel) }; _inks.set(key, ink); }
  return ink;
}

/** REGION-LINES: the Bay's capitals - the three kingdoms' own cities (systems/region/regionHubs.js HUB_CAPITALS) - as the
 *  continent's layer names a capital, so out on the continent the Bay stands as every other province does.
 *  @param {{ marks?: Array<{ kind: string, name?: string, x: number, y: number, summary?: any }> }} bayModel */
export function bayCapitals(bayModel) {
  return (bayModel?.marks ?? []).filter((m) => m.kind === 'city' && HUB_CAPITALS.includes(m.name ?? '')).map((m) => ({ name: m.name, x: m.x, y: m.y, capital: true, kind: 'city-state', mapId: m.summary?.mapID ?? m.summary?.mapId ?? null }));   // WW7-6: its seat's key
}

// ── THE PAINT ───────────────────────────────────────────────────

/** Does the view reach past the Bay's own ground? ONE rectangle test - the whole of this layer's cost while the
 *  sheet shows the Bay. */
export function viewLeavesBay(view, paperW, paperH) {
  const s = view.scale;
  return view.ox < 0 || view.oy < 0 || view.ox + paperW / s > BAY_W || view.oy + paperH / s > BAY_H;
}

/** Is the sheet out on the continent - zoomed past CONTINENT_BELOW of the Bay's own fit? */
export const onContinent = (scale, bayFit) => scale < bayFit * CONTINENT_BELOW;

/**
 * The places' marks a view past the Bay inks, a glyph's reach round it: none out on the continent, where the capitals
 * stand alone. The page's half of the paint (the bucket a place is in is the classic window's law), so a map worker is
 * handed the list.
 * @param {{ox:number,oy:number,scale:number}} view
 * @param {{ paperW: number, paperH: number, band?: string, continent?: boolean, filters?: any, portsOnly?: boolean,
 *   placesIn?: ?PlacesIn, frame?: ?{ x0: number, y0: number, w: number, h: number } }} opts
 * @returns {import('./ink/pastBayPaint.js').PlaceMark[]}
 */
export function pastBayMarks(view, opts) {
  if (opts.continent) return [];
  const pad = MARK_REACH_PX / view.scale;
  const near = { ox: view.ox - pad, oy: view.oy - pad, scale: view.scale };
  const { band, filters, portsOnly = false, frame = null } = opts;
  const marks = tamrielMarksIn(near, opts.placesIn ?? null, {
    paperW: opts.paperW + 2 * MARK_REACH_PX, paperH: opts.paperH + 2 * MARK_REACH_PX, band: band ?? zoomBand(view.scale), filters, portsOnly, frame,
  });
  return marks.map(({ kind, x, y }) => ({ kind, x, y }));
}
/**
 * The land past the Bay painted into a view (ink/pastBayPaint.js) with its places' marks read here. Handed a tile's `job`
 * it answers its paint as steps, so a frame's budget is read between them; with none it paints whole.
 * @param {CanvasRenderingContext2D} ctx @param {{ox:number,oy:number,scale:number}} view
 * @param {{ paperW: number, paperH: number, band?: string, continent?: boolean, filters?: any, inks?: any, portsOnly?: boolean,
 *   placesIn?: ?PlacesIn, frame?: ?{ x0: number, y0: number, w: number, h: number } }} opts
 * @param {?import('./ink/pastBayPaint.js').PaintJob} [job]
 */
export function paintPastBay(ctx, view, opts, job = null) {
  const steps = pastBayJob(ctx, view, { ...opts, marks: () => pastBayMarks(view, opts) }, job);
  if (job) return steps;
  ctx.save();
  drain(steps);
  ctx.restore();
  return undefined;
}

/** MAP-WHOLE (ui/tamrielTiles.js BASE_SCALE): the base's paint - the continent's whole frame out on the continent, under
 *  the view's own filters and hues (its key is theirs), its words read again when the roads' installs or the places'
 *  adds move. */
export function baseOf(past, ink) {
  if (!ink.frame) return null;
  return { key: `far|1|${JSON.stringify(past.filters)}|${JSON.stringify(past.inks)}`, paint: { ...past, band: 'far', continent: true }, frame: ink.frame, version: `${arenaRoadsVersion()}|${pastBayPlacesVersion()}|${watersInkVersion()}` };
}

/** REGION-LINES: the provinces' line (PROVINCE_PEN) - halo, then the stroke, solid. */
function provinceLines(ctx, view, paperW, paperH, chains) {
  const { stroke } = penOf(ctx, view, paperW, paperH);
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';
  stroke(chains, PROVINCE_PEN.halo, PEN.halo);
  stroke(chains, PROVINCE_PEN.line, PEN.line);
}

/** What the past-Bay tiles' words are made of (pastBayStamp), as one: while it stands no tile's word is read again. */
const pastBayVersion = () => `${arenaRoadsVersion()}|${pastBayPlacesVersion()}|${watersInkVersion()}|${discoveryGeneration()}`;

/**
 * The continent onto the sheet, over the Bay's own static ink (which clears the canvas first, so this comes after).
 * Answers whether anything was painted.
 * @param {CanvasRenderingContext2D} ctx @param {{ox:number,oy:number,scale:number}} view
 * @param {ReturnType<typeof buildTamrielInk>} ink
 * TESA13: the roads past the Bay, and the countryside's and the lairs' marks where the window hands its places
 * (`placesIn`), under the band and the filters the Bay's own ink keeps (`band`, `filters`, each kind's ink in `inks`) -
 * TESA15: off the window's kept tiles (`tiles`, at its `dpr`) where it keeps them.
 * @param {{ paperW: number, paperH: number, continent?: boolean, bayFit?: number, band?: string, filters?: any,
 *   inks?: any, placesIn?: ?PlacesIn, tiles?: ?ReturnType<typeof import('./tamrielTiles.js').createTamrielTiles>, dpr?: number,
 *   under?: () => void, part?: 'under' | 'roads' | 'over', settling?: boolean, seatAt?: (city: any) => any,
 *   nameless?: ?((c: any) => boolean), portsOnly?: boolean }} opts - `under` painted under the names, `nameless` a city
 *   the window names itself. ZOOM-FAST: `part` one third alone (the land, the roads' tiles, or over them) - so the window keeps the first
 *   and the last on layers of their own and a frame that only paints the roads' owed tiles is three drawImages; `settling` (the view's scale still moving) paints no
 *   tile, only the kept ones and their stand-ins. WW7-6: `seatAt` the seat a city is (its `mapId`, the seat's key), or
 *   null - ringed under its glyph. BAY-LEFT-MAPS (C11): `portsOnly` the travel map's Ports filter - a port alone inked, as
 *   on the Bay - and a port's anchor beside its glyph in to the Bay's own scale.
 */
export function paintTamrielInk(ctx, view, ink, opts) {
  const { paperW, paperH } = opts;
  if (!ink) return false;
  const part = opts.part ?? null;
  const s = view.scale;
  const continent = opts.continent ?? false;
  const band = opts.band ?? zoomBand(s);
  // TESA13: the roads, the tracks, the countryside and the lairs past the Bay
  const past = { paperW, paperH, band, continent, filters: opts.filters ?? {}, inks: opts.inks ?? null, placesIn: opts.placesIn ?? null, frame: ink.frame, portsOnly: !!opts.portsOnly };   // BAY-LEFT-MAPS C11: the Ports filter
  if (!viewLeavesBay(view, paperW, paperH)) {
    if (!part || part === 'roads') opts.tiles?.prepare?.(baseOf(past, ink), opts.dpr ?? 1);   // their stand-ins, before the first zoom out
    return false;
  }
  const { visible, stroke } = penOf(ctx, view, paperW, paperH);
  ctx.save();
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';
  if (!part || part === 'under') {
    // the shore, in the Bay's own hand
    stroke(ink.coast, Math.max(3, s * 1.6), PEN.wash);
    stroke(ink.coast, 1.3, PEN.line);
    // the high ground: the lattice thinned so a caret never lands under its neighbour
    const unit = s * tamrielFit().ppu * CARET_LATTICE;   // paper px between lattice points
    const k = Math.max(1, Math.ceil(5 / Math.max(unit, 1e-6)));
    const caret = Math.max(2.5, Math.min(7, s * 0.9));
    ctx.strokeStyle = PEN.relief;
    ctx.lineWidth = 1;
    ctx.beginPath();
    for (const h of ink.carets) {
      if (h.ix % k !== 0 || h.iy % k !== 0 || !visible(h.x, h.y)) continue;
      const [x, y] = toPaper(view, h.x, h.y);
      const c = h.peak ? caret * 1.3 : caret;
      ctx.moveTo(x - c, y + c * 0.6); ctx.lineTo(x, y - c * 0.6); ctx.lineTo(x + c, y + c * 0.6);
    }
    ctx.stroke();
    // the rivers (REGION-LINES: the provinces' borders are drawn over the roads' web, below)
    stroke(ink.rivers, 1, PEN.soft);
  }
  // TESA15: the roads and the marks off the window's kept tiles of them (ui/tamrielTiles.js, paintPastBay's paint a tile
  // at a time), or painted here where it keeps none
  if (!part || part === 'roads') {
    if (opts.tiles) opts.tiles.draw(ctx, view, { paperW, paperH, dpr: opts.dpr ?? 1, key: `${band}|${continent ? 1 : 0}|${JSON.stringify(past.filters)}|${JSON.stringify(past.inks)}|${past.portsOnly ? 1 : 0}`, paint: past, ...(opts.settling ? { budgetMs: 0, force: false } : {}), version: pastBayVersion(), base: baseOf(past, ink) });
    else paintPastBay(ctx, view, past);
  }
  if (part && part !== 'over') { ctx.restore(); return true; }
  // REGION-LINES (the owner: "Theres no visible region lines", then a map of Tamriel each province cleanly parted: "This is
  // what I mean by region lines. Each region distinctly separated"): the provinces' borders - the regions past the Bay
  // (WW-R) - solid on a halo (PROVINCE_PEN), OVER the roads' web (under it, in the tracks' own pen, a border read as one
  // more track). High Rock and Hammerfell need none on the Bay: its water and the Bjoulsae part them on Daggerfall's own
  // map. The 43 biome zones' borders stood here a day and were withdrawn (2026-10-25, the owner: "Those are just random
  // lines"): unnamed, wandering through the land, they told a player nothing
  provinceLines(ctx, view, paperW, paperH, ink.borders);
  opts.under?.();   // what the window lays over the land and under its names (Cyrodiil's tiers and halls)
  // the Bay's own edge: a faint dotted frame, so the player sees where the data's ground ends
  const bay = [{ x: 0, y: 0 }, { x: BAY_W, y: 0 }, { x: BAY_W, y: BAY_H }, { x: 0, y: BAY_H }, { x: 0, y: 0 }];
  stroke([bay], 1, PEN.wash, [2, 4]);
  // the cities: every capital at any zoom, the rest once the sheet is in to the Bay's own scale
  const all = !continent;
  ctx.textBaseline = 'alphabetic';
  ctx.textAlign = 'left';
  const named = [], marks = [];
  for (const c of continent && ink.bayCapitals ? ink.cities.concat(ink.bayCapitals) : ink.cities) {   // REGION-LINES: the Bay's capitals out on the continent
    if (!c.capital && !all) continue;
    if (!visible(c.x, c.y)) continue;
    // TESA1: a place past the Bay by its kind - AUDIT TESA II M7: its bucket under the map's filters, its glyph that
    // bucket's and in its classic hue (MAP-KEY), as the Bay's own towns and the countryside's
    const bucket = tamrielCityBucket(c, opts.filters ?? {});
    if (bucket < 0) continue;
    // BAY-LEFT-MAPS (AUDIT LEFT IN THE BAY C11): the Ports filter keeps a port alone, as the Bay's own marks (heldMap.js
    // _discovered, portsFilterAllows) - and a port's anchor beside its glyph wherever the sheet is in to the Bay's own scale
    // (inkMap paintHarbour, PORT-MAP's: out on the continent the Bay draws none either, REGION-LINES)
    if (opts.portsOnly && !c.port) continue;
    const glyph = markKind(bucket);
    const [x, y] = toPaper(view, c.x, c.y);
    marks.push({ kind: glyph, seat: c.mapId != null ? opts.seatAt?.(c) ?? null : null, x, y, port: all && !!c.port });   // WW7-6: its seat's ring under its glyph
    if (!opts.nameless?.(c)) named.push([c, x, y]);   // a name the window letters itself (the tiers' map's)
  }
  // WW7-6: a seat's ring past the Bay as the Bay rings its own (inkMap paintSeatRing, Seats-Arc 3.3) - under the glyph
  for (const m of marks) if (m.seat) paintSeatRing(ctx, m.x, m.y, markReach(m), seatMapMark(m.seat));
  for (const m of marks) paintGlyph(ctx, m.kind, m.x, m.y, true);
  for (const m of marks) paintGlyph(ctx, m.kind, m.x, m.y, false, opts.inks?.[m.kind]);   // AUDIT TESA II M7: in its classic hue (MAP-KEY)
  for (const m of marks) if (m.port) paintHarbour(ctx, m.x, m.y, true);   // BAY-LEFT-MAPS C11: a port's anchor, beside its glyph
  const size = continent ? 11 : 12;
  ctx.font = `${size}px ${NAME_FACE}`;
  ctx.strokeStyle = PEN.halo;
  ctx.lineWidth = 2 * HALO_PEN;
  for (const [c, x, y] of named) ctx.strokeText(c.name, x + (c.capital ? 8 : 5), y + 4);
  ctx.fillStyle = PEN.name;
  for (const [c, x, y] of named) ctx.fillText(c.name, x + (c.capital ? 8 : 5), y + 4);
  // the provinces' names, and the seas'
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  // REGION-LINES: each province's name on a halo of the parchment, as a place's is - over the roads' web the bare name
  // was lost, and the name is what tells one parted province from the next
  ctx.font = `300 ${continent ? 18 : 19}px ${NAME_FACE}`;
  const shown = ink.provinces.filter((p) => visible(p.x, p.y, 60)).map((p) => [spacedName(p.name), ...toPaper(view, p.x, p.y)]);
  ctx.strokeStyle = PEN.halo;
  ctx.lineWidth = 3 * HALO_PEN;
  for (const [name, x, y] of shown) ctx.strokeText(name, x, y);
  ctx.fillStyle = PEN.region;
  for (const [name, x, y] of shown) ctx.fillText(name, x, y);
  ctx.fillStyle = PEN.soft;
  ctx.font = `italic 300 ${continent ? 13 : 16}px ${NAME_FACE}`;
  for (const sea of ink.seas) {
    if (!visible(sea.x, sea.y, 60)) continue;
    const [x, y] = toPaper(view, sea.x, sea.y);
    ctx.fillText(spacedName(sea.name), x, y);
  }
  // in to the Bay's own scale, the landmarks', the lakes' and the rivers' names
  if (!continent && ink.landmarks?.length) paintLandmarkNames(ctx, view, ink.landmarks, visible);
  ctx.restore();
  return true;
}

/**
 * What a hover over the continent answers: a city within CITY_HIT_PX, else (TESA13) a mark of the countryside's or a
 * lair's the view inks (`marks`: the window's places, band and filters; TESA15: its name `nameOf` the host's roll - the
 * places the roads' regions laid carry none), else the province, else the sea - or null on the
 * Bay's own ground (the Bay's reads are the window's).
 * @param {number} mx @param {number} my sheet coordinates @param {{ox:number,oy:number,scale:number}} view
 * @param {?ReturnType<typeof buildTamrielInk>} [ink]
 * @param {?{ placesIn: ?PlacesIn, nameOf?: ?((x: number, y: number) => string), band?: string, filters?: any, portsOnly?: boolean, continent?: boolean }} [marks]
 */
export function tamrielPlaceAt(mx, my, view, ink = null, marks = null) {
  return tamrielHoverAt(mx, my, view, ink, marks)?.label ?? null;
}
/** AUDIT TESA II M8, M14: tamrielPlaceAt's answer and what it answers ON - `{ on: 'city' | 'mark' | 'land' | 'sea', label }`,
 *  a mark's with its `name` and world `pixel` - so the window can hand bare land its ore card as the Bay's own ground has, and ask the
 *  seam: a city's or a mark's glyph past the Bay answers within its reach though the pointer is on the Bay's side of the
 *  edge (the Bay's own reads come first; the land and the sea answer past the Bay alone).
 *  `marks.continent`: on the continent the cities' hover is the capitals', as the sheet inks them. */
export function tamrielHoverAt(mx, my, view, ink = null, marks = null) {
  const best = tamrielCityAt(mx, my, view, ink, { filters: marks?.filters ?? {}, continent: !!marks?.continent, portsOnly: !!marks?.portsOnly });   // BAY-LEFT-MAPS C11: the Ports filter
  if (best) return { on: 'city', label: TAMRIEL_TEXT.city(provinceByKey(best.province)?.name ?? best.province, best.name, best.kind) };
  // TESA13: a mark of the countryside's or a lair's the view inks, named with its kind in DFU's own words - its province
  // its own pixel's (AUDIT TESA II M14: the pointer may stand on the Bay's side)
  const mark = marks ? tamrielMarkAt(mx, my, view, marks.placesIn, { ...marks, frame: ink?.frame ?? null }) : null;
  if (mark) {
    const mk = provinceKeyAt(...bayToPicture(mark.x, mark.y));
    const name = mark.place.name ?? marks?.nameOf?.(mark.place.x, mark.place.y) ?? '';
    return { on: 'mark', label: TAMRIEL_TEXT.city(provinceByKey(mk)?.name ?? TAMRIEL_TEXT.beyond, name, locationTypeName(mark.place.type)), name, pixel: { x: mark.place.x, y: mark.place.y } };   // OW-PAST-BAY: the pixel a press walks to
  }
  if (inBay(mx, my)) return null;
  const [px, py] = bayToPicture(mx, my);
  const key = provinceKeyAt(px, py);
  if (key) {
    // in to the Bay's own scale, the land names the lake, the river or the landmark under the pointer
    const named = !marks?.continent && ink?.landmarks?.length ? landmarkNameAt(mx, my, view.scale) : null;
    const province = provinceByKey(key)?.name ?? key;
    return { on: 'land', label: named ? TAMRIEL_TEXT.city(province, named) : TAMRIEL_TEXT.land(province) };
  }
  const sea = seaAt(px, py);
  return sea ? { on: 'sea', label: TAMRIEL_TEXT.sea(sea.name) } : null;
}
/** AUDIT TESA II M14: a point on the Bay's own ground further than `reach` from its edge - none of the land past the Bay's
 *  glyphs reaches it. */
const farInBay = (x, y, reach) => inBay(x, y) && Math.min(x, BAY_W - x, y, BAY_H - y) >= reach;
