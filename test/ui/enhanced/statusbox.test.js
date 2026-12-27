// The status widget's Buffs box (ui/enhanced/statusBox.js), driven in a fake document: what it shows shut, what opens and
// shuts it, and that a redraw under the pointer leaves it open.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { createBuffsBox, BOX_PICTURES, SHUT_DELAY_MS } from '../../../src/ui/enhanced/statusBox.js';

const kept = { document: globalThis.document, add: globalThis.addEventListener, remove: globalThis.removeEventListener };
afterEach(() => {
  globalThis.document = kept.document;
  globalThis.addEventListener = kept.add;
  globalThis.removeEventListener = kept.remove;
});

/** A node with the tree, classes and listeners the box uses. */
function fakeNode() {
  const classes = new Set(), listeners = {};
  const node = {
    children: [], style: {}, attributes: {}, textContent: '',
    set className(value) { classes.clear(); for (const name of value.split(' ')) classes.add(name); },
    classList: { toggle: (name, on) => (on ? classes.add(name) : classes.delete(name)), contains: (name) => classes.has(name) },
    append(...nodes) { node.children.push(...nodes); },
    replaceChildren(...nodes) { node.children = nodes; },
    setAttribute(name, value) { node.attributes[name] = value; },
    addEventListener(type, listener) { listeners[type] = listener; },
    contains: (other) => other === node || node.children.some((child) => child.contains?.(other)),
    fire(type, event = {}) { listeners[type]?.({ preventDefault() {}, stopPropagation() {}, target: node, ...event }); },
    find: (name) => (classes.has(name) ? node : node.children.map((child) => child.find?.(name)).find(Boolean) ?? null),
  };
  return node;
}

/** The box in a fake page, drawn with `count` buffs. */
function openPage(count, { canPoint = true } = {}) {
  const page = {};
  globalThis.document = { createElement: fakeNode };
  globalThis.addEventListener = (type, listener) => { page[type] = listener; };
  globalThis.removeEventListener = (type, listener) => { if (page[type] === listener) delete page[type]; };
  const pictures = [];
  const box = createBuffsBox({
    tileCell: (tile, dpr, picture) => Object.assign(fakeNode(), { said: [tile.key, dpr, picture] }),
    tilePicture: (_image, tile, dpr, picture) => pictures.push([tile.key, dpr, picture]),
    canPoint: () => canPoint,
  });
  const draw = (buffs) => {
    pictures.length = 0;
    box.draw({ buffs: Array.from({ length: buffs }, (_, i) => ({ key: `buff${i}` })), place: { aside: false, columns: 2, height: 200 }, picture: 32, dpr: 1.5 });
  };
  draw(count);
  return { box, page, pictures, draw, listed: () => box.cell.find('hst-panel').children.map((cell) => cell.said[0]), isOpen: () => box.cell.classList.contains('hst-opened') };
}

test('shut, the box says how many buffs there are and shows the first four pictures at half size', () => {
  const { box, pictures, draw, listed } = openPage(10);
  assert.equal(BOX_PICTURES, 4);
  assert.equal(box.cell.find('hst-foot').textContent, '10');
  assert.equal(box.cell.find('hst-name').textContent, 'Buffs');
  assert.equal(box.cell.attributes['aria-label'], 'Buffs: 10');
  assert.deepEqual(pictures, [0, 1, 2, 3].map((i) => [`buff${i}`, 1.5, 16]));
  assert.equal(box.cell.find('hst-mosaic').children.length, 4);
  assert.deepEqual([listed(), box.panelCells()], [[], []], 'and builds no list');
  draw(2);
  assert.equal(box.cell.find('hst-mosaic').children.length, 2);
});

test('pointing at it lists every buff, each a whole tile, and leaving it shuts it', (context) => {
  context.mock.timers.enable({ apis: ['setTimeout'] });
  const { box, listed, isOpen } = openPage(5);
  box.cell.fire('mouseenter');
  assert.deepEqual([isOpen(), listed()], [true, ['buff0', 'buff1', 'buff2', 'buff3', 'buff4']]);
  assert.deepEqual(box.panelCells()[0].said, ['buff0', 1.5, 32], 'at the widget\'s own size');
  assert.deepEqual([box.cell.find('hst-panel').style.gridTemplateColumns, box.cell.find('hst-panel').style.maxHeight], ['repeat(2, max-content)', '200px']);
  box.cell.fire('mouseleave');
  context.mock.timers.tick(SHUT_DELAY_MS);
  assert.deepEqual([isOpen(), listed(), box.panelCells()], [false, [], []]);
});

test('a hand that cuts the corner between the box and its list, and is back in a moment, does not shut it', (context) => {
  context.mock.timers.enable({ apis: ['setTimeout'] });
  const { box, isOpen } = openPage(5);
  box.cell.fire('mouseenter');
  box.cell.fire('mouseleave');
  context.mock.timers.tick(SHUT_DELAY_MS - 1);
  assert.equal(isOpen(), true);
  box.cell.fire('mouseenter');
  context.mock.timers.tick(SHUT_DELAY_MS * 2);
  assert.equal(isOpen(), true, 'and the wait it began is over');
});

test('a mouse that is not free opens nothing', () => {
  const { box, isOpen } = openPage(5, { canPoint: false });
  box.cell.fire('mouseenter');
  assert.equal(isOpen(), false);
});

test('a redraw under the pointer leaves it open, with the new buffs; the HUD can shut it', () => {
  const { box, draw, listed, isOpen } = openPage(2);
  const { cell } = box;
  cell.fire('mouseenter');
  draw(3);
  assert.deepEqual([box.cell === cell, isOpen(), listed()], [true, true, ['buff0', 'buff1', 'buff2']]);
  box.shut();
  assert.equal(isOpen(), false);
});

test('a finger opens and shuts it with a tap, and a tap elsewhere shuts it; the mouse\'s press does neither', () => {
  const { box, page, isOpen } = openPage(3, { canPoint: false });
  const tile = box.cell.find('hst-tile');
  let stopped = 0;
  const tap = (pointerType) => tile.fire('pointerdown', { pointerType, stopPropagation: () => { stopped += 1; } });
  tap('mouse');
  assert.deepEqual([isOpen(), stopped], [false, 0]);
  tap('touch');
  assert.deepEqual([isOpen(), stopped], [true, 1], 'and the tap is not the world\'s');
  page.pointerdown({ pointerType: 'touch', target: box.cell.find('hst-panel') });
  assert.equal(isOpen(), true, 'a tap in the list is the list\'s');
  page.pointerdown({ pointerType: 'mouse', target: fakeNode() });
  assert.equal(isOpen(), true);
  page.pointerdown({ pointerType: 'touch', target: fakeNode() });
  assert.equal(isOpen(), false);
  tap('pen');
  tap('pen');
  assert.equal(isOpen(), false, 'open, and shut');
});

test('the HUD\'s teardown takes the page\'s listener and the wait to shut', (context) => {
  context.mock.timers.enable({ apis: ['setTimeout'] });
  const { box, page, isOpen } = openPage(1);
  assert.equal(typeof page.pointerdown, 'function');
  box.cell.fire('mouseenter');
  box.cell.fire('mouseleave');
  box.off();
  context.mock.timers.tick(SHUT_DELAY_MS);
  assert.deepEqual([page.pointerdown, isOpen()], [undefined, true], 'nothing is touched after it');
});
