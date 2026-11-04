// @ts-check
// WG2 VEGETATION: which plant stands where, from each species' needs
// (data/species.json) - its warmth, its water, its soil, its slope and height, its sun - against the environment at the
// point. Plants grow in groves (a slow field at the species' cluster scale), not in an even sprinkle; a tree keeps its
// spacing from every tree placed before it, the taller kinds first. Pure in the point and the bake: the same rectangle
// grows the same plants on every machine, and `plantProblems` says which need a plant breaks (none, for any it placed).
import { rand01, noise2, seedOf, smoothExact } from './exact.js';
import { BIOME_TABLE, SOILS, species as speciesOf } from './tables.js';
import { TERRAIN_SIZE as PIXEL_M } from './../terrain/terrainSampler.js';   // a world pixel's metres
import { WATER_KIND } from './hydrology.js';

/** The kinds in the order they claim ground. */
const KIND_ORDER = Object.freeze(['tree', 'fungus', 'shrub', 'reed', 'grass']);
/** The water a wetland or a flood plain gives a plant, as if it were more rain (mm a year). */
export const GROUND_WATER_MM = 700;

/** The environment a plant reads at a world point. @param {import('./regionSampler.js').RegionSampler} sampler @param {number} x @param {number} y */
export function plantSite(sampler, x, y) {
  const e = /** @type {any} */ (sampler.env(x, y));
  const wet = e.water & (WATER_KIND.wetland | WATER_KIND.floodplain) ? GROUND_WATER_MM : 0;
  return { temp: e.temp, precip: e.precip + wet, soil: SOILS[e.soil].key, slope: sampler.slopeAt(x, y), elev: sampler.heightAt(x, y), solar: e.solar,
    biome: BIOME_TABLE[e.biome].key, water: (reach) => sampler.waterNear(x, y, reach), inWater: !!sampler.waterAt(x, y) };
}

/** Which of a species' needs the site breaks: none, where it may grow. @param {import('./tables.js').Species} species @param {ReturnType<typeof plantSite>} site */
export function speciesProblems(species, site) {
  const out = [];
  if (site.inWater && species.kind !== 'reed') out.push('in water');
  if (site.temp < species.temp[0] || site.temp > species.temp[1]) out.push('temp');
  if (species.water !== 'needs' && (site.precip < species.precip[0] || site.precip > species.precip[1])) out.push('precip');
  if (!species.soils.includes(site.soil)) out.push('soil');
  if (site.slope > species.slope) out.push('slope');
  if (site.elev > species.elev) out.push('elev');
  if (species.water === 'needs' && !(site.water(/** @type {number} */ (species.reach)) <= /** @type {number} */ (species.reach))) out.push('water');
  if (species.sun === 'full' && site.solar < 0.55) out.push('sun');
  return out;
}

/**
 * The plants in a rectangle of world pixels: `{ species, x, y, scale }`. Each species of the biomes present walks its
 * own lattice (its spacing a side, jittered); a lattice point grows with the chance the species' density gives it,
 * thinned by its grove field and by how well it is suited (water it merely likes counts double near water).
 * @param {import('./regionSampler.js').RegionSampler} sampler @param {{ x: number, y: number, w: number, h: number }} rect @param {{ cap?: number }} [options]
 */
export function plantsIn(sampler, rect, options = {}) {
  const seed = seedOf(sampler.header.seed, 'plants'), cap = options.cap ?? 200000, out = [];
  const kinds = new Set();
  for (let y = Math.floor(rect.y); y < rect.y + rect.h; y++) for (let x = Math.floor(rect.x); x < rect.x + rect.w; x++) {
    if (!sampler.owns(x + 0.5, y + 0.5)) continue;
    for (const b of [BIOME_TABLE[/** @type {any} */ (sampler.env(x + 0.5, y + 0.5)).biome], BIOME_TABLE[/** @type {any} */ (sampler.env(x, y)).biome]]) for (const k of b.species) kinds.add(k);
  }
  const list = [...kinds].map(speciesOf).sort((a, b) => KIND_ORDER.indexOf(a.kind) - KIND_ORDER.indexOf(b.kind) || b.spacing - a.spacing || (a.key < b.key ? -1 : 1));
  /** @type {Map<number, { x: number, y: number, sp: number }[]>} the trees placed, filed by 20 m square */
  const trees = new Map(), BUCKET = 20 / PIXEL_M;
  const crowded = (x, y, spacing) => {
    const bucketX = Math.floor(x / BUCKET), bucketY = Math.floor(y / BUCKET), reach = Math.ceil(spacing / 20);
    for (let j = bucketY - reach; j <= bucketY + reach; j++) for (let i = bucketX - reach; i <= bucketX + reach; i++) {
      for (const tree of trees.get(j * 1048576 + i) ?? []) { const distance = Math.sqrt((tree.x - x) * (tree.x - x) + (tree.y - y) * (tree.y - y)) * PIXEL_M; if (distance < Math.max(spacing, tree.sp) * 0.8) return true; }
    }
    return false;
  };
  list.forEach((species, speciesIndex) => {
    const step = Math.max(2, species.spacing) / PIXEL_M, chance = Math.min(1, (species.density * species.spacing * species.spacing) / 10000);
    const firstColumn = Math.floor(rect.x / step), endColumn = Math.ceil((rect.x + rect.w) / step), firstRow = Math.floor(rect.y / step), endRow = Math.ceil((rect.y + rect.h) / step);
    for (let j = firstRow; j < endRow && out.length < cap; j++) for (let i = firstColumn; i < endColumn; i++) {
      const x = (i + rand01(seed, speciesIndex, i, j, 1)) * step, y = (j + rand01(seed, speciesIndex, i, j, 2)) * step;
      if (x < rect.x || y < rect.y || x >= rect.x + rect.w || y >= rect.y + rect.h || !sampler.owns(x, y)) continue;
      const grove = smoothExact(-0.15, 0.45, noise2(seed + speciesIndex * 131, (x * PIXEL_M) / species.cluster, (y * PIXEL_M) / species.cluster));
      if (rand01(seed, speciesIndex, i, j, 3) >= chance * grove) continue;
      const biome = BIOME_TABLE[/** @type {any} */ (sampler.env(x, y)).biome];
      if (!biome.species.includes(species.key)) continue;
      const site = plantSite(sampler, x, y);
      if (speciesProblems(species, site).length) continue;
      if (species.kind === 'tree' || species.kind === 'fungus') {
        if (crowded(x, y, species.spacing)) continue;
        const k = Math.floor(y / BUCKET) * 1048576 + Math.floor(x / BUCKET), b = trees.get(k);
        if (b) b.push({ x, y, sp: species.spacing }); else trees.set(k, [{ x, y, sp: species.spacing }]);
      }
      out.push({ species: species.key, x, y, scale: 0.8 + 0.4 * rand01(seed, speciesIndex, i, j, 4) });
    }
  });
  return out;
}

/** Which of its needs a placed plant breaks (none for any `plantsIn` placed). @param {import('./regionSampler.js').RegionSampler} sampler @param {{ species: string, x: number, y: number }} plant */
export const plantProblems = (sampler, plant) => speciesProblems(speciesOf(plant.species), plantSite(sampler, plant.x, plant.y));
