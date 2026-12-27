// @ts-check
// PVP-VITALS (2026-10-30, net/wild/pvpVitals.js): WHAT MY GAME TELLS THE REFEREE IT SPENT. While my flag is up the relay
// owns my health's rises and my magicka and fatigue, so it must hear of a potion I drank and a PvP bar spell I cast on
// myself (a party member's gift is its own cast frame, paid where the relay passes it). Each is queued here and leaves on
// the next health report (net/siege/refereeHealthMirror.js). A potion's Fortify Health lifts a duel's or a siege's count
// too. My harmful casts carry their number (`c`): one cast's area, landing on several players, is paid for once. A leaf
// but for the cast hook and the potion keys.
import { registerPlayerCastListener } from '../systems/playerCasts.js';
import { DECLARE, DECLARES_PER_REPORT, KIT_ORDER } from '../net/wild/pvpVitals.js';
import { POTION_EFFECT_KEYS, elementalShieldElement } from '../systems/spell/potionEffects.js';

const queue = /** @type {number[]} */ ([]);
/** The most declarations held while none can leave (offline): the newest are kept. */
const QUEUE_MAX = 32;
const push = (code) => {
  queue.push(code);
  if (queue.length > QUEUE_MAX) queue.shift();
};
let castNo = 0;

/** The keyed first effects the referee credits by their own code. */
const OWN_CODES = Object.freeze({
  [POTION_EFFECT_KEYS.fortifyHealth]: DECLARE.fortifyHealth,
  [POTION_EFFECT_KEYS.fortifyMagicka]: DECLARE.fortifyMagicka,
});

/**
 * The code a potion's first effect `effect` is declared by, where the referee credits it as itself: a Fortify Health, a
 * Fortify Magicka or an elemental shield. Null for any other.
 * @param {any} effect
 * @returns {number|null}
 */
export function ownPotionCode(effect) {
  if (typeof effect?.key !== 'string') return null;
  if (Object.hasOwn(OWN_CODES, effect.key)) return OWN_CODES[effect.key];
  return elementalShieldElement(effect) !== null ? DECLARE.shieldPotion : null;
}

/**
 * A potion of `kind` ('health', 'magicka', 'other' - combat/pvpPotions.js pvpPotionKind) drunk in a fight, `effect` the
 * first effect it landed: declared by that effect's own code where it has one, else by its kind.
 * @param {string} kind @param {any} [effect]
 */
export function declarePotion(kind, effect = null) {
  const own = ownPotionCode(effect);
  push(own ?? (kind === 'health' ? DECLARE.hpPotion : kind === 'magicka' ? DECLARE.mpPotion : DECLARE.otherPotion));
}
/** A PvP bar spell (`id`, systems/wild/pvpKit.js) cast on myself. */
export function declareKitSelf(id) {
  const i = KIT_ORDER.indexOf(id);
  if (i >= 0 && id !== 'damage') push(DECLARE.kit + i);
}
/** The declarations owed, at most a report's worth - left queued until `sent` says they went. */
export const pendingDeclares = () => queue.slice(0, DECLARES_PER_REPORT);
export function declaresSent(n) {
  queue.splice(0, n);
}
/** My last cast's number, for a harmful cast's frame. */
export const pvpCastNo = () => castNo;
/** Pins only. */
export function resetPvpDeclares() {
  queue.length = 0;
  castNo = 0;
}

registerPlayerCastListener('pvp-vitals', () => {
  castNo = castNo >= 1_000_000 ? 1 : castNo + 1;
});
