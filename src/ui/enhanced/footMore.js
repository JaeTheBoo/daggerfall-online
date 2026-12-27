// @ts-check
// The More plaque in the front door's foot. A phone's foot is one row - Tutorials, Patch Notes and Options - so the
// doors keep their band between the mark and the foot; More opens a framed list of the foot's other pages and the
// build line. Wider screens hide More and keep every plaque (uiCalmStyle.js). A row presses its plaque, so each page
// opens as the plaque opens it.

import { t } from '../../systems/textManager.js';
import { FOOT_LIST_CLASS, closeFootList, wireFootList } from './footList.js';

/** The classes of the plaques that stay in a phone's foot row; every other plaque folds into More's list. */
export const FOOT_ROW_CLASSES = Object.freeze(['px-tuts', 'px-patchnotes', 'px-options']);

/** The class a folded plaque wears: a phone's foot hides it, and its row in More's list stands for it. */
export const FOLDED_CLASS = 'px-folds';

/**
 * Whether a plaque stays out of More's list: a row plaque, or one already in a foot list (the Options plaque's).
 * @param {HTMLElement} plaque
 */
const staysOutOfMore = (plaque) =>
  FOOT_ROW_CLASSES.some((rowClass) => plaque.classList.contains(rowClass)) ||
  Boolean(/** @type {HTMLElement | null} */ (plaque.parentNode)?.classList?.contains(FOOT_LIST_CLASS));

/**
 * Folds the foot's plaques, all but the row's and those already in a list, into a More plaque and its list: one row a
 * folded plaque, in the foot's order, and the build line's words under them. A list still open from the last foot is
 * closed.
 * @param {HTMLElement} foot the front door's foot (enhancedMenu.js appendPxFoot)
 * @param {Document} [doc]
 * @returns {HTMLButtonElement | null} More, or null when every plaque stays in the row
 */
export function foldFootPlaques(foot, doc = document) {
  closeFootList(false);
  const folded = [.../** @type {NodeListOf<HTMLElement>} */ (foot.querySelectorAll('.px-about'))].filter(
    (plaque) => !staysOutOfMore(plaque),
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
  const close = wireFootList(more, list, doc);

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
