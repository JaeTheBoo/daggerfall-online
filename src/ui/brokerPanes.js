// @ts-check
// The two panes of a Broker-shaped window (the Broker, the Reforge, the Wyrd's shop, the Wardrobe): its rows, and the
// card of the row picked. A press on a row far down the list shows its card and leaves the rows where they were. On a
// wide screen the card stands beside the rows and scrolls alone; on a phone it opens under the row picked.
import { repaintKeepingScroll } from './domRepaint.js';

/** The width at which the Broker's sheet lays the window as one column (ui/enhanced/enhancedPlusStyle.js BROKER_CSS). */
const ONE_COLUMN = '(max-width: 720px)';

/** Whether the focused control takes its focus back after a redraw: one with a `data-focus` key, as every row has. Any
 *  other press may read another word by then ("Salvage" becomes "Break it"), and its old word is another row's. */
const isFocusKept = () => Boolean(globalThis.document?.activeElement?.getAttribute?.('data-focus'));

/**
 * Builds the card's pane beside a window's rows, and redraws the two without moving the view.
 * @param {HTMLElement} body the window's body, which takes both panes
 * @param {HTMLElement} list the rows' pane; the row picked carries the class `on`
 * @returns {{ side: HTMLElement, repaint: (draw: () => void) => void, shows: (rowsShown: unknown, cardShown: unknown) => void }}
 *   `side` takes the card; `repaint` runs a redraw; `shows`, called inside it, names what the panes show now - a pane
 *   that shows something else starts at its top.
 */
export function createBrokerPanes(body, list) {
  const side = document.createElement('div');
  side.className = 'broker-side';
  body.append(list, side);
  const oneColumn = globalThis.matchMedia?.(ONE_COLUMN) ?? null;
  /** @type {{ rows: unknown, card: unknown }} */
  let shown = { rows: undefined, card: undefined };
  let keysGiven = 0;
  let isSideInRows = false;

  const rowsNow = () => /** @type {HTMLElement[]} */ ([...list.children].filter((child) => child !== side));
  const isPicked = (/** @type {HTMLElement} */ row) => Boolean(row.classList?.contains?.('on'));

  /** Puts a pane at its top, under a new key so that the redraw does not put its old offset back. */
  const startOver = (/** @type {HTMLElement} */ pane) => {
    keysGiven += 1;
    pane.setAttribute('data-scroll-key', String(keysGiven));
    pane.scrollTop = 0;
  };

  /** Keys the rows that can be pressed, for the focus: the card opened among them changes a row's place in the list. */
  const keyRows = () => {
    rowsNow().forEach((row, index) => {
      if (row.getAttribute('role') === 'button' && !row.getAttribute('data-focus'))
        row.setAttribute('data-focus', `row-${index}`);
    });
  };

  /** Stands the card's pane where the layout shows it. It is moved only when it must be: a moved pane loses its scroll. */
  const placeSide = () => {
    const pickedRow = oneColumn?.matches && side.children.length ? rowsNow().find(isPicked) : undefined;
    if (pickedRow) {
      side.setAttribute('role', 'listitem');
      pickedRow.after(side);
    } else if (isSideInRows) {
      side.removeAttribute('role');
      body.append(side);
    }
    isSideInRows = Boolean(pickedRow);
  };
  /** A phone turned on its side changes the layout with no redraw to follow it. */
  const onLayout = () => {
    if (body.isConnected) placeSide();
    else oneColumn?.removeEventListener?.('change', onLayout);
  };
  oneColumn?.addEventListener?.('change', onLayout);

  return {
    side,
    repaint(draw) {
      const rowsShownBefore = shown.rows;
      const topsBefore = oneColumn?.matches ? rowsNow().map((row) => row.offsetTop) : [];
      repaintKeepingScroll(
        body,
        () => {
          draw();
          keyRows();
          placeSide();
        },
        { focus: isFocusKept() },
      );
      // the last card, closed above the row now picked, pulls that row up: the scroll follows it
      const rows = rowsNow();
      if (shown.rows !== rowsShownBefore || rows.length !== topsBefore.length) return;
      const pickedAt = rows.findIndex(isPicked);
      if (pickedAt >= 0) list.scrollTop += rows[pickedAt].offsetTop - topsBefore[pickedAt];
    },
    shows(rowsShown, cardShown) {
      const isOtherList = rowsShown !== shown.rows;
      if (isOtherList) startOver(list);
      if (isOtherList || cardShown !== shown.card) startOver(side);
      shown = { rows: rowsShown, card: cardShown };
    },
  };
}
