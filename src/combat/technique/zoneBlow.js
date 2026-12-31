// @ts-check
// A technique that acts by itself for a time (systems/specialGems/zones.js), opened by the page for its player. Each of
// its hits on an enemy this page runs is rolled as a swing of the weapon in hand is, and lands through the scene's door.
// A game server rolls those on the enemies it holds (game-server/src/seatZones.js), so the page tells it the technique
// and the hand. Of an enemy the server holds, the page only counts what its own roll would have counted.
import { isBackFacing } from '../../characters/enemy/enemyMotor.js';
import { hitHand } from '../../net/gsHand.js';
import { noteMyTechnique } from '../../net/peer/peerGems.js';
import { backstabSkillOf, backstabSkillSeen, tallySwingSkills } from '../../scenes/hostCombat.js';
import { playerDoor } from '../../systems/playerDoor.js';
import { noteSkillChallenge } from '../../systems/skillSoftcap.js';
import { tellGemServer } from '../../systems/specialGems/gemLink.js';
import { openZone } from '../../systems/specialGems/zones.js';
import { liveStat } from '../../systems/statMods.js';
import { calculateAttackDamage } from '../formulas.js';
import { foeUnaware, playerAttackOptions } from '../playerWeapon.js';
import { offHandToHit, OFF_HAND_BLOW } from '../twoHands/handsLaw.js';
import { scaleBlowDamage } from './techniqueBlow.js';
import { techniqueSeconds } from './techniqueRoster.js';

/**
 * @typedef {object} ZoneHand what a technique's hits are rolled with
 * @property {any} weapon the piece in the hand, or null for a fist @property {any} wraps a fist's wraps
 * @property {boolean} offHand whether it is the other hand of a pair
 * @property {any} [tech] the technique's row of the roster
 */
/** @type {ZoneHand} */
const NO_HAND = Object.freeze({ weapon: null, wraps: null, offHand: false });
/** The hand of the newest technique opened here: a game server's word of a hit names none. */
let lastHand = NO_HAND;
/** The hand a hit that a game server landed was made with. */
export const zoneHand = () => lastHand;

/** Shows the flames on an enemy that the newest technique opened here set alight, if it burns. @param {any} foe */
export function showBurning(foe) {
  const seconds = lastHand.tech?.burnSeconds;
  if (seconds) playerDoor()?.gemFx?.('burning', { foe, seconds });
}

/** @param {any} playerWeapon its PlayerWeapon @param {{ side: string | null, tech: any }} hand the technique's
 *  @returns {ZoneHand} */
function handOf(playerWeapon, { side, tech }) {
  const held = side ? playerWeapon.handItem(side) : (playerWeapon.restingWeapon ?? null);
  const weapon = held?.werecreatureClaws ? null : held;
  return { weapon, wraps: weapon ? null : (playerWeapon.wraps ?? null), offHand: side != null, tech };
}

/** The terms of a technique's hit for the damage formula. @param {any} player @param {ZoneHand} hand
 *  @param {{ strike: string | null, toHit: number }} tech @param {number} backstab the skill a back adds from
 *  @param {import('../../systems/specialGems/zones.js').ZoneHit} hit */
export function zoneHitOptions(player, { weapon, wraps, offHand }, tech, backstab, hit) {
  const options = playerAttackOptions(weapon, tech.strike, backstab);
  options.toHitMod += tech.toHit + (offHand ? offHandToHit(liveStat(player, 'agility')) : 0);
  const share = offHand ? OFF_HAND_BLOW : { blowWeight: 1 };
  return { ...options, wraps, ...share, ...(hit.quiet ? { blowWeight: 0 } : {}), landing: hit };
}

/**
 * Opens the technique in hand where the player stands. @param {any} player @param {any} playerWeapon its PlayerWeapon
 * @param {{ id: string, value: number, tech: any, side: string | null }} technique as techniques.js reads it in hand
 */
export function openTechniqueZone(player, playerWeapon, technique) {
  const { id, value, tech } = technique;
  const hand = handOf(playerWeapon, technique);
  lastHand = hand;
  let isTallied = false;
  const tally = () => {
    if (!isTallied) tallySwingSkills(player, hand.weapon, hand.offHand ? OFF_HAND_BLOW.blowWeight : 1);
    isTallied = true;
  };
  const isBehind = (/** @type {any} */ foe) => {
    const feet = playerDoor()?.feet();
    return !!feet && isBackFacing(foe.ai.yaw, foe.ai.feet, feet);
  };
  playerDoor()?.gemFx?.(id, { seconds: techniqueSeconds(tech) });
  noteMyTechnique(id);
  openZone(player, id, value, {
    strike(foe, hit) {
      const backstab = (hit.quiet ? backstabSkillSeen : backstabSkillOf)(player, isBehind(foe), foe);
      const options = zoneHitOptions(player, hand, tech, backstab, hit);
      const rolled = calculateAttackDamage(player, foe.entity, { ...options, unaware: foeUnaware(foe) });
      const dealt = scaleBlowDamage(rolled, hit.times);
      if (!hit.quiet) tally();
      if (dealt > 0) playerDoor()?.hurtFoe(foe, dealt);
      if (dealt > 0 && !hit.quiet) showBurning(foe);
      return dealt;
    },
    pass(foe) {
      backstabSkillOf(player, isBehind(foe), foe);
      noteSkillChallenge(player, foe.entity);
      tally();
    },
  });
  tellGemServer({ e: 'technique', tc: id, ...hitHand(hand.weapon), ...(hand.offHand ? { oh: 1 } : {}) });
}
