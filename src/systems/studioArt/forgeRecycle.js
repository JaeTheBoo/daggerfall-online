// @ts-check
// AN ARCHIVE GIVEN TO ANOTHER LOOK. The placed people (forgeStanding.js) and the dressed looks (forgeDressed.js) each
// take archives from a block of their own, and a full block gives its least wanted archive to the next look. Everything
// keyed by that archive is the old look's: its points, its masks, a foe's measure of it, a peer's glow mask, and its
// pictures on the GPU. Each keeper lets its own go here before the new look registers. A block gives an archive away
// only while the GPU's keeper is set (`setForgeGpu`), so an old picture never stands under a new look.

/** @type {Set<(archive: number) => void>} */
const keepers = new Set();

/** A keeper of something keyed by an archive: `forget(archive)` lets it go. Answers the call that stops it.
 *  @param {(archive: number) => void} forget */
export function onForgeRecycled(forget) {
  keepers.add(forget);
  return () => { keepers.delete(forget); };
}

/** @typedef {{ shown: () => Set<number>, evict: (archive: number) => void }} ForgeGpu */
/** @type {ForgeGpu | null} what holds the forge's pictures on the GPU */
let _gpu = null;

/** What holds the forge's pictures on the GPU: `shown()` the archives it holds a picture of now, `evict(archive)` lets
 *  every picture of one go. Null stops every block giving archives away. @param {ForgeGpu | null} gpu */
export function setForgeGpu(gpu) {
  _gpu = gpu && typeof gpu.shown === 'function' && typeof gpu.evict === 'function' ? gpu : null;
}

/** Whether a full block may give an archive away now. */
export const forgeRecycles = () => _gpu != null;

/** The archives with a picture on the GPU now, or null where no keeper is set. */
export const forgeShownNow = () => _gpu?.shown() ?? null;

/** Every keeper and the GPU let go of what `archive` held. @param {number} archive */
export function forgeRecycled(archive) {
  _gpu?.evict(archive);
  for (const forget of [...keepers]) {
    try {
      forget(archive);
    } catch (e) {
      console.warn(`[forge] archive ${archive}: a keeper would not let go:`, /** @type {any} */ (e)?.message ?? e);
    }
  }
}

/**
 * The GPU keeper for a renderer that keys its pictures `${archive}_${record}` (render/renderer.js uploadTexture): the
 * archives past `from` it holds a picture of, and every picture and light map of one let go.
 * @param {any} renderer @param {number} [from] the lowest archive asked of
 * @returns {ForgeGpu}
 */
export function rendererForgeGpu(renderer, from = 0) {
  const archiveOf = (/** @type {string} */ key) => {
    const n = Number.parseInt(key, 10);
    return Number.isInteger(n) && n >= from && key.startsWith(`${n}_`) ? n : null;
  };
  return {
    shown() {
      const at = new Set();
      for (const key of renderer?.textures?.keys?.() ?? []) {
        const n = archiveOf(key);
        if (n != null) at.add(n);
      }
      return at;
    },
    evict(archive) {
      const head = `${archive}_`;
      for (const key of [...(renderer?.textures?.keys?.() ?? [])]) if (key.startsWith(head)) renderer.evictTexture?.(key);
      for (const key of [...(renderer?.emissionTextures?.keys?.() ?? [])]) if (key.startsWith(head)) renderer.evictEmissionTexture?.(key);
    },
  };
}

/**
 * The texture door's entries for frames `from` up to `to` of an archive's record that its old look registered and its
 * new one has not: answered with nothing, never read ahead, and no stand-in's, so they count in no record's frames.
 * @param {number} archive @param {number} record @param {number} from @param {number} to @param {string} fileName
 */
export const emptyFrames = (archive, record, from, to, fileName) =>
  Array.from({ length: Math.max(0, to - from) }, (_, i) => ({ archive, record, frame: from + i, studio: true, lazy: true,
    fileName, build: async () => null }));

/** Test seam: no GPU keeper. */
export function _resetForgeRecycle() {
  _gpu = null;
}
