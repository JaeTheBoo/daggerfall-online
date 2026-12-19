// @ts-check
// How a mix is said on the page: an effect's name in the player's language, a mixed potion's name and its lines, and
// the effects an ingredient's card shows at the reader's Alchemy rank. The law (net/mixLaw.js) keeps the English the
// account service reads; the page says it through the text tables. A maker's name is starred as any player's name is.
// Alchemy is online alone: offline no rank is read, and an ingredient's card shows no effect.
import { t } from './textManager.js';
import { mixEffectWord } from './mixEffectNames.js';
import { maskText } from '../net/nameFilter.js';
import { MIX_ROUND_S, mixEffectById, mixIngredientOf, mixRecordOk, mixShownEffects, mixToolOf } from '../net/mixLaw.js';

/** @type {() => unknown} the reader's Alchemy rank, or null where Alchemy is not practised (offline) */
let rankOf = () => null;

/** The host's reader of the player's Alchemy rank: null, or no reader, where Alchemy is not practised. @param {unknown} read */
export function setMixRank(read) {
  rankOf = typeof read === 'function' ? /** @type {() => unknown} */ (read) : () => null;
}

/** The reader's Alchemy rank, or null where Alchemy is not practised. */
export function mixRank() {
  const rank = rankOf();
  return Number.isSafeInteger(rank) && /** @type {number} */ (rank) >= 0 ? /** @type {number} */ (rank) : null;
}

/** An effect's name in the player's language, or '' for no effect. @param {unknown} id */
export function mixEffectName(id) {
  const effect = mixEffectById(id);
  return effect ? mixEffectWord(effect.id, effect.name) : '';
}

/** A mixed potion's name as shown: its maker's, starred, else "Potion of" its first effect. @param {import('../net/mixLaw.js').MixRecord} record */
export function mixPotionName(record) {
  if (typeof record.n === 'string') return maskText(record.n);
  return t('mix.potionOf', 'Potion of {effect}', { effect: mixEffectName(record.e[0]?.[0]) });
}

/**
 * One effect of a potion as its card says it: "Restore Health 120", "Fortify Strength 12 for 60 seconds", "Levitate for
 * 60 seconds" or "Cure Poison". @param {[string, number, number]} row its id, magnitude and rounds
 */
export function mixEffectLine([id, magnitude, rounds]) {
  const effect = mixEffectName(id);
  const seconds = rounds * MIX_ROUND_S;
  if (magnitude > 0 && rounds > 0)
    return t('mix.line.both', '{effect} {magnitude} for {seconds} seconds', { effect, magnitude, seconds });
  if (magnitude > 0) return t('mix.line.magnitude', '{effect} {magnitude}', { effect, magnitude });
  if (rounds > 0) return t('mix.line.duration', '{effect} for {seconds} seconds', { effect, seconds });
  return effect;
}

/**
 * A mixed bottle's card: each effect's line, a harmful one marked, and whether its maker named it. Null for any other
 * item. @param {any} item
 * @returns {{ lines: Array<{ text: string, harmful: boolean }>, named: boolean } | null}
 */
export function mixedPotionLines(item) {
  const record = item?.mix;
  if (!mixRecordOk(record)) return null;
  return {
    lines: record.e.map((row) => ({ text: mixEffectLine(row), harmful: mixEffectById(row[0])?.harmful === true })),
    named: typeof record.n === 'string',
  };
}

/** What a named bottle's card adds under its effects. */
export const mixNamedLine = () => t('mix.named', 'Named by its maker');

/** An apparatus' card line: its quality, and that a mix uses the pack's best of each kind. Null for no apparatus. */
export function apparatusCardLine(/** @type {unknown} */ template) {
  const tool = mixToolOf(template);
  return tool
    ? t('mix.apparatus.card', 'Quality {quality, number}. A mix uses the best of each kind in your pack.', {
        quality: tool.quality,
      })
    : null;
}

/**
 * The effects an ingredient shows at `rank`, in the order a rising rank shows them: an effect's id, or null for one not
 * shown yet. Null for an item that is no ingredient, or where Alchemy is not practised.
 * @param {unknown} template @param {number|null} [rank]
 * @returns {Array<string|null> | null}
 */
export function ingredientEffectsSeen(template, rank = mixRank()) {
  const ingredient = mixIngredientOf(template);
  if (!ingredient || rank == null) return null;
  const shown = mixShownEffects(rank);
  return ingredient.effects.map((id, i) => (i < shown ? id : null));
}
