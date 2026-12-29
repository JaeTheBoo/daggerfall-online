// @ts-check
// Willpower and Endurance each magic round (a classic minute, five real seconds). Willpower restores magicka:
// WILLPOWER_REGEN_PER_POINT per cent of the maximum a point it counts as (attributeSoftcap.js), 7.2% a real minute at
// 100, in a fight or out, beside every other regeneration and with no cap. Offline a NoRegenSpellPoints career gets
// none; online every career's runs, as the Wellspring's does. A game server credits the same share in its pool book
// (game-server/src/poolCount.js). An Endurance bonus adds health (statMods.js enduranceHealthOf): a rise heals
// nothing, and when it ends the round takes back what it lent, down to the lower maximum and no further.
// Not a DFU member: Daggerfall restores magicka only by rest.
import { liveStat, enduranceHealthOf } from './statMods.js';
import { hasSpecialAbility, SPECIAL_ABILITY, restIgnoresNoRegen } from './rest/rest.js';
import { registerMagicRoundHook } from './worldTick.js';
import { manaMine } from './playerHeal.js';
import { ownPowers, servedRecord } from './ownPowers.js';
import { wornHpOn } from './renownLayer.js';

/** Per cent of the maximum magicka each point of live Willpower restores a magic round. */
export const WILLPOWER_REGEN_PER_POINT = 0.006;
/** Magic rounds in a real minute: a round is a classic minute, five real seconds. */
export const ROUNDS_PER_REAL_MINUTE = 12;

/**
 * Per cent of its maximum magicka `entity` gets back each magic round from its Willpower. The career's rule is the
 * caller's (`regeneratesMagicka`): a game server is always online.
 * @param {any} entity @returns {number}
 */
export const willpowerRegenPct = (entity) => Math.max(0, liveStat(entity ?? {}, 'willpower')) * WILLPOWER_REGEN_PER_POINT;

/** Whether `entity`'s magicka comes back on its own here: never offline for a NoRegenSpellPoints career. @param {any} entity */
export const regeneratesMagicka = (entity) =>
  !(hasSpecialAbility(entity?.career, SPECIAL_ABILITY.NoRegenSpellPoints) && !restIgnoresNoRegen());

/** What the last round read of the health each entity's Endurance and worn Vigour lend it, so a fall is seen. */
const _lentHp = new WeakMap();

/**
 * The round for MY entity: the health an ended Endurance bonus or a piece taken off lent is taken back, down to the
 * lower maximum, then Willpower's magicka.
 * @param {any} entity
 */
export function attributeVitalsRound(entity) {
  if (!ownPowers(entity) || servedRecord(entity)) return;
  const lentHp = enduranceHealthOf(entity) + wornHpOn(entity, entity.rawMaxHealth);
  const was = _lentHp.get(entity) ?? lentHp;
  _lentHp.set(entity, lentHp);
  if (lentHp < was && entity.health > entity.maxHealth)
    entity.health = Math.max(entity.maxHealth, entity.health - (was - lentHp));
  if (!(entity.health > 0) || !(entity.maxMagicka > 0) || !Number.isFinite(entity.magicka)) return;
  if (entity.magicka >= entity.maxMagicka || !regeneratesMagicka(entity)) return;
  manaMine(entity, (entity.maxMagicka * willpowerRegenPct(entity)) / 100);
}

export const ATTRIBUTE_VITALS = 'attributeVitals';
registerMagicRoundHook(ATTRIBUTE_VITALS, attributeVitalsRound);
