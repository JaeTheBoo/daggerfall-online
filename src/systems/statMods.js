// Attribute stat-mod layer (S14; drains joined in S15). Standalone
// (no imports) so both the effect system and the combat formulas can
// read a live stat without forming an import cycle (formulas <-
// spellcast <- effects would close one if liveStat lived in
// effects.js).
//
// DFCareer.Stats order: 0 Strength .. 7 Luck - STAT_KEYS_ORDER's one
// home (chargen.js re-exports it). Fortify effects (classic type 9, subType =
// the stat index) push a TEMPORARY additive modifier onto
// entity.activeEffects for a duration (DFU ChangeStatMod:
// statMods[stat] += magnitude); Drain/Transfer effects (types 7/11)
// push a PERMANENT-until-healed negative one (DFU SetStatMod(stat,
// -magnitude)). The live value is base + the active mods on that stat,
// of the Fortify spells the strongest alone (isSpellFortify), so expiry
// or heal restores the base and the raw (permanent) stat never changes.

import { mentoredStat } from './mentorMode.js'; // mentor mode's overlay - a leaf, so this file stays cycle-free
import { effectiveAttribute } from './attributeSoftcap.js'; // a leaf too
export const STAT_KEYS_ORDER = Object.freeze([
  'strength',
  'intelligence',
  'willpower',
  'agility',
  'endurance',
  'personality',
  'speed',
  'luck',
]);

/** The ceiling on a PERMANENT attribute: chargen, a level-up and a save stop one here. A live total goes past it with
 *  gear, Fortify, potions and every other bonus; attributeSoftcap.js says what a total past it counts as. */
export const MAX_STAT_VALUE = 100;

/** Entry kinds a spell or a potion puts on a character: a Fortify, and a drug's poison entry. */
const BUFF_KINDS = Object.freeze(['fortifyAttribute', 'poison']);

/**
 * Whether a live entry is a Fortify Attribute from a spell someone cast: the character's own, an item's Cast When Used,
 * or a party mate's gift. Of these, only the strongest on a stat counts (liveStatTotal), an online potion with them
 * (countsStrongestOnly). A dish, a feast, a loot proc, a worn item's effect and an offline potion add as before. A
 * departure from DFU, whose parallel Fortify bundles add up: it clamps a stat at 100, and this game does not.
 * @param {any} entry an entry of `entity.activeEffects`
 * @returns {boolean}
 */
export const isSpellFortify = (entry) =>
  entry?.kind === 'fortifyAttribute' &&
  entry.settingsKey != null &&
  (entry.bundleSelfCast === true || entry.bundleAlly === true) &&
  entry.bundleType !== 'HeldMagicItem' &&
  entry.bundleFeast !== true;

/**
 * Whether a live Fortify Attribute counts only if it is the strongest on its stat: a spell's (isSpellFortify), or a
 * potion drunk online, where one potion of each Fortify is in force and a spell beside it does not add.
 * @param {any} entry an entry of `entity.activeEffects`
 * @returns {boolean}
 */
export const countsStrongestOnly = (entry) =>
  isSpellFortify(entry) || (entry?.kind === 'fortifyAttribute' && entry.onePotion === true);

/**
 * The magnitude of the one live entry of `kind` (and of `pool`, when one is named), or 0. A potion's Fortify of a vital,
 * of the maximum magicka or of the attack is one of each at a time (spell/potionEffects.js), so the first one found is it.
 * @param {any} entity @param {string} kind @param {string|null} [pool]
 * @returns {number}
 */
export function liveFortifyPct(entity, kind, pool = null) {
  const list = entity?.activeEffects;
  if (!list) return 0;
  for (const a of list) {
    if (a?.kind === kind && !a.ended && (pool == null || a.pool === pool)) return Math.max(0, Number(a.magnitude) || 0);
  }
  return 0;
}

