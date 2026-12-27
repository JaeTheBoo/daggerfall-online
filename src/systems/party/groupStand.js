// @ts-check
// A dungeon stood for a group. In a player's own copy of a dungeon every foe is as strong as the largest group that has
// been in it that day, by the numbers a fight's own players weigh it by (partyScale.js). The size is kept for each
// character, by dungeon and day, so it holds for each of them when the group breaks up and one comes back alone.
// Not a DFU member.
import { foeFighters, partySizeOf, partyToughness } from './partyScale.js';
import { notePlayerScale } from '../foeStrength.js';

/** @typedef {Record<string, [day: number, size: number]>} GroupSizes a character's sizes, by the dungeon's public room */

/** The most dungeons a character's sizes are kept for: more than anyone clears in a day. */
export const GROUP_PLACES_MAX = 32;

/**
 * Raises `entity` to stand for a group of `size`, over the size it stands for already. It keeps the share of its
 * health it has. No skill learns more from it, since the raise answers the players and not the foe.
 * @param {any} entity a foe's entity @param {number} size
 * @returns {boolean} whether it rose
 */
export function standForGroup(entity, size) {
  const now = partySizeOf(size);
  const before = partySizeOf(entity.groupSize ?? 1);
  if (now <= before) return false;
  const raise = partyToughness(now) / partyToughness(before);
  const share = entity.maxHealth > 0 ? entity.health / entity.maxHealth : 1;
  entity.maxHealth = Math.max(1, Math.round(entity.maxHealth * raise));
  entity.health = entity.health > 0 ? Math.max(1, Math.round(entity.maxHealth * share)) : entity.health;
  entity.healthMult = (entity.healthMult ?? 1) * raise;
  // each player of the group brings hits of their own, so more of them fell a foe no single hit does
  if (entity.fewestHits > 1) entity.fewestHits *= raise;
  notePlayerScale(entity, { health: raise });
  entity.groupSize = now;
  return true;
}

/**
 * How many players a foe's blow is weighed for: those who fight it now, and no fewer than the group it stands for.
 * @param {any} foe @param {number} nowMs the clock its fighters are noted on
 */
export const fightersWeighed = (foe, nowMs) =>
  Math.max(foeFighters(foe, nowMs), partySizeOf(foe?.entity?.groupSize ?? 1));

/**
 * The size a character's dungeon stands at for `day`: 1 where none was kept, or one of another day.
 * @param {GroupSizes | null | undefined} sizes @param {string} place @param {number | null} day
 */
export function keptGroupSize(sizes, place, day) {
  const kept = sizes?.[place];
  return Array.isArray(kept) && kept[0] === day ? partySizeOf(kept[1]) : 1;
}

/**
 * A character's sizes with `size` kept for `place` on `day`, in a new record. Those of the days before go.
 * @param {GroupSizes | null | undefined} sizes @param {string} place @param {number} day @param {number} size
 * @returns {GroupSizes}
 */
export function keepGroupSize(sizes, place, day, size) {
  const others = Object.entries(sizes ?? {}).filter(([other, kept]) => other !== place && kept?.[0] >= day);
  return Object.fromEntries([...others.slice(1 - GROUP_PLACES_MAX), [place, [day, partySizeOf(size)]]]);
}
