// @ts-check
// The Combine tab of the jeweler's bench: three gems of one kind and grade make one of the next grade, up to Flawless.
import { COMBINE_IN, COMBINE_RECIPES, SMELT_MAX } from '../../../net/professionLaw.js';
import { GEM_GRADES } from '../../../systems/loot/gemGrades.js';
import { t } from '../../../systems/textManager.js';
import { pictureNode } from '../../menu/menuGlyphs.js';
import { keepPress } from '../stationPresses.js';
import { gemGradeWord, gemThemeWord } from './gemCraftWords.js';
import { GEM_TABLE, gemKeyOf } from './gemPicks.js';

/** The side of a gem's picture in the arrow from the three to the one, in the page's pixels. */
const GEM_BOX = 40;

/** The work that combines a gem, or null for one that no work takes. @param {string} key the gem's key in the Stores */
const combineOf = (key) => COMBINE_RECIPES.find((work) => work.inputs[0].key === key) ?? null;

/**
 * Draws the tab.
 * @param {HTMLElement} box
 * @param {object} tab
 * @param {Function} tab.el @param {any} tab.state the bench's page state: `combine` is the gem chosen
 * @param {any} tab.provider the pages' host @param {(key: string) => number} tab.held
 * @param {boolean} tab.isOpen whether the crafter may combine now
 * @param {boolean} tab.canPress whether the bench takes a press now, its goods aside
 * @param {(work: any) => string} tab.paysLine what one combining pays, in words
 * @param {(work: any, times: number) => void} tab.combine @param {() => void} tab.rerender @param {() => void} tab.wake
 */
export function drawCombineTab(
  box,
  { el, state, provider, held, isOpen, canPress, paysLine, combine, rerender, wake },
) {
  box.append(
    el(
      'p',
      'px-note',
      t('prof.combine.how', 'Three gems of one kind and grade make one of the next grade, up to Flawless.'),
    ),
  );
  if (!isOpen) {
    box.append(el('p', 'px-note', t('prof.combine.closed', 'Gems cannot be combined right now.')));
    return;
  }
  const grid = el('div', 'gem-grid');
  grid.append(el('span'), ...GEM_GRADES.map((grade) => el('span', 'gem-grade', gemGradeWord(grade))));
  for (const { kind, keys } of GEM_TABLE) {
    const head = el('span', 'gem-kind', provider.name(gemKeyOf(kind, 'plain')));
    head.append(el('small', null, gemThemeWord(kind)));
    grid.append(head);
    for (const key of keys) {
      const count = held(key);
      const tile = el('button', `gem-tile${state.combine === key ? ' on' : ''}`);
      tile.type = 'button';
      tile.disabled = !combineOf(key) || count === 0;
      tile.setAttribute('aria-pressed', String(state.combine === key));
      tile.setAttribute(
        'aria-label',
        t('prof.gem.pick.tile', '{gem}, {n} left', { gem: provider.name(key), n: count }),
      );
      const picture = pictureNode(provider.picture?.(key, wake) ?? null, el, 'gem-tile-picture');
      tile.append(...(picture ? [picture] : []), el('span', null, String(count)));
      tile.onclick = () => {
        state.combine = key;
        rerender();
      };
      grid.append(tile);
    }
  }
  box.append(grid);
  const work = combineOf(state.combine);
  if (!work) return;
  const count = held(state.combine);
  const most = Math.min(SMELT_MAX, Math.floor(count / COMBINE_IN));
  const trade = el('div', 'gem-trade');
  /** @param {string} key @param {string} words */
  const side = (key, words) => {
    const picture = pictureNode(provider.picture?.(key, wake, GEM_BOX) ?? null, el, 'gem-trade-picture');
    trade.append(...(picture ? [picture] : []), el('b', null, words));
  };
  side(
    state.combine,
    t('prof.combine.from', '{n} {gem} of {held}', { n: COMBINE_IN, gem: provider.name(state.combine), held: count }),
  );
  trade.append(el('span', null, t('prof.combine.make', 'make')));
  side(work.out, t('prof.combine.to', '1 {gem}', { gem: provider.name(work.out) }));
  const acts = el('div', 'prof-acts');
  /** @param {string} name @param {string} words @param {number} times */
  const press = (name, words, times) => {
    const button = el('button', name === 'one' ? 'act primary' : 'act', words);
    button.type = 'button';
    button.disabled = !canPress || most < times;
    button.onclick = () => combine(work, times);
    keepPress(state, `combine ${name}`, button);
    acts.append(button);
  };
  press('one', t('prof.combine.one', 'Combine three'), 1);
  if (most > 1) press('all', t('prof.combine.all', 'Combine all {n}', { n: most * COMBINE_IN }), most);
  box.append(trade, el('p', 'px-note', paysLine(work)), acts);
}