/**
 * The points a potion's Fortify of a vital adds onto `max`, that vital's maximum without it: its per cent of `max`.
 * @param {any} entity @param {'health'|'fatigue'|'magicka'} pool @param {number} max
 * @returns {number}
 */
export function fortifyPoolOn(entity, pool, max) {
  const pct = liveFortifyPct(entity, 'fortifyPool', pool);
  return pct > 0 && max > 0 ? Math.round((max * pct) / 100) : 0;
}

/**
 * The points a potion's Fortify Maximum Magicka adds to the maximum magicka: its per cent of the Intelligence a formula
 * reads.
 * @param {any} entity
 * @returns {number}
 */
export function fortifyMaxMagickaOn(entity) {
  const pct = liveFortifyPct(entity, 'fortifyMaxMagicka');
  return pct > 0 ? Math.round((liveStat(entity, 'intelligence') * pct) / 100) : 0;
}

/** True when `skipKind` (one kind, a list of kinds or null) leaves an entry of `kind` out. */
const skips = (skipKind, kind) =>
  skipKind != null && (Array.isArray(skipKind) ? skipKind.includes(kind) : kind === skipKind);

/** The total of a stat: base + every active mod on it (fortify adds, the strongest Fortify spell
 *  alone of those on the stat, drain/transfer subtracts, disease entries carry an
 *  accumulated NEGATIVE per-stat statMods map), never below 0. There is
 *  no ceiling: DFU clamps at MaxStatValue (DaggerfallStats.GetLiveStatValue
 *  :155-161), and this game lets bonuses carry a total past it.
 *  The producers (poison/disease damage, fortify magnitudes) accumulate
 *  unbounded, as DFU's do. A screen prints this; a formula reads liveStat.
 *  `skipKind` leaves one entry kind, or a list of kinds, out. */
export function liveStatTotal(entity, statName, skipKind = null) {
  const base = mentoredStat(entity, statName, entity.stats?.[statName] ?? 0); // mentor mode's attribute overlay (a no-op outside it)
  let mod = 0;
  let survival = 0; // the needs' entry, capped below against everything else
  let curse = 0; // a racial override's PENALTY (the vampire's day), capped below so it never zeroes a stat
  let sap = 0; // a potion's temporary Drain (spell/potionEffects.js), held below as the curse is
  let strongestSpellFortify = 0; // of the Fortify spells on this stat, the largest alone counts (isSpellFortify)
  const list = entity.activeEffects;
  if (list) {
    for (const a of list) {
      if (skips(skipKind, a?.kind)) continue;
      // disease/poison entries carry a signed per-stat statMods map (poison drugs push POSITIVE mods)
      if (a.kind === 'disease' || a.kind === 'poison') {
        mod += a.statMods?.[statName] ?? 0;
        continue;
      }
      // the racial override's SetStatMod channel - the curse entry's map, re-applied every round by
      // lycanthropyMagicRound exactly as RacialOverrideEffect's constant pass does
      if (a.kind === 'racialOverride') {
        const v = a.ended ? 0 : (a.statMods?.[statName] ?? 0);
        if (v < 0) curse += v;
        else mod += v;
        continue;
      }
      // the artifact channel - the Mace of Molag Bal's strength gain, reset by the effect's own 12-minute decay
      // rather than a duration
      if (a.kind === 'artifact') {
        if (!a.ended) mod += a.statMods?.[statName] ?? 0;
        continue;
      }
      // the needs' one entry - hunger, thirst, sleep, exposure and drink as a signed map rewritten every world
      // minute (survival/needs.js applySurvivalMods), never a duration
      if (a.kind === 'survival') {
        survival += a.statMods?.[statName] ?? 0;
        continue;
      }
      if (a.stat !== statName) continue;
      if (a.kind === 'tempDrainAttribute') {
        if (!a.ended) sap += Math.max(0, Number(a.magnitude) || 0);
        continue;
      }
      if (countsStrongestOnly(a)) strongestSpellFortify = Math.max(strongestSpellFortify, a.magnitude);
      else if (a.kind === 'fortifyAttribute') mod += a.magnitude;
      else if (a.kind === 'drainAttribute' || a.kind === 'transferAttribute') mod -= a.magnitude;
    }
  }
  mod += strongestSpellFortify;
  // the entity's modifier channels (systems/entityMods.js computeEntityMods sums every registered fold onto
  // entity._mods at every equip change and every magic round) - a field read, so this leaf stays cycle-free
  const worn = entity._mods?.stats?.[statName] ?? 0;
  // a share of the attribute counts last, over the character's own points and every flat bonus, and over no spell
  mod += worn + Math.trunc(((base + worn) * (entity._mods?.statPct?.[statName] ?? 0)) / 100);
  // A live 0 is death (killIfAnyLiveStatZero below), and a vampire's -20 by day on a stat of twenty or less would
  // kill at dawn, so the curse's penalty stops at a live 1, as DFU's DrainEffect stops at 1.
  if (curse < 0) curse = -Math.min(-curse, Math.max(0, Math.max(base + mod, 0) - 1));
  mod += curse;
  // A potion's temporary Drain takes all it says: one that reaches a live 0 kills, as any harm to a stat does.
  mod -= sap;
  // The minute law caps the needs' entry five above the stat (survival/needs.js applySurvivalMods), but the zero-stat
  // kill below reads every 0.2 real seconds, and a Drain between two minutes could make a live 0. So the entry's drain
  // is held here too, against the stat without it and never past the permanent stat's five.
  if (survival < 0) survival = -Math.min(-survival, Math.max(0, Math.min(base, Math.max(base + mod, 0)) - 5));
  mod += survival;
  return Math.max(base + mod, 0);
}

