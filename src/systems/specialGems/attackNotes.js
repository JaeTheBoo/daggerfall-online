// @ts-check
// What an attack of the player's leaves for the next ones: the average hit, Rising Tempo's hits in a row, Pounce's wait
// and Twin Arts' turn. The end that rolls a hit notes it, and so does the page as a game server tells it of one, since
// the swing's pace and a spell's price are the page's to play.
import { registerAttackResolutionListener } from '../../combat/formulas.js';
import { ownPowers } from '../ownPowers.js';
import { registerPlayerCastListener } from '../playerCasts.js';
import { registerSpellCostMod } from '../spellcost.js';
import { isContinuousDamage, isDamageHealth } from '../spell/effectRolls.js';
import { registerSpellSwing } from '../spell/spellPower.js';
import { SAME_ATTACK_S, gemSpellTimes } from './blowGems.js';
import { GEM_EFFECTS } from './effectNumbers.js';
import { gemNow } from './foeHolds.js';
import { gemStateOf } from './gemState.js';
import { weaponEffects, workingEffects } from './workingGems.js';

const { pounce: POUNCE, twinArts: TWIN_ARTS, risingTempo: TEMPO } = GEM_EFFECTS;
/** How long after a cast its damage still counts as that spell's for Pounce, in seconds: a missile's longest flight. */
const SPELL_FLIES_S = 3;

/** @typedef {import('./gemState.js').GemState} GemState */

/** Whether a spell does damage, at once or over time. @param {any} spell */
export const isDamageSpell = (spell) =>
  (spell?.effects ?? []).some(
    (/** @type {any} */ effect) => effect && (isDamageHealth(effect) || isContinuousDamage(effect)),
  );

/** An attack ended Pounce's wait or began it again. `gains` says how long what it does still gains; a miss gains nothing
 *  and leaves the gem armed for the next hit. @param {GemState} state @param {number | null} gains in seconds */
function notePounce({ pounce }, gains) {
  const now = gemNow();
  const waited = pounce.armed || now - pounce.attackedAt >= POUNCE.after;
  pounce.attackedAt = now;
  pounce.armed = waited && gains === null;
  if (waited && gains !== null) pounce.until = now + gains;
}

/** One more hit in a row. A swing that strikes several enemies counts once, and a miss before it ended the row, unless
 *  it was a miss of the same swing. @param {GemState} state */
function noteTempo({ tempo }) {
  const now = gemNow();
  if (now >= tempo.until || (tempo.missedAt > tempo.at && now - tempo.missedAt > SAME_ATTACK_S)) tempo.hits = 0;
  if (now - tempo.at > SAME_ATTACK_S || tempo.hits === 0) {
    tempo.hits = Math.min(TEMPO.most / TEMPO.speed, tempo.hits + 1);
    tempo.at = now;
  }
  tempo.until = now + TEMPO.seconds;
}

/** A weapon hit of the player's landed, here or on a game server. @param {any} player @param {any} held the weapon that
 *  struck, or a fist's wraps */
export function noteWeaponHit(player, held) {
  const effects = workingEffects(player);
  if (!effects.size) return;
  const state = gemStateOf(player);
  state.foughtAt = gemNow();
  notePounce(state, SAME_ATTACK_S);
  if (effects.has('twinArts')) {
    state.arts.weaponUntil = -Infinity;
    state.arts.spellUntil = gemNow() + TWIN_ARTS.seconds;
  }
  if (weaponEffects(player, held).includes('risingTempo')) noteTempo(state);
}

/** A weapon attack of the player's missed. @param {any} player */
export function noteWeaponMiss(player) {
  if (!workingEffects(player).size) return;
  const state = gemStateOf(player);
  notePounce(state, null);
  state.tempo.missedAt = gemNow();
}

/** What Rising Tempo adds to the attack speed now, in per cent. @param {any} entity */
export function tempoPct(entity) {
  if (!ownPowers(entity)) return 0;
  const { hits, at, missedAt, until } = gemStateOf(entity).tempo;
  const now = gemNow();
  const missed = missedAt > at && now - missedAt > SAME_ATTACK_S;
  return hits > 0 && now < until && !missed && workingEffects(entity).has('risingTempo') ? hits * TEMPO.speed : 0;
}

/** A spell left the player's hands. @param {any} player @param {any} spell */
export function noteCast(player, spell) {
  if (!ownPowers(player) || !isDamageSpell(spell)) return;
  const effects = workingEffects(player);
  if (!effects.size) return;
  const state = gemStateOf(player);
  notePounce(state, SPELL_FLIES_S);
  state.arts.spellUntil = -Infinity;
  if (effects.has('twinArts')) state.arts.weaponUntil = gemNow() + TWIN_ARTS.seconds;
}

/** A damage spell's magicka after a weapon hit, by Twin Arts. @param {any} entity @param {number} cost
 *  @param {any} [spell] */
export function gemCastCost(entity, cost, spell = null) {
  if (!ownPowers(entity) || !isDamageSpell(spell) || gemNow() >= gemStateOf(entity).arts.spellUntil) return cost;
  return workingEffects(entity).has('twinArts') ? cost * (1 - TWIN_ARTS.cost / 100) : cost;
}

registerAttackResolutionListener('specialGems', (/** @type {any} */ { attacker, target, damage }) => {
  if (ownPowers(attacker) && !target?.isPlayer && !(damage > 0)) noteWeaponMiss(attacker);
});
registerPlayerCastListener('specialGems', noteCast);
registerSpellCostMod('specialGems', gemCastCost);
registerSpellSwing('specialGems', gemSpellTimes);
