// @ts-check
// WG2 A TOWN'S PADS: the ground a terraced building is cut and filled to -
// an oriented rectangle of its footprint grown by PAD_MARGIN_M at its level, falling back to the land over
// PAD_FALLOFF_M (the retaining wall stands there). One law for the generator that lays them and the sampler that stands
// the streamed ground on them, so the building and its ground agree on every thread.
import { TERRAIN_SIZE, HEIGHTMAP_DIMENSION } from '../terrain/terrainSampler.js';

export const PAD_MARGIN_M = 0.5;
/** A stair's step: its rise and its tread, metres - the town's stairs' and their models' (settle2/settle2Features.js). */
export const STAIR_M = Object.freeze({ rise: 0.3, tread: 0.32 });
export const PAD_FALLOFF_M = 1;

/** @typedef {{ at: number[], dir: number[], size: number[], level: number, flush?: boolean }} Pad at: world pixels; dir: its
 *  door's facing; size: metres; flush: its front drawn back PAD_MARGIN_M to its building's face, its door's stair there */

/** The ground at a world point with a pad on it: `h` where the pad does not reach. @param {Pad} pad @param {number} x @param {number} y @param {number} landHeight */
export function groundOnPad(pad, x, y, landHeight) {
  const dx = (x - pad.at[0]) * TERRAIN_SIZE, dy = (y - pad.at[1]) * TERRAIN_SIZE, along = pad.dir[0] * dx + pad.dir[1] * dy;
  const overAcross = Math.abs(-pad.dir[1] * dx + pad.dir[0] * dy) - pad.size[0] / 2, overAlong = Math.abs(along) - (pad.flush && along > 0 ? pad.size[1] / 2 - PAD_MARGIN_M : pad.size[1] / 2);
  if (overAcross <= 0 && overAlong <= 0) return pad.level;
  const beyondAcross = overAcross > 0 ? overAcross : 0, beyondAlong = overAlong > 0 ? overAlong : 0, e = Math.sqrt(beyondAcross * beyondAcross + beyondAlong * beyondAlong);
  if (e >= PAD_FALLOFF_M) return landHeight;
  const fraction = e / PAD_FALLOFF_M, ease = fraction * fraction * (3 - 2 * fraction);
  return pad.level + (landHeight - pad.level) * ease;
}
/** The pad's reach in world pixels from its centre (for an index). @param {Pad} pad */
export const padReach = (pad) => (Math.sqrt(pad.size[0] * pad.size[0] + pad.size[1] * pad.size[1]) / 2 + PAD_FALLOFF_M) / TERRAIN_SIZE;

/** The stream's nodes a world pixel (the kernel's near grid, 6.4 m apart). */
export const DRAWN_NODES = HEIGHTMAP_DIMENSION - 1;
/** THE GROUND AS THE STREAM DRAWS IT at a world point: `h` read at the four nodes of its quad and laid as the kernel's two
 *  triangles (terrain/terrainSurface.js surfaceHeightAt, the diagonal (i, j)-(i + 1, j + 1)). A pad narrower than a quad
 *  is not drawn whole, so a door is judged here. @param {(x: number, y: number) => number} heightAt @param {number} x @param {number} y */
export function drawnAt(heightAt, x, y) {
  const px = Math.floor(x), py = Math.floor(y), n = DRAWN_NODES, nodeX = (x - px) * n, nodeZ = (py + 1 - y) * n;
  const i = Math.max(0, Math.min(n - 1, Math.floor(nodeX))), j = Math.max(0, Math.min(n - 1, Math.floor(nodeZ))), fractionX = nodeX - i, fractionZ = nodeZ - j;
  const at = (a, b) => heightAt(px + a / n, py + 1 - b / n), h00 = at(i, j), h11 = at(i + 1, j + 1);
  if (fractionZ >= fractionX) { const h01 = at(i, j + 1); return h00 + fractionZ * (h01 - h00) + fractionX * (h11 - h01); }
  const h10 = at(i + 1, j);
  return h00 + fractionX * (h10 - h00) + fractionZ * (h11 - h10);
}
