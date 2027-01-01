// @ts-check
// What a reroll of an affix a gem gave can become: the gem and the strength it stays in, and every affix left in that
// list with its values and its chance. The Mages Guild's Reforge and the Enchanter's station both show it before a player
// pays, and say so when nothing is left.
import { gemRerollRows } from '../../../systems/loot/lootRarity.js';
import { GEM_NAMES } from '../../../systems/loot/gemGrades.js';
import { t } from '../../../systems/textManager.js';
import { affixRangeWords, percentWords, strengthWord } from './gemCraftWords.js';

/** The list an affix came from, in words: "Ruby, Minor", or the trade-offs. @param {any} affix */
const listWords = ({ gemTable, strength }) =>
  strength === 'twisted'
    ? t('prof.reroll.tradeoffs', 'Trade-offs')
    : t('prof.reroll.list', '{gem}, {strength}', { gem: GEM_NAMES[gemTable], strength: strengthWord(strength) });

/** Whether a gem's craft gave the piece this affix. A reroll of any other affix has no list to show. @param {any} item @param {number} index */
export const isListedAffix = (item, index) => item?.affixes?.[index]?.strength !== undefined;

/** The affixes of a piece that have nothing left to become, so no reroll takes them. @param {any} item @returns {number[]} */
export const spentAffixes = (item) =>
  (item?.affixes ?? [])
    .map((/** @type {any} */ _, /** @type {number} */ index) => index)
    .filter((/** @type {number} */ index) => isListedAffix(item, index) && !gemRerollRows(item, index).length);

/**
 * What a reroll of one affix can give, or that it can give nothing. Null for an affix no gem gave.
 * @param {Function} el the window's element maker @param {any} item @param {number} index
 * @returns {HTMLElement | null}
 */
export function rerollOdds(el, item, index) {
  if (!isListedAffix(item, index)) return null;
  const affix = item.affixes[index];
  const rows = gemRerollRows(item, index);
  const from = listWords(affix);
  if (!rows.length)
    return el(
      'p',
      'reroll-none',
      t('prof.reroll.none', '{list}: nothing else is left in this list, so the affix cannot be rerolled.', {
        list: from,
      }),
    );
  const odds = el('details', 'reroll-odds');
  odds.append(
    el(
      'summary',
      null,
      t('prof.reroll.summary', '{list}: {n, plural, one {# affix} other {# affixes}} it can become', {
        list: from,
        n: rows.length,
      }),
    ),
  );
  const list = el('ul', 'gem-affixes');
  const total = rows.reduce((sum, row) => sum + row.weight, 0);
  for (const row of rows) {
    const line = el('li');
    line.append(
      el('span', null, affixRangeWords(row, affix.strength)),
      el('span', 'gem-share', percentWords((100 * row.weight) / total)),
    );
    list.append(line);
  }
  odds.append(list);
  return odds;
}
