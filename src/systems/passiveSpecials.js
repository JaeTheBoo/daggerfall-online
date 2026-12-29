// V2c - PASSIVE SPECIALS + THE SUNLIGHT SEAM: PassiveSpecialsEffect.cs
// and PlayerEnterExit's two state flags (MIT, Daggerfall Workshop).
// The one key that was holding three doors: the vampire's actual sun
// and holy burn (V2b shipped the FLAGS and this ships the FIRE), the
// custom-class careers whose regeneration / sun damage / light-and-
// darkness magery have been mintable since chargen and read by
// nothing, and the enchantment conditions' inSunlight/inHolyPlace ctx
// arms, which had stood open since E1 and are answered here: the two
// readers below are wired into the enchant ctx at world.js:"V2c filled inSunlight/inHolyPlace"
// off the host seam that worldModes.js:"now: () => Math.floor(skyMinutes())" and dungeonContext.js:"const _prevPassiveHost"
// register (bible/01-Overview/Port-Ledger.md:884 strikes the pair
// through as closed, V2c 2026-08-27).
//
// THE TWO FLAGS ARE SMALL LAWS, verbatim:
//   IsPlayerInSunlight  = IsDay && !IsPlayerInside && !InPrison
//                         (PlayerEnterExit.cs:371 - no weather term)
//   IsPlayerInHolyPlace = inside a building whose type is Temple, or
//                         whose faction is Fighter_Trainers (849) -
//                         DFU's own quirky pair (:1424-1431)
// The day half is the clock's (gameDate); the inside/prison/temple
// halves are the HOST's, registered once per scene like the infection
// videos and the enchant ctx.
//
// CADENCE. DFU's %4 gates run on MagicRoundsSinceStartup (session-
// phase); the port passes the absolute classic minute - the same
// substitution enchantments.js records for its own %4/%60 gates.
// LightPoweredMagery/DarknessPoweredMagery are CONSTANT effects in
// DFU (per frame); folded to the round here, where the modifier they
// write is re-derived anyway.
//
// THE MODIFIER IS A SUM. ChangeMaxMagickaModifier accumulates from
// every producer and clears per round; the port has two producers -
// the enchantment fold (ExtraSpellPts) and this magery pass - so this
// pass, running AFTER the fold in worldTick's round, writes
// enchantMods.maxMagicka + its own delta into the one field the
// maxMagicka accessor reads.

import { isDayFromMinutes } from './gameDate.js';
import { SPECIAL_ABILITY_BITS, REGENERATION_FLAGS } from './specialAdvantages.js';
import { onlineMpOf, uncutMaxMagicka, wornMpOf } from './renownLayer.js'; // AUDIT RENOWN1 GAME-5: the magery's third is of Daggerfall's own maximum, never the online layer (EG15: nor the folds' magicka)
import { healLanding } from './playerHeal.js';
import { regenShare } from './courtRules.js'; // WBX6 / EVENT-RULES: a made level holds regeneration
import { cloakState } from './survival/temperature.js'; // HOOD-CAREER: the ONE "is the hood up" - the felt temperature's, never a second list
import { playerHarmedWithin } from './harmMark.js';
import { RAPID_HEALING } from './rest/rest.js';
import { syntheticTimeIncrease } from './effectBroker.js';
import { shareOfMax, sunBurnAmount, holyBurnAmount, HOLY_DAMAGE_AMOUNT } from './burnAmounts.js';
// the burns live in burnAmounts.js, which the User Takes Damage enchantment shares
export {
  SUN_DAMAGE_AMOUNT,
  HOLY_DAMAGE_AMOUNT,
  SUN_DAMAGE_SHARE,
  HOLY_DAMAGE_SHARE,
  SUN_HOOD_SHARE,
  sunBurnAmount,
  holyBurnAmount,
} from './burnAmounts.js';

// PassiveSpecialsEffect.cs:35-40: DFU's amounts are the least a heal is, and its rounds the burns' cadence.
export const REGENERATE_AMOUNT = 1;
export const SUN_DAMAGE_PER_ROUNDS = 4;
export const HOLY_DAMAGE_PER_ROUNDS = 4;
/** Regenerate Health heals every round, a departure from DFU's every fourth: a heal 20 s apart came too late to matter
 *  in a fight. */