/** The value of a stat that every formula reads: its total (liveStatTotal) as it counts, so a total past 100 counts
 *  for less on the attribute's own curve (attributeSoftcap.js). Combat and advancement read THIS, never the raw base.
 *  `skipKind` leaves one entry kind, or a list of kinds, out: the survival law caps its own entry against the stat
 *  without it. */
export function liveStat(entity, statName, skipKind = null) {
  return effectiveAttribute(statName, liveStatTotal(entity, statName, skipKind));
}

/** The Luck a loot roll and a critical roll read. A spell or a potion counts up to 100, and only gear and lasting
 *  bonuses carry it past, so one Fortify Luck neither opens every chest nor doubles every critical chance
 *  (pcaao.js critLuckDivisor). Below 100 it is liveStat's. @param {any} entity @returns {number} */
export function steadyLuck(entity) {
  const live = liveStat(entity, 'luck');
  if (live <= MAX_STAT_VALUE) return live;
  return Math.min(live, Math.max(MAX_STAT_VALUE, liveStat(entity, 'luck', BUFF_KINDS)));
}

/** The Luck a loot roll reads: steadyLuck, or the middling 50 where nobody opens it. @param {any} entity */
export const lootLuck = (entity) => (entity ? steadyLuck(entity) : 50);

/** DrainEffect.IncreaseMagnitude, verbatim: the drain never reduces
 *  the stat below 1 relative to its PERMANENT value ("no invisible
 *  healing debt" - drain alone cannot zero a stat). One home (AUDIT 68
 *  S24-drain-clamp-duplicate): effects.js's Drain/Transfer and the Mace
 *  of Molag Bal's DrainTargetStrength both raise a drain through it. */
export function increaseDrainMagnitude(target, entry, amount) {
  const permanentValue = target.stats?.[entry.stat] ?? 0;
  if (permanentValue - (entry.magnitude + amount) < 1) entry.magnitude = permanentValue - 1;
  else entry.magnitude += amount;
}

/** EntityEffectManager.refreshModsDelay (:79) - UpdateEntityMods runs
 *  on a REAL-TIME timer out of Update(), "more frequently than magic
 *  rounds, but not too frequently", and the reset is to zero rather
 *  than a subtract (:213-217). */
