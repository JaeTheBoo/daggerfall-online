// @ts-check
// A seat's special gems in the game server's room (src/systems/specialGems): stepped for each seat that wears one, met by
// each blow, shaft and spell of the room's enemies, and told to the seat's page in one `gem` frame a step
// (src/net/gemWire.js). The effects are the page's own code, run on the seat's sheet with the room as their scene
// (gemMeans.js). What only the page knows comes up in the same frame, and is held to the seat's gems and their waits.
import { foeDamageScaled } from '../../src/combat/formulas.js';
import { GS_PAGE_HARM } from '../../src/net/gsPageHarms.js';
import { gemStateOf, takeTurn } from '../../src/systems/specialGems/gemState.js';
import {
  blockedGems,
  guardedByGems,
  hurtGems,
  landedGems,
  missedGems,
  perfectDodgeGems,
  shieldBroke,
} from '../../src/systems/specialGems/guardGems.js';
import { GEM_EFFECTS } from '../../src/systems/specialGems/effectNumbers.js';
import { reflectsSpell, showReflect } from '../../src/systems/specialGems/reflectGem.js';
import { healedByPotion, healedBySpell, healedPastFull } from '../../src/systems/specialGems/spellGems.js';
import { tickGems } from '../../src/systems/specialGems/tickGems.js';
import { workingEffects, wornGems } from '../../src/systems/specialGems/workingGems.js';
import { take } from './bucket.js';
import { gemsOf } from './gemMeans.js';
import { HELD_SHAFT_M, heldAlly } from './heldBlows.js';
import { LED_SWING_S } from './ledFoes.js';
import { asSeat } from './seatRolls.js';
import { asSeatInRoom } from './seatPowers.js';

/** How often a seat's gems are stepped, in milliseconds. */
export const GEM_STEP_MS = 50;
/** How long after an enemy's hit the page's word of a broken shield is believed, in milliseconds. */
const SHIELD_HEARD_MS = 3000;
/** How much sooner than its rule the page may say that an ill ran its time, in seconds: the way of its word. */
const CURE_SLACK_S = 0.5;
/** How near an enemy stands whose blow the page says it dodged, in metres: the longest reach and a step aside. */
const DODGE_REACH_M = 12;
/** The least health a hit takes: the page's word of a smaller one is no hit. */
const LEAST_HIT = 1;

/** What an enemy's harm is to the gems, by its kind on a page's report. @type {Readonly<Record<number, 'arrow' | 'spell'>>} */
const HARM_KINDS = Object.freeze({
  [GS_PAGE_HARM.blow]: 'arrow',
  [GS_PAGE_HARM.spell]: 'spell',
  [GS_PAGE_HARM.round]: 'spell',
});

/** Whether the seat wears a special gem with an effect, read again when its sheet or what it wears changes. @param {any} seat */
function wearsGems(seat) {
  if (!seat.sheet) return false;
  const gems = gemsOf(seat);
  const worn = seat.wear?.n ?? 0;
  if (gems.sheet !== seat.sheet || gems.worn !== worn) {
    gems.any = wornGems(seat.sheet).length > 0;
    gems.sheet = seat.sheet;
    gems.worn = worn;
  }
  return gems.any;
}

/** Whether something a gem set off is still to come, whatever the seat wears by now. @param {any} sheet */
function hasGemsRunning(sheet) {
  const { deeds, wisps, patches, zones } = gemStateOf(sheet);
  return deeds.length > 0 || wisps.length > 0 || patches.length > 0 || zones.length > 0;
}

/** Whether an effect works on the seat now. @param {any} seat @param {string} effect */
export const gemWorn = (seat, effect) =>
  wearsGems(seat) && asSeat(seat.sheet, () => workingEffects(seat.sheet).has(effect));

/** Whether the gem of Reflect sends enemy `foe`'s spell back, rolled once for the whole spell. @param {any} room
 *  @param {any} seat @param {any} foe @param {any} spell @param {number} nowMs */
export function gemReflects(room, seat, foe, spell, nowMs) {
  let isSentBack = false;
  asSeatInRoom(room, seat, nowMs, () => {
    isSentBack = reflectsSpell(seat.sheet, room.rolls);
    if (isSentBack) showReflect(foe, spell);
  });
  return isSentBack;
}

/**
 * What the seat's gems leave of an enemy's hit, before the count takes it. An enemy's own scale is held out of a
 * rolled blow, and laid on by the page, so the gems weigh the blow at that scale and answer in the roll's own terms.
 * @param {any} room @param {any} seat @param {any} foe null for a round of what a spell left @param {number} rolled
 * @param {import('../../src/systems/specialGems/guardGems.js').HurtKind} kind @param {number} nowMs
 */
export function gemGuarded(room, seat, foe, rolled, kind, nowMs) {
  if (!(rolled > 0) || !wearsGems(seat) || room.vitals.out(seat)) return rolled;
  const full = kind === 'spell' ? rolled : foeDamageScaled(foe.entity, rolled);
  let left = full;
  asSeatInRoom(room, seat, nowMs, () => (left = guardedByGems(seat.sheet, foe?.entity ?? null, full, kind)));
  return left >= full ? rolled : Math.round((rolled * left) / full);
}

