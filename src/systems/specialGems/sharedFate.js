// @ts-check
// Shared Fate: a hit of the player's links the enemy it struck with up to three near it, and while the link holds, each
// takes a share of what the others take from the player's hits and damage spells. A hit shares before it links, so the
// first one on a group only ties it together. What a gem does is never shared.
import { GEM_EFFECTS } from './effectNumbers.js';
import { gemNow } from './foeHolds.js';
import { gemStateOf } from './gemState.js';
import { foesNear, hurtWithGem, showGem } from './gemStage.js';
import { workingEffects } from './workingGems.js';

const { enemies, range, seconds, share } = GEM_EFFECTS.sharedFate;

/** A hit or a damage spell of the player's landed `hit` on an enemy this end runs. @param {any} player
 *  @param {any} foe the scene's record of it, or null @param {number} hit */
export function shareFate(player, foe, hit) {
  if (!foe || !workingEffects(player).has('sharedFate')) return;
  const state = gemStateOf(player);
  if (gemNow() < state.fate.until && state.fate.foes.includes(foe))
    for (const linked of state.fate.foes)
      if (linked !== foe && !linked.dead) hurtWithGem(player, linked, (hit * share) / 100, 'sharedFate');
  const foes = foesNear(foe.ai.feet, range, foe.entity).slice(0, enemies);
  state.fate = { foes: foes.length ? [foe, ...foes] : [], until: gemNow() + seconds };
  if (foes.length) showGem('sharedFate', { foe, foes, seconds });
}
