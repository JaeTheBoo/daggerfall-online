// @ts-check
// How a screen says an attribute: the total a player has, and past 100 what it counts as in every formula
// (systems/attributeSoftcap.js). And the magicka Willpower restores (systems/attributeVitals.js).
import { t } from '../systems/textManager.js';
import { liveStat, liveStatTotal, MAX_STAT_VALUE } from '../systems/statMods.js';
import { willpowerRegenPct, regeneratesMagicka, ROUNDS_PER_REAL_MINUTE } from '../systems/attributeVitals.js';

/** An attribute's total and what it counts as. @param {any} entity @param {string} key */
export const attributeReading = (entity, key) => ({
  total: liveStatTotal(entity ?? {}, key),
  counts: liveStat(entity ?? {}, key),
});

/** "168 (counts as 125)", or the total alone where the two agree. @param {number} total @param {number} counts */
export const countsAsText = (total, counts) =>
  total === counts ? String(total) : t('attribute.countsAs', '{total} (counts as {counts})', { total, counts });

/** Whether any of `entity`'s attributes stands past 100. @param {any} entity @param {readonly string[]} keys */
export const anyPastHundred = (entity, keys) => keys.some((k) => liveStatTotal(entity ?? {}, k) > MAX_STAT_VALUE);

/** The line a screen shows while an attribute is past 100. */
export const pastHundredText = () =>
  t('attribute.past100', 'Past 100, each point counts a little less than the one before.');

/** The share of its maximum magicka `entity` gets back a real minute from Willpower, in per cent to a tenth; 0 for a
 *  career whose magicka does not come back here. @param {any} entity */
export const magickaRegenPerMinute = (entity) =>
  regeneratesMagicka(entity) ? Math.round(willpowerRegenPct(entity) * ROUNDS_PER_REAL_MINUTE * 10) / 10 : 0;

/** The sheet's magicka regeneration row: its label and "7.2% a minute". @param {any} entity */
export const magickaRegenRow = (entity) => [
  t('stats.magickaRegen', 'Magicka regeneration'),
  t('stats.magickaRegen.value', '{pct, number}% a minute', { pct: magickaRegenPerMinute(entity) }),
];
