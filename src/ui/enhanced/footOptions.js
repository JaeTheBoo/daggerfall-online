// @ts-check
// The Options plaque in the two-question door's foot. One plaque stands where the settings pages, Screenshots and
// About stood; a press raises them in a column over it, and a second press lowers them back into it (the motion is
// the sheet's: enhancedStyle.js). The plaques move into the list as they are, so each page opens as it always did.

import { t } from '../../systems/textManager.js';
import { closeFootList, wireFootList } from './footList.js';

/** The custom property that orders the rise: 0 for the plaque nearest Options, one more for each plaque above it. */
export const RISE_ORDER_PROPERTY = '--px-rise';

/**
 * Builds the Options plaque and its list in one box, and moves the plaques into the list in their order, top to
 * bottom. A plaque pressed in the list shuts it before its page opens. A list still open from the last foot is closed.
 * @param {HTMLElement[]} plaques the foot's plaques to hold, each with its own press
 * @param {{ buildWords?: string, doc?: Document }} [options] the build line, shown under the plaques on a phone
 * @returns {HTMLElement} the box: Options, then its list
 */
export function optionsPlaque(plaques, { buildWords = '', doc = document } = {}) {
  closeFootList(false);
  const box = doc.createElement('div');
  box.className = 'px-optionsbox';
  const label = t('menu.foot.options', 'Options');
  const optionsButton = /** @type {HTMLButtonElement} */ (doc.createElement('button'));
  optionsButton.className = 'px-about px-options door-options';
  optionsButton.textContent = label;
  const list = doc.createElement('div');
  list.className = 'px-optionslist';
  list.id = 'px-optionslist';
  list.setAttribute('role', 'group');
  list.setAttribute('aria-label', label);
  const close = wireFootList(optionsButton, list, doc);

  plaques.forEach((plaque, index) => {
    plaque.style.setProperty(RISE_ORDER_PROPERTY, String(plaques.length - 1 - index));
    const openPage = plaque.onclick;
    plaque.onclick = (event) => {
      close(false);
      openPage?.call(plaque, event);
    };
    list.append(plaque);
  });
  if (buildWords) {
    const build = doc.createElement('div');
    build.className = 'px-optionsbuild';
    build.textContent = buildWords;
    list.append(build);
  }
  box.append(optionsButton, list);
  return box;
}
