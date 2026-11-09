// What the page's foe senses count for the seat a server foe hunts, beside the server's own detection, which stays as it
// is. The first time a foe sees a seat is its first contact (EnemySenses.cs:503-528): a foe with a language rolls the
// page's check once for that character, on dice the page can work out, and a success calms the foe for the room. While
// the foe does not see the seat, the minute's Stealth check counts as the page's does (enemyMotor.js _stealthCheck):
// once a game minute a seat, in the classic spawn band and in stealth reach, a slow mover on even minutes alone and a
// fast mover only before contact, never while the foe can hear a seat it has met.
import { SKILLS } from '../../src/systems/skills.js';
import { seededRolls } from '../../src/systems/roomLoot.js';
import { tongueUses, tongueRollName } from '../../src/systems/skillUses.js';
import { enemyLanguageSkill, calculateEnemyPacification } from '../../src/combat/formulas.js';
import { STEALTH_MAX_DISTANCE, STEALTH_TALLY, stealthMinute, wouldBeSpawnedInClassic, canHearTarget } from '../../src/characters/enemy/enemyMotor.js';
import { sharedClassicMinutes } from '../../src/net/wire.js';
import { stockSheet } from './character.js';
import { tallyUse } from './seatEvents.js';

/** The realm's game minute at wall time `ms`: the page's foes check Stealth on its clock. */
export const realmMinute = (/** @type {number} */ ms) => Math.floor(sharedClassicMinutes(ms));

/** A foe's number on the dice: a rest encounter's has an `x` before it, as its own numbers are. */
export const foeDiceName = (/** @type {any} */ f) => `${f.enc ? 'x' : ''}${f.i}`;

/** The roll of the language check of foe `f` against character `ci` in room `room`, in [0, 1). */
export const tongueRoll = (/** @type {string} */ room, /** @type {any} */ f, /** @type {string} */ ci) => seededRolls(tongueRollName(room, foeDiceName(f), ci))();

/**
 * One step of foe `f` hunting `body` (`{ seat, feet, height }`) in `room`, after its brain ran: contact or Stealth.
 * Only a counted seat and a hostile foe take part.
 * @param {any} room @param {any} f @param {any} body @param {number} minute the realm's game minute @param {number} nowMs
 */
export function senseSeat(room, f, body, minute, nowMs) {
  const seat = body.seat;
  if (!seat?.events || f.ai.isHostile === false) return;
  if (f.ai.inSight) {
    if (!f.met?.includes(seat.ci)) meet(room, f, seat, nowMs);
    return;
  }
  stealthCheck(f, body, minute, nowMs);
}

/** The foe's first contact with the seat's character: its language check, when it speaks one (hostCombat.js). */
function meet(/** @type {any} */ room, /** @type {any} */ f, /** @type {any} */ seat, /** @type {number} */ nowMs) {
  (f.met ??= []).push(seat.ci);
  if (f.entity.pacifyImmune) return;
  const lang = enemyLanguageSkill(f.entity);
  if (lang === -1) return;
  seat.sheet ??= stockSheet();
  const comprehend = room.spells?.tongueChance?.(seat, nowMs) ?? 0;
  const calmed = calculateEnemyPacification(seat.sheet, lang, seat.shadow?.sheathed === true, tongueRoll(room.key, f, seat.ci), comprehend);
  if (calmed) {
    f.ai.isHostile = false;
    seat.send?.({ t: 'calm', i: f.i, m: f.t, s: lang, ...(f.enc ? { xs: 1 } : {}) });
  }
  const n = tongueUses(calmed, lang);
  if (n) tallyUse(seat, lang, n, false, nowMs);
}

/** The minute's Stealth check of a foe that does not see the seat. */
function stealthCheck(/** @type {any} */ f, /** @type {any} */ body, /** @type {number} */ minute, /** @type {number} */ nowMs) {
  const seat = body.seat;
  const e = seat.events;
  if (e.stealthMin === minute) return;
  const ai = f.ai;
  // The classic spawn band, from the transforms, as the page's foe keeps it (enemyMotor.js _classicSenses).
  const yDiff = ai.feet[1] + ai.centreOffset - (body.feet[1] + body.height / 2);
  const dist = Math.hypot(body.feet[0] - ai.feet[0], yDiff, body.feet[2] - ai.feet[2]);
  f.band = wouldBeSpawnedInClassic(dist, yDiff, f.band === true, ai.spawnDistanceType, ai.playerInside ?? true);
  if (!f.band || !(ai._dist <= STEALTH_MAX_DISTANCE)) return;
  const met = f.met?.includes(seat.ci) === true;
  if (stealthMinute(seat.shadow?.motor?.movingLessThanHalfSpeed === true, met, minute) !== STEALTH_TALLY) return;
  if (met && hears(f, body, minute)) return;
  e.stealthMin = minute;
  tallyUse(seat, SKILLS.Stealth, 1, false, nowMs);
}

/** Whether the foe can hear the body, asked once a minute a foe and seat (the page asks while it detects the seat). */
function hears(/** @type {any} */ f, /** @type {any} */ body, /** @type {number} */ minute) {
  if (f.earMin !== minute || f.earSeat !== body.seat) {
    const ai = f.ai;
    f.earMin = minute;
    f.earSeat = body.seat;
    f.ear = canHearTarget(ai.collider, ai.feet, ai.height, body.feet, ai._dist, ai.centreOffset, body.height / 2);
  }
  return f.ear;
}
