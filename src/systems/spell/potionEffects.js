// @ts-check
// Daggerfall Online's own potion effects, which Daggerfall Unity's engine has no class for: Morrowind's Fortify of a
// vital, of the maximum magicka and of the attack. Each arrives under a string key, as Heal-SpellPoints does
// (systems/potions.js), and one of each is in force at a time: a stronger or equal potion replaces it and runs its full
// duration, and a weaker one is refused. Online, a potion's Fortify of an attribute takes the same rule. effects.js
// hands each effect here; statMods.js, chargen.js and combat/formulas.js read what is in force. A leaf but for those
// two imports, so the effect engine and the formulas can both import it.
import { maxFatigue, liveFortifyPct, STAT_KEYS_ORDER } from '../statMods.js';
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

/** The entry kinds this module's effects land as. */
export const POTION_EFFECT_KINDS = Object.freeze(['fortifyPool', 'fortifyMaxMagicka', 'fortifyAttack']);

/**
 * What a keyed effect lands as, or null for an effect this module does not own.
 * @param {any} e an effect of a bundle
 * @returns {OneSpec|null}
 */
export const potionEffectOf = (e) => (typeof e?.key === 'string' && Object.hasOwn(LANDS, e.key) ? LANDS[e.key] : null);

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
 * takes back what it gave, and Fortify Maximum Magicka takes the magicka past the maximum it leaves. The engine calls
 * it for the entries a round expired and for a bundle dispelled or ended; any other kind is passed over.
 * @param {any} entity @param {any[]} gone
 */
export function settlePotionEnds(entity, gone) {
  for (const a of gone ?? []) {
    if (a?.kind === 'fortifyPool' && Object.hasOwn(POOLS, a.pool)) fallBack(entity, a.pool, a.given);
    else if (a?.kind === 'fortifyMaxMagicka') fallBack(entity, 'magicka', 0);
  }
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
