// @ts-check
// A window of the stations' pages, in the middle of the screen over the page it was opened from. It takes the keys and the
// presses until it closes, and holds the page still. One stands at a time: the finished pieces (ui/professions/madeBox.js),
// a socket's gem, or a Wild gem's three affixes (ui/professions/gemCraft/).
import { listenWindowKeys } from '../windowStack.js';
import { eventMeans, swallowBrowserKey } from '../input.js';
import { element } from '../domElement.js';

/** The window takes no press for this long after it opens, so the last strike of a small game cannot press it unseen. */
export const SETTLE_MS = 400;

/** The window that stands, or null. @type {{ close: () => void } | null} */
let standing = null;

/** Whether a window stands: the page under it leaves the keys to it. */
export const stationWindowOpen = () => standing !== null;

/** The child of the body that holds `node`, or null. @param {Node | null | undefined} node */
function pageRoot(node) {
  let root = node ?? null;
  while (root?.parentNode && root.parentNode !== document.body) root = root.parentNode;
  return root?.parentNode ? /** @type {HTMLElement} */ (root) : null;
}

/**
 * Opens a window over `page`, in place of one that stands.
 * @param {object} setup
 * @param {string} setup.title @param {HTMLElement} setup.body what scrolls between the title and the buttons
 * @param {string} [setup.shape] a class for the window's width
 * @param {string[]} [setup.notes] the lines under the body
 * @param {HTMLButtonElement[]} [setup.buttons]
 * @param {() => HTMLButtonElement[]} setup.stops the buttons that Tab walks, in their order
 * @param {Element | null} setup.page what it stands over; the window closes when that goes
 * @param {boolean} [setup.canLeave] whether Escape and a press beside the card close it
 * @param {() => void} [setup.onClosed] told once, however it closed
 * @returns {{ close: () => void, isSettled: () => boolean }}
 */
export function openStationWindow({
  title,
  body,
  shape = '',
  notes = [],
  buttons = [],
  stops,
  page,
  canLeave = true,
  onClosed,
}) {
  standing?.close();
  const openedAt = performance.now();
  const isSettled = () => performance.now() - openedAt >= SETTLE_MS;
  const under = pageRoot(page);

  const box = element('div', `inv-info made-box${shape ? ` ${shape}` : ''}`);
  box.setAttribute('role', 'dialog');
  box.setAttribute('aria-modal', 'true');
  box.setAttribute('aria-label', title);
  box.setAttribute('data-dom-focus', '');
  const scroll = element('div', 'made-scroll');
  scroll.tabIndex = -1;
  scroll.append(body);
  const card = element('div', 'card');
  card.append(element('h2', 'made-title', title), scroll, ...notes.map((note) => element('p', 'made-note', note)));
  if (buttons.length) {
    const row = element('div', 'acts');
    row.append(...buttons);
    card.append(row);
  }
  box.append(card);

  /** Whether the press under way began beside the card. */
  let isPressBeside = false;
  const wasInert = under?.hasAttribute('inert') ?? true;
  const pageGone =
    typeof globalThis.MutationObserver === 'function'
      ? new globalThis.MutationObserver(() => {
          if (!under?.isConnected) close();
        })
      : null;

  function close() {
    if (standing !== mine) return;
    standing = null;
    pageGone?.disconnect();
    unlisten();
    box.remove();
    if (!wasInert) under?.removeAttribute('inert');
    onClosed?.();
  }
  const mine = { close };

  /** Tab walks the window's own buttons. @param {boolean} isBack */
  const walkFocus = (isBack) => {
    const open = stops().filter((button) => !button.disabled);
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
    if (canLeave && isSettled() && !event.repeat) close();
  });

  box.addEventListener('pointerdown', (event) => {
    event.stopPropagation();
    isPressBeside = event.target === box;
  });
  box.addEventListener('click', (event) => {
    event.stopPropagation();
    if (canLeave && event.target === box && isPressBeside && isSettled()) close();
  });
  box.addEventListener('wheel', (event) => event.stopPropagation(), { passive: true });

  standing = mine;
  document.body.append(box);
  if (!wasInert) under?.setAttribute('inert', '');
  if (under) pageGone?.observe(document.body, { childList: true });
  // The body takes the focus, not a button: an Enter still on its way from the small game then does nothing.
  scroll.focus({ preventScroll: true });
  return { close, isSettled };
}
