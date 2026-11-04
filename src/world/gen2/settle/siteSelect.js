// @ts-check
// WG2 SETTLEMENT 2.0: A SITE'S WORTH for each kind of
// settlement (data/settlementTypes.json `suit`): level ground, water near, fertile soil, ore near, high ground over its
// neighbourhood (defence), low ground, wet ground, dry air - each 0..1, weighed by the type. A fishing village favours
// the water, a mining town the ore, a fortress the heights. The candidates are the best sites a type's spacing apart.
import { distanceTo, prominence } from '../gridOps.js';
import { WATER_KIND } from '../hydrology.js';
import { clampExact } from '../exact.js';
import { typeOf, RAYS } from './settlementGen.js';
import { REGION_BLEND_PX } from '../regionSampler.js';

const _fields = new WeakMap();
/** The sampler's site fields, made once: distance to a lake's cells (cells; the rivers are measured on their courses), prominence (m). */
function fieldsOf(sampler) {
  let cached = _fields.get(sampler);
  if (!cached) {
    const w = sampler.fields.water;
    cached = { water: distanceTo(w, (k) => !!(w.data[k] & WATER_KIND.lake)), prom: prominence(sampler.fields.elev, 3 * sampler.header.res) };
    _fields.set(sampler, cached);
  }
  return cached;
}

/** Metres from a world point to the nearest open water the bake drew: a river's course, a lake's cell, a spring.
 *  @param {import('../regionSampler.js').RegionSampler} sampler @param {number} x @param {number} y */
export function waterDistM(sampler, x, y) {
  let best = Infinity;
  for (const river of sampler.header.rivers) for (let i = 0; i + 1 < river.pts.length; i++) {
    const [startX, startY, , , startWidth] = river.pts[i], [endX, endY] = river.pts[i + 1], spanX = endX - startX, spanY = endY - startY, lengthSquared = spanX * spanX + spanY * spanY;
    let along = lengthSquared > 0 ? ((x - startX) * spanX + (y - startY) * spanY) / lengthSquared : 0;
    if (along < 0) along = 0; else if (along > 1) along = 1;
    const dx = x - startX - spanX * along, dy = y - startY - spanY * along, distance = Math.sqrt(dx * dx + dy * dy) * 819.2 - startWidth / 2;
    if (distance < best) best = distance;
  }
  for (const spring of sampler.header.springs ?? []) best = Math.min(best, Math.sqrt((spring.x - x) * (spring.x - x) + (spring.y - y) * (spring.y - y)) * 819.2);
  const siteFields = fieldsOf(sampler), [i, j] = sampler.fields.elev.cellOf(x, y);
  return Math.max(0, Math.min(best, siteFields.water.get(i, j) * (819.2 / sampler.header.res)));
}

/** Is open water within `reach` metres, found as the generator finds its shore - sixteen rays out, a step at a time,
 *  water or a channel's bank? @param {import('../regionSampler.js').RegionSampler} sampler @param {number} x @param {number} y @param {number} reach */
export function waterWithin(sampler, x, y, reach) {
  for (let k = 0; k < 48; k += 3) {
    const [dx, dy] = RAYS[k];
    for (let metres = 6; metres <= reach; metres += 6) {
      const px = x + (dx * metres) / 819.2, py = y + (dy * metres) / 819.2;
      if (sampler.waterAt(px, py)) return true;
      const course = sampler.channel(px, py);
      if (course && course.d < course.half + 3) return true;
    }
  }
  return false;
}

/** What a world point is worth, need by need (0..1 each). @param {import('../regionSampler.js').RegionSampler} sampler @param {number} x @param {number} y */
export function siteNeeds(sampler, x, y) {
  const siteFields = fieldsOf(sampler), [i, j] = sampler.fields.elev.cellOf(x, y), e = /** @type {any} */ (sampler.env(x, y));
  const waterM = waterDistM(sampler, x, y);
  let ore = Infinity;
  for (const resource of sampler.header.resources) if (resource.kind === 'ore') ore = Math.min(ore, Math.sqrt((resource.x - x) * (resource.x - x) + (resource.y - y) * (resource.y - y)) * 819.2);
  const [lo, hi] = sampler.fields.elev.range();
  return {
    flat: clampExact(1 - sampler.slopeAt(x, y) / 0.12, 0, 1),
    water: clampExact(1 - waterM / 1500, 0, 1),
    fertile: clampExact(e.fertility, 0, 1),
    ore: clampExact(1 - ore / 3000, 0, 1),
    defense: clampExact(siteFields.prom.get(i, j) / 120, 0, 1),
    low: clampExact(1 - (e.elev - lo) / (hi - lo + 1), 0, 1),
    wet: e.water & WATER_KIND.wetland ? 1 : 0,
    dry: clampExact(1 - e.precip / 500, 0, 1),
  };
}

/** A site's score for a type: its needs weighed, nothing where the ground is water or the region's edge band.
 *  @param {import('../regionSampler.js').RegionSampler} sampler @param {string} type @param {number} x @param {number} y */
export function siteScore(sampler, type, x, y) {
  const settlementType = typeOf(type);
  if (!settlementType || sampler.weight(x, y) < 1 || !sampler.owns(x - REGION_BLEND_PX, y) || sampler.waterAt(x, y)) return -Infinity;
  if (settlementType.docks && (waterDistM(sampler, x, y) > settlementType.radius * 0.6 || !waterWithin(sampler, x, y, settlementType.radius * 0.6))) return -Infinity;   // a water town stands on its water
  const n = siteNeeds(sampler, x, y);
  let score = 0;
  for (const [k, wgt] of Object.entries(settlementType.suit)) score += wgt * /** @type {any} */ (n)[k];
  return score;
}

/** The best sites for a type, a lattice `step` world pixels apart, each its type's spacing from the last; best first.
 *  @param {import('../regionSampler.js').RegionSampler} sampler @param {string} type @param {{ step?: number, count?: number }} [options] */
export function townSites(sampler, type, options = {}) {
  const settlementType = typeOf(type), step = options.step ?? 2, rect = sampler.rect, all = [];
  for (let y = rect.y + REGION_BLEND_PX + 1; y < rect.y + rect.h - REGION_BLEND_PX - 1; y += step) for (let x = rect.x + REGION_BLEND_PX + 1; x < rect.x + rect.w - REGION_BLEND_PX - 1; x += step) {
    const score = siteScore(sampler, type, x + 0.5, y + 0.5);
    if (score > -Infinity) all.push({ x: x + 0.5, y: y + 0.5, v: score });
  }
  all.sort((a, b) => b.v - a.v || a.y - b.y || a.x - b.x);
  const out = [], gap = /** @type {any} */ (settlementType).spacing / 819.2;
  for (const candidate of all) {
    if (out.length >= (options.count ?? 8)) break;
    if (out.some((taken) => (taken.x - candidate.x) * (taken.x - candidate.x) + (taken.y - candidate.y) * (taken.y - candidate.y) < gap * gap)) continue;
    out.push(candidate);
  }
  return out;
}