export const REFRESH_MODS_DELAY = 0.2;

/** The tail of EntityEffectManager.UpdateEntityMods (:1855-1866):
 *
 *      // Kill host if any stat is reduced to 0 live total
 *      for (int i = 0; i < DaggerfallStats.Count; i++)
 *          if (entityBehaviour.Entity.Stats.GetLiveStatValue(i) == 0)
 *          { entityBehaviour.Entity.CurrentHealth = 0; return; }
 *
 *  AUDIT 24 (wave 31): unported. A stat drained to zero was merely a
 *  stat at zero - Drain Strength held long enough, a Transfer, or a
 *  disease with a heavy per-day stat cost left the character alive at
 *  Strength 0 (and, because the fatigue ceiling is
 *  (LiveStrength + LiveEndurance) x 64, at a max fatigue of zero and
 *  therefore permanently collapsing). DFU kills outright.
 *
 *  The port has no AssignMods moment - liveStat is computed on read -
 *  so the check rides the same real-time cadence DFU gives it, off the
 *  host tick's dt. The accumulator lives on the entity so it survives a
 *  host swap, exactly like the Running tally's.
 *
 *  @param {object} entity
 *  @param {object} sinks   the entity's own doors - the kill goes through
 *                          `hurt`, which is the one damage door, so the
 *                          death presenter runs (DFU's CurrentHealth
 *                          setter raises OnDeath the same way)
 *  @param {number} dt      real seconds since the last host tick
 *  @returns {boolean} true if the host was killed this call
 */
export function killIfAnyLiveStatZero(entity, sinks, dt = 0) {
  if (!entity) return false;
  entity._refreshModsTimer = (entity._refreshModsTimer ?? 0) + (Number(dt) || 0);
  if (!(entity._refreshModsTimer > REFRESH_MODS_DELAY)) return false;
  entity._refreshModsTimer = 0;
  if ((entity.health ?? 0) <= 0) return false; // already dead: DecreaseHealth has nothing to take
  for (const stat of STAT_KEYS_ORDER) {
    // A stat the port has never recorded is not a stat at zero. DFU's
    // DaggerfallStats always carries all eight permanent values, so
    // GetLiveStatValue is never answering about a stat that does not
    // exist; here foes and fixtures routinely carry a partial block, and
    // reading the ?? 0 default as "drained to death" would kill every one
    // of them on their first frame.
    if (entity.stats?.[stat] == null) continue;
    if (liveStat(entity, stat) !== 0) continue;
    sinks?.hurt?.(entity.health, { whole: true }); // AUDIT PSCALE1 DOORS-1: DFU's CurrentHealth = 0 - a kill, never divided by a party's toughness
    return true;
  }
  return false;
}

// ---- The fatigue stat (S15), DaggerfallEntity verbatim ----
// Classic fatigue is stored x64: FatigueMultiplier = 64,
// MaxFatigue = (LiveStrength + LiveEndurance) * 64. Spell effects
// that heal/damage fatigue pass assignMultiplier=true, i.e. their
// magnitude lands x64. Current fatigue is a stored entity field
// (entity.fatigue); the max is always derived live, so a fortified
// or drained strength moves the ceiling exactly as DFU's getter does.
export const FATIGUE_MULTIPLIER = 64;

/** DaggerfallEntity.MaxFatigue (live stats), and a potion's Fortify Fatigue on top: a per cent of it. */
export function maxFatigue(entity) {
  const max = (liveStat(entity, 'strength') + liveStat(entity, 'endurance')) * FATIGUE_MULTIPLIER;
  return max + fortifyPoolOn(entity, 'fatigue', max);
}
/** DaggerfallEntity.SetFatigue's clamp, the one every fatigue write takes: [0, MaxFatigue]. AUDIT C&C N5: the hosts'
 *  drains clamped at nought alone, so a pool a lapsed boon or a Fortify's end had left over its new ceiling (8,320 in
 *  7,680) stayed over it through every drain. */
