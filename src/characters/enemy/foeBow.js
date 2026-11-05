// @ts-check
// A forged foe draws the bow it carries (systems/studioArt/forgeBows.js): an Archer with a daedric short bow is drawn
// from its class archive composed with that bow. Its billboard keeps the class archive until the bow's archive has
// loaded, then draws from it, so the foe is never drawn from an archive with nothing in it. The foe's own archive (its
// death, its name in a revenant's tale) stays the class archive.

import { forgeBowArchive, forgeBowLayerOf } from '../../systems/studioArt/forgeBows.js';
import { studioComposes } from '../../systems/studioArt/studioArt.js';

/**
 * Point `batch` (a foe's billboard, drawn from class archive `batch.archive`) at that archive composed with the bow
 * `entity` holds, once `getTexture` has it - where the studio composes one. Answers the batch, so a host wraps its
 * billboard in it and grows nothing.
 * @param {any} batch @param {any} entity @param {(archive: number) => Promise<any>} getTexture
 * @param {(archive: number) => boolean} [composes]
 */
export function wieldForgedBow(batch, entity, getTexture, composes = studioComposes) {
  const layer = forgeBowLayerOf(entity?.weapon);
  const at = batch && layer ? forgeBowArchive(batch.archive, layer) : null;
  if (at == null || !composes(at) || typeof getTexture !== 'function') return batch;
  const from = batch.archive;
  Promise.resolve()
    .then(() => getTexture(at))
    .then((t) => { if (t && batch.archive === from) batch.archive = at; })
    .catch(() => {});
  return batch;
}
