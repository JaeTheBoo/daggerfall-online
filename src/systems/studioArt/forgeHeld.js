// @ts-check
// WHERE A FORGE FRAME'S WEAPON IS, AND ITS SPELL'S LIGHT. A composed frame knows which of its pixels the weapon in hand
// wins and which the cast's spark wins (forgeLayers.js composeFrame `held`, `light`). The texture door keeps only the
// picture, so each frame's are kept here as it is built: the weapon for the glow to outline (eotbGlow.js
// heldGlowRecord), the light for the dress to dye in the cast's element (eotbDressed.js). Pure but for its own store.

/** How many frames' weapons are kept, the oldest let go first: a few class archives' worth. */
export const HELD_KEPT = 768;

/** @type {Map<string, { held: Uint8Array, width: number, height: number, light?: Uint8Array }>} */
const kept = new Map();

/** The store's key of an archive's record's frame, as the renderer's texture key is. */
export const heldKey = (/** @type {number} */ archive, /** @type {number} */ record, /** @type {number} */ frame) =>
  `${archive}_${record}#${frame}`;

/** Keep a built frame's weapon (`held` top row first, 1 the weapon in hand, `width` by `height`), and its spell's
 *  light where it has one (`light`, the same shape, 1 the spark). */
export function keepHeld(archive, record, frame, held, width, height, light = null) {
  if (!held || held.length !== width * height) return;
  const key = heldKey(archive, record, frame);
  if (kept.has(key)) kept.delete(key);
  else if (kept.size >= HELD_KEPT) kept.delete(/** @type {string} */ (kept.keys().next().value));
  kept.set(key, { held, width, height, ...(light?.length === width * height ? { light } : {}) });
}

/** A frame's weapon as kept (and its light, where it has one), or null where none was built or none was in hand. */
export function heldKept(archive, record, frame) {
  return kept.get(heldKey(archive, record, frame)) ?? null;
}

/** Let every kept frame go (tests). */
export function clearHeld() { kept.clear(); }
