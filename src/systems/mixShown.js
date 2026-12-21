// @ts-check
// How a mix is said on the page: an effect's name in the player's language, and what the reader's Alchemy rank reads of
// a mixed potion and of an ingredient. A potion's effect the rank cannot read yet is "?", and the potion is an Unknown
// Potion unless its maker named it. The law (net/mixLaw.js) keeps the English the account service reads; the page says
// it through the text tables. A maker's name is starred as any player's name is. Alchemy is online alone: offline no
// rank is read, so a potion reads as unknown and an ingredient's card shows no effect.
import { t } from './textManager.js';
import { mixEffectWord } from './mixEffectNames.js';
import { maskText } from '../net/nameFilter.js';
import {
  MIX_ROUND_S,
  mixEffectById,
  mixIngredientOf,
  mixReadFrom,
  mixRecordOk,
  mixShownEffects,
  mixToolOf,
} from '../net/mixLaw.js';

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

/**
 * Whether `rank` reads a potion's effect: it reaches the rank the effect's row is read from (net/mixLaw.js
 * mixReadFrom). No rank reads none. @param {import('../net/mixLaw.js').MixRow} row @param {number|null} [rank]
 */
export const mixRowRead = (row, rank = mixRank()) => rank != null && rank >= mixReadFrom(row);

/**
 * A mixed potion's name as shown: its maker's, starred; "Unknown Potion" while the reader cannot read one of its
 * effects; else "Potion of" its first effect. @param {import('../net/mixLaw.js').MixRecord} record
 * @param {number|null} [rank]
 */
export function mixPotionName(record, rank = mixRank()) {
  if (typeof record.n === 'string') return maskText(record.n);
  if (!record.e.every((row) => mixRowRead(row, rank))) return t('mix.unknown', 'Unknown Potion');
  return t('mix.potionOf', 'Potion of {effect}', { effect: mixEffectName(record.e[0]?.[0]) });
}

/**
 * One effect of a potion as its card says it: "Restore Health 120", "Fortify Strength 12 for 60 seconds", "Levitate for
 * 60 seconds" or "Cure Poison". @param {import('../net/mixLaw.js').MixRow} row its id, magnitude and rounds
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
 * A mixed bottle's card: each effect's line, a harmful one marked, then a "?" for each one the reader's rank cannot
 * read yet; and whether its maker named it. Null for any other item. @param {any} item @param {number|null} [rank]
 * @returns {{ lines: Array<{ text: string, harmful: boolean, hidden: boolean }>, named: boolean } | null}
 */
export function mixedPotionLines(item, rank = mixRank()) {
  const record = item?.mix;
  if (!mixRecordOk(record)) return null;
  const lines = record.e.map((row) =>
    mixRowRead(row, rank)
      ? { text: mixEffectLine(row), harmful: mixEffectById(row[0])?.harmful === true, hidden: false }
      : { text: '?', harmful: false, hidden: true },
  );
  return {
    lines: [...lines.filter((l) => !l.hidden), ...lines.filter((l) => l.hidden)],
    named: typeof record.n === 'string',
  };
}

/** What a named bottle's card adds under its effects. */
export const mixNamedLine = () => t('mix.named', 'Named by its maker');

/** An apparatus' card line: its quality, and which of each kind the Potion Maker uses. Null for no apparatus. */
export function apparatusCardLine(/** @type {unknown} */ template) {
  const tool = mixToolOf(template);
  return tool
    ? t('mix.apparatus.card', 'Quality {quality, number}. The Potion Maker uses the best of each kind you carry unless you choose another.', {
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
