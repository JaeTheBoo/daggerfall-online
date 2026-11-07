// @ts-check
// A forged foe draws the bow, crossbow or staff it carries (systems/studioArt/forgeBows.js, forgeCrossbows.js,
// forgeStaffs.js): an Archer with a daedric short bow is drawn from its class archive composed with that bow, one with
// a dwarven crossbow with that crossbow, a Mage with an ebony staff from its own composed with that staff. Its
// billboard keeps the class archive until that archive has loaded, then draws from it, so the foe is never drawn from
// an archive with nothing in it. The foe's own archive (its death, its name in a revenant's tale) stays the class
// archive.

import { forgeBowArchive, forgeBowLayerOf } from '../../systems/studioArt/forgeBows.js';
import { forgeStaffArchive, forgeStaffLayerOf } from '../../systems/studioArt/forgeStaffs.js';
import { forgeCrossbowArchive, forgeCrossbowLayerOf } from '../../systems/studioArt/forgeCrossbows.js';
import { studioComposes } from '../../systems/studioArt/studioArt.js';

/** Class archive `archive` drawn with the forged weapon `item` is, or null where the forge made none. @param {any} item */
export function forgedWeaponArchive(archive, item) {
  const bow = forgeBowLayerOf(item);
  if (bow) return forgeBowArchive(archive, bow);
  const crossbow = forgeCrossbowLayerOf(item);
  if (crossbow) return forgeCrossbowArchive(archive, crossbow);
  const staff = forgeStaffLayerOf(item);
  return staff ? forgeStaffArchive(archive, staff) : null;
}

/**
 * Point `batch` (a foe's billboard, drawn from class archive `batch.archive`) at that archive composed with the bow or
 * staff `entity` holds, once `getTexture` has it - where the studio composes one. Answers the batch, so a host wraps
 * its billboard in it and grows nothing.
 * @param {any} batch @param {any} entity @param {(archive: number) => Promise<any>} getTexture
 * @param {(archive: number) => boolean} [composes]
 */
export function wieldForgedWeapon(batch, entity, getTexture, composes = studioComposes) {
  const at = batch ? forgedWeaponArchive(batch.archive, entity?.weapon) : null;
  if (at == null || !composes(at) || typeof getTexture !== 'function') return batch;
  const from = batch.archive;
  Promise.resolve()
    .then(() => getTexture(at))
    .then((texture) => { if (texture && batch.archive === from) batch.archive = at; })
    .catch(() => {});
  return batch;
}
