// A building's service a seat's page used (`vit` `pl`, src/net/gsPlaceUses.js): what it gives the pools, at its most,
// where the seat's room is that building and its record is owed it. A temple heals its own whole at its healing rank
// (guild/guildServices.js freeHealing), and a Mages Guild's hall fills a Sorcerer member's magicka (freeMagickaRecharge).
// A tavern's drink gives its strongest pour's fatigue and magicka after its quarter hour (survival/tavernMenu.js
// tavernDrink, tavernRefresh). Anywhere else, or to a record not owed it, nothing.
import { GS_VIT_PLACES } from '../../src/net/gsPlaceUses.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { TEMPLE_DATA } from '../../src/systems/guild/guildVariants.js';
import { activeMemberships, isMember } from '../../src/systems/guild/guilds.js';
import { hasSpecialAbility, SPECIAL_ABILITY } from '../../src/systems/rest/rest.js';
import { GUILD_FACTION_IDS } from '../../src/systems/guild/guildFactions.js';
import { DRINK_ALCOHOL, DRINK_MINUTES } from '../../src/systems/survival/tavernMenu.js';
import { FATIGUE_MULTIPLIER } from '../../src/systems/statMods.js';

/** The strongest pour a tavern serves, of any tier (tavernMenu.js DRINK_ALCOHOL). */
export const STRONGEST_POUR = Math.max(...Object.values(DRINK_ALCOHOL).flat());

/** The type of the building a room stands in, from its classic block, or its made town's past the Bay (interiors.js
 *  openBuilding), or null for any other room. */
export function buildingTypeOf(/** @type {any} */ level) {
  const i = level?.interior;
  const t = i?.dfBlock?.rmbBlock?.fldHeader?.buildingDataList?.[i.record]?.buildingType ?? level?.buildingType;
  return Number.isInteger(t) ? t : null;
}

/** The faction of the building a room stands in, as buildingTypeOf reads its type, or null. */
export function buildingFactionOf(/** @type {any} */ level) {
  const i = level?.interior;
  const f = i?.dfBlock?.rmbBlock?.fldHeader?.buildingDataList?.[i.record]?.factionId ?? level?.buildingFaction;
  return Number.isInteger(f) ? f : null;
}

/** Whether the record is a Mages Guild member whose career cannot regenerate spell points (guildServices.js
 *  freeMagickaRecharge). */
export function guildRecharges(/** @type {any} */ sheet) {
  if (!sheet || !hasSpecialAbility(sheet.career, SPECIAL_ABILITY.NoRegenSpellPoints)) return false;
  return Object.values(activeMemberships(sheet) ?? {}).some((m) => m?.guild === 'MagesGuild' && isMember(m));
}

/** Whether the record holds a divine's rank at or past its temple's healing rank (guildServices.js freeHealing). */
export function templeHeals(/** @type {any} */ sheet) {
  if (!sheet) return false;
  for (const m of Object.values(activeMemberships(sheet) ?? {})) {
    const divine = typeof m?.guild === 'string' && m.guild.startsWith('Temple:') ? m.guild.slice('Temple:'.length) : null;
    const rank = divine && Object.hasOwn(TEMPLE_DATA, divine) ? TEMPLE_DATA[/** @type {keyof typeof TEMPLE_DATA} */ (divine)].healing : null;
    if (Number.isInteger(rank) && /** @type {number} */ (rank) <= (m.rank ?? -1)) return true;
  }
  return false;
}

/**
 * What service `code` gives a seat standing on `sheet` in the room of `level`: `whole` its health filled, `m` and
 * `f` the points, `minutes` the game minutes it passed first. Null for a service the room or the record does not give.
 * `mFull` its magicka filled. @returns {{ whole: boolean, m: number, f: number, minutes: number, mFull?: boolean } | null}
 */
export function placeGift(/** @type {any} */ level, /** @type {any} */ sheet, /** @type {number} */ code) {
  const type = buildingTypeOf(level);
  if (code === GS_VIT_PLACES.heal) return type === BUILDING_TYPES.Temple && templeHeals(sheet) ? { whole: true, m: 0, f: 0, minutes: 0 } : null;
  // a Mages Guild's hall fills a Sorcerer member's magicka (DaggerfallGuildServicePopupWindow.OnPush)
  if (code === GS_VIT_PLACES.recharge) return type === BUILDING_TYPES.GuildHall && buildingFactionOf(level) === GUILD_FACTION_IDS.MagesGuild && guildRecharges(sheet) ? { whole: false, m: 0, f: 0, minutes: 0, mFull: true } : null;
  if (code === GS_VIT_PLACES.drink) return type === BUILDING_TYPES.Tavern ? { whole: false, m: STRONGEST_POUR, f: STRONGEST_POUR * FATIGUE_MULTIPLIER, minutes: DRINK_MINUTES } : null;
  return null;
}
