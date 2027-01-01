// @ts-check
// The Gathering tab's gem table in the edit: how many gem veins a square of each climate stands, a dungeon's chance of
// its own vein, and one section a region with its gems, each with its weight, its climates and how often a vein there is
// of it, and its Amber Trees. Gems may be added and taken out. The tab (gatherTablesTab.js) holds the edit and wires
// this in.
import { h, fill } from './dom.js';
import { CLIMATE_CHOICES, climateWords, regionWords } from './gatherFields.js';
import {
  amberShareWords,
  freeGems,
  gemChanceOf,
  gemName,
  gemRegionWords,
  gemShareWords,
  newAmber,
  newGem,
} from './gatherGemModel.js';
import { GEM_CLIMATES, GEM_COUNT_MOST, GEM_WEIGHT_MOST } from '../../src/net/gemTables.js';

/** @typedef {import('./gatherGemModel.js').DraftGemRegion} DraftGemRegion */
/** The climates a gem may stand on, each with its words. */
const GEM_CLIMATE_CHOICES = CLIMATE_CHOICES.filter(({ id }) => GEM_CLIMATES.includes(id));

/**
 * @param {{ draft: () => { gems: import('./gatherGemModel.js').DraftGems }, changed: () => void }} deps `draft` answers
 *   the edit as it stands; `changed` is called after each change to it
 */
