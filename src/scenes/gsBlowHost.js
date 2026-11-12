// The page's half of a blow's verdict from the game server (game-server/src/foes.js hit). On a foe the server rolls,
// the page's swing rolls nothing: it reaches the foe, sends the blow and keeps what the swing was. The server's
// `blow` frame says what the blow did, and the hit or the miss is played from that: the hit's sound, the blood, the
// foe's cry, its thorns and a concealed foe's flash, or the miss's sound, and the number the server landed in the
// HUD's hit numbers. A dose the server spent comes off the blade. So no hit shows that the server did not land.
import { audio } from '../systems/audio.js';
import { hitSoundFor, ENEMY_HIT_VOLUME } from '../systems/soundClips.js';
import { ENEMY_BASICS } from '../characters/enemy/enemyBasics.js';
import { monsterVolume } from '../systems/monsterVolume.js';
import { bossStrikeAt } from '../systems/bossTraits.js';
import { markConcealedHit } from '../systems/combatVisuals.js';
import { bloodHit } from '../combat/blood/bloodDecals.js';
import { reportPlayerAttack } from '../combat/formulas.js';
import { GS_FOE_OWNER } from '../net/gsWire.js';
import { bloodCentre } from './hitEffects.js';
import { zeroDamageHitSound, playFoeVoice, enemyPainVoice } from './hostCombat.js';

/** How long a swing waits for its verdict before it is forgotten: a frame the wire lost answers nothing. */
export const SERVED_SWING_KEPT_MS = 5000;
/** The most a swing's number runs to before it starts over (the wire's bound on `q`). */
export const SERVED_SWING_NUMBERS = 0xffff;

/** The swings whose verdict has not come, oldest first, and the foes this pass's swing reached. */
const swings = [];
const reached = new Set();
let numbered = 0;

/** A foe's name on the wire, as the dungeon's blow names it: a rest's encounter by the room's number, else its place. */
const wireKey = (i, xs) => `${xs ? 'x' : 'l'}${i}`;
const keyOf = (foe, foes) => (foe._encId != null ? wireKey(foe._encId, true) : wireKey(foe._surI ?? foes.indexOf(foe), false));

function forget(now) {
  while (swings.length && now - swings[0].at >= SERVED_SWING_KEPT_MS) swings.shift();
}

/**
 * The foes a swing reached (combat/playerWeapon.js resolveHit over `args`), those the game server rolls among them
 * at no damage and unrolled: each is kept until its verdict comes. `foesFrom` is whose stream the dungeon's foes
 * are and `isRoomFoe` its test for a foe the room shares; `forward`, `hitEffects`, `hurt` and `ecvT` are the swing's
 * look, the dungeon's blood, its door for harm to the player and its foe pass's clock, for the verdict's play.
 */
export function* servedSwings(weapon, args, foesFrom, isRoomFoe, foes, forward, hitEffects, hurt, ecvT, now = performance.now()) {
  reached.clear();
  forget(now);
  const served = (foe) => foesFrom === GS_FOE_OWNER && foe?._ownFrom == null && !!isRoomFoe(foe);
  for (const hit of weapon.resolveHit(...args, { served })) {
    if (hit.served) {
      reached.add(hit.foe);
      swings.push({ key: keyOf(hit.foe, foes), q: null, foe: hit.foe, weapon, blade: weapon.strikingWeapon ?? null, swing: weapon.machine?.state, forward, hitEffects, hurt, ecvT, at: now });
    }
    yield hit;
  }
}

/** Whether this pass's swing reached `foe` as one the server rolls: its miss is not played at the swing. */
export const servedSwingHeld = (foe) => reached.has(foe);

/**
 * The `hit` frame of a blow goes up the server's socket by `send`, carrying the number of the oldest swing that
 * waits on that foe: its verdict names the swing by it. A blow no swing made goes as it is, and its verdict plays
 * nothing. A frame the socket refused numbers no swing, so the blow's next try does.
 */
export function sendServedSwing(hit, send) {
  const waits = swings.find((s) => s.q == null && s.key === wireKey(hit.i, hit.xs === 1));
  if (!waits) return send(hit);
  const q = (numbered % SERVED_SWING_NUMBERS) + 1;
  if (!send({ ...hit, q })) return false;
  numbered = q;
  waits.q = q;
  return true;
}

/**
 * The server's verdict on a swing (net/gsWire.js readGsBlow), played: a blow that took health as a hit, any other
 * as a miss. Answers whether a swing waited for it.
 */
export function landServedBlow(blow, now = performance.now()) {
  forget(now);
  const at = blow.q == null ? -1 : swings.findIndex((s) => s.q === blow.q);
  if (at < 0) return false;
  const [s] = swings.splice(at, 1);
  const { foe, blade } = s;
  if (blow.pz && blade) blade.poisonType = -1;
  s.weapon.onAttackResult?.({ foe, damage: blow.d });
  reportPlayerAttack({ hit: blow.d > 0, damage: blow.d, target: foe.entity, weapon: blade });
  if (!(blow.d > 0)) {
    const snd = zeroDamageHitSound({ weapon: blade, arrowHit: false, parrySounds: !!ENEMY_BASICS[foe.mobileType]?.parrySounds, roll: Math.random() });
    if (snd?.at === 'enemy') audio.play3d(snd.sound, foe.ai.feet, 1.1, { maxDistance: 16 });
    else if (snd) audio.playOneShot(snd.sound, 1.1);
    return true;
  }
  audio.play3d(hitSoundFor(blade), foe.ai.feet, ENEMY_HIT_VOLUME, { maxDistance: 16 });
  const blood = bloodHit(blow.d, foe.entity, { fromPlayer: true, weapon: blade, swing: s.swing, forward: s.forward });
  s.hitEffects?.showBloodSplash(ENEMY_BASICS[foe.mobileType]?.bloodIndex ?? 0, bloodCentre(foe.ai.feet, foe.ai.height), null, blood);
  playFoeVoice(audio, foe, enemyPainVoice(foe, blow.d), monsterVolume);
  bossStrikeAt(foe.entity, blow.d, 'melee', blade, null, false, s.hurt);
  markConcealedHit(foe, s.ecvT + (now - s.at) / 1000);
  return true;
}

/** Tests: no swing waits. */
export function _resetServedSwings() {
  swings.length = 0;
  reached.clear();
  numbered = 0;
}
