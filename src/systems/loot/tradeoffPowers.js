// @ts-check
// What the trade-offs (tradeoffs.js) do in the player's own world: the hits Long Fuse still owes, the sworn Revenant the
// Blood Oath hands its share to, and the seconds its fall takes health away. The shares a hit, a heal and a regeneration
// ask for are handed out here too. The page keeps the memory of it for its one player (tradeoffMemory.js). A game server
// counts its own from the seat's record (game-server/src/seatDues.js), and none of this memory is a record's.
import { hurtPlayer, servedHurtLanding, setHurtDelay } from '../../characters/playerEntity.js';
import { healthCountedByServer } from '../../net/gsHealthCounted.js';
import { registerRegenStop } from '../courtRules.js';
import { computeEntityMods } from '../entityMods.js';
import { HARM_MARK_STRUCK_MS, foeHarmLanding, markPlayerHarm } from '../harmMark.js';
import { withHarmCause } from '../harmCause.js';
import { hudText } from '../notify.js';
import { memoryHeldFor, servedRecord } from '../ownPowers.js';
import { registerHealShare } from '../playerHeal.js';
import { guardRoom } from '../powerCeiling.js';
import { pendingPlayerBlow } from '../sigil/sigilSetPowers.js';
import { t } from '../textManager.js';
import { breakOath, dropFuse, fuseOwed, oathLeft, oweFuse, takeFuseDue } from './tradeoffMemory.js';
import {
  TRADEOFF,
  TRADEOFF_DUE_S,
  activeTradeoffs,
  fuseHeld,
  fuseParts,
  hasTradeoff,
  heavySetLess,
  pickTradeoff,
  regeneratesHealth,
  tradeoffHeal,
} from './tradeoffs.js';

/** What the sworn Revenant nearest the player takes a blow through. @typedef {{ hurt: (points: number) => void }} OathBearer */

/** @type {() => OathBearer | null} */
let nearestBearer = () => null;

/**
 * Sets what answers the sworn Revenant that stands nearest the player, or null with none at their side.
 * @param {(() => OathBearer | null) | null} find
 */
export function setOathBearer(find) {
  nearestBearer = typeof find === 'function' ? find : () => null;
}

/**
 * The player picks trade-off `id` to work: what it changes is laid on them at once.
 * @param {any} entity @param {string} id @returns {boolean} whether the picks changed
 */
export function chooseTradeoff(entity, id) {
  if (!pickTradeoff(entity, id)) return false;
  computeEntityMods(entity);
  if (entity.health > entity.maxHealth) entity.health = entity.maxHealth;
  if (entity.magicka > entity.maxMagicka) entity.magicka = entity.maxMagicka;
  return true;
}

/** Whether the hurt in hand is an enemy's hit: a blow, a shot, a spell, or a round of what one left. */
const enemyHitLanding = () => !!pendingPlayerBlow() || servedHurtLanding() || !!foeHarmLanding();

/**
 * What the trade-offs leave of a hurt of `damage` on the player, before a Shield spell's pool: Heavy Set's cut of a big
 * one, the Blood Oath's share of an enemy's hit, which the sworn Revenant takes, and Glass Edge's price last.
 * @param {any} entity @param {number} damage @returns {number}
 */
export function tradeoffTaken(entity, damage) {
  const active = activeTradeoffs(entity);
  let left = damage;
  if (active.includes('heavySet')) left *= 1 - guardRoom(heavySetLess(left, entity.maxHealth), 'loot') / 100;
  if (active.includes('bloodOath') && enemyHitLanding()) {
    const bearer = nearestBearer();
    const borne = bearer ? (left * guardRoom(TRADEOFF.bloodOath.share, 'loot')) / 100 : 0;
    left -= borne;
    if (Math.round(borne) > 0) bearer.hurt(Math.round(borne));
  }
  // a price is taken whole and makes room (powerCeiling.js guardRoom)
  if (active.includes('glassEdge')) left *= 1 - guardRoom(-TRADEOFF.glassEdge.taken, 'loot') / 100;
  return left;
}

/** A sworn Revenant fell: a player under the Blood Oath loses part of their maximum health for a time. @param {any} entity */
export function swornFell(entity) {
  if (!entity || !hasTradeoff(entity, 'bloodOath')) return;
  breakOath(TRADEOFF.bloodOath.seconds);
  computeEntityMods(entity);
  if (entity.health > entity.maxHealth) entity.health = entity.maxHealth;
  hudText(t('loot.tradeoff.oathBroken', 'Your Blood Oath is broken. You have less health for a time.'));
}

/** What the broken Blood Oath takes off the maximum health now, per cent: none for a game server's record. @param {any} entity */
export const oathHealthLess = (entity) =>
  !servedRecord(entity) && oathLeft() > 0 && hasTradeoff(entity, 'bloodOath') ? TRADEOFF.bloodOath.healthLess : 0;

/** The whole points of an enemy's hit of `damage` that come later. @param {any} entity @param {number} damage */
const heldBack = (entity, damage) => (hasTradeoff(entity, 'longFuse') ? fuseHeld(damage) : 0);

/** Owes the player `points` of the hit just taken, a part each second. @param {any} _entity @param {number} points */
const owe = (_entity, points) =>
  oweFuse(fuseParts(points), healthCountedByServer(), pendingPlayerBlow()?.attacker ?? foeHarmLanding()?.foe ?? null);

/**
 * Pays what Long Fuse owes by now, as one hurt that no guard, Shield or death save lessens. A part the game server has
 * taken by itself meanwhile (TRADEOFF_DUE_S) is let go. The debt ends with the player's life.
 * @param {any} entity
 */
export function payFuse(entity) {
  if (!(entity?.health > 0)) {
    dropFuse();
    return;
  }
  const owed = takeFuseDue().filter((debt) => !debt.wall || debt.late < TRADEOFF_DUE_S);
  const points = owed.reduce((total, debt) => total + debt.points, 0);
  if (!(points > 0)) return;
  const { foe } = owed[owed.length - 1];
  if (foe) markPlayerHarm(foe, { ms: HARM_MARK_STRUCK_MS });
  withHarmCause('longFuse', () => hurtPlayer(entity, points, { bypassShield: true }), foe);
}

/**
 * The HUD's chips for the trade-offs now: the health Long Fuse still takes, and the broken Blood Oath.
 * @param {any} entity
 */
export function tradeoffChips(entity) {
  const chips = [];
  const { points, seconds } = fuseOwed();
  if (points > 0 && memoryHeldFor(entity)) {
    const name = t('loot.tradeoff.fuseChip', 'Long Fuse {points}', { points });
    chips.push({ key: 'longFuse', set: 'legendary', name, text: `${seconds}s`, state: 'recovering' });
  }
  if (oathHealthLess(entity) > 0) {
    const name = t('loot.tradeoff.oathChip', 'Oath broken');
    chips.push({ key: 'bloodOath', set: 'legendary', name, text: `${Math.ceil(oathLeft())}s`, state: 'recovering' });
  }
  return chips;
}

setHurtDelay({ held: heldBack, owe });
registerHealShare('tradeoffs', tradeoffHeal);
registerRegenStop('tradeoffs', (entity) => !regeneratesHealth(entity));