export const REGENERATE_PER_ROUNDS = 1;
/** Regenerate Health's share of the maximum health a round, a departure from DFU's flat point, never under its 1. */
export const REGENERATE_SHARE = 0.01;
/** Its share while the body stands under REGENERATE_LOW_HEALTH of its maximum, as the Hist-Sap power's. */
export const REGENERATE_LOW_SHARE = 0.02;
/** The share of the maximum health under which Regenerate Health heals its low share. */
export const REGENERATE_LOW_HEALTH = 0.5;
/** Rapid Healing out of a fight: a share of the maximum health each round, once no harm has reached the player for
 *  RAPID_HEALING_CALM_MS. DFU's Rapid Healing heals only in rest. */
export const RAPID_HEALING_SHARE = 0.02;
export const RAPID_HEALING_CALM_MS = 10_000;

/**
 * What Regenerate Health heals in one of its rounds: its low share while `health` stands under REGENERATE_LOW_HEALTH
 * of `maxHealth`, else its share, never under DFU's point.
 * @param {number} maxHealth @param {number} health @returns {number}
 */
export function regenerateAmount(maxHealth, health) {
  const isLow = health < maxHealth * REGENERATE_LOW_HEALTH;
  return shareOfMax(maxHealth, isLow ? REGENERATE_LOW_SHARE : REGENERATE_SHARE, REGENERATE_AMOUNT);
}
/** The most Regenerate Health heals in one of its rounds, of a body of `maxHealth`: its low share.
 *  @param {number} maxHealth @returns {number} */
export const regenerateMostAmount = (maxHealth) => regenerateAmount(maxHealth, 0);
/**
 * What Regenerate Health heals over `rounds` of its rounds from `health`, of a body of `maxHealth`: round by round, so
 * the low share stops once the body passes REGENERATE_LOW_HEALTH. Never past the maximum.
 * @param {number} maxHealth @param {number} health @param {number} rounds @returns {number}
 */
export function regenerateOverRounds(maxHealth, health, rounds) {
  let healed = 0;
  for (let round = 0; round < rounds && health + healed < maxHealth; round++) {
    healed += regenerateAmount(maxHealth, health + healed);
  }
  return Math.min(healed, Math.max(0, maxHealth - health));
}
/** What Rapid Healing heals a round out of a fight, of a body of `maxHealth`. */
export const rapidHealingAmount = (maxHealth) => shareOfMax(maxHealth, RAPID_HEALING_SHARE, 1);
/** The two magery penalties (:143-166): a third of the RAW pool, or
 *  all of it (DFU writes -10000000 and the accessor floors at 0). */
export const MAGERY_REDUCED_FRACTION = -0.33;
export const MAGERY_UNABLE = -10000000;
/** FactionFile.FactionIDs.Fighter_Trainers (:521) - the holy pair's
 *  second member. */
export const FIGHTER_TRAINERS_FACTION = 849;

// ── THE HOST SEAM ────────────────────────────────────────────────
// { now(), isInside(), inPrison(), isHolyPlace(), isSwimming(),
//   inDungeon() } - every member optional; an absent member idles its
// arm (the headless charter). Registered once per scene boot.
// Answers the PREVIOUS host (the setDeathPresenter shape), so a
// nested mount - worldModes' dungeon branch building a dungeonContext
// - can restore the outer registration on destroy.
let _host = null;
export function setPassiveSpecialsHost(host) {
  const prev = _host;
  _host = host ?? null;
  return prev;
}

/** PlayerEnterExit.cs:371, with the clock passed or read from the
 *  registered host. */
export function playerInSunlight(nowMinutes = null) {
  const now = nowMinutes ?? _host?.now?.() ?? 0;
  return isDayFromMinutes(now) && !(_host?.isInside?.() ?? false) && !(_host?.inPrison?.() ?? false);
}
/** PlayerEnterExit.cs:201, "Same as !IsPlayerInSunlight" - RegensHealth.cs:98's InDarkness arm. Not the
 *  career's darkness (`!day || dungeon` below, PassiveSpecialsEffect's own law): a lit shop at noon is dark here. AUDIT
 *  FB1024 (lane A N1): with no host registered and no clock handed in, idle (false), as the seam's every arm is - the
 *  unregistered clock reads minute 0, midnight, and would answer dark. */
export const playerInDarkness = (nowMinutes = null) =>
  (_host !== null || nowMinutes !== null) && !playerInSunlight(nowMinutes);
/** PlayerEnterExit.cs:1424-1431, the host's answer. */
export const playerInHolyPlace = () => !!(_host?.isHolyPlace?.() ?? false);

