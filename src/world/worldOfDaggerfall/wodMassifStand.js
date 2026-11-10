// @ts-check
// ═══════════════════════════════════════════════════════════════════
// WOD-MASSIF - A MOUNTAINS LAYOUT STOOD AS ITS MASSIF (world/worldOfDaggerfall/wodMassif.js builds it).
//
// THE HOST (scenes/pixelBuild.js): a Mountains pick's pieces are read as the mod laid them, the ones a road or a breach's
// clearing refuses left out, and handed here. The massif is built on the ground its pixel stands - the pixel's own
// samples over its tile, and past it its neighbours' as their builds will stand them (the terrain kernel on this
// thread) - and its two models go on the model door: the near form drawn, the far form its twin past its distance.
//
// KEPT (EVERY ALLOCATION HAS AN OWNER): the WOD_MASSIF_KEEP most recently stood, by the instance and the ground it was
// built on. One past them is taken off the model door; its GPU meshes are the pixels' holds, freed with them
// (scenes/dataPipeline.js PLACE-LRU). A model id is never reused in a session.
// ═══════════════════════════════════════════════════════════════════
import { registerCustomModelFamily, hasCustomModel } from '../customModels.js';
import { massifSteps } from './wodMassif.js';
import { walkGroundAt } from '../terrain/terrainSurface.js';
import { HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, STREAMING_TERRAIN_SCALE, TERRAIN_SIZE } from '../terrain/terrainSampler.js';

/** The massifs' model ids: past the towns' fabric (5,000,000 on), short of the Imperial City's (7,000,000). */
export const WOD_MASSIF_MODEL_BASE = 6_000_000;
const WOD_MASSIF_MODEL_SPAN = 1_000_000;
/** How many massifs' models are kept. */
export const WOD_MASSIF_KEEP = 12;
/** A Mountains layout's prefab (worldOfDaggerfall.js WOD_MOUNTAIN_PREFAB's law, kept here so the leaf needs no loader). */
export const isWodMassifPrefab = (name) => /^WOD_Mountain_/.test(String(name ?? ''));
export const isWodMassifId = (id) => id >= WOD_MASSIF_MODEL_BASE && id < WOD_MASSIF_MODEL_BASE + WOD_MASSIF_MODEL_SPAN;

const _models = new Map(); // model id -> its model, while its massif is kept
const _kept = new Map(); // instance key -> { groundKey, massif, near, far }
let _next = 0;

function family() {
  if (hasCustomModel(WOD_MASSIF_MODEL_BASE)) return;
  registerCustomModelFamily({ owns: isWodMassifId, build: (id) => _models.get(id) ?? null, keep: 2 * WOD_MASSIF_KEEP });
}

/**
 * The ground a massif stands on, pixel-local metres: the pixel's own drawn ground (`samples`) over its tile, and past
 * it a neighbour's kernel (`kernelAt(px, py)`, normalized samples as terrainSampler.js sampleKernel answers) - the
 * ground that pixel's build will stand before any place of its own moves it.
 * @param {Float32Array} samples @param {number} px @param {number} py
 * @param {(px: number, py: number) => (x: number, y: number) => number} kernelAt
 */
export function massifGround(samples, px, py, kernelAt) {
  const T = TERRAIN_SIZE, cell = T / (HEIGHTMAP_DIMENSION - 1), H = MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE;
  const kernels = new Map();
  return (x, z) => {
    if (x >= 0 && x <= T && z >= 0 && z <= T) return walkGroundAt(samples, x, z);
    // the kernel's frame (terrainSampler.js ghostSampler): x east into px + 1, z past the tile north into py - 1
    const dx = Math.floor(x / T), dz = Math.floor(z / T), k = dx * 4096 + dz;
    let f = kernels.get(k);
    if (!f) kernels.set(k, (f = kernelAt(px + dx, py - dz)));
    return f((x - dx * T) / cell, (z - dz * T) / cell) * H;
  };
}

/** A 32-bit FNV-1a over a float array's bits - what a massif's own ground is known by. @param {ArrayLike<number>} a */
export function floatPrint(a) {
  const f = new Float32Array(a), u = new Uint32Array(f.buffer);
  let h = 0x811c9dc5;
  for (let i = 0; i < u.length; i++) h = Math.imul(h ^ u[i], 0x01000193);
  return h >>> 0;
}

/**
 * Stand one massif: built (or kept from its last stand on the same ground), its two models on the model door, the near
 * one's far twin linked for the draw (render/renderer.js drawMesh: `lodFar`). Null where no piece stands over the level.
 * @param {{ key: string, groundKey: string, job: import('./wodMassif.js').MassifJob,
 *   getGpuMesh: (id: number) => Promise<any>, breathe?: () => Promise<any> }} o
 */
export async function standWodMassif({ key, groundKey, job, getGpuMesh, breathe = async () => {} }) {
  family();
  let kept = _kept.get(key);
  if (kept && kept.groundKey !== groundKey) {
    forget(key);
    kept = null;
  }
  if (!kept) {
    const steps = massifSteps(job);
    let r = steps.next();
    while (!r.done) {
      await breathe();
      r = steps.next();
    }
    if (!r.value) return null;
    const meanwhile = _kept.get(key); // stood by another build of it while this one breathed
    if (meanwhile && meanwhile.groundKey === groundKey) kept = meanwhile;
    else {
      if (meanwhile) forget(key);
      const near = WOD_MASSIF_MODEL_BASE + ((2 * _next) % WOD_MASSIF_MODEL_SPAN);
      _next++;
      _models.set(near, r.value.near);
      _models.set(near + 1, r.value.far);
      kept = { groundKey, massif: r.value, near, far: near + 1 };
    }
  }
  _kept.delete(key);
  _kept.set(key, kept);
  for (const [k] of _kept) {
    if (_kept.size <= WOD_MASSIF_KEEP) break;
    forget(k);
  }
  const m = kept.massif;
  const gpu = await getGpuMesh(kept.near), far = await getGpuMesh(kept.far);
  if (!gpu) return null;
  const d = m.reach + m.lodM;
  if (far) gpu.lodFar = { mesh: far, at: m.centre, d2: d * d };
  return { gpu, far, id: kept.near, massif: m };
}

function forget(key) {
  const k = _kept.get(key);
  if (!k) return;
  _kept.delete(key);
  _models.delete(k.near);
  _models.delete(k.far);
}

/** The massifs kept, newest last: each instance's key, its model ids, its box (pixel-local) and its numbers - what a
 *  probe or a test reads. */
export const wodMassifsKept = () =>
  [..._kept].map(([key, k]) => ({ key, near: k.near, far: k.far, box: k.massif.box.slice(), centre: k.massif.centre.slice(), lodM: k.massif.lodM, stats: k.massif.stats }));

/** Test seam. */
export function _resetWodMassifs() {
  _kept.clear();
  _models.clear();
  _next = 0;
}
