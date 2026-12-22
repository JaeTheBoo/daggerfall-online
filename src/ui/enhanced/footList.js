// @ts-check
// A plaque in the front door's foot that opens a list over the doors: More on a phone (footMore.js) and Options on the
// two-question door (footOptions.js). One list is open at a time, so the menu's Escape has one list to shut.

/** The class every foot list wears. A plaque in one already stands behind a plaque, so a phone's row never folds it. */
export const FOOT_LIST_CLASS = 'px-footlist';

/**
 * The open list's close, or null when none is open. The menu builds one foot at a time, on each repaint.
 * @type {((focusPlaque: boolean) => void) | null}
 */
let closeOpenList = null;

/** Whether a foot list is open: the menu's Escape shuts it before anything else on the door. */
export const footListOpen = () => closeOpenList !== null;

/**
 * Shuts the open foot list, if there is one.
 * @param {boolean} [focusPlaque] give the keyboard back to the list's plaque, as Escape does
 */
export function closeFootList(focusPlaque = true) {
  closeOpenList?.(focusPlaque);
}

/**
 * Makes a plaque open and shut a list. The list starts shut, the plaque tells a screen reader which list it opens and
 * whether it is open, and while it is open a press outside the plaque and the list shuts it.
 * @param {HTMLButtonElement} plaque
 * @param {HTMLElement} list it must have an id
 * @param {Document} doc
 * @returns {(focusPlaque: boolean) => void} the list's close
 */
export function wireFootList(plaque, list, doc) {
  list.classList.add(FOOT_LIST_CLASS);
  list.hidden = true;
  plaque.setAttribute('aria-controls', list.id);
  plaque.setAttribute('aria-expanded', 'false');

  /** @param {Event} event */
  const closeOnPressOutside = (event) => {
    const pressed = /** @type {Node} */ (event.target);
    if (!list.contains(pressed) && !plaque.contains(pressed)) close(false);
  };
  /** @param {boolean} focusPlaque */
  function close(focusPlaque) {
    list.hidden = true;
    plaque.setAttribute('aria-expanded', 'false');
    doc.removeEventListener('pointerdown', closeOnPressOutside, true);
    if (closeOpenList === close) closeOpenList = null;
    if (focusPlaque) plaque.focus();
  }
  function open() {
    closeOpenList?.(false);
    list.hidden = false;
    plaque.setAttribute('aria-expanded', 'true');
    doc.addEventListener('pointerdown', closeOnPressOutside, true);
    closeOpenList = close;
  }
  plaque.onclick = () => (list.hidden ? open() : close(false));
  return close;
}
