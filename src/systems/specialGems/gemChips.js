// @ts-check
// What the status row says of the player's special gems: a tile for each effect that holds a count or runs for a time,
// and one for a moment when an effect without a look of its own went off. Two Moons has none: it only adds to a blow.
import { ownPowers } from '../ownPowers.js';
import { tempoPct } from './attackNotes.js';
import { isRoaming } from './bodyGems.js';
import { GEM_EFFECTS } from './effectNumbers.js';
import { gemEffectName } from './effectWords.js';
import { gemNow } from './foeHolds.js';
import { gemStateOf } from './gemState.js';
import { chosenGems, workingEffects } from './workingGems.js';

/** @typedef {import('./effectNumbers.js').GemEffect} GemEffect */
/** @typedef {import('./gemState.js').GemState} GemState */

/** How long the tile of an effect that only went off stays, in seconds. */
const MOMENT_S = 3;
/** The effects that go off with no look of their own. */
const MOMENTS = Object.freeze(/** @type {GemEffect[]} */ (['carryThrough', 'luckyBreak', 'clearBlood', 'bodyguard']));

/** The seconds left of a time on the gems' clock, or nothing once it is over. @param {number} until */
const secondsLeft = (until) => (until > gemNow() ? `${Math.ceil(until - gemNow())}s` : '');
/** A count of a most, or nothing at none. @param {number} count @param {number} most */
const countOf = (count, most) => (count > 0 ? `${count}/${most}` : '');
/** A gain in per cent, or nothing at none. @param {number} gain */
const gainOf = (gain) => (gain > 0 ? `+${gain}%` : '');

/** What each effect's tile says now, empty for no tile.
 *  @type {Readonly<Partial<Record<GemEffect, (state: GemState, player: any) => string>>>} */
const SAYS = Object.freeze({
  staticCharge: ({ charges }) => countOf(charges, GEM_EFFECTS.staticCharge.blows),
  circlingStones: ({ stones }) => countOf(stones.count, GEM_EFFECTS.circlingStones.most),
  constellation: ({ stars }) => (gemNow() < stars.until ? countOf(stars.count, GEM_EFFECTS.constellation.stars) : ''),
  overflow: ({ overflow }) => (overflow > 0 ? `${Math.ceil(overflow)}` : ''),
  giantForm: ({ giant }) => secondsLeft(giant.until),
  dustVeil: ({ dustUntil }) => secondsLeft(dustUntil),
  risingTempo: (_state, player) => gainOf(tempoPct(player)),
  twinArts: ({ arts }) => secondsLeft(Math.max(arts.weaponUntil, arts.spellUntil)),
  wayfinder: (_state, player) => (isRoaming(player) ? gainOf(GEM_EFFECTS.wayfinder.speed) : ''),
});

/** When the tile of each effect that only goes off ends. @type {Map<string, number>} */
const moments = new Map();
/** An effect went off: it gets its moment if nothing else shows it. @param {string} effect */
export function noteGemMoment(effect) {
  if (MOMENTS.includes(/** @type {GemEffect} */ (effect))) moments.set(effect, gemNow() + MOMENT_S);
}

/**
 * The tiles of the gems that work on the player, beside the other powers' (loot/lootPowers.js).
 * @param {any} entity
 */
export function gemHudChips(entity) {
  if (!ownPowers(entity)) return [];
  const effects = workingEffects(entity);
  if (!effects.size) return [];
  const state = gemStateOf(entity);
  return chosenGems(entity).flatMap((gem) => {
    const text = SAYS[gem.effect]?.(state, entity) ?? '';
    if (!text && !(gemNow() < (moments.get(gem.effect) ?? 0))) return [];
    return [{ key: `gem:${gem.effect}`, set: 'gem', name: gemEffectName(gem.effect), text, state: 'active', gem }];
  });
}
