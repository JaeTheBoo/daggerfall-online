// The box that says how many (ui/numberBox.js): its field, its presses and the count it hands on, over the stand-in
// document.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { numberBox } from '../../src/ui/numberBox.js';

/** A number box, its parts and every count it told. @param {Partial<Parameters<typeof numberBox>[0]>} how */
function stand(how) {
  /** @type {number[]} */
  const told = [];
  const box = numberBox({ value: 1, most: 9, change: (count) => told.push(count), ...how });
  const [less, more, most] = [...box.querySelectorAll('button')];
  const field = /** @type {HTMLInputElement} */ (box.querySelector('input'));
  const type = (/** @type {string} */ typed) => {
    field.value = typed;
    /** @type {any} */ (field).oninput();
  };
  const press = (/** @type {HTMLButtonElement} */ button) => /** @type {any} */ (button).onclick();
  return { box, told, less, more, most, field, type, press };
}

test('the presses step the count, take the most, and shut at the ends (mutants: a step past the end; an end left open)', () => {
  const { less, more, most, field, press, told } = stand({ value: 2, most: 4 });
  assert.deepEqual([less.disabled, more.disabled, most.disabled], [false, false, false]);
  press(less);
  assert.deepEqual([field.value, less.disabled, told], ['1', true, [1]]);
  press(less);
  assert.equal(field.value, '1', 'never under the least');
  press(more);
  press(most);
  assert.deepEqual([field.value, more.disabled, most.disabled, told], ['4', true, true, [1, 1, 2, 4]]);
  press(more);
  assert.equal(told.at(-1), 4, 'never past the most');
});

test('a count typed is held to what there is, and the field shows it once it is left (mutants: the typed count handed on unheld; the field left wrong)', () => {
  const { field, type, told, less, more } = stand({ value: 3, most: 7 });
  for (const typed of ['25', '0', '', '4.9', '-3']) type(typed);
  assert.deepEqual(told, [7, 1, 1, 4, 1]);
  type('25');
  assert.deepEqual([field.value, more.disabled, less.disabled], ['25', true, false], 'as typed while it is typed');
  /** @type {any} */ (field).onchange();
  assert.equal(field.value, '7');
});

test('a least of its own, a count past the most, and none to have (mutants: the least unread; a most under the least)', () => {
  const pair = stand({ value: 1, most: 9, least: 2 });
  assert.deepEqual([pair.field.value, pair.less.disabled], ['2', true]);
  assert.equal(stand({ value: 40, most: 9 }).field.value, '9');
  const none = stand({ value: 5, most: 0 });
  assert.deepEqual([none.field.value, none.field.max, none.more.disabled, none.most.disabled], ['1', '1', true, true]);
});

test('a shut box takes no press, and every part says what it does (mutants: a shut box with an open press)', () => {
  const { box, field, less, more, most } = stand({ value: 3, isShut: true, label: 'How many to refine' });
  assert.deepEqual([field.disabled, less.disabled, more.disabled, most.disabled], [true, true, true, true]);
  assert.deepEqual([box.getAttribute('role'), box.getAttribute('aria-label')], ['group', 'How many to refine']);
  assert.deepEqual(
    [field, less, more, most].map((part) => part.getAttribute('aria-label')),
    ['How many to refine', 'One less', 'One more', 'As many as you can'],
  );
  assert.equal(stand({}).field.getAttribute('aria-label'), 'How many');
});
