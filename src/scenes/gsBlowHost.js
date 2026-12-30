// The page's half of a blow's verdict from the game server (game-server/src/foes.js hit). On a foe the server rolls,
// the page's swing rolls nothing: it reaches the foe, sends the blow and keeps what the swing was. The server's
// `blow` frame says what the blow did, and the hit or the miss is played from that: the hit's sound, the blood, the
// foe's cry, its thorns and a concealed foe's flash, or the miss's sound, and the number the server landed in the
// HUD's hit numbers, with the critical strike and the backstab the server's roll told, and the number of each strike
// spell the weapon cast. A dose the server spent comes off the blade. So no hit shows that the server did not land.
// A shaft is the same: the page's own arrow lands nothing on such a foe, and the server's shaft says what it did.
// A blow that landed gives this player what its powers give for one (systems/servedStrikeGifts.js).
import { audio } from '../systems/audio.js';
import { hitSoundFor, ENEMY_HIT_VOLUME } from '../systems/soundClips.js';
import { ENEMY_BASICS } from '../characters/enemy/enemyBasics.js';
import { monsterVolume } from '../systems/monsterVolume.js';
import { bossStrikeAt } from '../systems/bossTraits.js';
import { markConcealedHit } from '../systems/combatVisuals.js';
import { bloodHit } from '../combat/blood/bloodDecals.js';
import { showBurning, zoneHand } from '../combat/technique/zoneBlow.js';
import { reportPlayerAttack, successfulBackstabText } from '../combat/formulas.js';
import { popupMessage } from '../systems/notify.js';
import { GS_FOE_OWNER } from '../net/gsWire.js';
import { hitHand } from '../net/gsHand.js';
import { ledDoor, ledHeld } from '../systems/ledDoor.js';
import { bloodCentre } from './hitEffects.js';
import { playerWeaponHitEntity } from '../systems/worldTick.js';
import { zeroDamageHitSound, playFoeVoice, enemyPainVoice, backstabSkillOf } from './hostCombat.js';
import { isBackFacing } from '../characters/enemy/enemyMotor.js';
import { noteSkillChallenge } from '../systems/skillSoftcap.js';
import { setMidScreenText } from '../ui/midScreenText.js';
import { gsBlowRefusedText } from '../systems/gsWords.js';
import { gsSwingTerms } from '../net/gsSwingTerms.js';
import { noteWeaponMiss } from '../systems/specialGems/attackNotes.js';
import { giveServedStrikeGifts } from '../systems/servedStrikeGifts.js';
import { playerDoor } from '../systems/playerDoor.js';

/** How long a swing waits for its verdict before it is forgotten: a frame the wire lost answers nothing. */
export const SERVED_SWING_KEPT_MS = 5000;
/** The most a swing's number runs to before it starts over (the wire's bound on `q`). */
export const SERVED_SWING_NUMBERS = 0xffff;

/** The shots whose verdicts may still come: the newest this many, each with the bow it left. */
export const SERVED_SHOTS_KEPT = 64;

/** The swings whose verdict has not come, oldest first, and the foes this pass's swing reached. */
const swings = [];
const reached = new Set();
let numbered = 0;
/** The shots loosed, by their number, and the dungeon's blood and its foe pass's clock as the last swing or shaft
 *  handed them: a shaft's verdict comes with neither, and plays through them. */
const shots = new Map();
let stage = { hitEffects: null, ecvT: null, at: 0 };
/** How many blows in a row the server has refused: the first of a run is said to the player. */
let refusals = 0;

/** A foe's name on the wire, as the dungeon's blow names it: a rest's encounter by the room's number, else its place. */
const wireKey = (i, xs) => `${xs ? 'x' : 'l'}${i}`;
/** The room's number for a foe among its encounters: a rest's encounter's, or a held foe's (scenes/gsLedHost.js),
 *  which a dungeon's own foe carries as `_gs` alone. */
const heldAs = (foe) => foe?._encId ?? foe?._gs ?? null;
const keyOf = (foe, foes) => (heldAs(foe) != null ? wireKey(heldAs(foe), true) : wireKey(foe._surI ?? foes.indexOf(foe), false));

function forget(now) {
  while (swings.length && now - swings[0].at >= SERVED_SWING_KEPT_MS) swings.shift();
}

/**
 * A swing at `foe` kept for its verdict: what played it, and what the blow's gifts read when it lands, as they stood at
 * the swing (the hand's wraps, the off hand, the technique's blow and the foe's health).
 */
