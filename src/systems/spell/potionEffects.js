// @ts-check
// Daggerfall Online's own potion effects, which Daggerfall Unity's engine has no class for, after Morrowind's. Each
// arrives under a string key, as Heal-SpellPoints does (systems/potions.js). A Fortify of a vital, of the maximum
// magicka or of the attack is one of each in force: a stronger or equal potion replaces it, a weaker one is refused.
// Online, a potion's Fortify of an attribute takes the same rule. The rest stack as Morrowind's do. effects.js hands
// each effect here; statMods.js, chargen.js, spellcast.js, combat/formulas.js, inventory.js and the motor's stats
// (scenes/shared.js) read what is in force, and the game server lands the same entries from a drink it judged
// (game-server/src/seatBuffs.js). A leaf but for its two imports, so all of them can import it.
import { maxFatigue, liveFortifyPct, STAT_KEYS_ORDER, FATIGUE_MULTIPLIER } from '../statMods.js';
import { t } from '../textManager.js';

/** The string keys of the effects this module lands, named as Daggerfall Unity names its own keys. */
export const POTION_EFFECT_KEYS = Object.freeze({
  fortifyHealth: 'Fortify-Health',
  fortifyFatigue: 'Fortify-Fatigue',
  fortifyMagicka: 'Fortify-SpellPoints',
  fortifyMaxMagicka: 'Fortify-MaxSpellPoints',
  fortifyAttack: 'Fortify-Attack',
});

/** @typedef {{ kind: string, pool: 'health'|'fatigue'|'magicka'|null, stat?: string }} OneSpec */

/** What each key lands as: the entry's kind, and for a vital the pool it raises. @type {Record<string, OneSpec>} */
const LANDS = Object.freeze({
  [POTION_EFFECT_KEYS.fortifyHealth]: Object.freeze({ kind: 'fortifyPool', pool: 'health' }),
  [POTION_EFFECT_KEYS.fortifyFatigue]: Object.freeze({ kind: 'fortifyPool', pool: 'fatigue' }),
  [POTION_EFFECT_KEYS.fortifyMagicka]: Object.freeze({ kind: 'fortifyPool', pool: 'magicka' }),
  [POTION_EFFECT_KEYS.fortifyMaxMagicka]: Object.freeze({ kind: 'fortifyMaxMagicka', pool: null }),
  [POTION_EFFECT_KEYS.fortifyAttack]: Object.freeze({ kind: 'fortifyAttack', pool: null }),
});

/** The entry kinds of the potion effects that only help: the player may end each as any buff (mysticism.js). */
export const POTION_EFFECT_KINDS = Object.freeze([
  'fortifyPool',
  'fortifyMaxMagicka',
  'fortifyAttack',
  'resistDisease',
  'feather',
  'swiftSwim',
  'nightEye',
]);

/** An attribute as a key names it: strength, Strength. */
const keyWord = (/** @type {string} */ stat) => stat.charAt(0).toUpperCase() + stat.slice(1);

/**
 * The keys of the potion effects that stack, each its own entry as Morrowind's are. A temporary Drain is Morrowind's
 * Drain, which lasts its duration only; DFU's Drain (7, 0..7) lasts until it is healed.
 */
export const LASTING_EFFECT_KEYS = Object.freeze({
  resistDisease: 'Resist-CommonDisease',
  weaknessFire: 'Weakness-Fire',
  weaknessPoison: 'Weakness-Poison',
  blind: 'Blind',
  drainHealth: 'TemporaryDrain-Health',
  drainFatigue: 'TemporaryDrain-Fatigue',
  drainMagicka: 'TemporaryDrain-SpellPoints',
  ...Object.fromEntries(STAT_KEYS_ORDER.map((stat) => [`drain${keyWord(stat)}`, `TemporaryDrain-${keyWord(stat)}`])),
  feather: 'Feather',
  burden: 'Burden',
  swiftSwim: 'SwiftSwim',
  nightEye: 'NightEye',
});

