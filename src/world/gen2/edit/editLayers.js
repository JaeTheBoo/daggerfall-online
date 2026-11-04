// WG2 THE EDITOR'S MODEL: a designer's changes as data, never written
// into the bake - named layers of operations (brushes on the ground, biome paint, roads, settlements, a building moved
// or removed), applied in order over the bake by `editedSampler`. The ground's changes are kept as patches filed by
// 16-pixel tile, so an edit costs what it touches. Every operation says the rectangle it moves, and the stages it
// makes stale downstream (stageGraph.js staleAfter) are the ones the editor bakes again.
import { worldPixelKey } from '../../worldWide/worldGrid.js';
import { smoothExact, fbmExact, seedOf } from '../exact.js';
import { staleAfter } from '../stageGraph.js';
import { TERRAIN_SIZE as PIXEL_M } from '../../terrain/terrainSampler.js';   // a world pixel's metres
import { nearCourse, ROAD_SHOULDER_M } from '../riverLaw.js';
import { isTownOrdinal } from '../settle/buildingRecord.js';

export const PATCH_TILE_PX = 16;
/** The operations and the stage each changes. */
export const OP_STAGE = Object.freeze({ raise: 'erosion', lower: 'erosion', smooth: 'erosion', flatten: 'erosion', noise: 'erosion', river: 'erosion', biome: 'biome', material: 'biome', road: 'settlements', settlement: 'settlements', building: 'settlements', exclude: 'suitability' });
const BRUSHES = new Set(['raise', 'lower', 'smooth', 'flatten', 'noise']);
const square = (value) => value * value;

/** @typedef {{ kind: string, x?: number, y?: number, r?: number, strength?: number, falloff?: string, level?: number, biome?: number, pts?: number[][], width?: number, spec?: any, id?: string, at?: any, remove?: boolean, rect?: any }} Op */
/** @typedef {{ name: string, visible: boolean, locked: boolean, ops: Op[] }} Layer */
/** @typedef {{ format: 'wg2-edit', region: string, base: string, revision: number, layers: Layer[] }} EditDoc */

/** A new document over a bake. @param {string} region @param {string} basePrint @returns {EditDoc} */
export const newDoc = (region, basePrint) => Object.freeze({ format: 'wg2-edit', region, base: basePrint, revision: 0, layers: Object.freeze([layer('Base edits')]) });
/** @param {string} name @returns {Layer} */
export const layer = (name) => Object.freeze({ name, visible: true, locked: false, ops: Object.freeze([]) });

/** An operation's problems, as words. @param {any} operation */
export function opProblems(operation) {
  const out = [];
  if (!operation || !OP_STAGE[operation.kind]) return ['kind'];
  if (BRUSHES.has(operation.kind) || operation.kind === 'biome' || operation.kind === 'material') {
    if (![operation.x, operation.y].every(Number.isFinite)) out.push('at');
    if (!(operation.r > 0 && operation.r <= 4000)) out.push('radius');
    if (BRUSHES.has(operation.kind) && operation.kind !== 'flatten' && !(operation.strength > 0 && operation.strength <= 500)) out.push('strength');
    if (operation.kind === 'flatten' && !Number.isFinite(operation.level)) out.push('level');
    if (operation.falloff && !['smooth', 'linear', 'flat'].includes(operation.falloff)) out.push('falloff');
  }
  if ((operation.kind === 'road' || operation.kind === 'river') && !(Array.isArray(operation.pts) && operation.pts.length >= 2 && operation.pts.every((point) => Number.isFinite(point[0]) && Number.isFinite(point[1])))) out.push('course');
  if (operation.kind === 'road' && !(operation.width > 0 && operation.width <= 30)) out.push('width');
  if (operation.kind === 'river' && !(operation.width > 0 && operation.width <= 200 && operation.depth > 0 && operation.depth <= 30)) out.push('width or depth');
  if (operation.kind === 'settlement' && !(operation.spec && typeof operation.spec.id === 'string')) out.push('settlement');
  if (operation.kind === 'settlement' && !isTownOrdinal(operation.spec?.ordinal)) out.push('ordinal');
  if (operation.kind === 'settlement' && operation.spec?.variant !== undefined && !(Number.isSafeInteger(operation.spec.variant) && operation.spec.variant >= 0)) out.push('variant');
  if (operation.kind === 'building' && typeof operation.id !== 'string') out.push('building');
  return out;
}

