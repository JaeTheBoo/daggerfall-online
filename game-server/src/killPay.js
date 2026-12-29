// @ts-check
// What a kill pays, and when. A foe that falls for good pays as it falls. A Troll its page runs lies a while and gets
// up again unless a spell's missile burns its body, so its fall is no kill yet: nothing is told and no power answers it
// until the body burns, and a body that rises first pays nothing. The burn is rolled here, by the page's own rule, from
// a cast the server judged. A dungeon's own Troll has no page to stand it again: it stays dead, and pays as it falls.
// The page keeps the same rule for the foes it runs alone (src/scenes/foeKill.js).
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { isTrollBody, spellOnBody, roundsOnBody } from '../../src/systems/enemyExpansion/trollBody.js';
import { noteFighter } from '../../src/systems/party/partyScale.js';
import { bodyBurns, layDown } from './downBody.js';
import { asSeat } from './seatRolls.js';
import { seatKill } from './seatPowers.js';
import { tellKill, tellAssists } from './seatEvents.js';
import { regionOfLevel } from './killRegion.js';
import { noteSwingKill } from './swingWatch.js';
import { noteBodyBurnt } from './balanceLog.js';

/** Whether a foe that falls gets up again unless its body burns. @param {any} foe */
export const bodyRises = (foe) => foe.led === true && isTrollBody(ENEMY_BASICS[foe.t]?.corpseTexture);

/** Whether `foe` counts as it falls, whatever rises after: its quest or its world event has it dead by then. @param {any} foe */
const countsAtFall = (foe) => foe.quest === true || foe.evt != null;

/**
 * Foe `foe` fell to `killer`'s blow, or to none: its kill pays now, or its body is laid down until it burns. Answers
 * the event its killer's home was told, or null.
 * @param {any} room @param {any} foe @param {any} killer @param {number} nowMs
 */
export function foeFell(room, foe, killer, nowMs) {
  const rises = bodyRises(foe);
  if (rises) layDown(foe);
  return rises && !countsAtFall(foe) ? null : payKill(room, foe, killer, nowMs);
}

/** A kill pays: the killer's powers, its home, and every other seat that fought the foe as it fell. One marked `unpaid`
 *  (unprovedKills.js) pays none of them. */
function payKill(/** @type {any} */ room, /** @type {any} */ foe, /** @type {any} */ feller, /** @type {number} */ nowMs) {
  const region = regionOfLevel(room.level);
  const fellMs = foe.killedMs;
  const killer = foe.unpaid ? null : feller;
  if (killer) {
    room.vitals.killed(killer, nowMs);
    seatKill(room, killer, foe, nowMs);
    noteSwingKill(room, killer, nowMs);
  }
  const paid = tellKill(killer, foe, false, fellMs, region);
  // a world event's foe that no seat is paid for is still one of the event's dead
  if (!killer && foe.evt && foe.askSeat?.left !== true) tellKill(foe.askSeat, foe, true, fellMs, region);
  // every other seat that fought it lately earns its Renown, as each page pays its own player who fought it
  if (!foe.unpaid) tellAssists(room.bodies ?? [], killer, foe, fellMs, region);
  return paid;
}

/**
 * `seat`'s spell met body `foe`: it lands on the body as the page lands one, and a body it burns pays its kill. Answers
 * the landing, or null where there is no body to burn.
 * @param {any} room @param {any} foe @param {any} seat @param {any} spell @param {number} level
 */
export function bodyStruck(room, foe, seat, spell, level) {
  if (!bodyBurns(foe)) return null;
  foe.down.by = seat;
  const landed = asSeat(seat.sheet, () => spellOnBody(foe.down.entity, spell, level, { entity: seat.sheet, sinks: {} }, room.rolls));
  settleBurn(room, foe);
  return landed;
}

/**
 * The magic rounds of a lasting spell on body `foe`, from round `from` to round `to`. Answers whether it holds one still.
 * @param {any} room @param {any} foe @param {number} from @param {number} to
 */
export function bodyRounds(room, foe, from, to) {
  // the body its page took away, risen or let go, burns no more
  if (!bodyBurns(foe) || room.rest.get(foe.i) !== foe) return false;
  if (to > from) roundsOnBody(foe.down.entity, from, to, room.rolls);
  settleBurn(room, foe);
  return bodyBurns(foe) && foe.down.entity.activeEffects.length > 0;
}

/**
 * A body with no health left is burnt, and a kill its fall did not pay pays now, once: the seat that felled the foe,
 * where it is here still, or the seat that burnt it. The burner is one of those who fought it.
 */
function settleBurn(/** @type {any} */ room, /** @type {any} */ foe) {
  if (foe.down.entity.health > 0) return;
  foe.down.burnt = true;
  if (countsAtFall(foe)) return;
  const burner = foe.down.by;
  noteFighter(foe, burner.account ?? burner, foe.killedMs);
  const feller = foe.killedBy?.left === true ? null : foe.killedBy;
  const killer = feller ?? burner;
  noteBodyBurnt(room, foe, killer, burner, payKill(room, foe, killer, room.nowMs));
}