/**
 * @typedef {{ kind: string, stat?: string, element?: 'fire'|'poison', pool?: 'health'|'fatigue'|'magicka',
 *   bare?: boolean }} LastSpec
 * `bare`: an effect of duration only, which lands with no magnitude.
 */

/** What each stacking key lands as. @type {Record<string, LastSpec>} */
const LASTS = Object.freeze({
  [LASTING_EFFECT_KEYS.resistDisease]: { kind: 'resistDisease' },
  [LASTING_EFFECT_KEYS.weaknessFire]: { kind: 'elementWeakness', element: 'fire' },
  [LASTING_EFFECT_KEYS.weaknessPoison]: { kind: 'elementWeakness', element: 'poison' },
  [LASTING_EFFECT_KEYS.blind]: { kind: 'blind' },
  [LASTING_EFFECT_KEYS.drainHealth]: { kind: 'tempDrainPool', pool: 'health' },
  [LASTING_EFFECT_KEYS.drainFatigue]: { kind: 'tempDrainPool', pool: 'fatigue' },
  [LASTING_EFFECT_KEYS.drainMagicka]: { kind: 'tempDrainPool', pool: 'magicka' },
  ...Object.fromEntries(
    STAT_KEYS_ORDER.map((stat) => [`TemporaryDrain-${keyWord(stat)}`, { kind: 'tempDrainAttribute', stat }]),
  ),
  [LASTING_EFFECT_KEYS.feather]: { kind: 'feather' },
  [LASTING_EFFECT_KEYS.burden]: { kind: 'burden' },
  [LASTING_EFFECT_KEYS.swiftSwim]: { kind: 'swiftSwim' },
  [LASTING_EFFECT_KEYS.nightEye]: { kind: 'nightEye', bare: true },
});

/**
 * What a stacking effect lands as, or null for an effect that is not one.
 * @param {any} e an effect of a bundle
 * @returns {LastSpec|null}
 */
export const lastingPotionSpec = (e) => (typeof e?.key === 'string' && Object.hasOwn(LASTS, e.key) ? LASTS[e.key] : null);

/**
 * What a keyed effect lands as, or null for an effect this module does not own.
 * @param {any} e an effect of a bundle
 * @returns {OneSpec|null}
 */
export const potionEffectOf = (e) => (typeof e?.key === 'string' && Object.hasOwn(LANDS, e.key) ? LANDS[e.key] : null);

/** The keys of a potion's Fire, Frost and Lightning Shield. */
export const ELEMENTAL_SHIELD_KEYS = Object.freeze({
  fire: 'ElementalShield-Fire',
  frost: 'ElementalShield-Frost',
  shock: 'ElementalShield-Shock',
});

/** The element of the ward each brings, as the resist family numbers them (effects.js ELEMENTS). */
const SHIELD_ELEMENTS = Object.freeze({
  [ELEMENTAL_SHIELD_KEYS.fire]: 0,
  [ELEMENTAL_SHIELD_KEYS.frost]: 1,
  [ELEMENTAL_SHIELD_KEYS.shock]: 3,
});

/** The most either half of an elemental shield gives: points of the Shield pool, and per cent of the ward. */
export const ELEMENTAL_SHIELD_MAX = 50;

/**
 * The element of the ward an elemental shield brings, or null for an effect that is not one.
 * @param {any} e an effect of a bundle
 * @returns {number|null}
 */
export const elementalShieldElement = (e) =>
  typeof e?.key === 'string' && Object.hasOwn(SHIELD_ELEMENTS, e.key) ? SHIELD_ELEMENTS[e.key] : null;

/** Recall's key: an effect at once, which carries the drinker to the Teleport anchor. */
export const RECALL_KEY = 'Recall';

/**
 * Whether an effect is Recall.
 * @param {any} e an effect of a bundle
 */
export const isRecallEffect = (e) => e?.key === RECALL_KEY;