function keptSwing(foe, weapon, foes, forward, hitEffects, hurt, ecvT, now) {
  const blade = weapon.strikingWeapon ?? null;
  return {
    key: keyOf(foe, foes), q: null, foe, weapon, blade, swing: weapon.machine?.state, forward, hitEffects, hurt, ecvT, at: now,
    wraps: blade ? null : (weapon.wraps ?? null),
    offHand: !!weapon.offStrike,
    technique: weapon.techniqueBlow ?? null,
    healthBefore: foe.entity?.health,
  };
}

/** The player this page plays, for a landed blow's gifts: the running scene's, or null before one has run a frame. */
const playerHere = () => playerDoor()?.player?.() ?? null;

/**
 * The foes a swing reached (combat/playerWeapon.js resolveHit over `args`), those the game server rolls among them
 * at no damage and unrolled: each is kept until its verdict comes. `foesFrom` is whose stream the dungeon's foes
 * are and `isRoomFoe` its test for a foe the room shares; `forward`, `hitEffects`, `hurt` and `ecvT` are the swing's
 * look, the dungeon's blood, its door for harm to the player and its foe pass's clock, for the verdict's play.
 */
export function* servedSwings(weapon, args, foesFrom, isRoomFoe, foes, forward, hitEffects, hurt, ecvT, now = performance.now()) {
  reached.clear();
  forget(now);
  stage = { hitEffects, ecvT, at: now };
  // a foe of the dungeon's own that the server holds is rolled there too, mine or my puppet of a party member's
  const served = (foe) => ledHeld(foe) || (foesFrom === GS_FOE_OWNER && foe?._ownFrom == null && !!isRoomFoe(foe));
  for (const hit of weapon.resolveHit(...args, { served })) {
    if (hit.served) {
      reached.add(hit.foe);
      swings.push(keptSwing(hit.foe, weapon, foes, forward, hitEffects, hurt, ecvT, now));
      // the dungeon sends a room foe's blow through its own door; a held foe's goes up by the held foes' door
      if (ledHeld(hit.foe)) ledDoor()?.sent(hit.foe);
    }
    yield hit;
  }
}

/**
 * One swing that reached `foe`, a foe the server rolls, kept until its verdict comes: a pool's swing, which finds its
 * held foes itself (scenes/gsLedHost.js), where a dungeon's keeps a whole pass's (servedSwings).
 */
export function keepServedSwing(foe, weapon, foes, forward, hitEffects, hurt, ecvT, now = performance.now()) {
  forget(now);
  stage = { hitEffects, ecvT, at: now };
  swings.push(keptSwing(foe, weapon, foes, forward, hitEffects, hurt, ecvT, now));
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
  // a melee blow names the piece its swing struck with, so the server rolls the blade in the hand now, and the
  // swing's way, hand and technique go with it (net/gsSwingTerms.js)
  if ((hit.kind ?? 'melee') === 'melee') hit = { ...hit, ...hitHand(waits.blade) };
  if (!send({ ...hit, q, ...gsSwingTerms(waits.weapon, waits.swing) })) return false;
  numbered = q;
  waits.q = q;
  return true;
}

/** A `shot` frame goes up by `send`, and the bow it left is kept by the shot's number for its shaft's verdict. */
export function sendServedShot(shaft, frame, send, now = performance.now()) {
  if (!send(frame)) return false;
  shots.delete(frame.n);
  shots.set(frame.n, { weapon: shaft.weapon ?? null, offHand: frame.oh === 1, at: now });
  if (shots.size > SERVED_SHOTS_KEPT) shots.delete(shots.keys().next().value);
  return true;
}

/**
 * This player's own shaft met `foe`, one the server rolls: it lands nothing here, no roll, no dose, no arrow left in
 * the body. The foe is told it was struck at, as every shaft that connects tells it, and the dungeon's blood is
 * kept for the verdict. The dungeon's host calls it in the arrow law's place (combat/arrowFlight.js), with its options.
 * The page still counts what its own roll counts (countServedShaft).
 */
export function servedShaftHit(m, foe, { playerEntity = null, playerFeet = null, hitEffects = null, onAttackFromPlayer = null } = {}) {
  if (!foe || foe.dead) return 0;
  stage = { ...stage, hitEffects };
  countServedShaft(playerEntity, playerFeet, foe);
  onAttackFromPlayer?.(foe, 0);
  playerWeaponHitEntity(playerEntity, foe.entity, { mobileType: foe.mobileType ?? null });
  return 0;
}