/** What a document makes of its region's towns: the settlements its visible layers place, in order, and the buildings
 *  they remove. The editor's view and the bake read a document through this one door. @param {EditDoc|null} doc */
export function docTowns(doc) {
  const visible = (doc?.layers ?? []).filter((layer) => layer.visible);
  const specs = visible.flatMap((layer) => layer.ops.filter((edit) => edit.kind === 'settlement').map((edit) => edit.spec));
  const removed = new Set(visible.flatMap((layer) => layer.ops.filter((edit) => edit.kind === 'building' && edit.remove).map((edit) => edit.id)));
  return { specs, removed };
}
/** A region's towns from its prototypes and a document: every town the document places, one of a prototype's id standing
 *  in that prototype's place - a prototype laid out again by hand (scenes/townLayoutEditor.js). @param {readonly any[]} prototypes @param {EditDoc|null} doc */
export function regionTowns(prototypes, doc) {
  const { specs } = docTowns(doc), ids = new Set(specs.map((spec) => spec.id));
  return [...prototypes.filter((town) => !ids.has(town.id)), ...specs];
}
/** How a town is made and minted: settlementGen.js generateBakedTown, buildingRecord.js mintIds and settlementMapId.
 *  @typedef {{ generate: Function, mint: Function, mapId: Function }} TownLaw */
/** One town made on `ground` and minted under its ordinal's map id from `book`, the buildings in `removed` taken out. Answers
 *  the town and the book it minted. @param {any} ground @param {any} spec @param {any} book @param {Set<string>} removed @param {TownLaw} law */
export function madeTown(ground, spec, book, removed, law) {
  const made = law.generate(ground, spec), mapId = law.mapId(spec.ordinal), minted = law.mint(made.id, mapId, made.buildings, book);
  return { town: { ...made, mapId, ordinal: spec.ordinal, buildings: minted.buildings.filter((/** @type {any} */ b) => !removed.has(b.id)) }, book: minted.book };
}
/** A region's towns as its bake makes them for a document (regionTowns), each on `ground` from its book in `books`, which is
 *  read and never written: the same document makes the same towns however often it is made.
 *  @param {any} ground @param {readonly any[]} prototypes @param {EditDoc|null} doc @param {Map<string, any>} books @param {TownLaw} law */
export function madeTowns(ground, prototypes, doc, books, law) {
  const { removed } = docTowns(doc);
  return regionTowns(prototypes, doc).map((spec) => madeTown(ground, spec, books.get(spec.id), removed, law));
}
/** The ordinal a newly placed town takes: one past every ordinal already given (the prototypes' and the document's).
 *  @param {Iterable<number>} taken */
export const nextOrdinal = (taken) => Math.max(0, ...taken) + 1;

/** The world-pixel rectangle an operation moves. @param {Op} operation */
export function opRect(operation) {
  if (operation.x !== undefined && operation.r !== undefined) { const radius = operation.r / PIXEL_M; return { x: Math.floor(operation.x - radius), y: Math.floor(operation.y - radius), w: Math.ceil(2 * radius) + 2, h: Math.ceil(2 * radius) + 2 }; }
  const pts = operation.pts ?? (operation.at ? [[operation.at.x, operation.at.y]] : operation.spec ? [[operation.spec.x, operation.spec.y]] : operation.rect ? [[operation.rect.x, operation.rect.y], [operation.rect.x + operation.rect.w, operation.rect.y + operation.rect.h]] : []);
  if (!pts.length) return { x: 0, y: 0, w: 0, h: 0 };
  const xValues = pts.map((point) => point[0]), yValues = pts.map((point) => point[1]), margin = operation.kind === 'settlement' ? 1 : 0.2;
  const x = Math.floor(Math.min(...xValues) - margin), y = Math.floor(Math.min(...yValues) - margin);
  return { x, y, w: Math.ceil(Math.max(...xValues) + margin) - x + 1, h: Math.ceil(Math.max(...yValues) + margin) - y + 1 };
}

