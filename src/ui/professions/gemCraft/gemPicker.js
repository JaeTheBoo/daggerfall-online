// @ts-check
// The window that chooses a socket's gem: a row for each kind of gem, a column for each grade, and how many the crafter
// can still set on each tile. A press sets the gem and closes the window.
import { gemPlaces } from '../../../net/recipeLaw.js';
import { GEM_GRADES } from '../../../systems/loot/gemGrades.js';
import { t } from '../../../systems/textManager.js';
import { noteFirstUse } from '../../../systems/tutorials.js';
import { element } from '../../domElement.js';
import { pictureNode } from '../../menu/menuGlyphs.js';
import { openStationWindow } from '../stationWindow.js';
import { gemGradeWord, gemThemeWord } from './gemCraftWords.js';
import { GEM_TABLE, gemKeyOf, gemPicksOf, gemsLeft, placeGem } from './gemPicks.js';

/** The names of the three places, in their order: the top one, the left one and the right one. */
const PLACE_WORDS = Object.freeze([
  () => t('prof.gem.place.first', 'First gem'),
  () => t('prof.gem.place.second', 'Second gem'),
  () => t('prof.gem.place.third', 'Third gem'),
]);
/** @param {number} place */
export const placeWord = (place) => PLACE_WORDS[place]();

/** @typedef {object} PickerSetup
 * @property {any} state the station's page state @property {any} recipe @property {number} place
 * @property {(key: string) => number} held how many of a gem the station may use
 * @property {number} rank the crafter's, which opens a tool's places
 * @property {any} provider the pages' host: a gem's `name` and `picture`
 * @property {Element | null} page what the window stands over @property {() => void} rerender draws the page again
 */

/** One gem's tile. @param {string} key @param {PickerSetup} setup @param {(key: string) => void} pick */
function gemTile(key, { state, recipe, place, held, provider, rank }, pick) {
  const left = gemsLeft(state, recipe, place, key, held, rank);
  const isSet = gemPicksOf(state).places[place] === key;
  const tile = element('button', `gem-tile${isSet ? ' on' : ''}`);
  tile.type = 'button';
  tile.disabled = left === 0;
  tile.setAttribute('aria-pressed', String(isSet));
  tile.setAttribute('aria-label', t('prof.gem.pick.tile', '{gem}, {n} left', { gem: provider.name(key), n: left }));
  const paint = () => {
    const picture = pictureNode(provider.picture?.(key, paint) ?? null, element, 'gem-tile-picture');
    tile.replaceChildren(...(picture ? [picture] : []), element('span', '', String(left)));
  };
  paint();
  tile.onclick = () => pick(key);
  return tile;
}

/** Opens the window over the station's page. @param {PickerSetup} setup */
export function openGemPicker(setup) {
  noteFirstUse('gem-crafting');
  const { state, recipe, place, page, rank, rerender } = setup;
  const grid = element('div', 'gem-grid');
  /** @type {HTMLButtonElement[]} */
  const tiles = [];
  /** @param {string | null} key */
  const pick = (key) => {
    placeGem(state, place, key);
    picker.close();
    rerender();
  };
  grid.append(element('span'), ...GEM_GRADES.map((grade) => element('span', 'gem-grade', gemGradeWord(grade))));
  for (const { kind, keys } of GEM_TABLE) {
    const head = element('span', 'gem-kind', setup.provider.name(gemKeyOf(kind, 'plain')));
    head.append(element('small', '', gemThemeWord(kind, recipe)));
    const row = keys.map((key) => gemTile(key, setup, pick));
    tiles.push(...row);
    grid.append(head, ...row);
  }
  const empty = element('button', 'act', t('prof.gem.pick.none', 'Leave it empty'));
  empty.type = 'button';
  empty.onclick = () => pick(null);
  const cancel = element('button', 'act', t('prof.made.close', 'Close'));
  cancel.type = 'button';
  const buttons = [...(gemPicksOf(state).places[place] ? [empty] : []), cancel];
  const picker = openStationWindow({
    title: t('prof.gem.pick.title', '{place} of {places}', {
      place: placeWord(place),
      places: gemPlaces(recipe, rank),
    }),
    body: grid,
    shape: 'gem-picker',
    notes: [
      t(
        'prof.gem.pick.note',
        'The kind of gem decides what the affix does. Its grade decides how strong the affix can be.',
      ),
    ],
    buttons,
    stops: () => [...tiles, ...buttons],
    page,
  });
  cancel.onclick = picker.close;
}
