// @ts-check
// Coin Draw: the gold on an enemy the player killed comes to them. A body's list is written once its room has rolled it,
// a moment after the fall, so the body is watched for a while. The gold leaves the list as a hand would take it, so a
// shared body claims it of its room like any other take. Alone the player takes it all, and beside party mates one
// even share of it.
import { isGoldPieces } from '../inventory.js';
import { applyTransfer, planTake } from '../item/itemTransfer.js';
import { killNeverCounts } from '../killCounts.js';
import { apartOnGround } from '../loot/foeReach.js';
import { ownPowers } from '../ownPowers.js';
import { isPersonalLoot } from '../roomLoot.js';
import { GEM_EFFECTS } from './effectNumbers.js';
import { gemNow } from './foeHolds.js';
import { alliesNear, gemBody, showGem } from './gemStage.js';
import { gemStateOf } from './gemState.js';
import { workingEffects } from './workingGems.js';

/** How long a body is watched for its gold, in seconds. */
const WATCHED_S = 10;
/** How near the body a party mate stands who shares its gold, in metres. */
const MATES_RANGE_M = 40;

/**
 * @typedef {object} CoinBody a body watched for its gold
 * @property {any} foe the enemy's record @property {number} until when the watch ends
 * @property {Set<'shared' | 'own'>} drawn the piles taken already: a claim its room refuses is not made again
 */

/** Whether an enemy lies near enough for its gold to come. @param {any} foe */
function isNear(foe) {
  const from = gemBody()?.feet;
  return !!from && !!foe.ai?.feet && apartOnGround(from, foe.ai.feet) <= GEM_EFFECTS.coinDraw.range;
}

/** Watches the body of an enemy the player killed for its gold. @param {any} player @param {any} foe */
export function watchCoins(player, foe) {
  if (!foe?.entity || killNeverCounts(foe.entity) || !ownPowers(player)) return;
  if (!workingEffects(player).has('coinDraw') || !isNear(foe)) return;
  gemStateOf(player).coins.push({ foe, until: gemNow() + WATCHED_S, drawn: new Set() });
}

/** How much of a pile is the player's: all of their own bonus, and an even share of what the party shares.
 *  @param {any} pile @param {number[]} feet where the body lies */
function shareOf(pile, feet) {
  const count = pile.stackCount ?? 1;
  if (isPersonalLoot(pile)) return count;
  const mates = alliesNear(feet, MATES_RANGE_M).filter((ally) => !ally.isSworn).length;
  return Math.ceil(count / (1 + mates));
}

/** Takes the gold a watched body shows. @param {any} player @param {CoinBody} body */
function drawFrom(player, { foe, drawn }) {
  const items = foe.entity.items;
  if (!Array.isArray(items) || !isNear(foe)) return;
  for (const pile of items.filter(isGoldPieces)) {
    const whose = isPersonalLoot(pile) ? 'own' : 'shared';
    if (drawn.has(whose)) continue;
    const plan = planTake(pile, { bag: player.items ?? [], entity: player });
    if (!plan.ok) continue;
    drawn.add(whose);
    const amount = Math.min(plan.amount, shareOf(pile, foe.ai.feet));
    applyTransfer(pile, { ...plan, amount }, items, (player.items ??= []), { entity: player, toPlayer: true });
    showGem('coinDraw', { at: foe.ai.feet, count: amount });
  }
}

/** Takes what gold the watched bodies show by now. @param {any} player */
export function drawCoins(player) {
  const state = gemStateOf(player);
  if (!state.coins.length) return;
  state.coins = state.coins.filter(({ until }) => gemNow() < until);
  for (const body of state.coins) drawFrom(player, body);
}