/** A copy of the document with an operation added to a layer (a locked layer refuses it). @param {EditDoc} doc @param {number} layerIndex @param {Op} operation */
export function addOp(doc, layerIndex, operation) {
  const targetLayer = doc.layers[layerIndex];
  if (!targetLayer || targetLayer.locked) throw new Error(`layer ${layerIndex} is locked or missing`);
  const bad = opProblems(operation);
  if (bad.length) throw new Error(`the operation is not whole: ${bad.join(', ')}`);
  return withLayer(doc, layerIndex, { ...targetLayer, ops: Object.freeze([...targetLayer.ops, Object.freeze({ ...operation })]) });
}
/** @param {EditDoc} doc @param {number} layerIndex @param {Layer} replacement */
export const withLayer = (doc, layerIndex, replacement) => Object.freeze({ ...doc, layers: Object.freeze(doc.layers.map((x, i) => (i === layerIndex ? Object.freeze(replacement) : x))) });
/** @param {EditDoc} doc @param {string} name */
export const addLayer = (doc, name) => Object.freeze({ ...doc, layers: Object.freeze([...doc.layers, layer(name)]) });

/** The weight of a brush at a distance (0..1). */
function falloffAt(operation, distance) {
  const radius = /** @type {number} */ (operation.r), fraction = distance / radius;
  if (fraction >= 1) return 0;
  if (operation.falloff === 'flat') return 1;
  if (operation.falloff === 'linear') return 1 - fraction;
  return 1 - smoothExact(0, 1, fraction);
}

/**
 * The ground's patches from a document's visible brushes, over the bake's grid (`sampler.fields.elev`): a map of tile key
 * to a Float32Array of metres added at each cell of the tile. Brushes apply in layer and operation order, each reading
 * the ground as the ones before it left it (a flatten flattens what a raise raised).
 * @param {EditDoc} doc @param {import('../regionSampler.js').RegionSampler} sampler
 */
export function groundPatches(doc, sampler) {
  const e = sampler.fields.elev, res = e.res, side = PATCH_TILE_PX * res, patches = new Map(), seed = seedOf(sampler.header.seed, 'brush');
  const tileOf = (i, j) => {
    const tileX = Math.floor(i / side), tileY = Math.floor(j / side), k = worldPixelKey(e.x0 + tileX * PATCH_TILE_PX, e.y0 + tileY * PATCH_TILE_PX);
    let patch = patches.get(k);
    if (!patch) patches.set(k, (patch = { tx: tileX, ty: tileY, data: new Float32Array(side * side) }));
    return patch;
  };
  const delta = (i, j) => { const patch = patches.get(worldPixelKey(e.x0 + Math.floor(i / side) * PATCH_TILE_PX, e.y0 + Math.floor(j / side) * PATCH_TILE_PX)); return patch ? patch.data[(j % side) * side + (i % side)] : 0; };
  for (const docLayer of doc.layers) {
    if (!docLayer.visible) continue;
    for (const operation of docLayer.ops) {
      if (!BRUSHES.has(operation.kind)) continue;
      const radiusCells = (/** @type {number} */ (operation.r) / PIXEL_M) * res, [centreColumn, centreRow] = e.cellOf(/** @type {number} */ (operation.x), /** @type {number} */ (operation.y));
      const cells = [];
      for (let j = Math.max(0, Math.floor(centreRow - radiusCells)); j <= Math.min(e.h - 1, Math.ceil(centreRow + radiusCells)); j++) for (let i = Math.max(0, Math.floor(centreColumn - radiusCells)); i <= Math.min(e.w - 1, Math.ceil(centreColumn + radiusCells)); i++) {
        const x = e.x0 + (i + 0.5) / res, y = e.y0 + (j + 0.5) / res, distance = Math.sqrt(square(x - /** @type {number} */ (operation.x)) + square(y - /** @type {number} */ (operation.y))) * PIXEL_M;
        const w = falloffAt(operation, distance);
        if (w > 0) cells.push([i, j, w]);
      }
      const now = (i, j) => e.get(i, j) + delta(i, j);
      const moves = cells.map(([i, j, w]) => {
        const strength = /** @type {number} */ (operation.strength ?? 0);
        if (operation.kind === 'raise') return strength * w;
        if (operation.kind === 'lower') return -strength * w;
        if (operation.kind === 'flatten') return (/** @type {number} */ (operation.level) - now(i, j)) * w;
        if (operation.kind === 'noise') return strength * w * fbmExact(seed, (e.x0 + i / res) * 3, (e.y0 + j / res) * 3, 3);
        let sum = 0;
        for (let b = -1; b <= 1; b++) for (let a = -1; a <= 1; a++) sum += now(i + a, j + b);
        return (sum / 9 - now(i, j)) * Math.min(1, w * strength / 10);
      });
      cells.forEach(([i, j], n) => { const patch = tileOf(i, j); patch.data[(j % side) * side + (i % side)] += moves[n]; });
    }
  }
  return patches;
}