/** Every kind of entry a keyed potion effect lands as, those that help and those that harm. */
export const POTION_ENTRY_KINDS = Object.freeze([...new Set([...Object.values(LANDS), ...Object.values(LASTS)].map((spec) => spec.kind))]);

/**
 * Whether an effect lands as one of those entries: a Fortify of a vital, of the maximum magicka or of the attack, or
 * one that stacks. An elemental shield lands the game's own entries, and Recall none.
 * @param {any} e an effect of a bundle
 */
export const landsPotionEntry = (e) => !!potionEffectOf(e) || !!lastingPotionSpec(e);

/** A Fortify of an attribute (9, 0..7): its stat, or null. */
const fortifyStatOf = (/** @type {any} */ e) => {
  const sub = Number(e?.subType) & 0xff;
  return e?.type === 9 && sub < STAT_KEYS_ORDER.length ? STAT_KEYS_ORDER[sub] : null;
};

/**
 * The spec an effect lands under the one-potion rule, or null to land it as before: a keyed effect of this module
 * always, and a Fortify of an attribute when `onePotion` (a potion drunk online).
 * @param {any} e @param {boolean} onePotion
 * @returns {OneSpec|null}
 */
export function onePotionSpec(e, onePotion) {
  const own = potionEffectOf(e);
  if (own) return own;
  const stat = onePotion ? fortifyStatOf(e) : null;
  return stat ? { kind: 'fortifyAttribute', pool: null, stat } : null;
}

/** The entry of this spec in force on `entity`, the one a new potion would replace; null when none is. */
function incumbentOf(/** @type {any} */ entity, /** @type {OneSpec} */ spec) {
  const list = entity?.activeEffects ?? [];
  return (
    list.find(
      (/** @type {any} */ a) =>
        a &&
        !a.ended &&
        a.kind === spec.kind &&
        (spec.kind === 'fortifyAttribute' ? a.onePotion === true && a.stat === spec.stat : (a.pool ?? null) === spec.pool),
    ) ?? null
  );
}

/** Each vital's maximum as the game reads it now, its field and the sink that raises it. */
const POOLS = Object.freeze({
  health: { max: (/** @type {any} */ e) => Number(e?.maxHealth) || 0, field: 'health', sink: 'heal' },
  fatigue: { max: (/** @type {any} */ e) => maxFatigue(e), field: 'fatigue', sink: 'restoreFatigue' },
  magicka: { max: (/** @type {any} */ e) => Number(e?.maxMagicka) || 0, field: 'magicka', sink: 'restoreMagicka' },
});

/** Raises a vital by `n` through the host's own sink, which clamps at the maximum; directly where there is no sink. */
function raisePool(/** @type {any} */ target, /** @type {keyof typeof POOLS} */ pool, /** @type {number} */ n, /** @type {any} */ sinks) {
  if (!(n > 0)) return;
  const p = POOLS[pool];
  const sink = sinks?.[p.sink];
  if (typeof sink === 'function') sink(n);
  else target[p.field] = Math.min(p.max(target), (Number(target[p.field]) || 0) + n);
}

/**
 * Lands one effect under the one-potion rule: refused if weaker than the entry in force, else in its place with its own
 * full duration. A Fortify of a vital raises the current amount by what its maximum gained and keeps all it gave
 * (`given`) for its end to take back. `push` is effects.js pushActive: the entry joins and runs its first round.
 * @param {OneSpec} spec what the effect lands as (onePotionSpec) @param {any} target the drinker
 * @param {{ magnitude: number, rounds: number, sinks?: any, push: (entry: any) => void }} how
 * @returns {'landed'|'replaced'|'refused'|null} null when it lasts no round
 */
