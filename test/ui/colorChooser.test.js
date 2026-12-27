// @ts-check
// The color chooser the page draws itself (src/ui/colorChooser.js).
import { byClass } from '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { READY_COLORS, cleanHex, colorChooser } from '../../src/ui/colorChooser.js';

/** The chooser with all it tells. The test page draws every box 100 pixels wide and high, from its corner. */
function chooser(/** @type {string | null} */ color = '#ff0000', isOpen = true) {
  /** @type {string[]} */
  const colors = [];
  /** @type {boolean[]} */
  const opened = [];
  let settled = 0;
  /** @type {any} */
  const { button, panel } = colorChooser({
    name: 'Color',
    color,
    mixed: 'Mixed',
    isOpen,
    keepOpen: (isOpenNow) => opened.push(isOpenNow),
    change: (next) => colors.push(next),
    done: () => settled++,
    focusKey: 'test',
  });
  const part = (/** @type {string} */ name) => byClass(panel, name)[0];
  const type = (/** @type {string} */ words) => {
    part('color-hex').value = words;
    part('color-hex').oninput();
  };
  const press = (/** @type {string} */ key) => {
    part('color-field').onkeydown({ key, preventDefault() {}, stopPropagation() {} });
    part('color-field').onkeyup({ key });
  };
  return { button, panel, part, type, press, colors, opened, settled: () => settled };
}

test('a hex code is read with its # or without, long or short, in any case, with spaces round it', () => {
  assert.deepEqual(['#FF8800', 'ff8800', ' #f80 ', 'F80'].map(cleanHex), Array(4).fill('#ff8800'));
  for (const wrong of ['', '#', 'ff88', '#ff88001', 'orange', '#gg0000', '##ff8800'])
    assert.equal(cleanHex(wrong), null, wrong);
});

test('the button says the color, or that there is no one answer, and opens and shuts the panel', () => {
  const { button, panel, opened } = chooser('#5a9dff', false);
  assert.equal(button.textContent, '#5A9DFF');
  assert.equal(button.attrs['aria-label'], 'Color: #5A9DFF');
  assert.equal(panel.hidden, true);
  button.click();
  assert.deepEqual([panel.hidden, button.attrs['aria-expanded']], [false, 'true']);
  button.click();
  assert.deepEqual([panel.hidden, opened], [true, [true, false]]);
  assert.equal(chooser(null).button.textContent, 'Mixed');
});

test('typing a hex code changes the color as soon as it is whole, and is settled when the player leaves the field', () => {
  const { button, part, type, colors, settled } = chooser();
  type('#5a9');
  assert.deepEqual(colors, [], 'three digits may be half of six');
  type('#5a9dff');
  assert.deepEqual([colors, settled()], [['#5a9dff'], 0]);
  part('color-hex').onchange();
  assert.deepEqual([settled(), button.textContent, part('color-hex').value], [1, '#5A9DFF', '#5A9DFF']);
  type('#f80');
  part('color-hex').onchange();
  assert.equal(colors.at(-1), '#ff8800', 'and left there, three are a color');
});

test('a code that makes no sense is refused, and the field goes back to the color there is', () => {
  const { part, type, colors, settled } = chooser('#5a9dff');
  type('orange');
  part('color-hex').onchange();
  assert.deepEqual([colors, settled(), part('color-hex').value], [[], 0, '#5A9DFF']);
});

test('the field: across is saturation, up is brightness, and the color is settled when the pointer lets go', () => {
  const { part, colors, settled } = chooser('#ff0000');
  const field = part('color-field');
  field.onpointermove({ clientX: 50, clientY: 50 });
  assert.deepEqual(colors, [], 'a pointer that is not down drags nothing');
  field.onpointerdown({ clientX: 100, clientY: 0, pointerId: 1 });
  field.onpointermove({ clientX: 50, clientY: 0 });
  field.onpointermove({ clientX: 100, clientY: 50 });
  field.onpointermove({ clientX: 500, clientY: -500 });
  assert.deepEqual(colors, ['#ff0000', '#ff8080', '#800000', '#ff0000'], 'past an edge it stays at the edge');
  assert.equal(settled(), 0);
  field.onpointerup();
  field.onpointermove({ clientX: 0, clientY: 0 });
  assert.deepEqual([settled(), colors.length], [1, 4]);
});

test("a gamepad's press, whose pointer the browser will not follow, still picks the shade", () => {
  const { part, colors } = chooser('#ff0000');
  const field = part('color-field');
  field.setPointerCapture = () => {
    throw new Error('no such pointer');
  };
  field.onpointerdown({ clientX: 50, clientY: 0, pointerId: 1 });
  assert.deepEqual(colors, ['#ff8080']);
});

test('the bar turns the hue, and black and white remember it', () => {
  const { part, colors } = chooser('#ff0000');
  const [field, hues] = [part('color-field'), part('color-hue')];
  hues.value = '240';
  hues.oninput();
  assert.equal(colors.at(-1), '#0000ff');
  field.onpointerdown({ clientX: 0, clientY: 100, pointerId: 1 });
  assert.equal(colors.at(-1), '#000000');
  field.onpointermove({ clientX: 100, clientY: 0 });
  assert.equal(colors.at(-1), '#0000ff', 'back out of black it is blue still');
});

test('the arrow keys move the shade too', () => {
  const { press, colors, settled } = chooser('#ff0000');
  press('ArrowLeft');
  press('ArrowDown');
  assert.deepEqual([colors, settled()], [['#ff0505', '#fa0505'], 2]);
  press('Tab');
  assert.equal(colors.length, 2);
});

test('the ready colors are each a press', () => {
  const { part, colors, settled } = chooser();
  const swatches = part('color-ready').querySelectorAll('button');
  for (const swatch of swatches) swatch.click();
  assert.deepEqual([colors, settled()], [[...READY_COLORS], READY_COLORS.length]);
});