/**
 * A sampler with a document's edits over it: the ground raised or lowered by its patches (bilinear between cells), a
 * painted biome where a brush laid one. The bake is untouched; dropping the document is the bake again.
 * @param {import('../regionSampler.js').RegionSampler} sampler @param {EditDoc} doc
 */
export function editedSampler(sampler, doc) {
  const patches = groundPatches(doc, sampler), e = sampler.fields.elev, res = e.res, side = PATCH_TILE_PX * res;
  const cellDelta = (i, j) => {
    i = i < 0 ? 0 : i >= e.w ? e.w - 1 : i; j = j < 0 ? 0 : j >= e.h ? e.h - 1 : j;
    const patch = patches.get(worldPixelKey(e.x0 + Math.floor(i / side) * PATCH_TILE_PX, e.y0 + Math.floor(j / side) * PATCH_TILE_PX));
    return patch ? patch.data[(j % side) * side + (i % side)] : 0;
  };
  const deltaAt = (x, y) => {
    if (!patches.size) return 0;
    const gridX = (x - e.x0) * res - 0.5, gridY = (y - e.y0) * res - 0.5, i = Math.floor(gridX), j = Math.floor(gridY), fractionX = gridX - i, fractionY = gridY - j;
    const a = cellDelta(i, j) + (cellDelta(i + 1, j) - cellDelta(i, j)) * fractionX, b = cellDelta(i, j + 1) + (cellDelta(i + 1, j + 1) - cellDelta(i, j + 1)) * fractionX;
    return a + (b - a) * fractionY;
  };
  const paints = doc.layers.filter((docLayer) => docLayer.visible).flatMap((docLayer) => docLayer.ops.filter((operation) => operation.kind === 'biome'));
  const ground = (x, y) => sampler.heightAt(x, y) + deltaAt(x, y), ways = authoredCourses(doc, ground);
  // the slope of the bake's land and the patches together: their gradients' sum, never the sum of their slopes
  const gradientAt = (x, y) => {
    const step = 0.5 / res, [slopeX, slopeY] = sampler.gradientAt(x, y);
    return /** @type {[number, number]} */ ([slopeX + (deltaAt(x + step, y) - deltaAt(x - step, y)) / (2 * step * PIXEL_M), slopeY + (deltaAt(x, y + step) - deltaAt(x, y - step)) / (2 * step * PIXEL_M)]);
  };
  return {
    ...sampler, patches, ways,
    heightAt: (x, y) => onCourses(ways, x, y, ground(x, y)),
    waterAt(x, y) {
      for (const river of ways.rivers) { const n = nearM(river.pts, x, y); if (n && n.d < river.width / 2) return { kind: 'river', surface: n.z, river: 'authored' }; }
      return sampler.waterAt(x, y);
    },
    env(x, y) {
      const out = /** @type {any} */ (sampler.env(x, y));
      for (const paint of paints) if (Math.sqrt(square(x - /** @type {number} */ (paint.x)) + square(y - /** @type {number} */ (paint.y))) * PIXEL_M < /** @type {number} */ (paint.r)) out.biome = paint.biome;
      return out;
    },
    gradientAt,
    slopeAt: (x, y) => { const [east, south] = gradientAt(x, y); return Math.sqrt(east * east + south * south); },
  };
}

/** What a document makes stale against its bake: each stage and the rectangle to bake again - the hydrology over the
 *  change's water downstream when `basinOf` is given (continent.js downstreamOf), over the region else.
 *  @param {EditDoc} doc @param {{ x: number, y: number, w: number, h: number }} bounds @param {(r: any) => any} [basinOf] */
