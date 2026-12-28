// @ts-check
// The window that shows what was just made, in the middle of the screen: its cards go three across, then down. It stands
// over the page it was opened from, and takes the keys and the presses until it closes. What was made is the player's
// before it opens, so closing it loses nothing. The cards come from ui/professions/madeShow.js.
import { listenWindowKeys } from '../windowStack.js';
import { eventMeans, swallowBrowserKey } from '../input.js';
import { element } from '../domElement.js';
import { t } from '../../systems/textManager.js';

/** The window takes no press for this long after it opens, so the last strike of a small game cannot close it unseen. */
export const MADE_SETTLE_MS = 400;

/** The most cards in a row. */
const CARDS_ACROSS = 3;
/** The window's class by the cards in its widest row. */
const WIDTHS = ['one', 'two', 'three'];

/** The window that stands, or null. @type {{ close: () => void } | null} */
let standing = null;

/** Whether the window stands: the page under it leaves the keys to it. */
export const madeBoxOpen = () => standing !== null;

/** The child of the body that holds `node`, or null. @param {Node | null | undefined} node */
function pageRoot(node) {
  let root = node ?? null;
  while (root?.parentNode && root.parentNode !== document.body) root = root.parentNode;
  return root?.parentNode ? /** @type {HTMLElement} */ (root) : null;
}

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
  standing?.close();
  const openedAt = performance.now();
  const isSettled = () => performance.now() - openedAt >= MADE_SETTLE_MS;
  const under = pageRoot(page);

  const box = element('div', `inv-info made-box ${WIDTHS[Math.min(cards.length, CARDS_ACROSS) - 1]}`);
  box.setAttribute('role', 'dialog');
  box.setAttribute('aria-modal', 'true');
  box.setAttribute('aria-label', title);
  box.setAttribute('data-dom-focus', '');
  const list = element('ul', 'made-cards');
  list.append(...cards);
  const scroll = element('div', 'made-scroll');
  scroll.tabIndex = -1;
  scroll.append(list);
  const doAgain = againButton(again);
  const done = element('button', 'act primary', t('prof.made.close', 'Close'));
  done.type = 'button';
  const buttons = element('div', 'acts');
  buttons.append(...(doAgain ? [doAgain] : []), done);
  const card = element('div', 'card');
  card.append(element('h2', 'made-title', title), scroll, ...notes.map((note) => element('p', 'made-note', note)), buttons);
  box.append(card);

  /** Whether the press under way began beside the card. */
  let isPressBeside = false;
  const wasInert = under?.hasAttribute('inert') ?? true;
  const pageGone = typeof globalThis.MutationObserver === 'function' ? new globalThis.MutationObserver(() => { if (!under?.isConnected) close(); }) : null;

  function close() {
    if (standing !== mine) return;
    standing = null;
    pageGone?.disconnect();
    unlisten();
    box.remove();
    if (!wasInert) under?.removeAttribute('inert');
    again?.button()?.focus({ preventScroll: true });
  }
  const mine = { close };

  /** Tab walks the window's own buttons. @param {boolean} isBack */
  const walkFocus = (isBack) => {
    const open = [doAgain, done].filter((button) => button && !button.disabled);
    const at = open.indexOf(/** @type {HTMLButtonElement} */ (document.activeElement));
    const from = at < 0 && isBack ? 0 : at;
    open.at((from + (isBack ? -1 : 1)) % open.length)?.focus();
  };

  // Every key is the window's while it stands: the page and the game under it hear none.
  const unlisten = listenWindowKeys(null, (event) => {
    event.stopImmediatePropagation();
    if (event.key === 'Tab') {
      event.preventDefault();
      walkFocus(event.shiftKey);
      return;
    }
    swallowBrowserKey(event);
    if (event.key !== 'Escape' && !eventMeans(event, 'Escape')) return;
    event.preventDefault();
    if (isSettled() && !event.repeat) close();
  });

  done.onclick = () => { if (isSettled()) close(); };
  if (doAgain) {
    doAgain.onclick = () => {
      if (!isSettled()) return;
      close();
      again?.run();
    };
  }
  box.addEventListener('pointerdown', (event) => {
    event.stopPropagation();
    isPressBeside = event.target === box;
  });
  box.addEventListener('click', (event) => {
    event.stopPropagation();
    if (event.target === box && isPressBeside && isSettled()) close();
  });
  box.addEventListener('wheel', (event) => event.stopPropagation(), { passive: true });

  standing = mine;
  document.body.append(box);
  if (!wasInert) under?.setAttribute('inert', '');
  if (under) pageGone?.observe(document.body, { childList: true });
  // The cards take the focus, not a button: an Enter still on its way from the small game then does nothing.
  scroll.focus({ preventScroll: true });
}