/** The health the count lost to the hit it named `word`. @param {any} seat @param {number | undefined} word */
const lostTo = (seat, word) => seat.vitals?.blows.find((/** @type {any} */ blow) => blow.w === word)?.d ?? 0;

/**
 * An enemy's blow or shaft at the seat was rolled and counted: the seat's gems answer the hit, the miss and the block.
 * @param {any} room @param {any} seat @param {any} foe @param {{ dmg: number, w?: number }} harm its frame
 * @param {{ dodged?: boolean, shieldBlocked?: boolean } | null} resolution what the formula said of it
 * @param {'melee' | 'arrow'} kind @param {boolean} missed whether the roll itself did nothing @param {number} nowMs
 */
export function gemsAnswered(room, seat, foe, harm, resolution, kind, missed, nowMs) {
  if (!wearsGems(seat) || room.vitals.out(seat)) return;
  asSeatInRoom(room, seat, nowMs, () => {
    if (resolution?.shieldBlocked) blockedGems(seat.sheet);
    if (missed) missedGems(seat.sheet, foe.entity, resolution?.dodged === true);
    else hurtGems(seat.sheet, lostTo(seat, harm.w), kind, room.rolls);
  });
}

/** An enemy's spell took health from the seat. @param {any} room @param {any} seat @param {number | undefined} word the
 *  count's word of it @param {number} nowMs */
export function gemsSpellHurt(room, seat, word, nowMs) {
  if (wearsGems(seat))
    asSeatInRoom(room, seat, nowMs, () => hurtGems(seat.sheet, lostTo(seat, word), 'spell', room.rolls));
}

/** How many living enemies near the seat may have landed a hit that only its page counted: an arrow of one that page
 *  leads, or a spell of any. @param {any} room @param {any} seat @param {'arrow' | 'spell'} kind */
function strikersNear(room, seat, kind) {
  const [x, , z] = seat.shadow?.motor?.pos ?? [NaN, NaN, NaN];
  const mayStrike = (/** @type {any} */ foe) =>
    !heldAlly(foe) && (foe.led ? foe.asker === (seat.account ?? seat) : kind === 'spell');
  return room.spells
    ._live()
    .filter(
      (/** @type {any} */ foe) => mayStrike(foe) && Math.hypot(foe.ai.feet[0] - x, foe.ai.feet[2] - z) <= HELD_SHAFT_M,
    ).length;
}

/** Whether the page's word of a hit comes no quicker than the enemies near the seat can strike. With none left, the
 *  rounds of a spell go on as one enemy's. @param {any} room @param {any} seat @param {'arrow' | 'spell'} kind
 *  @param {number} nowMs */
function isHitBelieved(room, seat, kind, nowMs) {
  const strikers = Math.max(1, strikersNear(room, seat, kind));
  const bank = (gemsOf(seat).toldHits[kind] ??= { n: strikers, at: nowMs });
  return take(bank, nowMs, strikers / LED_SWING_S, strikers);
}

/** Enemies harmed the seat in ways its page landed itself: an arrow or a spell of an enemy the page leads. The gems count
 *  no more of it than the `lost` health its report shows, and no more hits than the enemies near can give.
 *  @param {any} room @param {any} seat
 *  @param {import('../../src/net/gsPageHarms.js').GsPageHarm[]} harms @param {number} lost @param {number} nowMs */
export function gemsPageHurt(room, seat, harms, lost, nowMs) {
  if (!(lost > 0) || !wearsGems(seat) || room.vitals.out(seat)) return;
  let left = lost;
  asSeatInRoom(room, seat, nowMs, () => {
    for (const { k, n } of harms) {
      const kind = HARM_KINDS[k];
      const points = Math.min(left, n);
      if (kind && points >= LEAST_HIT && isHitBelieved(room, seat, kind, nowMs))
        hurtGems(seat.sheet, points, kind, room.rolls);
      left = Math.max(0, left - n);
    }
  });
}

/** The seat's page kept `kept` points off a hit that the server had counted whole: they were never lost, so they do not
 *  bring Giant Form nearer. @param {any} seat @param {number} kept */
export function gemsKept(seat, kept) {
  if (!(kept > 0) || !wearsGems(seat)) return;
  const { giant } = gemStateOf(seat.sheet);
  giant.lost = Math.max(0, giant.lost - kept);
}

/** Of a heal the seat had, `past` points were past its full health. @param {any} room @param {any} seat
 *  @param {number} past @param {number} nowMs */
export function gemsPastFull(room, seat, past, nowMs) {
  if (past > 0 && wearsGems(seat)) asSeatInRoom(room, seat, nowMs, () => healedPastFull(seat.sheet, past));
}

/** The seat's own healing spell gave it up to `points`. @param {any} room @param {any} seat @param {number} points
 *  @param {number} nowMs */
