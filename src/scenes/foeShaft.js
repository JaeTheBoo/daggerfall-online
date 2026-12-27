// A foe's shaft that reached the player in a dungeon, landed as Daggerfall's BowDamage lands it on the player
// (EnemyAttack.cs:134-148): ApplyDamageToPlayer's Dodging tally, the roll, the hit sound, the flash and the cry, or
// the miss sound from the shooter, and the arrow added to the player's pack. The dungeon's flight calls it when a
// shaft strikes the player, and so does a game server's `harm` frame for a shaft it flew and rolled itself.
import { ledHeld } from '../systems/ledDoor.js';
import { playerEntity, surfacePlayer } from '../characters/playerEntity.js';
import { tallySkill, SKILLS } from '../systems/skills.js';
import { inflictPoison } from '../systems/poisons.js';
import { addItem } from '../systems/inventory.js';
import { bowDamageArrow } from '../combat/enemyEquipment.js';
import { hitSoundFor, PLAYER_HIT_VOLUME } from '../systems/soundClips.js';
import { flashPlayerDamage } from '../ui/damageFlash.js';
import { audio } from '../systems/audio.js';
import { aimedBlowInfo, enemyMissSound, playerPainVoice, playPlayerVoice } from './hostCombat.js';
import { GS_FOE_OWNER } from '../net/gsWire.js';
import { limitedBlow } from '../combat/foeBlowLimit.js';
import { missileHitsCapsule, missileHitsFoe, PLAYER_BODY_RADIUS } from '../systems/spellcast.js';
import { servedRoll } from './gsFoesHost.js';

/**
 * Whether the game server rolls `foe`'s blows and shafts: a foe the room shares (`isRoomFoe`, the dungeon's own test:
 * its layout's run and the room's encounters) while the server streams the room, and none another player owns. A foe
 * this client alone runs, a quest's or a loose one, rolls here.
 */
export const gsRollsFoe = (foe, foesFrom, isRoomFoe) => !!foe && foe._ownFrom == null && foesFrom === GS_FOE_OWNER && !!isRoomFoe?.(foe);
/** Whether the game server lands this player's shaft on `foe`: a foe it rolls, or one of the dungeon's own that it
 *  holds (scenes/gsDungeonLed.js), this page's or a party member's. The server flies every shaft loosed in a dungeon
 *  it runs, so the page's own arrow lands nothing on such a foe. */
export const gsLandsShaft = (foe, foesFrom, isRoomFoe) => gsRollsFoe(foe, foesFrom, isRoomFoe) || ledHeld(foe);

/**
 * Whether a drawn `shaft`, one another machine flies and rolls, stops where it is now: on the player's body or on a
 * foe's, but never on the foe that loosed it. The shaft leaves from inside its shooter's reach, and a fast frame's
 * short step does not carry it out.
 */
export function drawnShaftStops(shaft, foes, playerFeet, playerHeight) {
  if (playerFeet && missileHitsCapsule(shaft.pos, playerFeet, playerHeight, PLAYER_BODY_RADIUS)) return true;
  for (const foe of foes) if (!foe.dead && foe !== shaft.shooterFoe && missileHitsFoe(shaft.pos, foe)) return true;
  return false;
}

/**
 * The dungeon's missile `shaft` (its `shooterFoe`, `weapon` and `aimed`) lands on the player. The dungeon's `deps`:
 * `foeDeps` its foe subsystem, `_weighHit` its party weight, `hurtPlayer` its door for damage, `say` its HUD line and
 * `minutes` its clock. With `served`, the game server's `harm` for the shaft, the roll is the server's and is weighed
 * already, and the arrow comes only where the server says it is the player's.
 * @param {any} shaft @param {any} foeDeps @param {import('../net/gsWire.js').GsHarm|null} [served]
 * @param {{ _weighHit: (foe: any, dmg: number) => number, hurtPlayer: (dmg: number) => void, say: (line: string) => void, minutes: { value: number } }} deps
 */
export function foeShaftOnPlayer(shaft, foeDeps, { _weighHit, hurtPlayer, say, minutes }, served = null) {
  const shooter = shaft.shooterFoe;
  // An arrow reaching the player rides the same ApplyDamageToPlayer as a melee blow, so Dodging counts it, hit or miss.
  tallySkill(playerEntity, SKILLS.Dodging, 1);
  const roll = served ? servedRoll(served) : foeDeps;
  const rolled = roll && shooter ? roll.calculateAttackDamage(shooter.entity, playerEntity, {
    weapon: shaft.weapon,   // the target's group comes from the entity: the player is Humanoid
    blowInfo: shaft.aimed ? aimedBlowInfo(shaft) : null,   // an aimed shot's weight
    onInflictPoison: (_attacker, _target, poison) => inflictPoison(playerEntity, poison, false, { currentMinute: Math.floor(minutes.value) }),
    say,
  }) : 0;
  // weighed once, so the flash and the cry read what I took, and held to the most one hit of a dungeon's foe takes
  const dmg = limitedBlow(shooter?.entity, playerEntity, served ? rolled : _weighHit(shooter, rolled));
  hurtPlayer(dmg);
  // The bow is the weapon, so its hit sound is the weapon's, at the player's own volume.
  if (dmg > 0) {
    audio.playOneShot(hitSoundFor(shaft.weapon), PLAYER_HIT_VOLUME);
    flashPlayerDamage(dmg);
    playPlayerVoice(audio, playerPainVoice(playerEntity, dmg));
  } else if (shaft.shooterFoe) {
    // ApplyDamageToPlayer's miss arm rings on the shooter's own source (EnemyAttack.cs:297-298).
    audio.play3d(enemyMissSound(shaft.weapon), [shooter.ai.feet[0], shooter.ai.feet[1] + 0.9, shooter.ai.feet[2]], 1, { maxDistance: 16 });
  }
  if (!served || served.ra) addItem(playerEntity.items, bowDamageArrow());
  surfacePlayer();
  return dmg;
}
