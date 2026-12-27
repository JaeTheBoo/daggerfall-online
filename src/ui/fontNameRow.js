// @ts-check
// A row that names one of the fonts installed on the player's machine: typed, and shown in its own face as it is typed,
// or picked from the machine's own list where the browser offers one.
//
// The list is the page's own, under the field, and not the browser's popup: a popup is a surface the system draws
// outside the page, and under some Wayland compositors it runs off the screen and takes no wheel.
import { t } from '../systems/textManager.js';
import { element } from './domElement.js';
import { canListFonts, cleanFamily, fontMatches, installedFamilies, wearFont, wordStack } from './textFont.js';

/** The machine's fonts, once it has been asked: once a session, for every row. @type {string[] | null} */
let familiesSeen = null;
/** Whether a pick is being kept: the repaint it causes gives the field its focus back, and that focus must not open
 *  the list again. */
let isKeepingPick = false;
/** Tells the lists of two rows on one page apart. */
let rowsMade = 0;

/** Write a node in the installed font it names. @param {HTMLElement} node @param {string} family */
const wearFamily = (node, family) => wearFont(node, wordStack('system', cleanFamily(family)));

/** The list button's words once the machine has answered: how many fonts, and where to pick. @param {number} n */
const pickBelow = (n) =>
  t('menu.font.pickBelow', '{n, plural, one {# font - pick below} other {# fonts - pick below}}', { n });

/**
 * @param {object} row
 * @param {string} row.name the font named now, or nothing
 * @param {(name: string) => void} row.keep told a new name, on Enter, on a pick or on leaving the field
 */
export function fontNameRow({ name, keep }) {
  const row = element('div', 'look-colours look-fontrow');
  const label = t('menu.font.name', 'Font name');
  row.setAttribute('role', 'group');
  row.setAttribute('aria-label', label);
  row.append(element('span', 'look-colours-label', label));

  const field = element('input', 'look-fontname');
  field.type = 'text';
  field.spellcheck = false;
  field.placeholder = 'Verdana';
  field.value = name;
  field.setAttribute('aria-label', label);
  field.setAttribute('role', 'combobox');
  field.setAttribute('aria-autocomplete', 'list');
  field.setAttribute('aria-expanded', 'false');
  const list = element('div', 'look-fontpick');
  list.id = `look-fontpick-${++rowsMade}`;
  list.setAttribute('role', 'listbox');
  list.setAttribute('aria-label', t('menu.font.installed', 'Installed fonts'));
  list.hidden = true;
  field.setAttribute('aria-controls', list.id);
  // the list scrolls on its own: no window under it takes the wheel
  list.addEventListener('wheel', (e) => e.stopPropagation(), { passive: true });

  let kept = name;
  /** The highlighted font's place among those shown, or -1. */
  let highlighted = -1;
  /** @type {string[]} */
  let shown = [];

  const wearTyped = () => wearFamily(field, field.value);
  const close = () => {
    list.hidden = true;
    field.setAttribute('aria-expanded', 'false');
    highlighted = -1;
  };
  const keepTyped = () => {
    const family = cleanFamily(field.value);
    if (family === kept) return;
    kept = family;
    keep(family);
  };
  const keepPicked = () => {
    isKeepingPick = true;
    try {
      keepTyped();
    } finally {
      isKeepingPick = false;
    }
  };
  const choose = (/** @type {string} */ family) => {
    field.value = family;
    wearTyped();
    close();
    keepPicked();
  };
  const option = (/** @type {string} */ family, /** @type {number} */ i) => {
    const button = element('button', 'look-fontopt', family);
    button.type = 'button';
    button.setAttribute('role', 'option');
    button.setAttribute('aria-selected', String(i === highlighted));
    button.title = family; // a font of symbols cannot spell its own name
    wearFamily(button, family);
    button.onmousedown = (e) => e.preventDefault(); // the field keeps its focus, so its blur never closes the list under the click
    button.onclick = (e) => {
      e.stopPropagation();
      choose(family);
    };
    return button;
  };
  const paint = () => {
    if (!familiesSeen?.length) return close();
    shown = fontMatches(familiesSeen, field.value);
    highlighted = Math.min(highlighted, shown.length - 1);
    const all = familiesSeen.length;
    const count =
      shown.length === all
        ? t('menu.font.count', '{n, plural, one {# font} other {# fonts}}', { n: all })
        : t('menu.font.countOf', '{shown} of {n, plural, one {# font} other {# fonts}}', {
            shown: shown.length,
            n: all,
          });
    list.replaceChildren(element('div', 'look-fontcount', count), ...shown.map(option));
    list.hidden = false;
    field.setAttribute('aria-expanded', 'true');
  };
  const moveHighlight = (/** @type {1 | -1} */ way) => {
    if (list.hidden) paint();
    if (list.hidden || !shown.length) return;
    if (highlighted < 0) highlighted = way > 0 ? 0 : shown.length - 1;
    else highlighted = (highlighted + way + shown.length) % shown.length;
    const options = list.querySelectorAll('.look-fontopt');
    options.forEach((button, i) => button.setAttribute('aria-selected', String(i === highlighted)));
    options[highlighted]?.scrollIntoView?.({ block: 'nearest' });
  };

  field.oninput = () => {
    wearTyped();
    highlighted = -1;
    if (!familiesSeen?.length) return;
    paint();
    list.scrollTop = 0; // a new filter starts at its top
  };
  field.onfocus = () => {
    if (familiesSeen?.length && !isKeepingPick) paint();
  };
  field.onblur = close;
  field.onchange = keepTyped;
  field.onkeydown = (e) => {
    e.stopPropagation();
    if (e.key === 'Escape' && list.hidden) return;
    if (!['ArrowDown', 'ArrowUp', 'Enter', 'Escape'].includes(e.key)) return;
    e.preventDefault();
    if (e.key === 'ArrowDown') moveHighlight(1);
    else if (e.key === 'ArrowUp') moveHighlight(-1);
    else if (e.key === 'Enter' && !list.hidden && shown[highlighted]) choose(shown[highlighted]);
    else {
      close();
      if (e.key === 'Enter') keepPicked();
    }
  };
  field.onkeyup = (e) => e.stopPropagation();
  field.onclick = (e) => {
    e.stopPropagation();
    if (list.hidden && familiesSeen?.length) paint();
  };
  wearTyped();
  row.append(field);

  if (canListFonts()) {
    const words = familiesSeen?.length ? pickBelow(familiesSeen.length) : t('menu.font.list', 'List my fonts');
    const button = element('button', 'look-colour', words);
    button.type = 'button';
    button.onclick = async (e) => {
      e.stopPropagation();
      if (!familiesSeen?.length) familiesSeen = await installedFamilies();
      button.textContent = familiesSeen.length
        ? pickBelow(familiesSeen.length)
        : t('menu.font.noList', 'No font list. Type the name');
      field.focus();
      paint();
    };
    row.append(button);
  }
  row.append(list);
  return row;
}

/** For tests: forget the machine's fonts, or stand some in for them. @param {string[] | null} [families] */
export function _setFamiliesSeenForTests(families = null) {
  familiesSeen = families;
}
