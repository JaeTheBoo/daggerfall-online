// @ts-check
// How a foe's scale (its elite, champion, place and hero-threat multipliers) weighs the harm that comes in one piece:
// a spell, which no armour meets, and the part of a blow's roll past HEAVY_ROLL_FROM. A player's health grows slower
// than that scale, so at the whole of it a Lich's blow or a Daedra Lord's Shock took most of a player's health at
// once, while other foes took a few per cent. Heavy harm takes a share of the scale, and never less than its own roll:
// a foe with no scale strikes as it always did. A departure: Daggerfall Unity's foes have no scale.
import { isFoeBlowAtPlayer } from './dodgeRoll.js';

/** How much of a foe's blow, as rolled, takes its whole scale; what is past it is heavy. Most foes roll 6 to 15. */
export const HEAVY_ROLL_FROM = 30;
/** The share of a foe's scale that its heavy harm takes. */
export const HEAVY_SCALE_SHARE = 0.4;

/** The share of `scale` that heavy harm keeps: 1 for a foe with no scale. @param {any} scale */
export const heavyShareOf = (scale) =>
  Number.isFinite(scale) && scale > 1 ? Math.max(HEAVY_SCALE_SHARE, 1 / scale) : 1;

/**
 * The share of its scale a foe's heavy harm keeps, where the whole scale is laid on it after. The game server holds the
 * scale out of a roll and lays it later, and names it in `damageScaleHeldOut`.
 * @param {any} foe
 * @returns {number}
 */
export const heavyScaleKept = (foe) => heavyShareOf(foe?.damageScaleHeldOut ?? foe?.damageScale);

/**
 * The scale a foe's spells take: its blows' own, less what a dungeon far from a city raised on its blows alone
 * (characters/farFoeStats.js wearFarStats). Undefined for a foe with no scale.
 * @param {any} foe
 * @returns {number | undefined}
 */
export const spellScaleOf = (foe) => (Number.isFinite(foe?.damageScale) ? foe.damageScale / (foe.farBlows ?? 1) : undefined);

/**
 * A foe's blow at a player as rolled, before a critical strike and armour, with its heavy part cut so that the foe's
 * scale counts on it as heavy harm. Any other blow comes back as it is.
 * @param {any} attacker @param {any} target @param {number} rolled
 * @returns {number}
 */
export function foeHeavyRoll(attacker, target, rolled) {
  if (!isFoeBlowAtPlayer(attacker, target) || !(rolled > HEAVY_ROLL_FROM)) return rolled;
  return HEAVY_ROLL_FROM + Math.round((rolled - HEAVY_ROLL_FROM) * heavyScaleKept(attacker));
}
