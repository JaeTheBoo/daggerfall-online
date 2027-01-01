// @ts-check
// The window that shows what was just made, in the middle of the screen: its cards go three across, then down. What was
// made is the player's before it opens, so closing it loses nothing. The cards come from ui/professions/madeShow.js.
import { element } from '../domElement.js';
import { t } from '../../systems/textManager.js';
import { openStationWindow } from './stationWindow.js';

/** The most cards in a row. */
const CARDS_ACROSS = 3;
/** The window's class by the cards in its widest row. */
const WIDTHS = ['one', 'two', 'three'];

/** The button that makes the same again, or null where the page no longer offers the press. @param {import('./stationPresses.js').PressAgain | null} again */
function againButton(again) {
  if (!again) return null;
  const words = again.words();
  if (!words) return null;
  const button = element('button', 'act', t('prof.made.again', '{press} again', { press: words }));
  button.type = 'button';
  button.disabled = !again.canRun();
  return button;
}

/**
 * Opens the window over `page`, in place of one that stands.
 * @param {object} made
 * @param {string} made.title @param {HTMLElement[]} made.cards
 * @param {string[]} made.notes the lines under the cards
 * @param {import('./stationPresses.js').PressAgain | null} made.again
 * @param {Element | null} made.page what it stands over: held still until it closes, and it closes when that goes
 */
export function openMadeBox({ title, cards, notes, again, page }) {
  const list = element('ul', 'made-cards');
  list.append(...cards);
  const doAgain = againButton(again);
  const done = element('button', 'act primary', t('prof.made.close', 'Close'));
  done.type = 'button';
  const buttons = [...(doAgain ? [doAgain] : []), done];
  const { close, isSettled } = openStationWindow({
    title,
    body: list,
    shape: WIDTHS[Math.min(cards.length, CARDS_ACROSS) - 1],
    notes,
    buttons,
    stops: () => buttons,
    page,
    onClosed: () => again?.button()?.focus({ preventScroll: true }),
  });
  done.onclick = () => {
    if (isSettled()) close();
  };
  if (doAgain) {
    doAgain.onclick = () => {
      if (!isSettled()) return;
      close();
      again?.run();
    };
  }
}
