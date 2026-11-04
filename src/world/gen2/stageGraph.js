// @ts-check
// THE STAGES AND WHAT EACH READS. World 2.0 is made in this order,
// each stage reading only the stages named in its `reads`. A change to one stage's output marks the stages downstream
// of it stale over the change's rectangle grown by each stage's reach - never the whole world. Hydrology's reach is the
// changed water's own basin, found by the caller (`basinOf`), since a river carries a change to its mouth.

/** Each stage: what it reads, its law's version (raised when its output changes for the same inputs), and how far past
 *  a changed input its own output can move, in world pixels. */
export const STAGE_GRAPH = Object.freeze({
  canon: { reads: [], version: 1, reach: 0 },
  geology: { reads: ['canon'], version: 1, reach: 2 },
  climate: { reads: ['canon', 'geology'], version: 1, reach: 24 },
  erosion: { reads: ['geology', 'climate'], version: 1, reach: 4 },
  hydrology: { reads: ['erosion', 'climate'], version: 1, reach: -1 },
  soil: { reads: ['geology', 'erosion', 'hydrology', 'climate'], version: 1, reach: 1 },
  biome: { reads: ['climate', 'soil', 'hydrology', 'erosion'], version: 1, reach: 1 },
  vegetation: { reads: ['biome', 'soil', 'climate', 'hydrology', 'erosion'], version: 1, reach: 1 },
  resources: { reads: ['geology', 'vegetation', 'hydrology', 'soil'], version: 1, reach: 2 },
  suitability: { reads: ['resources', 'soil', 'hydrology', 'climate', 'erosion', 'biome'], version: 1, reach: 4 },
  settlements: { reads: ['suitability'], version: 2, reach: 0 },
});
/** @type {readonly StageId[]} the order the stages run in - every stage after all it reads */
export const STAGE_ORDER = Object.freeze(/** @type {StageId[]} */ (Object.keys(STAGE_GRAPH)));
/** @typedef {'canon'|'geology'|'climate'|'erosion'|'hydrology'|'soil'|'biome'|'vegetation'|'resources'|'suitability'|'settlements'} StageId */
/** @typedef {{ x: number, y: number, w: number, h: number }} Rect world pixels, x and y the north-west corner */

/** @param {Rect} rect @param {number} margin */
export const grow = (rect, margin) => ({ x: rect.x - margin, y: rect.y - margin, w: rect.w + 2 * margin, h: rect.h + 2 * margin });
/** The smallest rectangle holding both. @param {Rect} a @param {Rect} b */
export const union = (a, b) => {
  const x = Math.min(a.x, b.x), y = Math.min(a.y, b.y);
  return { x, y, w: Math.max(a.x + a.w, b.x + b.w) - x, h: Math.max(a.y + a.h, b.y + b.h) - y };
};
/** The overlap, or null. @param {Rect} a @param {Rect} b */
export const intersect = (a, b) => {
  const x = Math.max(a.x, b.x), y = Math.max(a.y, b.y), x1 = Math.min(a.x + a.w, b.x + b.w), y1 = Math.min(a.y + a.h, b.y + b.h);
  return x1 > x && y1 > y ? { x, y, w: x1 - x, h: y1 - y } : null;
};

/**
 * What a change makes stale: each stage downstream of `stage` (and `stage` itself when `self`) with the rectangle it
 * must be made again over, clipped to `bounds`. `basinOf(rect)` answers the rectangle of the drainage a change in
 * `rect` reaches (its basin and the river to its mouth); without it, hydrology goes stale over all of `bounds`.
 * @param {StageId} stage @param {Rect} rect @param {Rect} bounds
 * @param {{ self?: boolean, basinOf?: (r: Rect) => Rect }} [options]
 * @returns {Map<StageId, Rect>}
 */
export function staleAfter(stage, rect, bounds, options = {}) {
  /** @type {Map<StageId, Rect>} */
  const out = new Map();
  if (options.self) out.set(stage, rect);
  const changed = new Map([[stage, rect]]);
  for (const downstream of STAGE_ORDER) {
    if (downstream === stage) continue;
    let reached = null;
    for (const input of STAGE_GRAPH[downstream].reads) {
      const changedRect = changed.get(/** @type {StageId} */ (input));
      if (changedRect) reached = reached ? union(reached, changedRect) : changedRect;
    }
    if (!reached) continue;
    const reach = STAGE_GRAPH[downstream].reach;
    const grown = reach < 0 ? (options.basinOf ? union(reached, options.basinOf(reached)) : bounds) : grow(reached, reach);
    const clipped = intersect(grown, bounds);
    if (!clipped) continue;
    changed.set(downstream, clipped);
    out.set(downstream, clipped);
  }
  return out;
}
