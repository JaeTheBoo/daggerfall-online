// @ts-check
// A seat's technique that acts by itself for a time (src/systems/specialGems/zones.js: Tornado, Dragon's Breath, Fire
// Tornado, Basalt Wave, Stone Gaze and Smokescreen). The page says that it went, and the piece it went from
// (src/net/gemWire.js). The server holds it to the record, the seat's own clock and its fatigue, and lets it act on the
// room's enemies. Each hit is rolled as the seat's swing with that piece is, and the page is told what it did.
import { isHandWraps } from '../../src/characters/handWrapsIds.js';
import { calculateAttackDamage } from '../../src/combat/formulas.js';
import { foeUnaware } from '../../src/combat/playerWeapon.js';
import { bareHandPiece, techniqueFatigue } from '../../src/combat/techniques.js';
import { scaleBlowDamage } from '../../src/combat/technique/techniqueBlow.js';
import { techniqueById } from '../../src/combat/technique/techniqueRoster.js';
import { zoneHitOptions } from '../../src/combat/technique/zoneBlow.js';
import { siegeIsBow } from '../../src/net/siege/siegeRef.js';
import { backstabSkillOf, backstabSkillSeen, SWING_FATIGUE_COST } from '../../src/scenes/hostCombat.js';
import { techniqueCooldown } from '../../src/systems/loot/attackSpeed.js';
import { techniqueOf } from '../../src/systems/loot/lootRarity.js';
import { openZone } from '../../src/systems/specialGems/zones.js';
import { weaponOf } from './foes.js';
import { strikeCtx, strikeWords } from './itemSpells.js';
import { noteChallenge, seatBehind, tallyBackstab, tallySwing } from './seatEvents.js';
import { handWeapon } from './seatHand.js';
import { holdsPair } from './seatHands.js';
import { unveil } from './seatConceal.js';
import { asSeatInRoom, inCrowd, seatAtSea, seatFollowUps } from './seatPowers.js';
import { rollNotedAsSeat, rollWords } from './seatRolls.js';
import { glovesOf } from './seatSwing.js';
import { SHOT_CLOCK_SLACK_MS, shotBow } from './shots.js';

/** @typedef {import('../../src/systems/specialGems/zones.js').ZoneHit} ZoneHit */
/** @typedef {{ id: string, rule: any, value: number, weapon: any, wraps: any, offHand: boolean }} SeatZone a technique,
 *  its row of the roster, its line's power, and the hand it went from */

/** The first hit of a technique on an enemy, and a later one, as a verdict says it (src/net/gsWire.js readGsBlow). */
const FIRST_HIT = 1;
const LATER_HIT = 2;

/** The piece the page says the technique went from, where the record holds it. @param {any} seat
 *  @param {import('../../src/net/gsWire.js').GsHand | undefined} hand */
const pieceOf = (seat, hand) =>
  hand && 'w' in hand && siegeIsBow(hand.w[0]) ? shotBow(seat, hand.w) : handWeapon(seat, hand, weaponOf(seat.sheet));

/** The technique the page names, where the piece in the seat's hand carries it, or null. @param {any} seat
 *  @param {import('../../src/net/gemWire.js').GemWord} word @returns {SeatZone | null} */
function zoneOf(seat, { tc = '', hand, offHand }) {
  const held = pieceOf(seat, hand);
  const wraps = isHandWraps(held) ? held : null;
  const weapon = wraps ? null : held;
  const line = techniqueOf(weapon ?? bareHandPiece(wraps, glovesOf(seat.sheet)));
  const rule = line?.param === tc ? techniqueById(tc) : null;
  if (!rule?.zone) return null;
  return { id: tc, rule, value: line.value, weapon, wraps, offHand: offHand === true && holdsPair(seat.sheet) };
}

/** What the seat's roll of one hit did. @param {any} room @param {any} seat @param {any} foe @param {SeatZone} zone
 *  @param {ZoneHit} hit */
function rollHit(room, seat, foe, zone, hit) {
  const { sheet } = seat;
  const isBehind = seatBehind(seat, foe);
  const backstab = (hit.quiet ? backstabSkillSeen : backstabSkillOf)(sheet, isBehind, foe);
  /** @type {number[]} */
  const strikeDamages = [];
  const options = {
    ...zoneHitOptions(sheet, zone, zone.rule, backstab, hit),
    rolls: room.rolls,
    unaware: !foe.led && foeUnaware(foe),
    enchantCtx: hit.quiet ? null : strikeCtx(room.spells, seat, foe, strikeDamages),
  };
  const roll = () => calculateAttackDamage(sheet, foe.entity, options);
  const noted = inCrowd(room, seat, () => rollNotedAsSeat(sheet, foe.entity, roll, seatAtSea(room, seat)));
  return { noted, isBehind, strikeDamages, dealt: Math.max(0, scaleBlowDamage(noted.dmg, hit.times)) };
}

/** Rolls and lands one hit of a seat's technique, and tells the seat's page. Answers the damage it dealt.
 *  @param {any} room @param {any} seat @param {any} foe @param {SeatZone} zone @param {ZoneHit} hit */
function strike(room, seat, foe, zone, hit) {
  const { nowMs } = room;
  const piece = zone.weapon ?? zone.wraps;
  const { noted, isBehind, strikeDamages, dealt } = rollHit(room, seat, foe, zone, hit);
  if (!hit.quiet) {
    seatFollowUps(room, seat, foe.entity, noted.dmg, piece, nowMs, { behind: isBehind, landing: hit });
    tallyBackstab(seat, isBehind, foe, nowMs);
    noteChallenge(seat, foe, nowMs, room);
    tallySwing(seat, piece, nowMs);
  }
  if (dealt > 0) unveil(room, seat, nowMs);
  // the hit's own strike spell or follow-up may have felled the enemy inside the roll
  const wasFelled = foe.dead;
  const how = { kind: 'melee', weapon: piece, element: hit.element, quiet: hit.quiet };
  const source = { power: zone.rule.name };
  const landed = wasFelled
    ? room.blowOnFelledFoe(seat, foe, dealt, nowMs, how, source)
    : room._land(foe, seat, dealt, nowMs, how, source);
  const words = { ...rollWords(noted, landed), ...strikeWords(strikeDamages) };
  const zh = hit.quiet ? LATER_HIT : FIRST_HIT;
  seat.send?.({ t: 'blow', i: foe.i, ...(foe.enc ? { xs: 1 } : {}), d: landed, zh, ...words });
  return dealt;
}

/**
 * The page says that a technique went. One that the record does not carry, or that comes before its cooldown is over,
 * does nothing. @param {any} room @param {any} seat @param {import('../../src/net/gemWire.js').GemWord} word
 * @param {number} [nowMs]
 */
export function zoneAsked(room, seat, word, nowMs = room.nowMs) {
  if (!seat.sheet || room.vitals.out(seat) || room.spells.magic?.paralysed(seat)) return;
  const zone = zoneOf(seat, word);
  if (!zone) return;
  const { ready } = room.shots._seat(seat, nowMs);
  if (nowMs < (ready.get(zone.id) ?? -Infinity)) return;
  ready.set(zone.id, nowMs + techniqueCooldown(seat.sheet, zone.rule) * 1000 - SHOT_CLOCK_SLACK_MS);
  room.vitals.spent(seat, 'f', techniqueFatigue(zone.rule) + (zone.rule.strike ? SWING_FATIGUE_COST : 0), nowMs);
  asSeatInRoom(room, seat, nowMs, () =>
    openZone(seat.sheet, zone.id, zone.value, { strike: (foe, hit) => strike(room, seat, foe, zone, hit) }),
  );
}
