// @ts-check
// WG2 THE BAKE: a region made whole, stage by stage in stageGraph.js's
// order - canon, geology, climate, erosion, hydrology, soil, biome, resources - each reading only what the stages before
// it made. Offline: tools/wg2Bake.mjs runs it and the bake ships; a client only reads a bake (regionSampler.js).
import { canonGrid, geology, regionGrid, infillCanon, wetHollows } from './geology.js';
import { BYTE_METRES as BYTE_M } from './gen2Ground.js';
import { climate } from './climate.js';
import { erode } from './erosion.js';
import { hydrology } from './hydrology.js';
import { soils } from './soil.js';
import { biomes, pixelClimates } from './biome.js';
import { resourceSites } from './resources.js';
import { provinceProfile } from './tables.js';
import { STAGE_GRAPH } from './stageGraph.js';
import { canonPrint } from './canon.js';
import { regionInflow } from './continent.js';
import { groundPatches, authoredCourses, madeTown, PATCH_TILE_PX } from './edit/editLayers.js';
import { docPrint } from './edit/revisions.js';

/** The generator's law (the manifest's `generatorVersion` names it). A change that moves any bake's bytes for the same
 *  spec raises it, and the old law is kept beside the new one while a published region was baked by it. */
export const BAKE_GENERATOR = 'wg2-3';

/** A world pixel's WOODS byte over its ground, `metres` high: 0 is the sea's alone, so ground under the sea's level
 *  inland (a basin the canon lays below it) takes the lowest land byte. @param {number} metres @param {boolean} sea */
export const pixelByte = (metres, sea) => (metres < 0 && sea ? 0 : byteOfMetres(metres < 0 ? 0 : metres));
/** The land byte whose far height (gen2Ground.js BYTE_METRES) is nearest `m` metres - the byte the kernel and the far rings read for a
 *  pixel of a published region. 0 under the sea. @param {number} metres */
export function byteOfMetres(metres) {
  if (metres < 0) return 0;
  let lo = 6, hi = 255;
  while (lo < hi) { const mid = (lo + hi) >> 1; if (BYTE_M[mid] < metres) lo = mid + 1; else hi = mid; }
  return lo > 6 && metres - BYTE_M[lo - 1] < BYTE_M[lo] - metres ? lo - 1 : lo;
}

/**
 * Bake a region. Answers every field on the region's grid, the vector water, the resource sites, and per world pixel
 * the byte and the climate the game's own readers take.
 * `doc`: an editor document (edit/editLayers.js) applied as the authored overrides - its brushes and hand rivers on the
 * worked land before the water is found, its biome paint after the biomes, its roads kept for the sampler to ease.
 * @param {import('./geology.js').RegionSpec} spec @param {{ doc?: any }} [options]
 */
export function bakeRegion(spec, options = {}) {
  const grid = regionGrid(spec);
  const canon = canonGrid(spec);
  const geo = geology(spec, canon);
  const isSea = (k) => canon.theatre.data[k] === 0;
  const air0 = climate(spec, canon, geo.elev);
  const inflow = regionInflow(spec);   // the rivers that enter from beyond the region's edge (continent.js)
  const worked = erode(geo.elev, geo.rock, geo.uplift, air0.precip, grid.cellM, { steps: spec.erosion?.steps, k: spec.erosion?.k, isSea, inflow });
  // the fans and the flats the water laid close small hollows a ridge of sediment wide: filled as before the erosion
  // (a dry land's great basins kept), and the wet lowlands' pools laid after
  infillCanon(spec, canon, worked.elev);
  wetHollows(spec, canon, worked.elev);
  const authored = options.doc ? applyGroundEdits(spec, options.doc, worked.elev) : null;
  const air = climate(spec, canon, worked.elev);
  const wet = worked.elev.like();
  for (let k = 0; k < wet.data.length; k++) wet.data[k] = provinceProfile(canon.theatre.data[k]).wet;
  const hyd = hydrology(spec, worked.elev, air, grid.cellM, { isSea, wet, inflow, forced: authored?.forced });
  const soil = soils(spec, hyd.elev, geo.rock, air, hyd, worked.deposit, grid.cellM);
  const bio = biomes(spec, hyd.elev, geo.rock, canon.theatre, air, soil, hyd);
  if (options.doc) applyBiomePaint(options.doc, bio.biome);
  const elev = bio.elev;
  // the game's own readers' half: a byte and a climate a world pixel. A pixel's byte stands at its node, its south-east
  // corner (landforms.js byteBeyond: the kernel's (x + 1) * 128, (MAP_H - y) * 128), so it is the land there
  const bytes = new Uint8Array(spec.rect.w * spec.rect.h);
  for (let py = 0; py < spec.rect.h; py++) for (let px = 0; px < spec.rect.w; px++) {
    const nodeX = spec.rect.x + px + 1, nodeY = spec.rect.y + py + 1;
    const metres = (elev.at(nodeX - 0.25, nodeY - 0.25) + elev.at(nodeX + 0.25, nodeY - 0.25) + elev.at(nodeX - 0.25, nodeY + 0.25) + elev.at(nodeX + 0.25, nodeY + 0.25)) / 4;
    const [cellColumn, cellRow] = elev.cellOf(nodeX, nodeY);
    bytes[py * spec.rect.w + px] = pixelByte(metres, canon.theatre.get(cellColumn, cellRow) === 0);
  }
  const climates = pixelClimates(bio.biome, spec.res);
  const resources = resourceSites(spec, { elev, rock: geo.rock, biome: bio.biome, soil, hyd, air });
  return {
    spec, generator: BAKE_GENERATOR, canon: canonPrint(), stages: Object.fromEntries(Object.entries(STAGE_GRAPH).map(([k, stage]) => [k, stage.version])),
    fields: {
      elev, rock: geo.rock, soil: soil.soil, soilDepth: soil.depth, fertility: soil.fertility, moisture: soil.moisture, biome: bio.biome,
      water: hyd.water, lake: hyd.lakeId, discharge: hyd.discharge, table: hyd.table, temp: air.temp, precip: air.precip,
      humidity: air.humidity, exposure: air.exposure, solar: air.solar, season: air.season, theatre: canon.theatre, deposit: worked.deposit,
    },
    rivers: hyd.rivers, lakes: hyd.lakes, falls: hyd.falls, springs: hyd.springs.map(({ cell, ...spring }) => spring), resources, bytes, climates,
    edits: options.doc ? docPrint(options.doc) : null, roads: authored?.roads ?? [],
    before: geo.elev,
  };
}