export function landOnePotion(spec, target, { magnitude, rounds, sinks = {}, push }) {
  if (!(rounds > 0)) return null;
  const inc = incumbentOf(target, spec);
  if (inc && magnitude < inc.magnitude) return 'refused';
  const pool = spec.pool;
  const before = pool ? POOLS[pool].max(target) : 0;
  if (inc) target.activeEffects = target.activeEffects.filter((/** @type {any} */ a) => a !== inc);
  /** @type {any} */
  const entry =
    spec.kind === 'fortifyAttribute'
      ? { kind: 'fortifyAttribute', stat: spec.stat, magnitude, roundsRemaining: rounds, onePotion: true }
      : { kind: spec.kind, ...(pool ? { pool, given: 0 } : {}), magnitude, roundsRemaining: rounds };
  push(entry);
  if (pool) {
    const gain = Math.max(0, POOLS[pool].max(target) - before);
    raisePool(target, pool, gain, sinks);
    entry.given = (Number(inc?.given) || 0) + gain;
  }
  return inc ? 'replaced' : 'landed';
}

/** The least a temporary Drain writes a vital down to; health's last point goes only through the damage door. */
const DRAIN_FLOOR = Object.freeze({ health: 1, fatigue: 0, magicka: 0 });
/** The host's sink that lowers each vital; health has none that is not a blow, so it is written. */
const DRAIN_SINKS = Object.freeze({ health: null, fatigue: 'drainFatigue', magicka: 'drainMagicka' });

/**
 * Takes a temporary Drain's points off a vital, fatigue in its 64ths, down to its floor. A Drain of health that wants
 * more than the body has takes the rest through the damage door, so it kills as any harm does. Answers what it took.
 */
function takePool(/** @type {any} */ target, /** @type {keyof typeof POOLS} */ pool, /** @type {number} */ n, /** @type {any} */ sinks) {
  const p = POOLS[pool];
  const cur = Number(target?.[p.field]);
  if (!Number.isFinite(cur)) return 0;
  const want = pool === 'fatigue' ? n * FATIGUE_MULTIPLIER : n;
  const taken = Math.max(0, Math.min(want, cur - DRAIN_FLOOR[pool]));
  const name = DRAIN_SINKS[pool];
  const sink = name ? sinks?.[name] : null;
  if (taken > 0) {
    if (typeof sink === 'function') sink(taken);
    else target[p.field] = cur - taken;
  }
  return pool === 'health' && want > taken && cur > 0 ? taken + drainPastLast(target, want - taken, sinks) : taken;
}

/** What a Drain of health takes past the floor: the rest through the hurt sink, which raises the death, else written. */
function drainPastLast(/** @type {any} */ target, /** @type {number} */ rest, /** @type {any} */ sinks) {
  const before = Number(target.health) || 0;
  if (!(before > 0)) return 0;
  if (typeof sinks?.hurt === 'function') sinks.hurt(rest);
  else target.health = Math.max(0, before - rest);
  return Math.max(0, before - (Number(target.health) || 0));
}

/**
 * Lands one stacking effect as its own entry with its full duration. A temporary Drain of a vital takes its points at
 * once and keeps what it took (`taken`) for its end to give back. `push` is effects.js pushActive.
 * @param {LastSpec} spec what the effect lands as (lastingPotionSpec) @param {any} target the drinker
 * @param {{ magnitude: number, rounds: number, sinks?: any, push: (entry: any) => void }} how
 * @returns {boolean} whether it landed: not when it lasts no round, nor with no magnitude unless it is of duration only
 */
export function landLasting(spec, target, { magnitude, rounds, sinks = {}, push }) {
  if (!(rounds > 0) || (!spec.bare && !(magnitude > 0))) return false;
  /** @type {any} */
  const entry = { kind: spec.kind, magnitude, roundsRemaining: rounds };
  if (spec.stat) entry.stat = spec.stat;
  if (spec.element) entry.element = spec.element;
  if (spec.pool) Object.assign(entry, { pool: spec.pool, taken: 0 });
  push(entry);
  if (spec.pool) entry.taken = takePool(target, spec.pool, magnitude, sinks);
  return true;
}

