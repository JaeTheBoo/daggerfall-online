// @ts-check
// WG2 THE SAMPLER: what a client reads of a decoded bake - the
// ground's height anywhere in it, its water, its byte and climate a pixel, and the environment a plant or a town asks
// for. Runtime and worker-safe: exact arithmetic over the bake's planes, nothing worked out that the bake did
// not already hold except the surface's grain and the rivers' channels, both pure in the point.
import { fbmExact, ridgedExact, seedOf, smoothExact } from './exact.js';
import { Field } from './field.js';
import { worldPixelKey } from '../worldWide/worldGrid.js';
import { nearCourse, ROAD_SHOULDER_M } from './riverLaw.js';
import { groundOnPad, padReach } from './padLaw.js';
import { SCALED_OCEAN_ELEVATION, STREAMING_TERRAIN_SCALE, TERRAIN_SIZE as PIXEL_M } from '../terrain/terrainSampler.js';   // PIXEL_M: a world pixel's metres, the terrain's own
/** The band inside a lone region's edge over which its ground eases in from the world's, world pixels (a tile's band is
 *  twice its tiling's overlap, tiling.js). */
export const REGION_BLEND_PX = 8;
/** The grain each biome's surface carries, metres (data/biomes.json's order), and the steep ground's extra a unit of slope. */
const GRAIN_M = [0, 1.5, 4, 2.5, 2, 3, 4, 3, 3, 0.5, 0.6, 9, 6, 5, 1.5, 1, 1.2, 0.2, 3];
const GRAIN_SLOPE_M = 14;
const DUNES = 1;
/** A spring's pool's radius, world pixels (some 150 m: the pool is about 300 m across). */
export const POOL_PX = 0.18;
/** How far a plant or a town may ask after water, metres (the rivers are filed this far out). */
export const WATER_REACH_M = 160;

/** A metre height over the sea in the kernel's units (the sea at SCALED_OCEAN_ELEVATION, 1.25 m a unit). @param {number} metres */
export const kernelUnits = (metres) => SCALED_OCEAN_ELEVATION + metres / STREAMING_TERRAIN_SCALE;

/**
 * A sampler over a decoded bake (bakeCodec.js decodeBake). `bare`: its ground without its towns' pads (the validator
 * lays a town's own).
 * @param {import('./bakeCodec.js').DecodedBake} bake @param {{ bare?: boolean }} [options]
 */
