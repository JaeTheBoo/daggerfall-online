// @ts-check
// WHERE A FORGE FRAME'S WEAPON IS, AND ITS SPELL'S LIGHT. A composed frame knows which of its pixels the weapon in hand
// wins and which the cast's spark wins (forgeLayers.js composeFrame `held`, `light`). The texture door keeps only the
// picture, so each frame's are kept here as it is built: the weapon for the glow to outline (eotbGlow.js
// heldGlowRecord), the light for the dress to dye in the cast's element (eotbDressed.js). A frame read and not kept is
// composed again by its archive's maker, so a frame still drawn gets its masks back. Pure but for its own stores.
import { onForgeRecycled } from './forgeRecycle.js';

/** How many bytes the kept masks may hold, the least recently read let go first. A mask is a byte a pixel: a class
 *  record's frame is about 16 KB (12 KB the median, 44 KB the largest), so this keeps some two thousand frames, every
 *  frame of a few looks at once (about 250 frames a class look, 550 a dressed one). */
export const HELD_BYTES = 32 * 1024 * 1024;

/** @type {Map<string, { held: Uint8Array, width: number, height: number, light?: Uint8Array }>} least recently read first */
const kept = new Map();
let keptBytes = 0;

/** The store's key of an archive's record's frame, as the renderer's texture key is. */
export const heldKey = (/** @type {number} */ archive, /** @type {number} */ record, /** @type {number} */ frame) =>
  `${archive}_${record}#${frame}`;

const bytesOf = (/** @type {{ held: Uint8Array, light?: Uint8Array }} */ e) => e.held.byteLength + (e.light?.byteLength ?? 0);
function drop(/** @type {string} */ key) {
  const e = kept.get(key);
  if (!e) return;
  kept.delete(key);
  keptBytes -= bytesOf(e);
}

/** Keep a built frame's weapon (`held` top row first, 1 the weapon in hand, `width` by `height`), and its spell's
 *  light where it has one (`light`, the same shape, 1 the spark). */
export function keepHeld(archive, record, frame, held, width, height, light = null) {
  if (!held || held.length !== width * height) return;
  const key = heldKey(archive, record, frame);
  drop(key);
  const e = { held, width, height, ...(light?.length === width * height ? { light } : {}) };
  kept.set(key, e);
  keptBytes += bytesOf(e);
  while (keptBytes > HELD_BYTES && kept.size > 1) drop(/** @type {string} */ (kept.keys().next().value));
}

/** A frame's weapon as kept (and its light, where it has one), or null where none was built or none was in hand. A
 *  read keeps it longest; a frame not kept is asked of its maker again (remakeMasks). */
export function heldKept(archive, record, frame) {
  const key = heldKey(archive, record, frame);
  const e = kept.get(key);
  if (!e) {
    remakeMasks(archive, record, frame);
    return null;
  }
  kept.delete(key);
  kept.set(key, e);
  return e;
}

/** A frame's weapon as heldKept answers, once a frame not kept has been composed again (null where it cannot be). */
export async function heldMade(archive, record, frame) {
  const now = heldKept(archive, record, frame);
  if (now) return now;
  await _remaking.get(heldKey(archive, record, frame))?.done;
  return kept.get(heldKey(archive, record, frame)) ?? null;
}

/** Each forge archive's maker: composes one of its frames again and keeps its masks, as the texture door's build does
 *  (forgeLayers.js buildKeptHeld). @type {Map<number, (record: number, frame: number) => any>} */
const _makers = new Map();
/** The frames being composed again, and when each was last asked: a frame that makes nothing is asked no more for a while. */
const _remaking = new Map();
/** How long a frame asked again waits before it is asked once more, ms. */
const REMAKE_MS = 5000;

/** Archive `archive`'s maker, or none. @param {number} archive @param {((record: number, frame: number) => any) | null} make */
export function setFrameMaker(archive, make) {
  if (typeof make === 'function') _makers.set(archive, make);
  else _makers.delete(archive);
}

/** Compose a frame again for its masks, where its archive has a maker and it was not asked a moment ago. Never throws.
 *  @param {number} archive @param {number} record @param {number} frame */
export function remakeMasks(archive, record, frame, now = Date.now()) {
  const make = _makers.get(archive);
  if (!make) return;
  const key = heldKey(archive, record, frame);
  if (now - (_remaking.get(key)?.at ?? -Infinity) < REMAKE_MS) return;
  if (_remaking.size > 256) for (const [k, asked] of _remaking) if (now - asked.at >= REMAKE_MS) _remaking.delete(k);
  const done = Promise.resolve().then(() => make(record, frame)).catch(() => null);
  _remaking.set(key, { at: now, done });
}

/** Let go of every mask kept for `archive` and its maker: the archive draws another look now. @param {number} archive */
export function forgetHeldArchive(archive) {
  const head = `${archive}_`;
  for (const key of [...kept.keys()]) if (key.startsWith(head)) drop(key);
  for (const key of [..._remaking.keys()]) if (key.startsWith(head)) _remaking.delete(key);
  _makers.delete(archive);
}

onForgeRecycled(forgetHeldArchive);   // an archive given to another look draws none of these

/** The bytes the kept masks hold. */
export const heldBytes = () => keptBytes;

/** Let every kept frame go (tests). */
export function clearHeld() { kept.clear(); keptBytes = 0; _remaking.clear(); }
