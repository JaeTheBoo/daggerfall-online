// @ts-check
// The two panes of a Broker-shaped window (the Broker, the Reforge, the Wyrd's shop, the Wardrobe): its rows, and the
// card of the row picked. A press on a row far down the list shows its card and leaves the rows where they were. On a
// wide screen the card stands beside the rows, or in a box of its own beside the window, and scrolls alone; on a phone
// it opens under the row picked.
import { repaintKeepingScroll } from './domRepaint.js';
import { CARD_APART_SCREEN } from './enhanced/enhancedPlusStyle.js';

/**
 * @typedef {object} BrokerPanes
 * @property {HTMLElement} side takes the card
 * @property {(draw: () => void) => void} repaint runs a redraw of the rows and the card
 * @property {(rowsShown: unknown, cardShown: unknown, isCardApart?: boolean) => void} shows called inside a redraw, names
 *   what the panes show now: one that shows another thing starts at its top, and a card apart stands in the box
 */

/** The width at which the Broker's sheet lays the window as one column (ui/enhanced/enhancedPlusStyle.js BROKER_CSS). */
const ONE_COLUMN = '(max-width: 720px)';
/** The shell's class while a card stands in the box: the sheet then lays the two side by side. Without it the window
 *  stands alone in the middle of the screen. */
const CARD_APART_CLASS = 'card-apart';

/**
 * Builds the box that stands beside a window and holds its card. It wears the window's own class, so it has the same
 * frame, the same presses, and a tap on it is a tap inside.
 * @param {HTMLElement} shell the window's shell, which takes the box after the window
 * @returns {HTMLElement}
 */
function createCardBox(shell) {
  const box = document.createElement('aside');
  box.className = 'broker-win broker-apart';
  shell.append(box);
  return box;
}

/** Whether the focused control takes its focus back after a redraw: one with a `data-focus` key, as every row has. Any
 *  other press may read another word by then ("Salvage" becomes "Break it"), and its old word is another row's. */
const isFocusKept = () => Boolean(globalThis.document?.activeElement?.getAttribute?.('data-focus'));

/**
 * Builds the card's pane for a window's rows, and redraws the two without moving the view.
 * @param {HTMLElement} body the window's body, which takes both panes
 * @param {HTMLElement} list the rows' pane; the row picked carries the class `on`
 * @param {HTMLElement | null} [shell] the window's shell, when a card of this window may stand in a box beside it
 * @returns {BrokerPanes}
 */
export function createBrokerPanes(body, list, shell = null) {
  const side = document.createElement('div');
  side.className = 'broker-side';
  body.append(list, side);
  const cardBox = shell ? createCardBox(shell) : null;
  const oneColumn = globalThis.matchMedia?.(ONE_COLUMN) ?? null;
  const apartScreen = globalThis.matchMedia?.(CARD_APART_SCREEN) ?? null;
  /** @type {{ rows: unknown, card: unknown }} */
  let shown = { rows: undefined, card: undefined };
  let keysGiven = 0;
  let isApart = false;
  /** The element the card's pane stands in now. */
  let sideHome = body;

  const rowsNow = () => /** @type {HTMLElement[]} */ ([...list.children].filter((child) => child !== side));
  const isPicked = (/** @type {HTMLElement} */ row) => Boolean(row.classList?.contains?.('on'));

  /** Puts a pane at its top, under a new key so that the redraw does not put its old offset back. */
  const startOver = (/** @type {HTMLElement} */ pane) => {
    keysGiven += 1;
    pane.setAttribute('data-scroll-key', String(keysGiven));
    pane.scrollTop = 0;
  };

  /** Keys the rows the keys can reach, for the focus: the card opened among them changes a row's place in the list. */
  const keyRows = () => {
    rowsNow().forEach((row, index) => {
      if (row.getAttribute('tabindex') === '0' && !row.getAttribute('data-focus'))
        row.setAttribute('data-focus', `row-${index}`);
    });
  };

  /** Stands the card's pane where the layout shows it. It is moved only when it must be: a moved pane loses its scroll. */
  const placeSide = () => {
    const isCardDrawn = side.children.length > 0;
    const isInBox = Boolean(cardBox && isApart && isCardDrawn && apartScreen?.matches);
    shell?.classList.toggle(CARD_APART_CLASS, isInBox);
    const pickedRow = oneColumn?.matches && isCardDrawn ? rowsNow().find(isPicked) : undefined;
    if (pickedRow) {
      side.setAttribute('role', 'listitem');
      pickedRow.after(side);
      sideHome = list;
      return;
    }
    const home = cardBox && isInBox ? cardBox : body;
    if (home === sideHome) return;
    side.removeAttribute('role');
    home.append(side);
    sideHome = home;
  };
  /** A phone turned on its side, or a window made smaller, changes the layout with no redraw to follow it. */
  const onLayout = () => {
    if (body.isConnected) return placeSide();
    for (const screen of [oneColumn, apartScreen]) screen?.removeEventListener?.('change', onLayout);
  };
  for (const screen of [oneColumn, apartScreen]) screen?.addEventListener?.('change', onLayout);

  return {
    side,
    repaint(draw) {
      const rowsShownBefore = shown.rows;
      const topsBefore = oneColumn?.matches ? rowsNow().map((row) => row.offsetTop) : [];
      repaintKeepingScroll(
        shell ?? body,
        () => {
          draw();
          keyRows();
          placeSide();
          cardBox?.setAttribute('aria-label', side.querySelector('h3')?.textContent ?? '');
        },
        { focus: isFocusKept() },
      );
      // the last card, closed above the row now picked, pulls that row up: the scroll follows it
      const rows = rowsNow();
      if (shown.rows !== rowsShownBefore || rows.length !== topsBefore.length) return;
      const pickedAt = rows.findIndex(isPicked);
      if (pickedAt >= 0) list.scrollTop += rows[pickedAt].offsetTop - topsBefore[pickedAt];
    },
    shows(rowsShown, cardShown, isCardApart = false) {
      isApart = isCardApart;
      const isOtherList = rowsShown !== shown.rows;
      if (isOtherList) startOver(list);
      if (isOtherList || cardShown !== shown.card) startOver(side);
      shown = { rows: rowsShown, card: cardShown };
    },
  };
}