/**
 * What the page's own roll of a shaft counts, for one the server rolls (arrowFlight.js playerArrowDamage): a back
 * turned to `playerFeet` counts Backstabbing as its skill is read, and the foe is noted as the one the blow was
 * traded with, which weighs the Archery and Critical Strike uses of the next shots past 100.
 * @param {any} playerEntity @param {number[] | null} playerFeet @param {any} foe
 */
function countServedShaft(playerEntity, playerFeet, foe) {
  if (!playerEntity) return;
  const isBehind = !!foe.ai && !!playerFeet && isBackFacing(foe.ai.yaw, foe.ai.feet, playerFeet);
  backstabSkillOf(playerEntity, isBehind, foe);
  noteSkillChallenge(playerEntity, foe.entity);
}

/**
 * A shaft's verdict played on the foe it names among the dungeon's `foes`: a hit's sound, blood, cry and number. A
 * layout foe is one under the page's own layout `run`: past it the slot holds a quest's foe or a summon the page runs.
 */
function landServedShot(blow, foes, now, run) {
  const shot = shots.get(blow.sh);
  const laid = blow.i < run ? foes[blow.i] : null;
  const foe = blow.xs ? foes.find((f) => heldAs(f) === blow.i) : (foes.find((f) => f?._surI === blow.i) ?? laid);
  if (!shot || !foe?.ai || !foe.entity) return false;
  reportServedBlow(blow, foe, shot.weapon);
  if (!(blow.d > 0)) {
    noteWeaponMiss(playerHere());
    return true;
  }
  audio.play3d(hitSoundFor(shot.weapon), foe.ai.feet, ENEMY_HIT_VOLUME, { maxDistance: 16 });
  stage.hitEffects?.showBloodSplash(ENEMY_BASICS[foe.mobileType]?.bloodIndex ?? 0, bloodCentre(foe.ai.feet, foe.ai.height), null,
    bloodHit(blow.d, foe.entity, { fromPlayer: true, weapon: shot.weapon }));
  playFoeVoice(audio, foe, enemyPainVoice(foe, blow.d), monsterVolume);
  if (stage.ecvT != null) markConcealedHit(foe, stage.ecvT + (now - stage.at) / 1000);
  // a shaft's technique gives no rider here: the server credits a press from a swing alone
  giveServedStrikeGifts(playerHere(), foe, blow.d, { weapon: shot.weapon, offHand: shot.offHand });
  return true;
}

/**
 * A spell's verdict played on the foe it names among the dungeon's `foes`: what the server's landing took off its
 * health, as the number this player's own spell would have shown, and its cry. A landing that took nothing shows none.
 */
function landServedSpell(blow, foes, run) {
  const laid = blow.i < run ? foes[blow.i] : null;
  const foe = blow.xs ? foes.find((f) => heldAs(f) === blow.i) : (foes.find((f) => f?._surI === blow.i) ?? laid);
  if (!foe?.ai || !foe.entity) return false;
  if (!(blow.d > 0)) return true;
  reportPlayerAttack({ hit: true, damage: Math.round(blow.d), target: foe.entity });
  playFoeVoice(audio, foe, enemyPainVoice(foe, blow.d), monsterVolume);
  return true;
}

/**
 * A hit of this player's technique that acts by itself, landed by the server on a foe it holds: its number, what a blow
 * gives, and with its first on that foe its sound and the foe's cry. A miss shows as the page's own does.
 */
function landServedZone(blow, foes, run) {
  const laid = blow.i < run ? foes[blow.i] : null;
  const foe = blow.xs ? foes.find((f) => heldAs(f) === blow.i) : (foes.find((f) => f?._surI === blow.i) ?? laid);
  if (!foe?.ai || !foe.entity) return false;
  const { weapon, wraps, offHand } = zoneHand();
  reportServedBlow(blow, foe, weapon);
  if (!(blow.d > 0)) return true;
  const quiet = blow.zh !== 1;
  giveServedStrikeGifts(playerHere(), foe, blow.d, { weapon, wraps, offHand, quiet });
  if (quiet) return true;
  showBurning(foe);
  audio.play3d(hitSoundFor(weapon), foe.ai.feet, ENEMY_HIT_VOLUME, { maxDistance: 16 });
  playFoeVoice(audio, foe, enemyPainVoice(foe, blow.d), monsterVolume);
  return true;
}