export function createGemEdit({ draft, changed }) {
  const el = h('div', { class: 'body' });
  /** The regions whose sections are open, kept while the edit is drawn again. @type {Set<number>} */
  const openRegions = new Set();
  /** Each region's section as drawn, so a change to one draws only that one again. @type {Map<number, any>} */
  const sections = new Map();

  /** A field over one of the edit's numbers: its text kept in the edit as it is typed.
   *  @param {import('./gatherGemModel.js').DraftNumber} number @param {string} label @param {() => void} [typed] */
  function numberField(number, label, typed = () => {}) {
    const field = h('input', {
      type: 'text',
      inputmode: 'decimal',
      value: number.text,
      'aria-label': label,
      class: 'short',
    });
    field.addEventListener('input', () => {
      number.text = field.value;
      typed();
      changed();
    });
    return field;
  }

  /** The climates in `list`, one box each: ticking one changes the list. @param {number[]} list @param {() => void} ticked */
  function climateBoxes(list, ticked) {
    const boxes = GEM_CLIMATE_CHOICES.map(({ id, name }) => {
      const box = h('input', { type: 'checkbox', checked: list.includes(id) });
      box.addEventListener('change', () => {
        if (box.checked && !list.includes(id)) list.push(id);
        if (!box.checked && list.includes(id)) list.splice(list.indexOf(id), 1);
        ticked();
        changed();
      });
      return h('label', null, box, ` ${name}`);
    });
    return h('div', { class: 'chips' }, h('span', { class: 'dim', text: 'Climates: ' }), ...boxes);
  }

  const button = (/** @type {string} */ words, /** @type {string} */ hint, /** @type {() => void} */ onclick) =>
    h('button', { class: 'btn', type: 'button', hint, onclick }, words);

  /** A region's gems, each with its weight, its share of the region's veins, its climates and Take out.
   *  @param {DraftGemRegion} home */
  function gemRows(home) {
    /** Each gem's share as drawn, said again after each change to any of them. @type {Map<any, any>} */
    const shares = new Map(home.gems.map((row) => [row, h('span', { class: 'dim' })]));
    const showShares = () => {
      for (const [row, span] of shares) span.textContent = gemShareWords(home, row);
    };
    showShares();
    return home.gems.map((row) => {
      const weight = h(
        'label',
        {
          hint: `How often a vein here is of this gem, against the region's others: above 0, up to ${GEM_WEIGHT_MOST}.`,
        },
        'Weight ',
        numberField(row.weight, `${gemName(row.gem)}: weight`, showShares),
      );
      const takeOut = button('Take out', 'Takes this gem out of the region.', () => {
        home.gems.splice(home.gems.indexOf(row), 1);
        drawRegion(home);
      });
      return h(
        'div',
        { class: 'gatherrow' },
        h(
          'div',
          { class: 'gatherhead' },
          h('b', { text: `${gemName(row.gem)} veins` }),
          weight,
          shares.get(row),
          takeOut,
        ),
        climateBoxes(row.climates, showShares),
      );
    });
  }

  /** A region's Amber Trees: their share of its trees, their climates and Take out. @param {DraftGemRegion} home */
  function amberRow(home) {
    const { amber } = home;
    if (!amber) return null;
    const said = h('span', { class: 'dim' });
    const show = () => {
      const share = gemChanceOf(amber.share);
      said.textContent = share === null ? '' : amberShareWords(share);
    };
    show();
    const takeOut = button('Take out', 'No Amber Tree stands in the region.', () => {
      home.amber = null;
      drawRegion(home);
    });
    return h(
      'div',
      { class: 'gatherrow' },
      h(
        'div',
        { class: 'gatherhead' },
        h('b', { text: 'Amber Trees' }),
        h('label', null, 'Share ', numberField(amber.share, 'Amber Trees: share of the trees', show), '% '),
        said,
        takeOut,
      ),
      climateBoxes(amber.climates, () => {}),
    );
  }

  /** What a region does not hold yet, and Add. @param {DraftGemRegion} home */
  function adder(home) {
    const free = [
      ...freeGems(home).map((gem) => ({
        value: gem,
        name: `${gemName(gem)} veins`,
        add: () => home.gems.push(newGem(gem)),
      })),
      ...(home.amber ? [] : [{ value: 'amber', name: 'Amber Trees', add: () => (home.amber = newAmber()) }]),
    ];
    if (!free.length) return null;
    const select = h(
      'select',
      { 'aria-label': `Add to ${regionWords(home.region)}` },
      ...free.map(({ value, name }) => h('option', { value, text: name })),
    );
    const add = button('Add', 'Adds it on no climate: tick the ones it stands on.', () => {
      free.find((choice) => choice.value === select.value)?.add();
      drawRegion(home);
    });
    return h('div', { class: 'actform' }, select, add);
  }

  /** A region's section: its name and what it holds, then its gems and its Amber Trees. @param {DraftGemRegion} home */
  function regionSection(home) {
    const section = h(
      'details',
      { class: 'gatherregion', open: openRegions.has(home.region) },
      h(
        'summary',
        null,
        h('b', { text: regionWords(home.region) }),
        ' ',
        h('span', { class: 'dim', text: gemRegionWords(home) }),
      ),
      ...gemRows(home),
      amberRow(home),
      adder(home),
    );
    section.addEventListener('toggle', () => {
      if (section.open) openRegions.add(home.region);
      else openRegions.delete(home.region);
    });
    sections.set(home.region, section);
    return section;
  }

  /** Draws one region's section again, in its place, after a gem is added or taken out. @param {DraftGemRegion} home */
  function drawRegion(home) {
    sections.get(home.region)?.replaceWith(regionSection(home));
    changed();
  }

  return {
    el,
    /** Draws the card for the edit as it stands. */
    draw() {
      const { gems } = draft();
      sections.clear();
      const counts = gems.counts.map(({ climate, count }) =>
        h(
          'label',
          null,
          `${climateWords(climate)} `,
          numberField(count, `${climateWords(climate)}: gem veins a square`),
        ),
      );
      fill(
        el,
        h('p', {
          class: 'dim',
          text: "Gem veins stand beside a square's ore veins, and Amber Trees beside its trees. A region with no gem of its own has no gem veins.",
        }),
        h('h4', { text: `Gem veins a square, by climate (0 to ${GEM_COUNT_MOST})` }),
        h('div', { class: 'chips' }, ...counts),
        h(
          'div',
          { class: 'actform' },
          h(
            'label',
            null,
            "A dungeon's own Diamond vein, a day: ",
            numberField(gems.dungeon, "A dungeon's gem vein: chance"),
            '%',
          ),
        ),
        ...gems.regions.map(regionSection),
      );
    },
  };
}