// ── THE CAREER READS (the CFG bitfields the port's careers carry) ─
const bitfield = (career) => career?.abilityFlagsAndSpellPointsBitfield ?? 0;
export const careerSunDamage = (career) => !!(bitfield(career) & SPECIAL_ABILITY_BITS.sunDamage);
/** Whether the travel rules hold the career's Damage from Sunlight to the night: its CFG bit, UNLESS the wearer's hood
 *  is up (survival/temperature.js cloakState, the one hood law vampirism.js racialSunAverse reads too). A departure from
 *  DFU, which reads the bit bare: the travel map's door and the arrival clamp (world.js) ask this. The burn itself
 *  only halves under the hood (sunBurnAmount). A hood in the pack shields nothing. */
export function careerSunAverse(entity) {
  if (!careerSunDamage(entity?.career)) return false;
  return !cloakState(entity.equip?.slots ?? null).hood;
}
export const careerHolyDamage = (career) => !!(bitfield(career) & SPECIAL_ABILITY_BITS.holyDamage);
/** SetLightMagery at bits 6-7, SetDarknessMagery at bits 8-9
 *  (specialAdvantages.js:"const v = secondary === 'unableToUseMagicInDaylight'"'s own writes): 1 = unable, 2 =
 *  reduced, 0 = none. */
export const careerLightMagery = (career) => (bitfield(career) >> 6) & 3;
export const careerDarknessMagery = (career) => (bitfield(career) >> 8) & 3;

/**
 * Whether `entity`'s Rapid Healing heals it this round: hurt, alive, no harm on it for RAPID_HEALING_CALM_MS, and
 * where its flag heals (Always anywhere, In Light in the sun, In Darkness out of it). @param {any} entity
 * @param {number} clockMinutes
 */
export function rapidHealingNow(entity, clockMinutes) {
  const rapid = entity.career?.rapidHealing ?? 0;
  if (!rapid || !(entity.health > 0) || !(entity.health < entity.maxHealth)) return false;
  if (playerHarmedWithin(RAPID_HEALING_CALM_MS)) return false;
  if (rapid === RAPID_HEALING.Always) return true;
  const sun = playerInSunlight(clockMinutes);
  return rapid === RAPID_HEALING.InLight ? sun : rapid === RAPID_HEALING.InDarkness && !sun;
}

/**
 * The per-round pass, riding worldTick's one round AFTER the enchantment fold. Player only: the career flags this reads
 * are the player's CLASSES.DAT/custom-class bitfields, and the racial arms read the player's own override - DFU's enemy
 * entities never carry either (ConstantEffect's race arm is explicitly IsPlayerEntity). `burnInSun` is the round's one
 * sun burn, shared with the User Takes Damage items (worldTick.js roundSunBurn); without it the sun burns `sinks.hurt`.
 * @param {any} entity
 * @param {{ nowMinutes?: number, clockMinutes?: number, sinks?: any, burnInSun?: ((amount: number) => void) | null }} [options]
 */
