// @ts-check
// The Unknown Gems tab of the jeweler's bench: a type to open and every gem it can hold with its chance, the two presses
// that open one, and the trade of three special gems for one Unknown Gem of the type. While a stone is being chipped the
// game stands in its place. The host asks the service (scenes/refineBenchHost.js).
import {
  GEMS_FOR_ONE,
  REFINE_ESSENCE,
  REFINE_GOODS,
  REFINE_RANK,
  SPECIAL_GEM_RARITIES,
  specialGemOf,
  specialGemsOfType,
} from '../../../net/specialGemLaw.js';
import { UNKNOWN_GEM_TYPES } from '../../../net/gemVeins.js';
import { mintUnknownGem, specialGemSample } from '../../../systems/gems.js';
import {
  gemPowerName,
  gemPowerSentence,
  gemRarityWord,
  gemTypeWord,
} from '../../../systems/specialGems/specialGemWords.js';
import { t } from '../../../systems/textManager.js';
import { pictureNode } from '../../menu/menuGlyphs.js';
import { SPECIAL_GEM_RINGS } from '../../socketWells.js';
import { keepPress } from '../stationPresses.js';
import { exactPercent } from './socketWords.js';

/** What the tab is drawn with. `canPress` is whether the bench takes a press now, its goods aside, `isCalm` whether the
 *  player asked for no small games, and `payLine` what an opening pays.
 *  @typedef {{ el: Function, state: any, provider: any, rank: number, canPress: boolean, isCalm: boolean, payLine: string,
 *    held: (key: string) => number, rerender: () => void, wake: () => void, open: (type: string, isQuick: boolean) => void,
 *    trade: (gems: any[], type: string) => void,
 *    goodsRow: (box: HTMLElement, goods: readonly { key: string, n: number }[], title: string) => void }} RefinePage */

/** The sides of the pictures, in the page's pixels: a type's tile, a gem in the list, a gem in the trade. */
const TYPE_PICTURE = 46;
const GEM_PICTURE = 34;
/** The record of an Unknown Gem that only a picture is drawn of. */
const NO_RECORD = '0'.repeat(16);

/** The tab's choices: the type at the top, the gem whose words show, the records of the gems put in the trade, what
 *  the last trade came to, and whether an opening with a lost answer was asked again on this visit.
 *  @typedef {{ type: string, shown: string | null, trade: string[], told: { words: string, isGood: boolean } | null,
 *    isSettled: boolean }} RefinePicks */
/** @returns {RefinePicks} */
const freshPicks = () => ({ type: UNKNOWN_GEM_TYPES[0], shown: null, trade: [], told: null, isSettled: false });
/** The tab's choices, made the first time they are asked for. @param {any} state the bench's page state @returns {RefinePicks} */
export const refinePicksOf = (state) => (state.refine ??= freshPicks());
/** A fresh visit starts with nothing chosen. @param {any} state */
export const resetRefinePicks = (state) => {
  state.refine = freshPicks();
};

/** @param {RefinePage} page @param {any} item @param {number} side */
const pictureOf = ({ el, provider, wake }, item, side) =>
  pictureNode(provider.itemPicture?.(item, wake, side) ?? null, el, 'gem-piece-picture');

/** The four types, a tile each, with how many of each the player holds. @param {HTMLElement} box @param {RefinePage} page @param {RefinePicks} picks */
function typeTiles(box, page, picks) {
  const { el, provider, rerender } = page;
  const row = el('div', 'prof-tiles refine-types');
  for (const type of UNKNOWN_GEM_TYPES) {
    const tile = el('button', `prof-family${type === picks.type ? ' on' : ''}`);
    tile.type = 'button';
    tile.setAttribute('aria-pressed', String(type === picks.type));
    const picture = pictureOf(page, mintUnknownGem(type, NO_RECORD), TYPE_PICTURE);
    tile.append(
      ...(picture ? [picture] : []),
      el('b', null, gemTypeWord(type)),
      el('span', null, t('prof.refine.held', '{n} held', { n: provider.refining.unknownHeld(type) })),
    );
    tile.onclick = () => {
      Object.assign(picks, { type, shown: null, told: null });
      rerender();
    };
    row.append(tile);
  }
  box.append(el('b', 'gem-head', t('prof.refine.pick', 'Unknown Gem to open')), row);
}

