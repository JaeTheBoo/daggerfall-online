// @ts-check
// Blood Casting, a trade-off's way to pay for a spell (systems/loot/tradeoffs.js): the magicka goes first, and health
// pays what it does not cover, the same share of its own maximum. It never takes the last health, and a spell that gives
// health or magicka back still needs its magicka. The page pays here, and the game server prices a cast it judges with
// the same law on the seat's record.
import { hurtPlayer } from '../../characters/playerEntity.js';
import { isHealHealth, isHealSpellPoints, isRegenerate, isTransferHealth } from '../effects.js';
import { hasTradeoff } from '../loot/tradeoffs.js';
import { t } from '../textManager.js';

/** Whether a spell gives health or magicka back, so health may not pay for it. @param {any} spell */
const givesBack = (spell) =>
  (spell?.effects ?? []).some(
    (/** @type {any} */ effect) =>
      effect &&
      (isHealHealth(effect) || isRegenerate(effect) || isTransferHealth(effect) || isHealSpellPoints(effect)),
  );

/**
 * The health a cast of `spell` takes from `entity` for the `short` magicka it lacks: 0 when it lacks none, and null when
 * its health may not pay for it.
 * @param {any} entity @param {any} spell @param {number} short @returns {number | null}
 */
export function bloodPriceOf(entity, spell, short) {
  if (!(short > 0)) return 0;
  if (!hasTradeoff(entity, 'bloodCasting') || !(entity.maxMagicka > 0) || givesBack(spell)) return null;
  return Math.max(1, Math.ceil((short / entity.maxMagicka) * entity.maxHealth - 1e-9));
}

/** What the player is told when their health is too low to pay for a spell. */
export const tooHurtToCastText = () =>
  t('loot.tradeoff.tooHurtToCast', 'You do not have enough health to cast this spell.');

/** What the player lacks for a cast of `cost`. @param {any} entity @param {number} cost */
const magickaShort = (entity, cost) => Math.max(0, cost - (entity?.magicka ?? 0));

/**
 * Whether the player can pay for a cast of `cost`: `'magicka'` when it lacks magicka that health may not pay, `'health'`
 * when its health is too low to pay, else null.
 * @param {any} entity @param {any} spell @param {number} cost @returns {'magicka' | 'health' | null}
 */
export function costRefusal(entity, spell, cost) {
  const price = bloodPriceOf(entity, spell, magickaShort(entity, cost));
  if (price == null) return 'magicka';
  return price > 0 && price >= (entity.health ?? 0) ? 'health' : null;
}

/**
 * Takes a cast's `cost` from the player: its magicka down to none, then its health. A spell readied while the magicka
 * was there is cast all the same when some of it has gone, as in the original. Answers what it took of each.
 * @param {any} entity @param {any} spell @param {number} cost @returns {{ magicka: number, health: number }}
 */
export function payForCast(entity, spell, cost) {
  const health = bloodPriceOf(entity, spell, magickaShort(entity, cost)) ?? 0;
  const magicka = Math.min(cost, entity.magicka ?? 0);
  entity.magicka = Math.max(0, (entity.magicka ?? 0) - cost);
  if (health > 0) hurtPlayer(entity, health, { bypassShield: true, cause: 'bloodCasting' });
  return { magicka, health };
}

/**
 * Gives back what a cast took (payForCast), for one the game server refused. A player who died since takes none.
 * @param {any} entity @param {{ magicka: number, health: number }} paid
 */
export function giveCastBack(entity, paid) {
  if (!(entity?.health > 0)) return;
  entity.magicka = Math.min(entity.maxMagicka ?? Infinity, (entity.magicka ?? 0) + paid.magicka);
  if (paid.health > 0) entity.health = Math.min(entity.maxHealth ?? Infinity, entity.health + paid.health);
}
