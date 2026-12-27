// @ts-check
// What my armour takes off a world boss's plain blow (net/gate/gateStrike.js armouredBlow). The breaches, the Sky Ketch,
// the Shattered Hour, the Dwarven Dragon and an invasion land theirs on my own screen as a share of my health, past the
// combat formulas that armour is read in.
import { afterArmorPoints, pcaaoArmorKept, pcaaoModules } from './pcaao.js';
import { entityArmorPoints } from '../systems/entityMods.js';
import { armouredBlow } from '../net/gate/gateStrike.js';

/**
 * What of an ordinary hit `entity`'s armour lets through, per cent, averaged over the body as a blow picks its parts: the
 * overhaul's edged row, the wear, the natural resistance and each part's armour points. A shield's block is a roll of its
 * own and is not counted. The stock formula's armour turns blows aside and cuts none, so without the overhaul it is all.
 * @param {any} entity @param {any} [modules] the overhaul's switches @returns {number}
 */
export function ordinaryHitKept(entity, modules = pcaaoModules()) {
  if (!entity || !modules.armorHitFormulaRedone) return 100;
  return pcaaoArmorKept(entity, 'edged', modules, (kept, part) => afterArmorPoints(kept, entityArmorPoints(entity, part)));
}

/** A plain blow of `dmg` on `entity` from a world boss's own body, after its armour.
 *  @param {any} entity @param {number} dmg */
export const breachBlow = (entity, dmg) => armouredBlow(dmg, ordinaryHitKept(entity));
