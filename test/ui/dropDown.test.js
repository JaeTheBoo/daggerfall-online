// @ts-check
// The drop-down list the page draws itself (src/ui/dropDown.js).
import { byClass } from '../chargenDom.mjs';
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { closeDropDown, dropDown, isDropDownOpen } from '../../src/ui/dropDown.js';

const page = /** @type {any} */ (globalThis).document;
const CHOICES = ['Iron', 'Steel', 'Silver'].map((words) => ({ id: words.toLowerCase(), words }));

afterEach(() => {
  closeDropDown();
  page.body.replaceChildren();
});

/** A list of metals on the page. @param {string | null} picked */
function metals(picked) {
  /** @type {string[]} */
  const picks = [];
  /** @type {string[]} */
  const dressedIds = [];
  /** @type {any} */
  const box = dropDown({
    name: 'Metal',
    choices: CHOICES,
    picked,
    unpicked: 'Mixed',
    dress: (node, id) => {
      node.style.setProperty('font-family', id);
      dressedIds.push(id);
    },
    pick: (id) => picks.push(id),
    focusKey: 'metal',
  });
  page.body.append(box);
  const [button] = byClass(box, 'drop-button');
  const options = () => byClass(box, 'drop-option');
  /** Press a key where the focus is; whether the list took it. */
  const press = (/** @type {string} */ key) => {
    let isTaken = false;
    box.dispatch('keydown', {
      key,
      target: page.activeElement,
      preventDefault: () => (isTaken = true),
      stopPropagation() {},
    });
    return isTaken;
  };
  const focused = () => page.activeElement.textContent;
  return { box, button, options, press, focused, picks, dressedIds };
}

test('shut, it shows the choice in its own look, or the words for no one answer; the list is made when it is opened', () => {
  const { button, options, dressedIds } = metals('steel');
  assert.equal(button.textContent, 'Steel');
  assert.equal(button.attrs['aria-label'], 'Metal: Steel');
  assert.deepEqual([options().length, dressedIds.length], [0, 1], 'no choice is dressed that is not looked at');
  assert.equal(metals(null).button.textContent, 'Mixed');
  button.click();
  assert.deepEqual(
    options().map((/** @type {any} */ option) => [option.textContent, option.style['font-family']]),
    [
      ['Iron', 'iron'],
      ['Steel', 'steel'],
      ['Silver', 'silver'],
    ],
  );
});

test('it opens on the choice worn now, and a press picks one, shuts the list and gives the button the focus', () => {
  const { button, options, focused, picks } = metals('steel');
  button.click();
  assert.deepEqual([isDropDownOpen(), focused(), button.attrs['aria-expanded']], [true, 'Steel', 'true']);
  options()[2].click();
  assert.deepEqual([picks, isDropDownOpen(), page.activeElement === button], [['silver'], false, true]);
  assert.equal(button.attrs['aria-expanded'], 'false');
});

test('the arrow keys open it and move in it, and stop at its ends; a key it has no use for is left to the page', () => {
  const { button, press, focused, picks } = metals('iron');
  button.focus();
  assert.equal(press('Home'), false, 'shut, only the arrows are its own');
  assert.equal(press('ArrowDown'), true);
  assert.deepEqual([isDropDownOpen(), focused()], [true, 'Iron']);
  press('ArrowUp');
  assert.equal(focused(), 'Iron');
  press('ArrowDown');
  assert.equal(focused(), 'Steel');
  press('End');
  press('ArrowDown');
  assert.equal(focused(), 'Silver');
  press('Home');
  assert.equal(focused(), 'Iron');
  assert.equal(press('Tab'), false);
  assert.deepEqual(picks, [], 'a look through is no choice');
});

test('it shuts with nothing picked when it is told to, when its button is pressed again and when the focus leaves', () => {
  const { box, button, options, picks } = metals('iron');
  button.click();
  closeDropDown();
  assert.deepEqual([isDropDownOpen(), page.activeElement === button], [false, true]);
  button.click();
  button.click();
  assert.equal(isDropDownOpen(), false);
  button.click();
  box.dispatch('focusout', { relatedTarget: options()[1] });
  assert.equal(isDropDownOpen(), true, 'from one choice to the next is no leaving');
  box.dispatch('focusout', { relatedTarget: page.body });
  assert.equal(isDropDownOpen(), false);
  assert.deepEqual(picks, []);
});

test('a list taken off the page with its window is not open any more', () => {
  metals('iron').button.click();
  page.body.replaceChildren();
  assert.equal(isDropDownOpen(), false);
});
