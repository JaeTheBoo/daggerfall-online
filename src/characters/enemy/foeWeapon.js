// @ts-check
// A forged class foe is drawn in what it wears and holds (systems/studioArt/forgeDressed.js): its rolled armour, each
// piece in its own metal, the clothes under it, its weapon. Where its look is not whole yet it draws the bow, crossbow
// or staff it carries (forgeBows.js, forgeCrossbows.js, forgeStaffs.js) in its class outfit. Its billboard keeps the
// class archive until the new archive has loaded, then draws from it, so the foe is never drawn from an archive with
// nothing in it. Its name in a revenant's tale stays the class archive's; a dressed foe falls in its own dress.

import { forgeBowArchive, forgeBowLayerOf } from '../../systems/studioArt/forgeBows.js';
import { forgeStaffArchive, forgeStaffLayerOf } from '../../systems/studioArt/forgeStaffs.js';
import { forgeCrossbowArchive, forgeCrossbowLayerOf } from '../../systems/studioArt/forgeCrossbows.js';
import { studioComposes, studioForgeStrips } from '../../systems/studioArt/studioArt.js';
import { dressedLook, dressedArchive } from '../../systems/studioArt/forgeDressed.js';
import { forgeMovesArchive } from '../../systems/studioArt/forgeMoves.js';
import { forgeRaceOf } from '../../systems/studioArt/forgeRaces.js';
import { addVendorTextures } from '../../systems/textureReplacement.js';
import { RACES } from '../../systems/races.js';
import { foeSpriteDress } from '../foeBodies.js';
import LOOKS from '../../systems/studioArt/forgeLooks.json' with { type: 'json' };

/** Class archive `archive` drawn with the forged weapon `item` is, or null where the forge made none. @param {any} item */
export function forgedWeaponArchive(archive, item) {
  const bow = forgeBowLayerOf(item);
  if (bow) return forgeBowArchive(archive, bow);
  const crossbow = forgeCrossbowLayerOf(item);
  if (crossbow) return forgeCrossbowArchive(archive, crossbow);
  const staff = forgeStaffLayerOf(item);
  return staff ? forgeStaffArchive(archive, staff) : null;
}

/** Class foe `entity`'s dressed archive on class archive `base` (forgeDressed.js), or null where its look is not whole
 *  or the studio has not installed the forge's strips. Its class's own clothes where every strip of them is drawn,
 *  else the plain clothes every foe wears, so a kit not yet drawn in every move never sends it back to the class
 *  outfit. @param {number} base @param {any} entity */
export function dressedFoeArchive(base, entity) {
  const body = LOOKS.looks[/** @type {keyof typeof LOOKS.looks} */ (String(base))]?.body;
  if (!body) return null;
  for (const kit of [true, false]) {
    const dress = foeSpriteDress(entity, body, { kit });
    if (!dress) return null;
    const raceId = RACES[/** @type {keyof typeof RACES} */ (dress.race)];
    const look = dressedLook(base, dress.slots, { race: forgeRaceOf(raceId) });
    const at = look ? dressedArchive(look, { strips: studioForgeStrips(), register: addVendorTextures }) : null;
    if (at != null) return at;
  }
  return null;
}

/**
 * Point `batch` (a foe's billboard, drawn from class archive `batch.archive`) at the foe dressed in what `entity` wears,
 * else at that archive composed with the bow or staff it holds, once `getTexture` has it - where the studio composes
 * the class archive's look. A dressed foe's own moves (its fall) are asked for with it. Answers the batch, so a host
 * wraps its billboard in it and grows nothing.
 * @param {any} batch @param {any} entity @param {(archive: number) => Promise<any>} getTexture
 * @param {(archive: number) => boolean} [composes] @param {(base: number, entity: any) => number | null} [dress]
 */
export function wieldForgedWeapon(batch, entity, getTexture, composes = studioComposes, dress = dressedFoeArchive) {
  if (!batch || typeof getTexture !== 'function') return batch;
  const dressed = composes(batch.archive) ? dress(batch.archive, entity) : null;
  const weapon = forgedWeaponArchive(batch.archive, entity?.weapon);
  const at = dressed ?? (weapon != null && composes(weapon) ? weapon : null);
  if (at == null) return batch;
  const from = batch.archive;
  Promise.resolve()
    .then(() => getTexture(at))
    .then((texture) => {
      if (!texture || batch.archive !== from) return;
      batch.archive = at;
      const moves = dressed != null ? forgeMovesArchive(at) : null;
      if (moves != null) Promise.resolve(getTexture(moves)).catch(() => {});
    })
    .catch(() => {});
  return batch;
}