export function passiveSpecialsMagicRound(
  entity,
  { nowMinutes = 0, clockMinutes = nowMinutes, sinks = null, burnInSun = null } = {},
) {
  if (!entity?.isPlayer) return;
  // DISC10-D V1: TWO CLOCKS, AS DFU HAS THEM. `nowMinutes` is the ROUND,
  // the MagicRoundsSinceStartup stand-in the `% N` gates count;
  // `clockMinutes` is WorldTime.Now, which every catch-up round of one
  // broker Update reads alike (EntityEffectBroker.cs:210-232). Every
  // day/night read below is the clock's: DamageFromSunlight's
  // IsPlayerInSunlight (:149-172), RegenerateHealth's and the magery's IsDay.
  const isDay = isDayFromMinutes(clockMinutes);
  const career = entity.career ?? null;
  const override = entity.racialOverride && !entity.racialOverride.ended ? entity.racialOverride : null;

  // RegenerateHealth (:81-105): the career's own flag, every REGENERATE_PER_ROUNDS rounds
  if (nowMinutes % REGENERATE_PER_ROUNDS === 0 && career?.regeneration) {
    const day = isDay;
    const dungeon = !!(_host?.inDungeon?.() ?? false);
    let regenerate = false;
    if (career.regeneration === REGENERATION_FLAGS.general) regenerate = true;
    else if (career.regeneration === REGENERATION_FLAGS.inDarkness) regenerate = !day || dungeon;
    else if (career.regeneration === REGENERATION_FLAGS.inLight) regenerate = day && !dungeon;
    else if (career.regeneration === REGENERATION_FLAGS.whileImmersed) regenerate = !!(_host?.isSwimming?.() ?? false);
    const held = regenerate ? regenShare(regenerateAmount(entity.maxHealth, entity.health), 'career', entity) : 0; // WBX6 / EVENT-RULES: held in a made level
    if (held > 0) sinks?.heal?.(healLanding(entity, held));
  }

  // Rapid Healing out of a fight, every round, where its rest would heal faster (rest.js healthRecoveryRate)
  if (rapidHealingNow(entity, clockMinutes)) {
    const held = regenShare(rapidHealingAmount(entity.maxHealth), 'rapid', entity);
    if (held > 0) sinks?.heal?.(healLanding(entity, held));
  }

  // DamageFromSunlight (:107-121): the career's flag or the vampire's curse, every 4th round in sunlight, half under
  // a raised hood (sunBurnAmount). Two departures from DFU. It burns through the round's one sun burn (`burnInSun`),
  // which a User Takes Damage item shares, so the sun burns once a round. And never in a synthetic window (a fast
  // travel, its arrival, prison, the turn): those rounds pass in no real time and read one sky, so a trip that
  // arrived by day burned for every round of the road at once.
  if (
    nowMinutes % SUN_DAMAGE_PER_ROUNDS === 0 &&
    (careerSunDamage(career) || override?.sunDamage) &&
    !syntheticTimeIncrease() &&
    playerInSunlight(clockMinutes)
  ) {
    (burnInSun ?? sinks?.hurt)?.(sunBurnAmount(entity));
  }

  // DamageFromHolyPlaces (:123-137): the same shape over the temple, and the same departure - never in a synthetic window
  if (
    nowMinutes % HOLY_DAMAGE_PER_ROUNDS === 0 &&
    (careerHolyDamage(career) || override?.holyDamage) &&
    !syntheticTimeIncrease() &&
    playerInHolyPlace()
  ) {
    // the class pick's burn grows with the body; the vampire's curse keeps DFU's 12
    sinks?.hurt?.(careerHolyDamage(career) ? holyBurnAmount(entity.maxHealth) : HOLY_DAMAGE_AMOUNT);
  }

  // Light & Darkness Powered Magery (:139-166): the modifier is the
  // SUM of the enchant fold and this pass (see header). RawMaxMagicka
  // is the accessor with the modifier ZEROED for the read - never
  // backed out by subtraction, because the accessor FLOORS at 0 and an
  // unable write (-10000000) would poison the back-out forever. A
  // plain headless maxMagicka reads the same either way.
  let magery = 0;
  const _mod = entity.maxMagickaModifier ?? 0;
  entity.maxMagickaModifier = 0;
  // AUDIT RENOWN1 GAME-5: and WITHOUT the online layer (renownLayer.js, 0 offline). The accessor adds Renown's magicka
  // on top, so the reduced-magery third was taken of Daggerfall's maximum AND the layer - the layer added only two
  // thirds of itself online, and a save (offlineVitals, which takes off the whole layer) came back at about 6% of the
  // magicka it had. Taken off here by subtraction, and safely: with the modifier zeroed the accessor's floor cannot
  // bite (the spell points are never below 0), so what it answers is exactly the raw value plus the layer.
  const raw = Math.max(0, uncutMaxMagicka(entity) - onlineMpOf(entity) - wornMpOf(entity)); // EG15: Renown's and the folds' (the Battlemage's Bearing) - both above the floor
  entity.maxMagickaModifier = _mod;
  const dark = !isDay || (_host?.isInside?.() ?? false);
  if (dark) {
    const light = careerLightMagery(career);
    if (light === 2) magery += Math.trunc(raw * MAGERY_REDUCED_FRACTION);
    else if (light === 1) magery += MAGERY_UNABLE;
  }
  if (playerInSunlight(clockMinutes)) {
    const darkness = careerDarknessMagery(career);
    if (darkness === 2) magery += Math.trunc(raw * MAGERY_REDUCED_FRACTION);
    else if (darkness === 1) magery += MAGERY_UNABLE;
  }
  entity.maxMagickaModifier = (entity._enchantMods?.maxMagicka ?? 0) + magery;
  if ((entity.magicka ?? 0) > (entity.maxMagicka ?? 0)) entity.magicka = entity.maxMagicka;
}
