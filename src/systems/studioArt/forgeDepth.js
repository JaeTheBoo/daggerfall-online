// @ts-check
// HOW DEEP A FORGE FRAME'S BODY STANDS AT EACH PIXEL. A composed frame knows the depth of the texel it drew at each
// pixel (forgeLayers.js composeFrame), along the forge eye's line from the feet. The texture door keeps only the
// picture, so each frame's depth is kept here as it is built, a byte a pixel, for what is worn on the picture to stand
// before or behind the body where the body is (render/bodyDepth.js). Pure but for its own store.

/** A kept depth's step (m) and the byte that is the feet's own depth: a byte reaches 0.635 m either side of the feet, 0
 *  is no body there. The step is a third of a forge pixel (1/62 m). */
export const FORGE_DEPTH_STEP_M = 0.005;
export const FORGE_DEPTH_ZERO = 128;

/** How many frames' depths are kept, the oldest let go first: as many as their weapons (forgeHeld.js HELD_KEPT). */
export const DEPTH_KEPT = 768;

/** The byte for a depth `metres` along the forge eye's line from the feet: 1..255, the far ends held at the last. */
export const forgeDepthByte = (/** @type {number} */ metres) =>
  Math.max(1, Math.min(255, Math.round(metres / FORGE_DEPTH_STEP_M) + FORGE_DEPTH_ZERO));

/** A kept byte's depth (m), or null for no body there. */
export const forgeDepthOf = (/** @type {number} */ byte) => (byte > 0 ? (byte - FORGE_DEPTH_ZERO) * FORGE_DEPTH_STEP_M : null);

/** @type {Map<string, { depth: Uint8Array, width: number, height: number }>} */
const kept = new Map();

const depthKey = (/** @type {number} */ archive, /** @type {number} */ record, /** @type {number} */ frame) =>
  `${archive}_${record}#${frame}`;

/** Keep a built frame's depth (`depth` top row first, forgeDepthByte's, `width` by `height`). */
export function keepDepth(archive, record, frame, depth, width, height) {
  if (!depth || depth.length !== width * height) return;
  const key = depthKey(archive, record, frame);
  if (kept.has(key)) kept.delete(key);
  else if (kept.size >= DEPTH_KEPT) kept.delete(/** @type {string} */ (kept.keys().next().value));
  kept.set(key, { depth, width, height });
}

/** A frame's depth as kept (one object a frame, so it can key its texture), or null where none was built. */
export function depthKept(archive, record, frame) {
  return kept.get(depthKey(archive, record, frame)) ?? null;
}

/** Let every kept frame go (tests). */
export function clearDepth() {
  kept.clear();
}