/**
 * THE AUTHORED OVERRIDES ON THE WORKED LAND (the toolchain's step 8): a document's brushes added cell by cell, then its
 * hand-drawn rivers cut along their courses (each cell under a course stood at its surface less its depth, the surface
 * never rising) and marked to be rivers whatever they carry. Answers the forced cells and the roads' courses.
 * @param {import('./geology.js').RegionSpec} spec @param {any} doc @param {import('./field.js').Field} elev
 */
export function applyGroundEdits(spec, doc, elev) {
  const res = elev.res, side = PATCH_TILE_PX * res, patches = groundPatches(doc, /** @type {any} */ ({ fields: { elev }, header: { seed: spec.seed } }));
  for (const patch of patches.values()) for (let j = 0; j < side; j++) for (let i = 0; i < side; i++) {
    const cellColumn = patch.tx * side + i, cellRow = patch.ty * side + j;
    if (cellColumn < elev.w && cellRow < elev.h) elev.data[cellRow * elev.w + cellColumn] += patch.data[j * side + i];
  }
  const ways = authoredCourses(doc, (x, y) => elev.at(x, y)), forced = new Uint8Array(elev.data.length);
  for (const river of ways.rivers) for (const [x, y, surface] of river.pts) {
    if (!elev.covers(x, y)) continue;
    const [i, j] = elev.cellOf(x, y), k = j * elev.w + i;
    elev.data[k] = Math.min(elev.data[k], surface - river.depth);
    forced[k] = 1;
  }
  return { forced, roads: ways.roads.map((road) => ({ width: road.width, pts: road.pts })) };
}

/** A document's biome paint on the bake's biomes (a cell whose centre a stroke reaches takes its biome). */
export function applyBiomePaint(doc, biome) {
  for (const layer of doc.layers) if (layer.visible) for (const operation of layer.ops) {
    if (operation.kind !== 'biome') continue;
    for (let j = 0; j < biome.h; j++) for (let i = 0; i < biome.w; i++) {
      const x = biome.x0 + (i + 0.5) / biome.res, y = biome.y0 + (j + 0.5) / biome.res, dx = (x - operation.x) * 819.2, dy = (y - operation.y) * 819.2;
      if (dx * dx + dy * dy < operation.r * operation.r) biome.data[j * biome.w + i] = operation.biome;
    }
  }
}

/**
 * THE REGION'S TOWNS, BAKED: each made on the region's own ground, minted under its ordinal's map id from its book
 * (`o.books`: a building that stands again keeps its id, slot and home key), `o.removed` taken out, refused whole on a
 * validator problem, a pixel `o.held` names, or two towns under one ordinal or id. Answers the towns and their books.
 * @param {Uint8Array} bytes @param {readonly any[]} towns specs with `ordinal` @param {(d: any) => any} sampler
 * @param {{ generate: Function, problems: Function, mint: Function, mapId: Function }} law @param {(b: Uint8Array) => any} decode
 * @param {{ books?: Iterable<[string, any]>, removed?: Set<string>, held?: (px: number, py: number) => string|null }} [opts]
 */
export function bakeTowns(bytes, towns, sampler, law, decode, opts = {}) {
  const books = new Map(opts.books ?? []), removed = opts.removed ?? new Set();
  if (!towns.length) return { towns: [], books };
  const ordinals = towns.map((spec) => spec.ordinal), ids = towns.map((spec) => spec.id);
  const twice = (list) => list.filter((value, i) => list.indexOf(value) !== i);
  if (twice(ordinals).length || twice(ids).length) throw new Error(`wg2: two towns share an ordinal or an id (${[...twice(ordinals), ...twice(ids)].join(', ')})`);
  const bakeSampler = sampler(decode(bytes));
  const baked = towns.map((spec) => {
    const holder = opts.held?.(Math.floor(spec.x), Math.floor(spec.y)) ?? null;
    if (holder) throw new Error(`wg2: ${spec.id} cannot be baked: ${holder} holds its pixel`);
    const { town, book } = madeTown(bakeSampler, spec, books.get(spec.id), removed, law);
    books.set(spec.id, book);
    const bad = law.problems(bakeSampler, town, { minted: true });
    if (bad.length) throw new Error(`wg2: ${spec.id} cannot be baked: ${bad.slice(0, 4).join('; ')}`);
    const { keep, ...plain } = town;
    return plain;
  });
  return { towns: baked, books };
}