/** One gem the type can hold. The chosen one says what it does. @param {RefinePage} page @param {RefinePicks} picks
 *  @param {import('../../../net/specialGemLaw.js').SpecialGem} gem */
function gemRow(page, picks, gem) {
  const { el, rerender } = page;
  const isShown = picks.shown === gem.id;
  const row = el('button', `refine-gem${isShown ? ' on' : ''}`);
  row.type = 'button';
  row.setAttribute('aria-pressed', String(isShown));
  row.style.setProperty?.('--ring', SPECIAL_GEM_RINGS[gem.rarity]);
  const picture = pictureOf(page, specialGemSample(gem.id), GEM_PICTURE);
  const words = el('span', 'refine-name');
  words.append(el('b', null, gemPowerName(gem)), el('small', null, gem.name));
  row.append(...(picture ? [picture] : []), words, el('span', 'gem-share', exactPercent(gem.chance)));
  if (isShown) row.append(el('span', 'refine-does', gemPowerSentence(gem)));
  row.onclick = () => {
    picks.shown = isShown ? null : gem.id;
    rerender();
  };
  return row;
}

/** Every gem of the type by rarity, each rarity with its share. @param {HTMLElement} box @param {RefinePage} page @param {RefinePicks} picks */
function gemsPart(box, page, picks) {
  const { el } = page;
  const gems = specialGemsOfType(picks.type);
  box.append(el('b', 'gem-head', t('prof.refine.holds', 'What it can hold: one of {n} gems', { n: gems.length })));
  for (const rarity of SPECIAL_GEM_RARITIES) {
    const some = gems.filter((gem) => gem.rarity === rarity);
    const share = some.reduce((sum, gem) => sum + gem.chance, 0);
    const head = el(
      'b',
      'refine-rarity',
      t('prof.refine.rarity', '{rarity}, {share}', { rarity: gemRarityWord(rarity), share: exactPercent(share) }),
    );
    head.style.setProperty?.('--ring', SPECIAL_GEM_RINGS[/** @type {keyof typeof SPECIAL_GEM_RINGS} */ (rarity)]);
    const list = el('div', 'refine-gems');
    list.append(...some.map((gem) => gemRow(page, picks, gem)));
    box.append(head, list);
  }
}

/** A press of the tab, kept so the finished window can make it again. @param {RefinePage} page @param {HTMLElement} acts
 *  @param {{ name: string, look: string, words: string, isReady: boolean, run: () => void }} press */
function addPress({ el, state }, acts, { name, look, words, isReady, run }) {
  const button = el('button', look, words);
  button.type = 'button';
  button.disabled = !isReady;
  button.onclick = run;
  keepPress(state, name, button);
  acts.append(button);
}

/** What an opening uses and pays, and its two presses. @param {HTMLElement} box @param {RefinePage} page @param {RefinePicks} picks */
function openPart(box, page, { type }) {
  const { el, provider, rank, held, canPress, isCalm, payLine, open } = page;
  page.goodsRow(box, REFINE_GOODS, t('prof.refine.takes', 'What it takes, beside the Unknown Gem'));
  box.append(
    el('p', 'px-note', payLine),
    el(
      'p',
      'px-note',
      t('prof.refine.odds', 'Your rank does not change the odds, and neither does how well you chip.'),
    ),
  );
  const isRanked = rank >= REFINE_RANK;
  if (!isRanked)
    box.append(
      el(
        'p',
        'px-note prof-short',
        t('prof.refine.rank', 'Opening an Unknown Gem needs Jewelcrafting rank {rank}.', { rank: REFINE_RANK }),
      ),
    );
  const isReady =
    canPress &&
    isRanked &&
    provider.refining.unknownHeld(type) > 0 &&
    REFINE_GOODS.every(({ key, n }) => held(key) >= n);
  const acts = el('div', 'prof-acts');
  if (!isCalm)
    addPress(page, acts, {
      name: 'chip',
      look: 'act primary',
      words: t('prof.refine.chip', 'Chip it open'),
      isReady,
      run: () => open(type, false),
    });
  addPress(page, acts, {
    name: 'crack',
    look: isCalm ? 'act primary' : 'act',
    words: t('prof.refine.crack', 'Crack it open'),
    isReady,
    run: () => open(type, true),
  });
  if (!isCalm)
    acts.append(
      el(
        'span',
        'px-note',
        t('prof.refine.cleanPays', 'Chip it open with no slip and the {n} Arcane Essence comes back.', {
          n: REFINE_ESSENCE,
        }),
      ),
    );
  box.append(acts);
}

