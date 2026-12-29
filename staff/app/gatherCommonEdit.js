// @ts-check
// The Gathering tab's common tables in the edit: one section a climate, each listing the ores, trees and herbs a node
// there draws where it draws none of its region's rare ones. Each entry has a weight and the share it draws at on read
// ground, a herb its rarity too; entries may be taken out and added. Above them the Every climate panel changes one entry
// in every climate's table at once. The tab (gatherTablesTab.js) holds the edit and wires this in.
import { h, fill } from './dom.js';
import { CLIMATE_CHOICES } from './gatherFields.js';
import {
  RESOURCE_KINDS, RARITY_CHOICES, rarityWords, commonChoices, choiceWords, commonWords, entryKey, newCommonEntry, draftCommon, sharesByKey,
  shareWords,
} from './gatherTablesModel.js';
import {
  climateCountWords, commonAcross, commonAcrossWords, commonHolders, commonAcrossWeight, commonAcrossScale, commonAcrossTier,
  commonAcrossAdd, commonAcrossTakeOut, commonDoneWords,
} from './gatherCommonAcrossModel.js';
import { COMMON_WEIGHT_MOST, HERB_RARITY_WEIGHTS, NODE_TIER_WEIGHTS, PINE_SHARE, PINE_WOOD, needsPine } from '../../src/net/commonDraws.js';

/**
 * @param {{ draft: () => any, setDraft: (next: any) => void, choices: () => { commonMaterials: any[], herbs: any[] },
 *   nameOf: (entry: { kind: string, material?: string, herb?: number }) => string, changed: () => void,
 *   setStatus: (words: string, warn?: boolean) => void }} deps `draft` answers the edit as it stands and `setDraft` puts
 *   a new one in its place; `changed` is called after each change to it
 */
