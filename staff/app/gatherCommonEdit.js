// @ts-check
// The Gathering tab's common tables in the edit: one section a climate, each listing the ores, trees and herbs a node
// there draws where it draws none of its region's rare ones. Each entry has a weight and the share it draws at on read
// ground, a herb its tier too; entries may be taken out and added. The tab (gatherTablesTab.js) holds the edit and
// wires this in.
import { h, fill } from './dom.js';
import {
  RESOURCE_KINDS, CLIMATE_CHOICES, commonChoices, choiceWords, commonWords, entryKey, newCommonEntry, draftCommon,
  sharesByKey, shareWords,
} from './gatherTablesModel.js';
import { BASE_HERB_TIERS, COMMON_WEIGHT_MOST, NODE_TIER_WEIGHTS, PINE_SHARE, PINE_WOOD, needsPine } from '../../src/net/commonDraws.js';

/**
 * @param {{
 *   draft: () => any,
 *   choices: () => { commonMaterials: any[], herbs: any[] },
 *   nameOf: (entry: { kind: string, material?: string, herb?: number }) => string,
 *   changed: () => void,
 * }} deps `draft` answers the edit as it stands; `changed` is called after each change to it
 */
export function createCommonEdit({ draft, choices, nameOf, changed }) {
  /** The climates whose sections are open, kept while the edit is drawn again. */
  const openClimates = new Set();
  /** Each climate's section as drawn, so a change to one draws only that one again. */
  const sections = new Map();

  /** A climate's table of `kind` in the edit, or undefined where the climate has none. */
  const tableOf = (kind, climate) => draft().common[kind].find((table) => table.climate === climate);

  /** The shares `kind`'s table on `climate` draws at as the edit stands, by entry key. */
  const sharesOf = (kind, climate) => sharesByKey(kind, draftCommon(draft())[kind][climate] ?? []);

  /** A weight field: the entry's weight as text, kept in the edit as it is typed. */
  function weightField(entry, onChange) {
    const field = h('input', { type: 'text', inputmode: 'decimal', value: entry.weight, 'aria-label': 'Weight', class: 'short' });
    field.addEventListener('input', () => {
      entry.weight = field.value;
      onChange();
    });
    return h('label', { hint: `Scales its part of its tier's weight, from above 0 up to ${COMMON_WEIGHT_MOST}.` }, 'Weight x', field);
  }

  /** A herb's tier: one of the base tiers it may grow at. */
  function tierSelect(entry, onChange) {
    const tiers = Array.from({ length: BASE_HERB_TIERS }, (_, index) => index + 1);
    const select = h('select', { 'aria-label': 'Tier' }, ...tiers.map((tier) => h('option', { value: String(tier), selected: tier === entry.tier, text: `Tier ${tier}` })));
    select.addEventListener('change', () => {
      entry.tier = Number(select.value);
      onChange();
    });
    return select;
  }

  /** One kind's table on a climate: each entry with its tier, weight, share and Take out, then what may be added. */
  function kindBlock({ kind, name }, climate) {
    const table = tableOf(kind, climate);
    if (!table) return [];
    /** Each entry's share as drawn, by its key, said again after each change. */
    const shareSpans = new Map();
    const pineLine = h('p', { class: 'dim' });
    const showShares = () => {
      const shares = sharesOf(kind, climate);
      for (const [key, span] of shareSpans) {
        const share = shares.get(key);
        span.textContent = share === undefined ? 'No share yet' : `${shareWords(share)} of ${name.toLowerCase()}s here`;
      }
      const weighed = draftCommon(draft()).tree[climate] ?? [];
      pineLine.textContent = kind === 'tree' && needsPine(weighed) ? `No tier 1 wood here, so ${nameOf({ kind, material: PINE_WOOD })} stands in ${shareWords(PINE_SHARE)} of trees first.` : '';
    };
    const onChange = () => {
      showShares();
      changed();
    };
    const rows = table.entries.map((entry) => {
      const share = h('span', { class: 'dim' });
      shareSpans.set(entryKey(entry), share);
      const tier = kind === 'herb' ? tierSelect(entry, onChange) : h('span', { class: 'dim', text: `tier ${entry.tier}` });
      return h('div', { class: 'gatherhead' }, h('b', { text: nameOf({ kind, ...entry }) }), tier, weightField(entry, onChange), share,
        h('button', { class: 'btn', type: 'button', hint: 'Takes this out of the table. A table keeps one at least.', onclick: () => {
          table.entries.splice(table.entries.indexOf(entry), 1);
          drawClimate(climate);
        } }, 'Take out'));
    });
    showShares();
    return [h('h4', { text: `${name}s` }), ...rows, pineLine, adder(kind, table, climate)];
  }

  /** A select of what the climate's table of `kind` does not hold yet, and Add. */
  function adder(kind, table, climate) {
    const held = new Set(table.entries.map(entryKey));
    const free = commonChoices(choices(), kind).filter((choice) => !held.has(choice.key));
    if (!free.length) return null;
    const select = h('select', { 'aria-label': `Add to ${commonWords(kind, climate)}` }, ...free.map((choice) => h('option', { value: choice.key, text: choiceWords(choice) })));
    const add = () => {
      const choice = free.find((option) => option.key === select.value);
      if (!choice) return;
      table.entries.push(newCommonEntry(choice));
      drawClimate(climate);
    };
    return h('div', { class: 'actform' }, select, h('button', { class: 'btn', type: 'button', hint: 'Adds it at weight 1.', onclick: add }, 'Add'));
  }

  /** How many entries each kind's table on `climate` holds, in words: `3 ores, 2 trees, 5 herbs`. */
  function countWords(climate) {
    return RESOURCE_KINDS.map(({ kind, name }) => ({ table: tableOf(kind, climate), name: name.toLowerCase() }))
      .filter(({ table }) => table)
      .map(({ table, name }) => `${table.entries.length} ${name}${table.entries.length === 1 ? '' : 's'}`)
      .join(', ');
  }

  /** A climate's section: its name and counts, then each kind's table. */
  function climateSection(climate, climateName) {
    const section = h('details', { class: 'gatherregion', open: openClimates.has(climate) },
      h('summary', null, h('b', { text: climateName }), ' ', h('span', { class: 'dim', text: countWords(climate) })),
      ...RESOURCE_KINDS.flatMap((kind) => kindBlock(kind, climate)));
    section.addEventListener('toggle', () => {
      if (section.open) openClimates.add(climate);
      else openClimates.delete(climate);
    });
    sections.set(climate, section);
    return section;
  }

  /** Draws one climate's section again, in its place, after an entry is added or taken out. */
  function drawClimate(climate) {
    const choice = CLIMATE_CHOICES.find((each) => each.id === climate);
    if (choice) sections.get(climate)?.replaceWith(climateSection(choice.id, choice.name));
    changed();
  }

  const el = h('div', { class: 'body' });
  return {
    el,
    /** Draws every climate's section from the edit as it stands. */
    draw() {
      sections.clear();
      const climates = CLIMATE_CHOICES.filter((choice) => RESOURCE_KINDS.some(({ kind }) => tableOf(kind, choice.id)));
      fill(
        el,
        h('p', { class: 'dim', text: "A node that draws none of its region's rare resources draws one of these. It draws a tier first, then an entry of that tier." }),
        h('p', { class: 'dim', text: `Tiers 1 to ${NODE_TIER_WEIGHTS.length} weigh ${NODE_TIER_WEIGHTS.join(', ')}. A weight scales its part of its tier. A share counts every herb as in season.` }),
        ...climates.map((choice) => climateSection(choice.id, choice.name)),
      );
    },
  };
}