/** Three special gems put in, for one Unknown Gem of the type at the top. @param {HTMLElement} box @param {RefinePage} page @param {RefinePicks} picks */
function tradePart(box, page, picks) {
  const { el, provider, rank, canPress, rerender, trade } = page;
  const loose = /** @type {any[]} */ (provider.refining.specialGems());
  picks.trade = picks.trade.filter((record) => loose.some((item) => item.provenance === record));
  const put = picks.trade.map((record) => loose.find((item) => item.provenance === record));
  box.append(
    el('b', 'gem-head', t('prof.refine.trade', 'Three unwanted gems make a new try')),
    el(
      'p',
      'px-note',
      t(
        'prof.refine.trade.how',
        'Put in three special gems that are not set in gear. They make one Unknown Gem of the type picked above: {type}.',
        {
          type: gemTypeWord(picks.type),
        },
      ),
    ),
  );
  const wells = el('div', 'refine-trade');
  for (let at = 0; at < GEMS_FOR_ONE; at++) {
    const item = put[at];
    const gem = item ? specialGemOf(item) : null;
    const well = el(gem ? 'button' : 'span', `refine-well${gem ? ' set' : ''}`);
    if (gem) {
      well.type = 'button';
      well.style.setProperty?.('--ring', SPECIAL_GEM_RINGS[gem.rarity]);
      well.setAttribute(
        'aria-label',
        t('prof.refine.takeOut', 'Take out {power}, {gem}', { power: gemPowerName(gem), gem: gem.name }),
      );
      const picture = pictureOf(page, item, GEM_PICTURE);
      if (picture) well.append(picture);
      well.onclick = () => {
        picks.trade = picks.trade.filter((record) => record !== item.provenance);
        rerender();
      };
    }
    wells.append(well);
  }
  addPress(page, wells, {
    name: 'trade',
    look: 'act',
    words: t('prof.refine.trade.make', 'Make the Unknown Gem'),
    isReady: canPress && rank >= REFINE_RANK && put.length === GEMS_FOR_ONE,
    run: () => trade(put, picks.type),
  });
  box.append(wells);
  if (picks.told) {
    const told = el('p', `socket-told${picks.told.isGood ? '' : ' bad'}`, picks.told.words);
    told.setAttribute('role', 'status');
    box.append(told);
  }
  const offers = loose.filter((item) => !picks.trade.includes(item.provenance));
  const list = el('div', 'refine-offers');
  for (const item of offers) {
    const gem = /** @type {import('../../../net/specialGemLaw.js').SpecialGem} */ (specialGemOf(item));
    const tile = el('button', 'gem-tile');
    tile.type = 'button';
    tile.disabled = put.length >= GEMS_FOR_ONE;
    const picture = pictureOf(page, item, GEM_PICTURE);
    const words = t('prof.refine.putIn', 'Put in {power}, {gem}', { power: gemPowerName(gem), gem: gem.name });
    tile.setAttribute('aria-label', words);
    tile.title = `${gemPowerName(gem)}, ${gem.name}`;
    tile.append(...(picture ? [picture] : []), el('small', null, gemPowerName(gem)));
    tile.onclick = () => {
      Object.assign(picks, { trade: [...picks.trade, item.provenance], told: null });
      rerender();
    };
    list.append(tile);
  }
  box.append(
    offers.length || put.length
      ? list
      : el('p', 'px-note', t('prof.refine.trade.none', 'You carry no special gem that is not set in gear.')),
  );
}

/** Draws the tab. @param {HTMLElement} detail @param {RefinePage} page */
export function drawUnknownTab(detail, page) {
  const picks = refinePicksOf(page.state);
  const box = page.el('div', 'prof-craft');
  detail.append(box);
  typeTiles(box, page, picks);
  gemsPart(box, page, picks);
  openPart(box, page, picks);
  tradePart(box, page, picks);
}
