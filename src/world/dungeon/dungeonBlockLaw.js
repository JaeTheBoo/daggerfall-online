// Small laws the dungeon's block build and its host both read, kept apart so the build can live in a module of its own.
import { ACTION_FLAGS } from '../rdbLayout.js';

/** A person whose flat shows text is that text's, never talked to (PlayerActivate.cs:745-751). */
export const showsText = (pn) => pn?.action?.actionFlag === ACTION_FLAGS.ShowText || pn?.action?.actionFlag === ACTION_FLAGS.ShowTextWithInput;

/**
 * The top of one placed model's world bounds, as Unity's Renderer.bounds.max.y reads it: the mesh's own local box (its
 * vertices' extent), its eight corners through the placement matrix, the highest. A renderer's world bounds are the
 * transformed box's, not the transformed vertices'.
 */
export function boundsTopY(positions, m) {
  let x0 = Infinity, y0 = Infinity, z0 = Infinity, x1 = -Infinity, y1 = -Infinity, z1 = -Infinity;
  for (let i = 0; i + 2 < positions.length; i += 3) {
    const x = positions[i], y = positions[i + 1], z = positions[i + 2];
    if (x < x0) x0 = x;
    if (x > x1) x1 = x;
    if (y < y0) y0 = y;
    if (y > y1) y1 = y;
    if (z < z0) z0 = z;
    if (z > z1) z1 = z;
  }
  if (!(x1 >= x0)) return -Infinity;
  let top = -Infinity;
  for (const x of [x0, x1]) for (const y of [y0, y1]) for (const z of [z0, z1]) top = Math.max(top, m[1] * x + m[5] * y + m[9] * z + m[13]);
  return top;
}