export function docStale(doc, bounds, basinOf = undefined) {
  /** @type {Map<string, any>} */
  const out = new Map();
  for (const docLayer of doc.layers) if (docLayer.visible) for (const operation of docLayer.ops) {
    for (const [stage, rect] of staleAfter(/** @type {any} */ (OP_STAGE[operation.kind]), opRect(operation), bounds, { self: true, basinOf })) {
      const was = out.get(stage);
      out.set(stage, was ? { x: Math.min(was.x, rect.x), y: Math.min(was.y, rect.y), w: Math.max(was.x + was.w, rect.x + rect.w) - Math.min(was.x, rect.x), h: Math.max(was.y + was.h, rect.y + rect.h) - Math.min(was.y, rect.y) } : rect);
    }
  }
  return out;
}

/** A hand river's banks past its channel, metres (a road's shoulder is riverLaw.js ROAD_SHOULDER_M). */
export const BANK_M = 10;
/** A course's points every this many metres, for its level. */
const COURSE_STEP_M = 8;

/**
 * The visible layers' roads and hand-drawn rivers as courses over the ground `heightAt`: a road's level the ground along
 * it smoothed (five points about each), a river's surface the ground along it, held so it never rises downstream (the
 * drawing's first point is its source). Each point [x, y, z] in world pixels and metres.
 * @param {EditDoc} doc @param {(x: number, y: number) => number} heightAt
 */
export function authoredCourses(doc, heightAt) {
  const roads = [], rivers = [];
  for (const docLayer of doc.layers) {
    if (!docLayer.visible) continue;
    for (const operation of docLayer.ops) {
      if (operation.kind !== 'road' && operation.kind !== 'river') continue;
      const pts = densify(/** @type {number[][]} */ (operation.pts), COURSE_STEP_M / PIXEL_M), heights = pts.map(([x, y]) => heightAt(x, y));
      if (operation.kind === 'road') {
        const z = heights.map((_, i) => { let sum = 0, n = 0; for (let k = Math.max(0, i - 2); k <= Math.min(heights.length - 1, i + 2); k++) { sum += heights[k]; n++; } return sum / n; });
        roads.push({ width: /** @type {number} */ (operation.width), pts: pts.map(([x, y], i) => [x, y, z[i]]) });
      } else {
        let surface = Infinity;
        rivers.push({ width: /** @type {number} */ (operation.width), depth: /** @type {number} */ (operation.depth), pts: pts.map(([x, y], i) => { surface = Math.min(surface, heights[i] - 0.5); return [x, y, surface]; }) });
      }
    }
  }
  return { roads, rivers };
}
/** A polyline with a point at least every `step` (world pixels). */
function densify(pts, step) {
  const out = [pts[0]];
  for (let i = 1; i < pts.length; i++) {
    const [startX, startY] = pts[i - 1], [endX, endY] = pts[i], n = Math.max(1, Math.ceil(Math.sqrt((endX - startX) * (endX - startX) + (endY - startY) * (endY - startY)) / step));
    for (let k = 1; k <= n; k++) out.push([startX + ((endX - startX) * k) / n, startY + ((endY - startY) * k) / n]);
  }
  return out;
}
/** The nearest point of a course in metres (riverLaw.js nearCourse, its distance in world pixels). @param {number[][]} pts */
const nearM = (pts, x, y) => { const n = nearCourse(pts, x, y); return n ? { d: n.d * PIXEL_M, z: n.z } : null; };
/** The ground at a point with the courses on it: a river's channel cut under its surface with banks over it, a road's
 *  bed eased to its level across its width and shoulder. @param {ReturnType<typeof authoredCourses>} ways */
export function onCourses(ways, x, y, ground) {
  for (const river of ways.rivers) {
    const n = nearM(river.pts, x, y), half = river.width / 2;
    if (!n || n.d >= half + BANK_M) continue;
    if (n.d < half) { const fromMiddle = n.d / half; return Math.min(ground, n.z - river.depth * (1 - fromMiddle * fromMiddle)); }
    const top = Math.max(ground, n.z + 0.4);
    return n.z + 0.4 + (top - n.z - 0.4) * smoothExact(half, half + BANK_M, n.d);
  }
  for (const road of ways.roads) {
    const n = nearM(road.pts, x, y), half = road.width / 2;
    if (!n || n.d >= half + ROAD_SHOULDER_M) continue;
    return n.z + (ground - n.z) * smoothExact(half, half + ROAD_SHOULDER_M, n.d);
  }
  return ground;
}
