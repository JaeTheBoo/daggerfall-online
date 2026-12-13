// @ts-check
// The More plaque in the front door's foot. A phone's foot is one row - Patch Notes, Settings and More - so the doors
// keep their band between the mark and the foot; More opens a framed list of the foot's other pages and the build line.
// Wider screens hide More and keep every plaque (uiCalmStyle.js). A row presses its plaque, so each page opens as the
// plaque opens it.

import { t } from '../../systems/textManager.js';

/** The classes of the plaques that stay in a phone's foot row; every other plaque folds into More's list. */
export const FOOT_ROW_CLASSES = Object.freeze(['px-patchnotes', 'door-settings']);

/** The class a folded plaque wears: a phone's foot hides it, and its row in More's list stands for it. */
export const FOLDED_CLASS = 'px-folds';

/**
 * The open list's close, or null when none is open. The menu builds one foot at a time, on each repaint.
 * @type {((focusMore: boolean) => void) | null}
 */
let closeOpenList = null;

/** Whether More's list is open: the menu's Escape closes it before anything else on the door. */
export const footMoreOpen = () => closeOpenList !== null;

/** Closes More's list, if one is open, and gives the keyboard back to More. */
export function closeFootMore() {
  closeOpenList?.(true);
}

/**
 * Folds the foot's plaques, all but the FOOT_ROW_CLASSES ones, into a More plaque and its list: one row a folded
 * plaque, in the foot's order, and the build line's words under them. A list still open from the last foot is closed.
 * @param {HTMLElement} foot the front door's foot (enhancedMenu.js appendPxFoot)
 * @param {Document} [doc]
 * @returns {HTMLButtonElement | null} More, or null when every plaque stays in the row
 */
export function foldFootPlaques(foot, doc = document) {
  closeOpenList?.(false);
  const folded = [.../** @type {NodeListOf<HTMLElement>} */ (foot.querySelectorAll('.px-about'))].filter(
    (plaque) => !FOOT_ROW_CLASSES.some((rowClass) => plaque.classList.contains(rowClass)),
  );
  if (!folded.length) return null;
  const label = t('menu.foot.more', 'More');
  const more = /** @type {HTMLButtonElement} */ (doc.createElement('button'));
  more.className = 'px-about px-footmore';
  more.textContent = label;
  const list = doc.createElement('div');
  list.className = 'px-footmorelist';
  list.id = 'px-footmorelist';
  list.setAttribute('role', 'group');
  list.setAttribute('aria-label', label);
  list.hidden = true;
  more.setAttribute('aria-controls', list.id);
  more.setAttribute('aria-expanded', 'false');

  /** @param {Event} event */
  const closeOnPressOutside = (event) => {
    const pressed = /** @type {Node} */ (event.target);
    if (!list.contains(pressed) && !more.contains(pressed)) close(false);
  };
  /** @param {boolean} focusMore */
  function close(focusMore) {
    list.hidden = true;
    more.setAttribute('aria-expanded', 'false');
    doc.removeEventListener('pointerdown', closeOnPressOutside, true);
    if (closeOpenList === close) closeOpenList = null;
    if (focusMore) more.focus();
  }
  function open() {
    list.hidden = false;
    more.setAttribute('aria-expanded', 'true');
    doc.addEventListener('pointerdown', closeOnPressOutside, true);
    closeOpenList = close;
  }
  more.onclick = () => (list.hidden ? open() : close(false));

  for (const plaque of folded) {
    plaque.classList.add(FOLDED_CLASS);
    const row = doc.createElement('button');
    row.className = 'px-footmorerow';
    row.textContent = plaque.textContent.trim();
    row.onclick = () => {
      close(false);
      plaque.click();
    };
    list.append(row);
  }
  const buildLine = foot.querySelector('.px-build');
  if (buildLine) {
    const buildWords = doc.createElement('div');
    buildWords.className = 'px-footmorebuild';
    buildWords.textContent = buildLine.textContent.trim();
    list.append(buildWords);
  }
  foot.append(more, list);
  return more;
}
