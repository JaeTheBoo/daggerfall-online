// @ts-check
// The last steps every procedural picture takes: light (with cast shadows), hollows darkened, a flat's outline, and
// the render into the textures' own palette (procPalette.js). Nothing here reads the game.
import { light, occlude, outline, soften, render } from './procSurface.js';
import { paletteShades } from './procRamps.js';
import { PALETTE_RGB } from './procPalette.js';

/** A record's own seed for the render's accent patches: the same picture every time it is painted. */
const recordSeed = (archive, record) => (Math.imul(archive | 0, 1000003) + (record | 0)) | 0;

/** The render's spread from a share or a map by material name (`default` for the rest; a null keeps a material's
 *  painted tones): fire and glow keep theirs unless named. */
function spreadOf(mats, spread) {
  if (spread === null || typeof spread === 'number') {
    if (spread === null) return null;
    const out = { default: spread };
    for (const name of ['fire', 'glassLit', 'lava']) if (mats[name] !== undefined) out[mats[name]] = null;
    return out;
  }
  const out = { default: spread.default ?? 0.7 };
  for (const [name, share] of Object.entries(spread)) if (name !== 'default' && mats[name] !== undefined) out[mats[name]] = share;
  return out;
}

/**
 * @param {import('./procSurface.js').Surface} surf
 * @param {any} mats - the picture's materials (procRamps.js materials)
 * @param {{ archive?: number, record?: number, strength?: number, cast?: number, reach?: number, ao?: number,
 *   edge?: number, contrast?: number, spread?: number | Record<string, number> | null, hsoft?: number,
 *   tsoft?: number }} [opts]
 */
export function finish(surf, mats, opts = {}) {
  soften(surf, 'height', opts.hsoft ?? 0.9);
  light(surf, { strength: opts.strength ?? 1, cast: opts.cast ?? 0.4, reach: opts.reach ?? 3, slope: 0.6 });
  if (opts.ao ?? 0.2) occlude(surf, { amount: opts.ao ?? 0.2 });
  if (!surf.tile && (opts.edge ?? 0.1)) outline(surf, opts.edge ?? 0.1);
  const contrast = opts.contrast ?? 0.55;
  for (let i = 0; i < surf.tone.length; i++) {
    surf.tone[i] += surf.shade[i] * contrast;
    surf.shade[i] = 0;
  }
  if (opts.tsoft) soften(surf, 'tone', opts.tsoft);
  const rgb = PALETTE_RGB;
  return render(surf, mats.ramps, {
    contrast,
    spread: spreadOf(mats, opts.spread === undefined ? 0.7 : opts.spread),
    palette: paletteShades(mats, rgb),
    seed: recordSeed(opts.archive ?? 0, opts.record ?? 0),
  });
}
