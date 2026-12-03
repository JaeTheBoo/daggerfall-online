// @ts-check
// Which gem of a pack takes a trapped soul: Azura's Star first, then the first empty Soul Trap (SoulTrap.cs:117-163).
// The spell's own account is mysticism.js's, which re-exports these. A leaf, so the character's home fills a gem the
// game server's roll took without loading the spell engine (server/src/homeServedPieces.js).
import { hasArtifactSubtype, ARTIFACTS } from './artifactEffects.js';
import { DWARVEN_DRAGON_ID } from '../characters/dwarvenDragonId.js';

/** MiscItems.Soul_trap, the template DFU searches for by group and index (SoulTrap.cs:144). */
export const SOUL_TRAP_TEMPLATE = 274;

/**
 * FillEmptyTrapItem: the first empty Azura's Star of `items` takes soul `soulType`, else (unless `azurasStarOnly`) the
 * first empty Soul Trap. Answers the gem filled, or null. The Star is known by its artifact effect, as SoulTrap.cs:129
 * asks the item.
 * @param {any[]} items @param {number} soulType
 * @param {{ azurasStarOnly?: boolean, isAzurasStar?: (it: any) => boolean, isSoulTrap?: (it: any) => boolean }} [o]
 */
export function fillEmptyTrap(
  items,
  soulType,
  {
    azurasStarOnly = false,
    isAzurasStar = (it) => hasArtifactSubtype(it, ARTIFACTS.AzurasStar),
    isSoulTrap = (it) => it?.group === 'MiscItems' && it?.templateIndex === SOUL_TRAP_TEMPLATE,
  } = {},
) {
  // a clockwork has no soul, and the item law knows none past Enemy Expansion's (itemLaw.js soulLawful)
  if (soulType === DWARVEN_DRAGON_ID) return null;
  const empty = (/** @type {any} */ it) => (it?.trappedSoulType ?? null) === null;
  let trap = (items ?? []).find((it) => isAzurasStar(it) && empty(it)) ?? null;
  if (!trap && azurasStarOnly) return null;
  if (!trap) trap = (items ?? []).find((it) => isSoulTrap(it) && empty(it)) ?? null;
  if (!trap) return null;
  trap.trappedSoulType = soulType;
  return trap;
}