/** Gives a temporary Drain's points back to a vital, never past its maximum; the dead regain nothing. */
function giveBack(/** @type {any} */ entity, /** @type {keyof typeof POOLS} */ pool, /** @type {number} */ taken) {
  const p = POOLS[pool];
  const cur = Number(entity?.[p.field]);
  if (!Number.isFinite(cur) || !(taken > 0) || (pool === 'health' && cur <= 0)) return;
  entity[p.field] = Math.max(cur, Math.min(p.max(entity), cur + taken));
}

/** Takes a vital back by `given`, never below 1 (a body already at nothing stays there), never above its maximum. */
function fallBack(/** @type {any} */ entity, /** @type {keyof typeof POOLS} */ pool, /** @type {number} */ given) {
  const p = POOLS[pool];
  const cur = Number(entity?.[p.field]);
  if (!Number.isFinite(cur) || cur <= 0) return;
  const fell = Math.max(Math.min(cur, 1), cur - Math.max(0, Number(given) || 0));
  entity[p.field] = Math.min(p.max(entity), fell);
}

/**
 * Settles what leaves with each entry in `gone`, once the entity's list no longer holds them: a Fortify of a vital
 * takes back what it gave, Fortify Maximum Magicka takes the magicka past the maximum it leaves, and a temporary Drain
 * of a vital gives back what it took. The engine calls
 * it for the entries a round expired and for a bundle dispelled or ended; any other kind is passed over.
 * @param {any} entity @param {any[]} gone
 */
export function settlePotionEnds(entity, gone) {
  for (const a of gone ?? []) {
    if (a?.kind === 'fortifyPool' && Object.hasOwn(POOLS, a.pool)) fallBack(entity, a.pool, a.given);
    else if (a?.kind === 'fortifyMaxMagicka') fallBack(entity, 'magicka', 0);
    else if (a?.kind === 'tempDrainPool' && Object.hasOwn(POOLS, a.pool)) giveBack(entity, a.pool, a.taken);
  }
}

/**
 * The rounds of the world's clock a drunk potion's entry is owed at `worldMinute`, its stored stamp (`worldRoundAt`)
 * moved there. Online its rounds are the world's, so a rest, a journey or the Overworld's speed never spends them. An
 * entry with no stamp, or one past the minute, is stamped and owed none; an unknown (NaN) minute changes nothing.
 * @param {{ worldRoundAt?: number }} entry a potion's live entry
 * @param {number} worldMinute the world's whole minute, NaN until the relay's clock is heard
 * @returns {number}
 */
export function potionWorldRoundsDue(entry, worldMinute) {
  if (!Number.isFinite(worldMinute)) return 0;
  const stamp = entry.worldRoundAt;
  entry.worldRoundAt = worldMinute;
  return typeof stamp === 'number' && Number.isFinite(stamp) && worldMinute > stamp ? worldMinute - stamp : 0;
}

/**
 * Fortify Attack's per cent on each landed blow, or 0.
 * @param {any} entity
 */
export const fortifyAttackPct = (entity) => liveFortifyPct(entity, 'fortifyAttack');

/**
 * A landed blow with Fortify Attack laid on: weapons, fists and arrows, read at calculateAttackDamage's tail after
 * either core, so it is never a spell's. Rounded, with a floor of 1, as the scales at that tail are.
 * @param {any} attacker @param {number} damage
 * @returns {number}
 */
export function fortifiedBlow(attacker, damage) {
  const pct = fortifyAttackPct(attacker);
  return damage > 0 && pct > 0 ? Math.max(1, Math.round((damage * (100 + pct)) / 100)) : damage;
}

/** The sum of the live entries of `kind` that `match` lets through, or 0. */
function liveSum(/** @type {any} */ entity, /** @type {string} */ kind, match = (/** @type {any} */ _a) => true) {
  let sum = 0;
  for (const a of entity?.activeEffects ?? [])
    if (a?.kind === kind && !a.ended && match(a)) sum += Math.max(0, Number(a.magnitude) || 0);
  return sum;
}

