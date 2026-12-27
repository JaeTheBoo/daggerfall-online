// @ts-check
// The row that names an installed font (src/ui/fontNameRow.js): its list is the page's own, under the field, and never the
// browser's popup, which some Wayland compositors run off the screen with no way to scroll it.
import { byClass } from '../../chargenDom.mjs';
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { _setFamiliesSeenForTests, fontNameRow } from '../../../src/ui/fontNameRow.js';
import { fontMatches } from '../../../src/ui/textFont.js';

const css = readFileSync(new URL('../../../src/ui/enhanced/enhancedPlusStyle.js', import.meta.url), 'utf8');
const page = /** @type {any} */ (globalThis);

afterEach(() => {
  page.document.body.replaceChildren();
  delete page.queryLocalFonts;
  _setFamiliesSeenForTests(null);
});

/** The row on the page, with the names it was told to keep. @param {string} [name] */
function openRow(name = '') {
  /** @type {string[]} */
  const kept = [];
  /** @type {any} */
  const row = fontNameRow({ name, keep: (family) => kept.push(family) });
  page.document.body.append(row);
  const [field] = byClass(row, 'look-fontname');
  const [list] = byClass(row, 'look-fontpick');
  const names = () => byClass(list, 'look-fontopt').map((/** @type {any} */ option) => option.textContent);
  const type = (/** @type {string} */ words) => {
    field.value = words;
    field.oninput();
  };
  /** Press a key in the field; answers whether the page kept it from the browser. */
  const press = (/** @type {string} */ key) => {
    let isKept = false;
    field.onkeydown({ key, stopPropagation() {}, preventDefault: () => (isKept = true) });
    return isKept;
  };
  return { row, field, list, kept, names, type, press };
}

test('FONT-PICK the filter: nothing typed (or the name worn) shows every font; a typed piece shows the names holding it, those beginning with it first, case aside (mutants: the order, the case, the worn name)', () => {
  const fams = ['Arial', 'Bitstream Vera Sans', 'DejaVu Sans', 'DejaVu Serif', 'Noto Sans', 'Sans Forgetica'];
  assert.deepEqual(fontMatches(fams, ''), fams);
  assert.deepEqual(fontMatches(fams, '   '), fams);
  assert.deepEqual(fontMatches(fams, 'DejaVu Sans'), fams, 'the field opens on the name worn: the whole list');
  assert.deepEqual(fontMatches(fams, 'sans'), ['Sans Forgetica', 'Bitstream Vera Sans', 'DejaVu Sans', 'Noto Sans'], 'beginning with it first, then holding it');
  assert.deepEqual(fontMatches(fams, 'DEJA'), ['DejaVu Sans', 'DejaVu Serif']);
  assert.deepEqual(fontMatches(fams, 'zzz'), []);
  const many = Array.from({ length: 376 }, (_, i) => `Font ${String(i).padStart(3, '0')}`);
  assert.equal(fontMatches(many, '').length, 376, 'every one of a long list');
});

test('FONT-PICK the list: under the field, filtered as the player types, each name in its own face', () => {
  _setFamiliesSeenForTests(['Arial', 'DejaVu Sans', 'DejaVu Serif']);
  const { row, field, list, names, type } = openRow('Arial');
  assert.equal(list.hidden, true, 'shut until the field is used');
  assert.ok(!field.hasAttribute('list'), 'no browser popup');
  assert.equal(list.getAttribute('role'), 'listbox');
  field.onfocus();
  assert.deepEqual([list.hidden, names()], [false, ['Arial', 'DejaVu Sans', 'DejaVu Serif']], 'the name worn shows them all');
  list.scrollTop = 40;
  type('deja');
  assert.deepEqual([names(), list.scrollTop], [['DejaVu Sans', 'DejaVu Serif'], 0], 'a new filter starts at its top');
  assert.deepEqual(byClass(list, 'look-fontopt').map((/** @type {any} */ option) => [option.style['font-family'].split(',')[0], option.title]), [["'DejaVu Sans'", 'DejaVu Sans'], ["'DejaVu Serif'", 'DejaVu Serif']]);
  assert.equal(byClass(list, 'look-fontcount')[0].textContent, '2 of 3 fonts');
  assert.match(field.style['font-family'], /^'deja',/, 'what is typed is shown in itself');
  let isWheelKept = false;
  list.dispatch('wheel', { stopPropagation: () => (isWheelKept = true) });
  assert.ok(isWheelKept, 'the wheel never reaches a window under the list');
  field.onblur();
  assert.equal(list.hidden, true);
  assert.equal(row.children.at(-1), list);
});

