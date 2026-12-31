// @ts-check
// Where the page's own fights reach the special gems: an enemy's blow it rolled, a harm it landed on the player, a kill,
// a fall, a shield that broke and a heal past full. Where a game server counts the player's health, its room answers the
// same moments of the enemies it runs (game-server/src/seatGems.js), so the page answers none of those twice.
import {
  registerPlayerDamageMod,
  registerPlayerHurtListener,
  hurtCountedByServer,
} from '../../characters/playerEntity.js';
import { isFoeBlowAtPlayer } from '../../combat/dodgeRoll.js';
import { registerAttackResolutionListener } from '../../combat/formulas.js';
import { registerFoeFellListener } from '../foeFalls.js';
import { foeHarmLanding } from '../harmMark.js';
import { ownPowers } from '../ownPowers.js';
import { playerDoor } from '../playerDoor.js';
import { registerHealPastFull } from '../playerHeal.js';
import { registerPlayerKillListener } from '../playerKills.js';
import { registerShieldBrokeListener } from '../shieldBroke.js';
import { pendingPlayerBlow } from '../sigil/sigilSetPowers.js';
import { watchCoins } from './coinDraw.js';
import { passSpellsOn } from './contagion.js';
import { gemNow } from './foeHolds.js';
import { tellGemServer } from './gemLink.js';
import { givesPlayer, runsFoe } from './gemStage.js';
import { gemStateOf, plan } from './gemState.js';
import { blockedGems, guardedByGems, hurtGems, missedGems, shieldBroke } from './guardGems.js';
import { killGems } from './killGems.js';
import { healedPastFull } from './spellGems.js';
import { workingEffects } from './workingGems.js';

/** The name every listener here goes by. */
const NAME = 'specialGems';
/** Its own name beside attackNotes.js, which hears the player's attacks. */
const GUARD_NAME = 'specialGemGuard';

/** @typedef {import('./guardGems.js').HurtKind} HurtKind */

/** The enemy whose harm lands on the player now, and how, or null for a fall or a trap.
 *  @returns {{ attacker: any, kind: HurtKind } | null} */
function enemyHarm() {
  const spell = foeHarmLanding();
  if (spell?.foe) return { attacker: spell.foe, kind: 'spell' };
  const attacker = pendingPlayerBlow()?.attacker;
  return attacker && !attacker.isPlayer ? { attacker, kind: 'melee' } : null;
}

/** What the gems leave of a harm this page lands. @param {any} player @param {number} points */
export function guardedOnPage(player, points) {
  const harm = hurtCountedByServer() ? null : enemyHarm();
  if (!harm) return points;
  const left = guardedByGems(player, harm.attacker, points, harm.kind);
  return left === points ? points : Math.round(left);
}

/** A harm took health from the player. @param {any} player @param {{ before: number, after: number }} hurt */
function hurtOnPage(player, { before, after }) {
  const harm = before > after && after > 0 ? enemyHarm() : null;
  if (!harm || !ownPowers(player)) return;
  gemStateOf(player).foughtAt = gemNow();
  // a server that counts this health heard of the harm, or is told of it, and its room answers it
  if (givesPlayer()) hurtGems(player, before - after, harm.kind);
}

/** An enemy's blow that this page rolled is decided. @param {any} resolution */
function foeBlowRolled({ attacker, target, damage, shieldBlocked, dodged }) {
  if (!isFoeBlowAtPlayer(attacker, target)) return;
  if (shieldBlocked) blockedGems(target);
  if (!(damage > 0)) missedGems(target, attacker, dodged === true);
}

/** The player killed an enemy. @param {any} entity @param {{ fx: { at: number[] } | null, foe: any }} kill */
function killed(entity, { fx, foe }) {
  const player = playerDoor()?.player?.();
  if (!player) return;
  watchCoins(player, foe);
  if (!foe || runsFoe(foe)) killGems(player, foe ?? { entity }, fx?.at ?? foe?.ai?.feet);
}

/** An enemy fell, whoever struck last. @param {any} foe */
function fell(foe) {
  const player = playerDoor()?.player?.();
  if (player && runsFoe(foe)) passSpellsOn(player, foe.entity, foe.ai?.feet);
}

/** Damage used up a shield of magic on the player. The harm still lands, so what answers it waits for the next step.
 *  @param {any} player */
function shieldGone(player) {
  if (!ownPowers(player) || !workingEffects(player).has('shatterward')) return;
  plan(gemStateOf(player), 0, () => shieldBroke(player));
  if (!givesPlayer()) tellGemServer({ e: 'shield' });
}

registerPlayerDamageMod(NAME, guardedOnPage);
registerPlayerHurtListener(NAME, hurtOnPage);
registerAttackResolutionListener(GUARD_NAME, foeBlowRolled);
registerPlayerKillListener(NAME, killed);
registerFoeFellListener(NAME, fell);
registerShieldBrokeListener(NAME, shieldGone);
registerHealPastFull(NAME, healedPastFull);
