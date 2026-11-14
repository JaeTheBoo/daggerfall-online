// @ts-check
// WHERE A FORGE FRAME'S WEAPON IS. A composed frame knows which of its pixels the weapon in hand wins (forgeLayers.js
// composeFrame `held`). The texture door keeps only the picture, so each frame's weapon is kept here as it is built,
// for the weapon glow to outline (eotbGlow.js heldGlowRecord) on a class sprite drawn from the forge. Pure but for its
// own store.

/** How many frames' weapons are kept, the oldest let go first: a few class archives' worth. */
export const HELD_KEPT = 768;

/** @type {Map<string, { held: Uint8Array, width: number, height: number }>} */
const kept = new Map();

/** The store's key of an archive's record's frame, as the renderer's texture key is. */
export const heldKey = (/** @type {number} */ archive, /** @type {number} */ record, /** @type {number} */ frame) =>
  `${archive}_${record}#${frame}`;

/** Keep a built frame's weapon (`held` top row first, 1 the weapon in hand, `width` by `height`). */
export function keepHeld(archive, record, frame, held, width, height) {
  if (!held || held.length !== width * height) return;
  const key = heldKey(archive, record, frame);
  if (kept.has(key)) kept.delete(key);
  else if (kept.size >= HELD_KEPT) kept.delete(/** @type {string} */ (kept.keys().next().value));
  kept.set(key, { held, width, height });
}

/** A frame's weapon as kept, or null where none was built or none was in hand. */
export function heldKept(archive, record, frame) {
  return kept.get(heldKey(archive, record, frame)) ?? null;
}

/** Let every kept frame go (tests). */
export function clearHeld() { kept.clear(); }
