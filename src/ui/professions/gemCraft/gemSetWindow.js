// @ts-check
// The two windows that set a special gem from the jeweler's bench: the gems of the pack that the piece on the bench can
// take, and the question before one is set, because it never comes out again.
import { specialGemOf } from '../../../net/specialGemLaw.js';
import {
  gemPowerName,
  gemPowerSentence,
  gemSetAskLines,
  specialGemLines,
} from '../../../systems/specialGems/specialGemWords.js';
import { t } from '../../../systems/textManager.js';
import { element } from '../../domElement.js';
import { pictureNode } from '../../menu/menuGlyphs.js';
import { SPECIAL_GEM_RINGS } from '../../socketWells.js';
import { openStationWindow } from '../stationWindow.js';

/** The sides of a gem's picture in the list and in the question, in the page's pixels. */
const LIST_PICTURE = 34;
const ASK_PICTURE = 92;

/** What the windows need: the piece by name, the gems of the pack it takes, the pages' host for the pictures, what the
 *  windows stand over, and the press that sets one.
 *  @typedef {{ name: string, gems: readonly any[], provider: any, page: Element | null, setGem: (gem: any) => void }} GemSetSetup */

const lawGem = (/** @type {any} */ item) =>
  /** @type {import('../../../net/specialGemLaw.js').SpecialGem} */ (specialGemOf(item));

/** A gem's picture that draws itself again when it lands late. @param {any} provider @param {any} gem @param {number} side */
function gemPictureBox(provider, gem, side) {
  const box = element('span', 'gem-set-picture');
  const paint = () => {
    const picture = pictureNode(provider.itemPicture?.(gem, paint, side) ?? null, element, 'gem-piece-picture');
    box.replaceChildren(...(picture ? [picture] : []));
  };
  paint();
  return box;
}

const button = (/** @type {string} */ look, /** @type {string} */ words) => {
  const made = /** @type {HTMLButtonElement} */ (element('button', look, words));
  made.type = 'button';
  return made;
};

/** Asks before a gem is set. @param {GemSetSetup} setup @param {any} gem */
function askGem({ name, provider, page, setGem }, gem) {
  const body = element('div', 'gem-set-ask');
  body.append(
    gemPictureBox(provider, gem, ASK_PICTURE),
    element('b', '', lawGem(gem).name),
    ...[...specialGemLines(gem).slice(0, 2), ...gemSetAskLines(name, lawGem(gem))].map((line) =>
      element('p', '', line),
    ),
  );
  const later = button('act', t('prof.gemSet.later', 'Not now'));
  const now = button('act primary', t('prof.gemSet.now', 'Set it for good'));
  const shown = openStationWindow({
    title: t('prof.gemSet.ask', 'Set a special gem'),
    body,
    shape: 'one',
    buttons: [later, now],
    stops: () => [later, now],
    page,
  });
  later.onclick = () => shown.close();
  now.onclick = () => {
    if (!shown.isSettled()) return;
    shown.close();
    setGem(gem);
  };
}

/** Opens the list of the gems a piece can take. @param {GemSetSetup} setup */
export function openGemSet(setup) {
  const { name, gems, provider, page } = setup;
  const list = element('div', 'refine-gems');
  const rows = gems.map((item) => {
    const gem = lawGem(item);
    const row = button('refine-gem', '');
    row.style.setProperty?.('--ring', SPECIAL_GEM_RINGS[gem.rarity]);
    const words = element('span', 'refine-name');
    words.append(element('b', '', gemPowerName(gem)), element('small', '', gem.name));
    row.append(
      gemPictureBox(provider, item, LIST_PICTURE),
      words,
      element('span', 'refine-does', gemPowerSentence(gem)),
    );
    row.onclick = () => {
      if (shown.isSettled()) askGem(setup, item);
    };
    return row;
  });
  list.append(...rows);
  const shown = openStationWindow({
    title: t('prof.gemSet.pick', 'Set a special gem in {name}', { name }),
    body: list,
    shape: 'gem-picker',
    stops: () => rows,
    page,
  });
}