export function createCommonEdit({ draft, setDraft, choices, nameOf, changed, setStatus }) {
  /** The climates whose sections are open, kept while the edit is drawn again. */
  const openClimates = new Set();
  /** Each climate's section as drawn, so a change to one draws only that one again. */
  const sections = new Map();
  /** The entry the Every climate panel changes, by its kind and key, kept while the card is drawn again. */
  let acrossPick = { kind: '', key: '' };
  /** The Every climate panel as drawn, and what says again how the climates hold its entry after a change. */
  let acrossShown = null;
  let showAcross = () => {};

  /** Says the panel again, then tells the tab: after every change to the edit this card makes. */
  const edited = () => {
    showAcross();
    changed();
  };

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
    return h('label', { hint: `Scales its tier's or rarity's weight, from above 0 up to ${COMMON_WEIGHT_MOST}.` }, 'Weight x', field);
  }

  /** A select of the herbs' rarities, on `selected`. @param {number} selected @param {string} label */
  const tierOptions = (selected, label) =>
    h('select', { 'aria-label': label }, ...RARITY_CHOICES.map((rarity) => h('option', { value: String(rarity.tier), selected: rarity.tier === selected, text: rarity.name })));

  /** A herb's rarity: its tier, Common to Fabled. */
  function tierSelect(entry, onChange) {
    const select = tierOptions(entry.tier, 'Rarity');
    select.addEventListener('change', () => {
      entry.tier = Number(select.value);
      onChange();
    });
    return select;
  }

  /** One kind's table on a climate: each entry with its tier or rarity, weight, share and Take out, then what may be added. */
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
      edited();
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
    edited();
  }

  // ═══ ONE ENTRY IN EVERY CLIMATE ═══

  /** Every entry a common table may hold, kind by kind. */
  const everyChoice = () => RESOURCE_KINDS.flatMap(({ kind }) => commonChoices(choices(), kind));

  /** An entry in the panel's select: its name, a material's tier, and how many climates hold it. */
  const heldWords = (choice) => `${choice.kind === 'herb' ? choice.name : choiceWords(choice)}: ${climateCountWords(commonAcross(draft(), choice.kind, choice.key).climates)}`;

  /** What names an entry in the panel's select: its kind and key. */
  const pickValue = (choice) => `${choice.kind} ${choice.key}`;

  /** A select of every entry by kind, on the panel's pick: picking one draws the panel again for it. */
  function acrossSelect() {
    const every = everyChoice();
    const select = h('select', { 'aria-label': 'Common entry' }, ...RESOURCE_KINDS.map(({ kind, name }) =>
      h('optgroup', { label: name }, ...every.filter((choice) => choice.kind === kind).map((choice) =>
        h('option', { value: pickValue(choice), selected: choice.kind === acrossPick.kind && choice.key === acrossPick.key, text: heldWords(choice) })))));
    select.addEventListener('change', () => {
      const picked = every.find((choice) => pickValue(choice) === select.value);
      if (picked) acrossPick = { kind: picked.kind, key: picked.key };
      drawAcross();
    });
    return select;
  }

  /** Takes an edit across every climate: the card drawn again from the new edit and what it did said, or its fault. */
  function takeAcross(made, done, none) {
    if (made.fault) {
      setStatus(made.fault, true);
      return;
    }
    setDraft(made.draft);
    drawCard();
    changed();
    setStatus(commonDoneWords(done, made.count, none, acrossPick.kind, made.kept));
  }

  /**
   * The Every climate panel: one entry, how the climates hold it and each climate that does as the edit stands, and
   * what changes it in each of them. Its weight and rarity start as the climates' own where they all agree.
   */
  function acrossPanel() {
    const every = everyChoice();
    let choice = every.find((each) => each.kind === acrossPick.kind && each.key === acrossPick.key);
    if (!choice) {
      choice = every.find((each) => commonAcross(draft(), each.kind, each.key).climates > 0) ?? every[0];
      acrossPick = { kind: choice?.kind ?? '', key: choice?.key ?? '' };
    }
    if (!choice) return h('div', { class: 'gatheracross' }, h('p', { class: 'quiet', text: 'The service offers nothing a common table may hold.' }));
    const picked = choice;
    const { kind, key } = picked;
    const across = commonAcross(draft(), kind, key);
    const startWeight = across.weights.length === 1 ? across.weights[0].value : across.climates ? '' : '1';
    const weightBox = h('input', { type: 'text', inputmode: 'decimal', value: startWeight, 'aria-label': 'Weight in every climate', class: 'short' });
    const factorBox = h('input', { type: 'text', inputmode: 'decimal', value: '', 'aria-label': 'Scale every weight by', class: 'short' });
    const tierBox = kind === 'herb' ? tierOptions(across.tiers.length === 1 ? across.tiers[0].value : 1, 'Rarity in every climate') : null;
    const select = acrossSelect();
    const summary = h('span', { class: 'dim' });
    const holders = h('div', { class: 'gatherholders' });
    showAcross = () => {
      summary.textContent = commonAcrossWords(commonAcross(draft(), kind, key));
      fill(holders, ...commonHolders(draft(), kind, key).map((holder) => h('span', { class: 'tag', tabindex: '0', hint: holder.hint, text: holder.name })));
      for (const option of select.querySelectorAll('option')) {
        const listed = every.find((each) => pickValue(each) === option.value);
        if (listed) option.textContent = heldWords(listed);
      }
    };
    showAcross();
    const button = (words, hint, onclick) => h('button', { class: 'btn', type: 'button', hint, onclick }, words);
    const none = 'No climate holds it.';
    const tierOf = () => Number(tierBox?.value ?? 1);
    return h('div', { class: 'gatheracross' },
      h('h4', { text: 'Every climate' }),
      h('div', { class: 'actform' }, select, summary),
      holders,
      h('div', { class: 'actform' },
        h('label', { hint: `Scales its tier's or rarity's weight, from above 0 up to ${COMMON_WEIGHT_MOST}.` }, 'Weight x', weightBox),
        button('Set where held', 'Sets this weight in every climate that holds it.', () =>
          takeAcross(commonAcrossWeight(draft(), kind, key, weightBox.value), `Weight set to x${weightBox.value.trim()} in`, none)),
        h('label', null, 'Scale by x', factorBox),
        button('Scale', 'Multiplies its weight in every climate that holds it, so each keeps its share of the others.', () =>
          takeAcross(commonAcrossScale(draft(), kind, key, factorBox.value), `Scaled by x${factorBox.value.trim()} in`, none))),
      tierBox && h('div', { class: 'actform' },
        h('label', null, 'Rarity ', tierBox),
        button('Set rarity where held', 'Sets this rarity in every climate that holds it.', () =>
          takeAcross(commonAcrossTier(draft(), key, tierOf()), `Rarity set to ${rarityWords(tierOf())} in`, none))),
      h('div', { class: 'actform' },
        button('Add where missing', `Adds it at the weight${tierBox ? ' and rarity' : ''} above to every climate whose ${kind === 'vein' ? 'ores' : `${kind}s`} lack it.`, () =>
          takeAcross(commonAcrossAdd(draft(), picked, weightBox.value, tierOf()), 'Added to', 'Every climate holds it already.')),
        button('Take out everywhere', 'Takes it out of every climate, but where it is the only one. Nothing is saved until you save the edit.', () =>
          takeAcross(commonAcrossTakeOut(draft(), kind, key), 'Taken out of', none))));
  }

  /** Draws the Every climate panel again in its place, for the entry just picked. */
  function drawAcross() {
    const panel = acrossPanel();
    acrossShown?.replaceWith(panel);
    acrossShown = panel;
  }

  const el = h('div', { class: 'body' });

  /** Draws the Every climate panel and every climate's section from the edit as it stands. */
  function drawCard() {
    sections.clear();
    const climates = CLIMATE_CHOICES.filter((choice) => RESOURCE_KINDS.some(({ kind }) => tableOf(kind, choice.id)));
    fill(
      el,
      h('p', { class: 'dim', text: "An ore or tree node that draws none of its region's rare ones draws one of these. It draws a tier first, then an entry of that tier." }),
      h('p', { class: 'dim', text: `Tiers 1 to ${NODE_TIER_WEIGHTS.length} weigh ${NODE_TIER_WEIGHTS.join(', ')}. A weight scales its part of its tier.` }),
      h('p', { class: 'dim', text: `A herb patch draws once over these herbs and its region's own. Each weighs its rarity's weight times its own.` }),
      h('p', { class: 'dim', text: `${RARITY_CHOICES.map((rarity) => `${rarity.name} weighs ${HERB_RARITY_WEIGHTS[rarity.tier - 1]}`).join(', ')}. A share counts every herb as in season.` }),
      (acrossShown = acrossPanel()),
      ...climates.map((choice) => climateSection(choice.id, choice.name)),
    );
  }

  return { el, draw: drawCard };
}
