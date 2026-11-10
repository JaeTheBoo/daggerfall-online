// @ts-check
// A MOUNTAINS LAYOUT STOOD AS ITS MASSIF (wodMassif.js builds it). The host (scenes/pixelBuild.js) hands its pieces
// here; the massif stands on the pixel's own samples over its tile and, past it, on its neighbours' ground as their
// builds will stand it (the terrain kernel on this thread). Its near and far models go on the model door, the far one
// the near one's twin past its distance. The WOD_MASSIF_KEEP most recently stood are kept, by the instance and the
// ground it was built on; one past them leaves the door, its GPU meshes the pixels' holds (scenes/dataPipeline.js
// place holds). A model id is never reused in a session.
import { registerCustomModelFamily, hasCustomModel } from '../customModels.js';
import { massifSteps } from './wodMassif.js';
import { walkGroundAt } from '../terrain/terrainSurface.js';
import {
  HEIGHTMAP_DIMENSION,
  MAX_TERRAIN_HEIGHT,
  STREAMING_TERRAIN_SCALE,
  TERRAIN_SIZE,
} from '../terrain/terrainSampler.js';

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
  const tileM = TERRAIN_SIZE,
    cell = tileM / (HEIGHTMAP_DIMENSION - 1),
    heightM = MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE;
  const kernels = new Map();
  return (x, z) => {
    if (x >= 0 && x <= tileM && z >= 0 && z <= tileM) return walkGroundAt(samples, x, z);
    // the kernel's frame (terrainSampler.js ghostSampler): x east into px + 1, z past the tile north into py - 1
    const dx = Math.floor(x / tileM),
      dz = Math.floor(z / tileM),
      k = dx * 4096 + dz;
    let kernel = kernels.get(k);
    if (!kernel) kernels.set(k, (kernel = kernelAt(px + dx, py - dz)));
    return kernel((x - dx * tileM) / cell, (z - dz * tileM) / cell) * heightM;
  };
}

/** A 32-bit FNV-1a over a float array's bits - what a massif's own ground is known by. @param {ArrayLike<number>} a */
export function floatPrint(a) {
  const floats = new Float32Array(a),
    bits = new Uint32Array(floats.buffer);
  let mix = 0x811c9dc5;
  for (let i = 0; i < bits.length; i++) mix = Math.imul(mix ^ bits[i], 0x01000193);
  return mix >>> 0;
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
    let step = steps.next();
    while (!step.done) {
      await breathe();
      step = steps.next();
    }
    if (!step.value) return null;
    const meanwhile = _kept.get(key); // stood by another build of it while this one breathed
    if (meanwhile && meanwhile.groundKey === groundKey) kept = meanwhile;
    else {
      if (meanwhile) forget(key);
      const near = WOD_MASSIF_MODEL_BASE + ((2 * _next) % WOD_MASSIF_MODEL_SPAN);
      _next++;
      _models.set(near, step.value.near);
      _models.set(near + 1, step.value.far);
      kept = { groundKey, massif: slim(step.value), near, far: near + 1 };
    }
  }
  _kept.delete(key);
  _kept.set(key, kept);
  for (const [k] of _kept) {
    if (_kept.size <= WOD_MASSIF_KEEP) break;
    forget(k);
  }
  const built = kept.massif;
  const gpu = await getGpuMesh(kept.near),
    far = await getGpuMesh(kept.far);
  if (!gpu) return null;
  const reach = built.reach + built.lodM;
  if (far) gpu.lodFar = { mesh: far, at: built.centre, d2: reach * reach };
  return { gpu, far, id: kept.near, massif: built };
}

/** What a kept massif holds: its forms and numbers. Its build's ground and relief read grids some 3 MB a massif. */
const slim = ({ near, far, collide, box, centre, reach, lodM, rocks, stats }) => ({
  near,
  far,
  collide,
  box,
  centre,
  reach,
  lodM,
  rocks,
  stats,
});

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
  [..._kept].map(([key, k]) => ({
    key,
    near: k.near,
    far: k.far,
    box: k.massif.box.slice(),
    centre: k.massif.centre.slice(),
    lodM: k.massif.lodM,
    stats: k.massif.stats,
  }));

/** Test seam. */
export function _resetWodMassifs() {
  _kept.clear();
  _models.clear();
  _next = 0;
}