test('FONT-PICK a click picks without the field losing its focus, and the repaint a pick causes does not open the list again', () => {
  _setFamiliesSeenForTests(['Arial', 'Verdana']);
  const { field, list, kept, type } = openRow();
  type('ver');
  const [option] = byClass(list, 'look-fontopt');
  let isHeld = false;
  option.onmousedown({ preventDefault: () => (isHeld = true) });
  assert.ok(isHeld, 'its press leaves the focus in the field');
  option.click();
  assert.deepEqual([field.value, kept, list.hidden], ['Verdana', ['Verdana'], true]);
  // the screen draws the row again as the name is kept, and gives the new field the focus the old one had
  /** @type {any} */
  let redrawn = null;
  const again = fontNameRow({ name: '', keep: () => ((redrawn = openRow('Arial')), redrawn.field.onfocus()) });
  /** @type {any} */
  const [againField] = byClass(again, 'look-fontname');
  againField.value = 'Arial';
  againField.onkeydown({ key: 'Enter', stopPropagation() {}, preventDefault() {} });
  assert.equal(redrawn.list.hidden, true);
  redrawn.field.onfocus();
  assert.equal(redrawn.list.hidden, false, 'a later focus opens it');
});

test('FONT-PICK the keys: arrows move and keep the marked name in view, Enter picks it or keeps what is typed, Escape shuts the list', () => {
  _setFamiliesSeenForTests(['Arial', 'Courier', 'Verdana']);
  const { field, list, kept, type, press } = openRow();
  const marked = () => byClass(list, 'look-fontopt').filter((/** @type {any} */ option) => option.attrs['aria-selected'] === 'true').map((/** @type {any} */ option) => option.textContent);
  field.onfocus();
  /** @type {string[]} */
  const inView = [];
  for (const option of byClass(list, 'look-fontopt')) option.scrollIntoView = () => inView.push(option.textContent);
  press('ArrowDown');
  press('ArrowDown');
  assert.deepEqual([marked(), inView], [['Courier'], ['Arial', 'Courier']]);
  press('ArrowUp');
  press('ArrowUp');
  assert.deepEqual(marked(), ['Verdana'], 'past the top is the bottom');
  assert.ok(press('Enter'));
  assert.deepEqual([field.value, kept, list.hidden], ['Verdana', ['Verdana'], true]);
  field.onclick({ stopPropagation() {} });
  assert.ok(press('Escape'), 'the list\'s Escape is not the window\'s');
  assert.equal(list.hidden, true);
  assert.equal(press('Escape'), false, 'the next one is');
  type('  Not  Installed ');
  press('Enter');
  assert.deepEqual(kept, ['Verdana', 'Not Installed'], 'a name that is not on the list is kept as typed');
  field.onchange();
  assert.equal(kept.length, 2, 'and once');
});

test('FONT-PICK the machine is asked for its fonts once a session, whichever row asks', async () => {
  let asked = 0;
  page.queryLocalFonts = async () => (asked++, [{ family: 'Arial' }, { family: 'Verdana' }]);
  for (let count = 0; count < 2; count++) {
    const { row, names } = openRow();
    const button = byClass(row, 'look-colour')[0];
    await button.onclick({ stopPropagation() {} });
    assert.deepEqual(names(), ['Arial', 'Verdana']);
    assert.equal(button.textContent, '2 fonts - pick below');
  }
  assert.equal(asked, 1);
});

test('FONT-PICK the list scrolls inside a fixed height, its count over the names', () => {
  assert.match(css, /\.look-fontpick \{ flex: 1 1 100%; display: flex; flex-direction: column; max-height: 260px; overflow-y: auto; overscroll-behavior: contain;/, 'a fixed height that scrolls');
  assert.match(css, /\.look-fontpick\[hidden\] \{ display: none; \}/);
  assert.match(css, /\.look-fontcount \{ position: sticky; top: 0; z-index: 1;/, 'the count over the names it heads');
});
