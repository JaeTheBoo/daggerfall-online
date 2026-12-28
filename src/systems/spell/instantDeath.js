// @ts-check
// Instant death on a strong foe of a hard ground: Cyrodiil's tiers and the dungeons with skulls (eliteFoes.js
// isStrongOnHardGround). It takes all of a foe's health at once, so no health answers it. A Disintegrate keeps a share
// of its chance there, rolled once a spell, and a stat drained to zero, which rolls no chance, does not kill. In DFU
// both kill any foe. A foe that takes no instant death at all is refused at the damage doors (refusesInstantDeath).
import { chanceValue, isDisintegrate } from '../effects.js';
import { isStrongOnHardGround } from '../eliteFoes.js';
import { killIfAnyLiveStatZero } from '../statMods.js';

/**
 * The share of its chance a Disintegrate keeps on such a foe. At a quarter a character who lives by it needs about as
 * many hits or casts for one as a character of the same level who has none.
 */
export const STRONG_FOE_DEATH_SHARE = 0.25;
/** The highest chance a roll can use: a spell may be made with more, and none of it past this helps. */
const SURE_CHANCE = 100;

/**
 * A player's spell as it lands on a foe. On a strong foe of a hard ground its best Disintegrate keeps
 * STRONG_FOE_DEATH_SHARE of its chance, before the saving throw, and any other in it is left out, so a spell made with
 * two or three rolls once. Its other effects, and any spell on another foe, are as they were.
 * @param {any} spell the spell's record, never changed @param {number} casterLevel the level it was cast at
 * @param {any} entity the foe's entity
 * @returns {any} the spell itself, or a copy with its Disintegrate weakened
 */
export function spellOnFoe(spell, casterLevel, entity) {
  const effects = /** @type {any[]} */ (spell?.effects ?? []);
  const deaths = effects.filter((effect) => effect && isDisintegrate(effect));
  if (!deaths.length || !isStrongOnHardGround(entity)) return spell;
  const chanceOf = (/** @type {any} */ death) => Math.min(SURE_CHANCE, chanceValue(death, casterLevel));
  const best = deaths.reduce((kept, death) => (chanceOf(death) > chanceOf(kept) ? death : kept));
  const weakened = { ...best, chanceBase: Math.round(chanceOf(best) * STRONG_FOE_DEATH_SHARE), chanceMod: 0 };
  const landing = effects.filter((effect) => effect === best || !deaths.includes(effect));
  return { ...spell, effects: landing.map((effect) => (effect === best ? weakened : effect)) };
}

/**
 * Kills a foe one of whose stats stands drained to zero, as killIfAnyLiveStatZero does, unless it is a strong foe of a
 * hard ground. @param {any} entity @param {any} sinks the foe's damage doors @param {number} dt seconds since the last call
 * @returns {boolean} whether it was killed
 */
export const killDrainedFoe = (entity, sinks, dt) =>
  !isStrongOnHardGround(entity) && killIfAnyLiveStatZero(entity, sinks, dt);
