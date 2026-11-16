// @ts-check
// The last steps every procedural picture takes: light (with cast shadows), hollows darkened, a flat's outline, and
// the render into the player's palette. The palette is the one DF-LOOK holds (the data pipeline hands it over); with
// none, the picture is drawn in the materials' own ramps.
import { light, occlude, outline, soften, render } from './procSurface.js';
import { paletteShades } from './procRamps.js';
import { dfLookPaletteRgb, lookSeed } from '../dfLook.js';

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
  const rgb = dfLookPaletteRgb();
  return render(surf, mats.ramps, {
    contrast,
    spread: opts.spread === undefined ? 0.7 : opts.spread,
    palette: rgb ? paletteShades(mats, rgb) : null,
    seed: lookSeed(opts.archive ?? 0, opts.record ?? 0),
  });
}
