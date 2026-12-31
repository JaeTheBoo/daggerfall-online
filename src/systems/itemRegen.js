// @ts-check
// What the Regenerates Health enchantment gives its wearer each magic round. A player's grows with their maximum health,
// so that it still counts on a strong character. A foe keeps Daggerfall's own point every four rounds (enchantments.js).
// The page heals by it, and the game server credits its count by it (game-server/src/poolCount.js).
import { ENCHANTMENT_TYPES } from '../formats/magicDef.js';
import { equipTableOf } from './equip.js';

/** What one enchantment gives a magic round, in per cent of the maximum health, and the most that all worn gear gives. */
const REGEN_PCT = 0.2;
const REGEN_PCT_MOST = 0.6;
/** The least one gives a round, in points: Daggerfall's one point every four rounds. */
const REGEN_LEAST = 1 / 4;

/** The health `count` worn enchantments give a body of `maxHealth` each round. @param {number} count @param {number} maxHealth */
const regenPoints = (count, maxHealth) =>
  Math.max(count * REGEN_LEAST, (Math.min(REGEN_PCT_MOST, count * REGEN_PCT) * maxHealth) / 100);

/** Each player's last round: which it was, how many enchantments it counted, and the part of a point left over. */
const lastRound = /** @type {WeakMap<object, { round: number, count: number, carry: number }>} */ (new WeakMap());

/**
 * One worn enchantment's whole points in magic round `round`, counted after the others that worked in the same round.
 * @param {any} player @param {number} round @returns {number}
 */
export function itemRegenTick(player, round) {
  const last = lastRound.get(player);
  const before = last?.round === round ? last.count : 0;
  const added = regenPoints(before + 1, player.maxHealth) - regenPoints(before, player.maxHealth);
  const owed = added + (last?.carry ?? 0);
  const whole = Math.floor(owed + 1e-9);
  lastRound.set(player, { round, count: before + 1, carry: Math.max(0, owed - whole) });
  return whole;
}

/**
 * The most that what `wearer` wears may regenerate a round, in per cent of `maxHealth`, as if each one's hour of light or
 * dark held. @param {any} wearer @param {number} maxHealth @returns {number}
 */
export function itemRegenPct(wearer, maxHealth) {
  const count = Object.values(equipTableOf(wearer))
    .filter((piece) => piece && (piece.currentCondition ?? 1) > 0)
    .flatMap((piece) => piece.enchantments ?? [])
    .filter((/** @type {any} */ row) => row?.type === ENCHANTMENT_TYPES.RegensHealth).length;
  return count && maxHealth > 0 ? (regenPoints(count, maxHealth) * 100) / maxHealth : 0;
}
