// @ts-check
// HOW DEEP A FORGE FRAME'S BODY STANDS AT EACH PIXEL. A composed frame knows the depth of the texel it drew at each
// pixel (forgeLayers.js composeFrame), along the forge eye's line from the feet. The texture door keeps only the
// picture, so each frame's depth is kept here as it is built, a byte a pixel, for what is worn on the picture to stand
// before or behind the body where the body is (render/bodyDepth.js). A frame read and not kept is composed again
// (forgeHeld.js remakeMasks). Pure but for its own store.
import { HELD_BYTES, remakeMasks } from './forgeHeld.js';
import { onForgeRecycled } from './forgeRecycle.js';

/** A kept depth's step (m) and the byte that is the feet's own depth: a byte reaches 0.635 m either side of the feet, 0
 *  is no body there. The step is a third of a forge pixel (1/62 m). */
export const FORGE_DEPTH_STEP_M = 0.005;
export const FORGE_DEPTH_ZERO = 128;

/** How many bytes the kept depths may hold, the least recently read let go first: as many as the weapons' (forgeHeld.js
 *  HELD_BYTES), a byte a pixel each. */
export const DEPTH_BYTES = HELD_BYTES;

/** The byte for a depth `metres` along the forge eye's line from the feet: 1..255, the far ends held at the last. */
export const forgeDepthByte = (/** @type {number} */ metres) =>
  Math.max(1, Math.min(255, Math.round(metres / FORGE_DEPTH_STEP_M) + FORGE_DEPTH_ZERO));

/** A kept byte's depth (m), or null for no body there. */
export const forgeDepthOf = (/** @type {number} */ byte) => (byte > 0 ? (byte - FORGE_DEPTH_ZERO) * FORGE_DEPTH_STEP_M : null);

/** @type {Map<string, { depth: Uint8Array, width: number, height: number, gap: number }>} least recently read first */
const kept = new Map();
let keptBytes = 0;

const depthKey = (/** @type {number} */ archive, /** @type {number} */ record, /** @type {number} */ frame) =>
  `${archive}_${record}#${frame}`;
function drop(/** @type {string} */ key) {
  const e = kept.get(key);
  if (!e) return;
  kept.delete(key);
  keptBytes -= e.depth.byteLength;
}

/** Keep a built frame's depth (`depth` top row first, forgeDepthByte's, `width` by `height`), and how many rows a laid
 *  frame was moved down its canvas (`gap`, forgeLayers.js laidOnGround), which its points move by too. */
export function keepDepth(archive, record, frame, depth, width, height, gap = 0) {
  if (!depth || depth.length !== width * height) return;
  const key = depthKey(archive, record, frame);
  drop(key);
  kept.set(key, { depth, width, height, gap });
  keptBytes += depth.byteLength;
  while (keptBytes > DEPTH_BYTES && kept.size > 1) drop(/** @type {string} */ (kept.keys().next().value));
}

/** A frame's depth as kept (one object a frame, so it can key its texture), or null where none was built. A read keeps
 *  it longest; a frame not kept is composed again (remakeMasks). */
export function depthKept(archive, record, frame) {
  const key = depthKey(archive, record, frame);
  const e = kept.get(key);
  if (!e) {
    remakeMasks(archive, record, frame);
    return null;
  }
  kept.delete(key);
  kept.set(key, e);
  return e;
}

/** Let go of every depth kept for `archive`: it draws another look now. @param {number} archive */
export function forgetDepthArchive(archive) {
  const head = `${archive}_`;
  for (const key of [...kept.keys()]) if (key.startsWith(head)) drop(key);
}

onForgeRecycled(forgetDepthArchive);   // an archive given to another look draws none of these

/** Let every kept frame go (tests). */
export function clearDepth() {
  kept.clear();
  keptBytes = 0;
}