export function gemsHealed(room, seat, points, nowMs) {
  if (points > 0 && wearsGems(seat)) asSeatInRoom(room, seat, nowMs, () => healedBySpell(seat.sheet, points));
}

/** The seat drank a potion that heals `points`. @param {any} room @param {any} seat @param {number} points
 *  @param {number} nowMs */
export function gemsDrank(room, seat, points, nowMs) {
  if (points > 0 && wearsGems(seat)) asSeatInRoom(room, seat, nowMs, () => healedByPotion(seat.sheet, points));
}

/** The seat stepped out of enemy `foe`'s blow at the last moment. @param {any} room @param {any} seat @param {any} foe
 *  @param {number} nowMs */
export function gemsDodged(room, seat, foe, nowMs) {
  if (wearsGems(seat)) asSeatInRoom(room, seat, nowMs, () => perfectDodgeGems(seat.sheet, foe.entity));
}

/** Whether the seat's body came down from a jump since the last step. @param {any} seat */
function hasLanded(seat) {
  const gems = gemsOf(seat);
  const motor = seat.shadow.motor;
  const wasInAir = gems.inAir;
  gems.inAir = motor.jumping === true;
  return wasInAir && !gems.inAir && motor.grounded === true;
}

/** Tells the seat's page what its gems did since the last word. @param {any} seat */
function tellShows(seat) {
  const gems = gemsOf(seat);
  if (!gems.shows.length) return;
  seat.send?.({ t: 'gem', l: gems.shows });
  gems.shows = [];
}

/** Lets time pass for the gems of every seat in the room's fight. @param {any} room @param {number} nowMs */
export function stepSeatGems(room, nowMs) {
  for (const { seat } of room.bodies) {
    if (!seat.sheet || !(wearsGems(seat) || (seat.gems?.sheet && hasGemsRunning(seat.sheet)))) continue;
    const gems = gemsOf(seat);
    if (nowMs < gems.stepAt) continue;
    gems.stepAt = nowMs + GEM_STEP_MS;
    const landed = hasLanded(seat);
    asSeatInRoom(room, seat, nowMs, () => {
      if (landed) landedGems(seat.sheet);
      tickGems(seat.sheet);
    });
    tellShows(seat);
  }
}

/** Whether a shield of magic may have stood on the seat a moment ago. @param {any} room @param {any} seat
 *  @param {number} nowMs */
function shieldStood(room, seat, nowMs) {
  const ledger = seat.vitals;
  if (!ledger) return false;
  const isHurtLately = nowMs - ledger.harmedAt <= SHIELD_HEARD_MS;
  const hasSpell = ledger.g.shieldTop > 0 && nowMs <= ledger.g.shieldUntil + SHIELD_HEARD_MS;
  // an enemy its page leads shoots and casts at the page alone, so the count hears of no hit
  return (isHurtLately || room.led) && (hasSpell || room.vitals._book(ledger, seat).loot.ward > 0);
}

/** An enemy within a perfect dodge's reach whose brain is a page's, by its number on the frame. @param {any} room
 *  @param {any} seat @param {number} number */
function dodgedFoe(room, seat, number) {
  const foe = room.rest.get(-number);
  const at = seat.shadow?.motor?.pos;
  if (!foe?.led || foe.dead || !at) return null;
  return Math.hypot(foe.ai.feet[0] - at[0], foe.ai.feet[2] - at[2]) <= DODGE_REACH_M ? foe : null;
}

/** Ends what holds the seat, if its gem's wait is over and it has been held as long as the gem asks. @param {any} room
 *  @param {any} seat @param {number} nowMs */
function clearBlood(room, seat, nowMs) {
  const { after, cooldown } = GEM_EFFECTS.clearBlood;
  const magic = room.spells.magic;
  if (!magic?.paralysed(seat) || magic.heldFor(seat, nowMs) < (after - CURE_SLACK_S) * 1000) return;
  if (gemWorn(seat, 'clearBlood') && takeTurn(gemStateOf(seat.sheet), 'clearBlood', cooldown)) magic.cured(seat, nowMs);
}

/**
 * The page's word of what only it knows (gemWire.js readGemWord). Each is held to the seat's gem and its wait, so a word
 * that is not true gives no more than the gem would have.
 * @param {any} room @param {any} seat @param {import('../../src/net/gemWire.js').GemWord} word @param {number} [nowMs]
 */
export function gemWordHeard(room, seat, word, nowMs = room.nowMs) {
  if (!wearsGems(seat)) return;
  if (word.e === 'sworn') {
    gemsOf(seat).sworn = word.p && word.h ? { feet: word.p, maxHealth: word.h, atMs: nowMs } : null;
  } else if (word.e === 'cure') clearBlood(room, seat, nowMs);
  else if (word.e === 'landed') seat.shadow?.landed?.();
  else if (word.e === 'shield') {
    if (shieldStood(room, seat, nowMs)) asSeatInRoom(room, seat, nowMs, () => shieldBroke(seat.sheet));
  } else if (word.i !== undefined) {
    const foe = dodgedFoe(room, seat, word.i);
    if (foe) gemsDodged(room, seat, foe, nowMs);
  }
}