/** The most Blind takes off a chance to hit, as the design's ceiling holds it. */
export const BLIND_TO_HIT_MAX = 50;

/**
 * What Blind takes off `entity`'s chance to hit, in points of the per cent: every live Blind summed, at most 50.
 * calculateSuccessfulHit reads it beside the attacker's own to-hit modifier, so it holds for weapons, fists and arrows.
 * @param {any} entity
 * @returns {number}
 */
export const blindToHit = (entity) => Math.min(BLIND_TO_HIT_MAX, liveSum(entity, 'blind'));

/**
 * What a potion's Weakness takes off the saving throw against the elements named (spellcast.js RESIST_NAMES: 'fire',
 * 'poison'), every live one summed. savingChance takes it after an immunity, so a race's immunity stands.
 * @param {any} entity @param {string[]} names
 * @returns {number}
 */
export const weaknessOn = (entity, names) =>
  names.length ? liveSum(entity, 'elementWeakness', (a) => names.includes(a.element)) : 0;

/**
 * Resist Common Disease's chance to turn a disease away whole, every live one summed: a ward savingThrow rolls with
 * Resist Poison's before the throw, as DFU sums its resistance chances. 100 or more and no disease is caught.
 * @param {any} entity
 * @returns {number}
 */
export const diseaseWard = (entity) => liveSum(entity, 'resistDisease');

/**
 * Kilograms added to what `entity` carries: every live Burden, less every live Feather. inventory.js carriedWeight
 * adds it and never answers less than nothing, so every reader of the load (the carry limit, the swimmer's sinking,
 * the speed it costs) follows.
 * @param {any} entity
 * @returns {number}
 */
export const carriedShiftKg = (entity) => liveSum(entity, 'burden') - liveSum(entity, 'feather');

/** The most Swift Swim adds to swimming speed, in per cent. */
export const SWIFT_SWIM_MAX = 100;

/**
 * What swimming speed is multiplied by: 1, plus every live Swift Swim summed in per cent, at most double. The motor
 * reads it through scenes/shared.js motorStats.
 * @param {any} entity
 * @returns {number}
 */
export const swimBoost = (entity) => 1 + Math.min(SWIFT_SWIM_MAX, liveSum(entity, 'swiftSwim')) / 100;

/** The most an effect can roll at `level` (spellcast.js rollMagnitude at the top of both ranges). */
const topMagnitude = (/** @type {any} */ e, /** @type {number} */ level) =>
  (Number(e.magnitudeBaseHigh) || 0) +
  (Number(e.magnitudeLevelHigh) || 0) * Math.floor((Number(level) || 0) / Math.max(1, Number(e.magnitudePerLevel) || 1));

/** The line said when a bottle is kept. */
export const weakerPotionText = () =>
  t('potion.weaker', 'A stronger potion of this kind is already working on you. The bottle stays in your pack.');

/**
 * Why a bottle is kept rather than drunk, or '' to drink it: every effect it carries is weaker than the one of its kind
 * in force. A bottle with anything else in it is drunk, and only its weaker part is refused as it lands.
 * @param {any} bundle the bundle the drink would land (any Potent share laid on) @param {any} entity the drinker
 * @param {number} level the level it lands at
 * @param {boolean} onePotion whether a Fortify of an attribute takes the rule (a potion drunk online)
 * @returns {string}
 */
export function weakerPotionRefusal(bundle, entity, level, onePotion) {
  const effects = bundle?.effects ?? [];
  const weaker = (/** @type {any} */ e) => {
    const spec = onePotionSpec(e, onePotion);
    const inc = spec ? incumbentOf(entity, spec) : null;
    return !!inc && topMagnitude(e, level) < inc.magnitude;
  };
  return effects.length && effects.every(weaker) ? weakerPotionText() : '';
}