export function regionSampler(bake, options = {}) {
  const { header, fields } = bake, rect = header.rect, seed = seedOf(header.seed, 'grain');
  const elev = fields.elev, biome = fields.biome, lake = fields.lake;
  // the grain's height a cell, from its biome and its slope
  const grain = new Field(elev.w, elev.h, elev.frame, Float32Array), cellM = PIXEL_M / header.res;
  for (let j = 0; j < elev.h; j++) for (let i = 0; i < elev.w; i++) {
    const slopeX = (elev.get(i + 1, j) - elev.get(i - 1, j)) / (2 * cellM), slopeY = (elev.get(i, j + 1) - elev.get(i, j - 1)) / (2 * cellM);
    grain.data[j * elev.w + i] = (GRAIN_M[biome.data[j * elev.w + i]] ?? 2) + GRAIN_SLOPE_M * Math.min(1, Math.sqrt(slopeX * slopeX + slopeY * slopeY));
  }
  // the dunes' share, read between cell centres: a dune field fades out across a cell, never steps at its edge
  const dunes = new Field(elev.w, elev.h, elev.frame, Float32Array);
  for (let k = 0; k < dunes.data.length; k++) dunes.data[k] = biome.data[k] === DUNES ? 1 : 0;
  // the rivers' segments, filed by every world pixel their channel and banks reach
  const segs = [];
  /** @type {Map<number, number[]>} */
  const index = new Map();
  for (const river of header.rivers) {
    for (let pointIndex = 0; pointIndex + 1 < river.pts.length; pointIndex++) {
      const [startX, startY, startDischarge, startSurface, startWidth, startDepth] = river.pts[pointIndex], [endX, endY, , endSurface, endWidth, endDepth] = river.pts[pointIndex + 1];
      const reach = Math.max(Math.max(startWidth, endWidth) / 2 + bankOf(Math.max(startWidth, endWidth)), WATER_REACH_M) / PIXEL_M;
      const segmentIndex = segs.length;
      segs.push({ ax: startX, ay: startY, bx: endX, by: endY, as: startSurface, bs: endSurface, aw: startWidth, bw: endWidth, ad: startDepth, bd: endDepth, q: startDischarge, river: river.id });
      for (let y = Math.floor(Math.min(startY, endY) - reach); y <= Math.floor(Math.max(startY, endY) + reach); y++) {
        for (let x = Math.floor(Math.min(startX, endX) - reach); x <= Math.floor(Math.max(startX, endX) + reach); x++) {
          const k = worldPixelKey(x, y), list = index.get(k);
          if (list) { if (list[list.length - 1] !== segmentIndex) list.push(segmentIndex); } else index.set(k, [segmentIndex]);
        }
      }
    }
  }
  /** The nearest channel to a point within its banks: its distance (m), surface, half width, depth and bank. */
  const channel = (x, y) => {
    const list = index.get(worldPixelKey(Math.floor(x), Math.floor(y)));
    if (!list) return null;
    let best = null, bd2 = Infinity;
    for (const segmentIndex of list) {
      const segment = segs[segmentIndex], spanX = segment.bx - segment.ax, spanY = segment.by - segment.ay, lengthSquared = spanX * spanX + spanY * spanY;
      let along = lengthSquared > 0 ? ((x - segment.ax) * spanX + (y - segment.ay) * spanY) / lengthSquared : 0;
      if (along < 0) along = 0; else if (along > 1) along = 1;
      const dx = x - (segment.ax + spanX * along), dy = y - (segment.ay + spanY * along), distanceSquared = dx * dx + dy * dy;
      if (distanceSquared < bd2) { bd2 = distanceSquared; best = { sg: segment, t: along }; }
    }
    if (!best) return null;
    const { sg: segment, t: along } = best, w = segment.aw + (segment.bw - segment.aw) * along, half = w / 2, bank = bankOf(w), distance = Math.sqrt(bd2) * PIXEL_M;
    if (distance >= half + bank) return null;
    return { d: distance, half, bank, surface: segment.as + (segment.bs - segment.as) * along, depth: segment.ad + (segment.bd - segment.ad) * along, river: segment.river, q: segment.q };
  };
  const inside = (x, y) => x >= rect.x && y >= rect.y && x < rect.x + rect.w && y < rect.y + rect.h;
  // a spring's pool: a bowl of POOL_PX's radius, its water a little over the ground the bake stood at the spring
  const pools = (header.springs ?? []).map((spring) => ({ x: spring.x, y: spring.y, level: elev.cubicAt(spring.x, spring.y) + 0.3, name: spring.name }));
  const poolAt = (x, y) => {
    for (const pool of pools) { const distanceSquared = (x - pool.x) * (x - pool.x) + (y - pool.y) * (y - pool.y); if (distanceSquared < POOL_PX * POOL_PX) return { p: pool, u: Math.sqrt(distanceSquared) / POOL_PX }; }
    return null;
  };
  /** The ground with its grain, before the channels: the bake's land (Catmull-Rom) and the surface's own roughness. */
  const land = (x, y) => {
    let height = elev.cubicAt(x, y);
    const grainHeight = grain.at(x, y);
    if (grainHeight > 0.05) height += grainHeight * fbmExact(seed, x * 24, y * 24, 3);
    const dune = dunes.at(x, y);
    if (dune > 0) height += 5 * dune * ridgedExact(seed + 1, x * 6, y * 1.5, 2);
    return height;
  };
  // the towns' pads (padLaw.js), filed by every world pixel they reach
  /** @type {Map<number, any[]>} */
  const padIndex = new Map();
  for (const town of options.bare ? [] : header.towns ?? []) for (const pad of town.terrainOps ?? []) {
    if (pad.kind !== 'pad') continue;
    const reach = padReach(pad);
    for (let y = Math.floor(pad.at[1] - reach); y <= Math.floor(pad.at[1] + reach); y++) for (let x = Math.floor(pad.at[0] - reach); x <= Math.floor(pad.at[0] + reach); x++) {
      const k = worldPixelKey(x, y), list = padIndex.get(k);
      if (list) list.push(pad); else padIndex.set(k, [pad]);
    }
  }
  const padded = (x, y, height) => { const list = padIndex.get(worldPixelKey(Math.floor(x), Math.floor(y))); if (list) for (const pad of list) height = groundOnPad(pad, x, y, height); return height; };
  // the authored roads (an editor document baked in): the ground eased to their level across width and shoulder
  const roads = header.roads ?? [];
  const eased = (x, y, height) => {
    for (const road of roads) {
      const n = nearCourse(road.pts, x, y), half = road.width / 2, distance = n ? n.d * PIXEL_M : Infinity;
      if (n && distance < half + ROAD_SHOULDER_M) return n.z + (height - n.z) * smoothExact(half, half + ROAD_SHOULDER_M, distance);
    }
    return height;
  };
  const api = {
    id: header.id, rect, print: bake.print, header, fields, towns: header.towns ?? [], tiling: header.tiling ?? null,
    /** Is a world point in the region? */
    owns: inside,
    /** The share of the region's ground at a point: 0 at its edge and outside, 1 past REGION_BLEND_PX inside. */
    weight(x, y) {
      if (!inside(x, y)) return 0;
      // a product of the two axes' eases over 2 x `blend` from the edge: tiles of one tiling sum to 1 where they overlap
      const band = 2 * (header.blend ?? REGION_BLEND_PX / 2);
      return smoothExact(0, band, Math.min(x - rect.x, rect.x + rect.w - x)) * smoothExact(0, band, Math.min(y - rect.y, rect.y + rect.h - y));
    },
    /** The ground's height at a world point, metres over the sea: the land, carved by any channel it lies in. */
    heightAt(x, y) {
      const pool = poolAt(x, y);
      if (pool) return Math.min(land(x, y), pool.p.level - 1.8 * (1 - pool.u * pool.u) + 0.5 * pool.u * pool.u);
      const height = padded(x, y, roads.length ? eased(x, y, land(x, y)) : land(x, y)), course = channel(x, y);
      if (!course) return height;
      if (course.d < course.half) { const fromMiddle = course.d / course.half; return Math.min(height, course.surface - course.depth * (1 - fromMiddle * fromMiddle)); }
      const bankTop = Math.max(height, course.surface + 0.4);
      return course.surface + 0.4 + (bankTop - course.surface - 0.4) * smoothExact(course.half, course.half + course.bank, course.d);
    },
    /** The water at a world point: a river's channel or a lake, with its surface (metres), or null. */
    waterAt(x, y) {
      const pool = poolAt(x, y);
      if (pool && api.heightAt(x, y) < pool.p.level) return { kind: 'spring', surface: pool.p.level, name: pool.p.name };
      const course = channel(x, y);
      if (course && course.d < course.half) return { kind: 'river', surface: course.surface, river: course.river, q: course.q };
      // a lake's water wherever the ground is under its level among the four cells the ground is read between - its
      // shore the level's own line, never a cell's edge
      const gridX = (x - lake.x0) * lake.res - 0.5, gridY = (y - lake.y0) * lake.res - 0.5, i = Math.floor(gridX), j = Math.floor(gridY);
      let height = null;
      for (let corner = 0; corner < 4; corner++) {
        const id = lake.get(i + (corner & 1), j + (corner >> 1));
        if (!id) continue;
        const lakeRecord = header.lakes[id - 1];
        if (lakeRecord.kind === 'playa') continue;
        if (height === null) height = api.heightAt(x, y);
        if (height < lakeRecord.level) return { kind: 'lake', surface: lakeRecord.level, lake: id };
      }
      return null;
    },
    /** How far a world point lies from the edge of the open water about it, metres - under 0 in it - within a river's
     *  banks or a lake's four cells, else NaN: a lake's by its ground's height under the level over the slope. */
    shoreDistance(x, y) {
      // the water about it is a channel's, a pool's and a lake's together (waterAt): its shore the nearest of their
      // edges, so a river's bank never calls the lake it runs into dry. `api` here is the point's own ground and slope,
      // each read of the sampler once however many of its waters ask (pointReads)
      const api = pointReads(x, y);
      let best = NaN;
      const take = (/** @type {number} */ edge) => { if (!(edge >= best)) best = edge; };
      const course = channel(x, y);
      if (course) take(course.d - course.half);
      const pool = poolAt(x, y);
      if (pool) take((api.heightAt(x, y) - pool.p.level) / Math.max(api.slopeAt(x, y), SHORE_SLOPE_MIN));
      const i = Math.floor((x - lake.x0) * lake.res - 0.5), j = Math.floor((y - lake.y0) * lake.res - 0.5);
      for (let cell = 0; cell < 4; cell++) {
        const id = lake.get(i + (cell & 1), j + (cell >> 1)), found = id ? header.lakes[id - 1] : null;
        if (!found || found.kind === 'playa') continue;
        take((api.heightAt(x, y) - found.level) / Math.max(api.slopeAt(x, y), SHORE_SLOPE_MIN));
      }
      return best;
    },
    /** A world pixel's WOODS byte (the kernel's and the far rings' read), or undefined off the region. */
    byteAt(px, py) { return inside(px, py) ? bake.bytes[(py - rect.y) * rect.w + px - rect.x] : undefined; },
    /** A world pixel's Daggerfall climate byte, or undefined off the region. */
    climateAt(px, py) { return inside(px, py) ? bake.climates[(py - rect.y) * rect.w + px - rect.x] : undefined; },
    /** Every plane's value at a world point (the nearest cell's), for the plants, the towns and the editor. */
    env(x, y) {
      const [i, j] = elev.cellOf(x, y), out = {};
      for (const k of Object.keys(fields)) out[k] = fields[k].get(i, j);
      return out;
    },
    channel,
    /** Metres from a world point to the nearest open water within `reach` (a channel's edge, a pool, a lake's cell), or
     *  Infinity. @param {number} x @param {number} y @param {number} reach */
    waterNear(x, y, reach) {
      if (poolAt(x, y) || lake.get(...lake.cellOf(x, y))) return 0;
      for (const pool of pools) { const distance = Math.sqrt((x - pool.x) * (x - pool.x) + (y - pool.y) * (y - pool.y)) * PIXEL_M - POOL_PX * PIXEL_M; if (distance < reach) return Math.max(0, distance); }
      const list = index.get(worldPixelKey(Math.floor(x), Math.floor(y)));
      let best = Infinity;
      for (const segmentIndex of list ?? []) {
        const segment = segs[segmentIndex], spanX = segment.bx - segment.ax, spanY = segment.by - segment.ay, lengthSquared = spanX * spanX + spanY * spanY;
        let along = lengthSquared > 0 ? ((x - segment.ax) * spanX + (y - segment.ay) * spanY) / lengthSquared : 0;
        if (along < 0) along = 0; else if (along > 1) along = 1;
        const dx = x - (segment.ax + spanX * along), dy = y - (segment.ay + spanY * along), distance = Math.sqrt(dx * dx + dy * dy) * PIXEL_M - (segment.aw + (segment.bw - segment.aw) * along) / 2;
        if (distance < best) best = Math.max(0, distance);
      }
      return best < reach ? best : Infinity;
    },
    /** The gradient (rise over run, east and south) at a world point, from the bake's land. @param {number} x @param {number} y
     *  @returns {[number, number]} */
    gradientAt(x, y) {
      const e = 0.5 / header.res, slopeX = (elev.cubicAt(x + e, y) - elev.cubicAt(x - e, y)) / (2 * e * PIXEL_M), slopeY = (elev.cubicAt(x, y + e) - elev.cubicAt(x, y - e)) / (2 * e * PIXEL_M);
      return [slopeX, slopeY];
    },
    /** The slope (rise over run) at a world point, from the bake's land. @param {number} x @param {number} y */
    slopeAt(x, y) {
      const [east, south] = api.gradientAt(x, y);
      return Math.sqrt(east * east + south * south);
    },
  };
  /** One point's ground and slope, each read of the sampler once however often it is asked; the point is the reads' own.
   *  @param {number} x @param {number} y */
  const pointReads = (x, y) => {
    /** @type {number | undefined} */
    let ground, slope;
    return { heightAt: (/** @type {any[]} */ ..._point) => (ground ??= api.heightAt(x, y)), slopeAt: (/** @type {any[]} */ ..._point) => (slope ??= api.slopeAt(x, y)) };
  };
  return api;
}
/** The least slope a lake's shore is read over (rise over run) - a flat's shore no farther than its height says. */
const SHORE_SLOPE_MIN = 0.02;
/** A river's banks past its channel, metres. @param {number} w */
const bankOf = (w) => Math.max(8, 1.5 * w);
/** @typedef {ReturnType<typeof regionSampler>} RegionSampler */
