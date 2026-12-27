// @ts-check
// The most one hit of a dungeon's foe takes from a player: a blow, an arrow, a spell or one round of a spell. A strong
// character met foes whose hardest hit took the whole of its health at once, so a fight ended before it could answer.
// No hit now takes more than BLOW_LIMIT_SHARE of the player's full health. Under BLOW_LIMIT_FROM_LEVEL nothing changes,
// but in a dungeon stood for a player of that level or more: it holds for a weaker friend in it too. It is weighed
// after armour and every scale, and before what the player's own guards take off. Not a DFU member.
import { effectiveLevel } from '../systems/mentorMode.js';

/** The most of a player's full health one hit takes. */
export const BLOW_LIMIT_SHARE = 0.4;
/** The first level it holds for: the level dungeons far from a city grow harder at (characters/farFoes.js). */
export const BLOW_LIMIT_FROM_LEVEL = 20;

/**
 * Marks `foe` as one whose hits are limited: a dungeon's (systems/dungeon/dungeonFoeStand.js).
 * @param {any} foe @param {number} [level] the level the dungeon stands at: the player's it was stood for
 */
export function limitBlowsOf(foe, level = 0) {
  if (foe) Object.assign(foe, { blowsLimited: true, stoodLevel: level });
}

/**
 * What a hit of `damage` by `foe` takes from `player`. `taken` is what the same hit already took: a spell of two harms
 * is one hit.
 * @param {any} foe the foe's entity, or null for a hit no foe dealt
 * @param {any} player the player's entity, or its level and full health
 * @param {number} damage @param {number} [taken]
 * @returns {number}
 */
export function limitedBlow(foe, player, damage, taken = 0) {
  if (foe?.blowsLimited !== true || !(damage > 0) || !(player?.maxHealth > 0)) return damage;
  if (Math.max(effectiveLevel(player), foe.stoodLevel ?? 0) < BLOW_LIMIT_FROM_LEVEL) return damage;
  const most = Math.max(1, Math.floor(player.maxHealth * BLOW_LIMIT_SHARE));
  return Math.min(damage, Math.max(0, most - taken));
}