/**
 * The server's verdict on a swing or on a shaft (net/gsWire.js readGsBlow), played: a blow that took health as a
 * hit, any other as a miss. `foes` are the dungeon's, for a shaft's foe, and `run` its layout's count. Answers whether
 * it was played.
 */
export function landServedBlow(blow, foes = [], now = performance.now(), run = foes.length) {
  forget(now);
  if (blow.sp != null) return landServedSpell(blow, foes, run);
  if (blow.zh != null) return landServedZone(blow, foes, run);
  if (blow.sh != null) return landServedShot(blow, foes, now, run);
  const at = blow.q == null ? -1 : swings.findIndex((s) => s.q === blow.q);
  if (at < 0) return false;
  const [s] = swings.splice(at, 1);
  const { foe, blade } = s;
  // a blow the server refused is no hit and no miss: neither plays, and the first of a run of them is said
  if (blow.no) return refusedBlow();
  refusals = 0;
  if (blow.pz && blade) blade.poisonType = -1;
  s.weapon.onAttackResult?.({ foe, damage: blow.d });
  reportServedBlow(blow, foe, blade);
  if (!(blow.d > 0)) {
    noteWeaponMiss(playerHere());
    const snd = zeroDamageHitSound({ weapon: blade, arrowHit: false, parrySounds: !!ENEMY_BASICS[foe.mobileType]?.parrySounds, roll: Math.random() });
    if (snd?.at === 'enemy') audio.play3d(snd.sound, foe.ai.feet, 1.1, { maxDistance: 16 });
    else if (snd) audio.playOneShot(snd.sound, 1.1);
    return true;
  }
  audio.play3d(hitSoundFor(blade), foe.ai.feet, ENEMY_HIT_VOLUME, { maxDistance: 16 });
  s.hitEffects?.showBloodSplash(ENEMY_BASICS[foe.mobileType]?.bloodIndex ?? 0, bloodCentre(foe.ai.feet, foe.ai.height), null,
    bloodHit(blow.d, foe.entity, { fromPlayer: true, weapon: blade, swing: s.swing, forward: s.forward }));
  playFoeVoice(audio, foe, enemyPainVoice(foe, blow.d), monsterVolume);
  bossStrikeAt(foe.entity, blow.d, 'melee', blade, null, false, s.hurt);
  markConcealedHit(foe, s.ecvT + (now - s.at) / 1000);
  giveServedStrikeGifts(playerHere(), foe, blow.d, { weapon: blade, wraps: s.wraps, offHand: s.offHand, technique: s.technique, healthBefore: s.healthBefore });
  return true;
}

/**
 * A swing's or a shaft's verdict on `foe`, told to the HUD's hit numbers as the page's own roll tells them: what each
 * of the weapon's strike spells took (`ss`), then the damage, with the critical strike and the backstab the server's
 * roll said (`cr`, `bs`). The strike spells come first because they land inside the blow's roll. A backstab is also
 * said on the HUD line, as the page's own roll says it (formulas.js backstabDamage).
 * @param {{ d: number, cr?: boolean, bs?: boolean, ss?: number[] }} blow @param {any} foe @param {any} weapon the piece it struck with
 */
function reportServedBlow(blow, foe, weapon) {
  for (const strikeDamage of blow.ss ?? []) reportPlayerAttack({ hit: true, damage: Math.round(strikeDamage), target: foe.entity });
  reportPlayerAttack({ hit: blow.d > 0, damage: blow.d, target: foe.entity, weapon, critical: !!blow.cr, backstab: !!blow.bs });
  if (blow.bs && blow.d > 0) popupMessage(successfulBackstabText());
}

/**
 * A swing whose blow the server refused: it stood too far by the server's body, came too soon, or its player is
 * out of the fight there. Nothing landed and nothing missed, so no sound, number or recoil plays. The player
 * reads one line for the first of each run, until a blow is judged again.
 */
function refusedBlow() {
  if (refusals++ === 0) setMidScreenText(gsBlowRefusedText());
  return true;
}

/** Tests: no swing waits. */
export function _resetServedSwings() {
  refusals = 0;
  swings.length = 0;
  reached.clear();
  numbered = 0;
  shots.clear();
  stage = { hitEffects: null, ecvT: null, at: 0 };
}
