// @ts-check
// A list brought up to date a row at a time (src/ui/keptRows.js): what a row says decides whether it is drawn again.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { updateRows } from '../../src/ui/keptRows.js';

/** A list of named rows, the names of those drawn kept in order. */
function namedList() {
  const list = document.createElement('div');
  /** @type {string[]} */
  const drawn = [];
  /** @param {[string, string][]} items each a key and its words */
  const show = (items) =>
    updateRows(list, items, {
      keyOf: ([key]) => key,
      saysOf: ([, words]) => words,
      draw: ([key, words]) => {
        drawn.push(key);
        const row = document.createElement('p');
        row.textContent = words;
        return row;
      },
    });
  const words = () => [...list.children].map((row) => row.textContent);
  return { list, drawn, show, words };
}

test('a row that says the same stays, one that says another thing is drawn again in its place, and one whose item is gone leaves', () => {
  const { list, drawn, show, words } = namedList();
  show([
    ['a', 'one'],
    ['b', 'two'],
    ['c', 'three'],
  ]);
  const [first, , last] = [...list.children];
  const rows = show([
    ['a', 'one'],
    ['b', 'TWO'],
    ['c', 'three'],
  ]);
  assert.deepEqual(words(), ['one', 'TWO', 'three']);
  assert.deepEqual(drawn, ['a', 'b', 'c', 'b']);
  assert.ok(list.children[0] === first && list.children[2] === last, 'the others are the elements they were');
  assert.ok(rows.get('b') === list.children[1], 'a row is answered by its key');
  show([['c', 'three']]);
  assert.deepEqual(words(), ['three']);
  assert.ok(list.children[0] === last);
  assert.equal(drawn.length, 4, 'a row that stays is never drawn again');
});

test("the rows stand in the items' order, a new one among them and a moved one in its new place", () => {
  const { drawn, show, words } = namedList();
  show([
    ['a', 'one'],
    ['b', 'two'],
  ]);
  show([
    ['b', 'two'],
    ['n', 'new'],
    ['a', 'one'],
  ]);
  assert.deepEqual(words(), ['two', 'new', 'one']);
  assert.deepEqual(drawn, ['a', 'b', 'n']);
});

test('two lists keep their rows apart', () => {
  const [one, other] = [namedList(), namedList()];
  one.show([['a', 'one']]);
  other.show([['a', 'one']]);
  assert.ok(one.list.children[0] !== other.list.children[0]);
  one.show([]);
  assert.deepEqual([one.words(), other.words()], [[], ['one']]);
});