export const clampFatigue = (entity, v) => Math.max(0, Math.min(maxFatigue(entity), v));

/** DaggerfallEntity.FillVitalSigns (:442-447), verbatim: all three
 *  pools to their maxima. AUDIT 26 F038 gave it one home - DFU calls
 *  it on the court's acquittal and Thieves-Guild rescue
 *  (DaggerfallCourtWindow.cs:191, :213), on level-up and on an
 *  enemy's mint. It is NOT a floor and it is NOT on the prison
 *  release (ReleaseFromPrison :482-490 never touches health). */
export function fillVitalSigns(entity) {
  if (!entity) return;
  entity.health = entity.maxHealth ?? entity.health;
  entity.fatigue = maxFatigue(entity);
  entity.magicka = entity.maxMagicka ?? entity.magicka;
}

/** Health a level for each point bonuses add to Endurance. A level-up adds HitPointsModifier(Endurance), a tenth of a
 *  point a point (chargen.js hitPointsModifier), so a bonus counts as if every level past the first had it. */
export const ENDURANCE_HP_PER_POINT_LEVEL = 0.1;

/** The maximum health Endurance bonuses add: (level - 1) x a tenth of what gear, spells, potions and every other bonus
 *  add over the permanent Endurance, rounded down. A drain takes none away; Daggerfall's level-ups read the permanent
 *  value, so this is the only place a bonus reaches health. `level` is the character's own unless a preview names one. */
export function enduranceHealthOf(entity, atLevel = entity?.level) {
  const level = Math.trunc(atLevel ?? 1);
  if (!(level > 1)) return 0;
  const permanent = mentoredStat(entity, 'endurance', entity.stats?.endurance ?? 0);
  const gain = liveStat(entity, 'endurance') - permanent;
  return gain > 0 ? Math.floor((level - 1) * gain * ENDURANCE_HP_PER_POINT_LEVEL + 1e-9) : 0;
}

/** DaggerfallEntity.MaxBreath, verbatim: LiveEndurance / 2 (C# int
 *  division). Current breath is a stored field (entity.currentBreath,
 *  P12); 0 whenever the head is above water. */
export function maxBreath(entity) {
  return Math.trunc(liveStat(entity, 'endurance') / 2);
}

/** PlayerEntity per-minute/per-jump fatigue losses, verbatim (RAW
 *  fatigue units - the x64 belongs to spell magnitudes only). The
 *  swimming loss applies on a FAILED Dice100 roll vs the live
 *  Swimming skill; success costs the default. */
export const FATIGUE_LOSS = Object.freeze({
  Default: 11,
  Climbing: 22,
  Running: 88,
  Swimming: 44,
  Jumping: 11,
});

/** BALANCE 2026-09-27 (Mac: "I want to adjust fatigue drain and durability
 *  drain. Just needs some balancing. Currently things drain a little too
 *  fast"): EXERTION COSTS A QUARTER LESS. The losses above stay DFU's
 *  verbatim, and measured as DFU's (a full bar at STR/END 50 walks 48.5
 *  real minutes and runs 6.1); this is the port's scale on what exertion
 *  CHARGES - the minute's walk, climb, run and failed swim, a jump, a
 *  swing (hostCombat SWING_FATIGUE_COST), Roleplay Realism's overload
 *  (its fraction carried) and Enhanced Riding's charge - applied where
 *  each is charged, inside the truncation DFU gives its own multiplier. NOT exertion, so not scaled: fatigue DAMAGE
 *  (spells, poisons, diseases), training's fixed cost, survival's needs
 *  (their own tier setting) and the deep's swim stroke (a burst bought on
 *  purpose). A departure: Ledger A, BALANCE1. */
export const FATIGUE_DRAIN_SCALE = 0.75;
