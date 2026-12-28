// The game canvas's size is read off the page once and kept until the page tells of a new one: a frame that asks for it
// between its writes must not lay the page out again.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { keepCanvasSize } from '../../src/render/canvasSize.js';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8').replace(/\r/g, '');

/** A page whose canvas counts how often its size is read, the way a browser holds it: on the prototype. */
function fakePage() {
  const page = { width: 800, height: 600, reads: 0, listeners: [], observers: [] };
  class Canvas {
    get clientWidth() { page.reads++; return page.width; }
    get clientHeight() { page.reads++; return page.height; }
  }
  page.canvas = new Canvas();
  page.view = {
    ResizeObserver: class {
      constructor(notice) { this.notice = notice; }
      observe(element) { page.observers.push({ element, notice: this.notice }); }
    },
    addEventListener: (type, listener, options) => page.listeners.push({ type, listener, options }),
  };
  return page;
}

test('the canvas is measured once, however often a frame asks (mutant: every ask measured)', () => {
  const page = fakePage();
  assert.equal(keepCanvasSize(page.canvas, page.view), true);
  assert.equal(page.reads, 0, 'nothing is laid out until a host asks');
  for (let ask = 0; ask < 50; ask++) assert.deepEqual([page.canvas.clientWidth, page.canvas.clientHeight], [800, 600]);
  assert.equal(page.reads, 2);
});

test('a window resized is measured anew, ahead of every other listener of it (mutants: the resize unheard; heard last)', () => {
  const page = fakePage();
  keepCanvasSize(page.canvas, page.view);
  assert.equal(page.canvas.clientWidth, 800);
  [page.width, page.height] = [1024, 768];
  const resize = page.listeners.find((entry) => entry.type === 'resize');
  assert.equal(resize.options?.capture, true);
  resize.listener();
  assert.deepEqual([page.canvas.clientWidth, page.canvas.clientHeight], [1024, 768]);
});

test('a canvas the page alone resized is measured anew (mutant: the canvas unobserved)', () => {
  const page = fakePage();
  keepCanvasSize(page.canvas, page.view);
  assert.equal(page.canvas.clientHeight, 600);
  page.height = 400;
  assert.equal(page.observers.length, 1);
  assert.equal(page.observers[0].element, page.canvas);
  page.observers[0].notice();
  assert.equal(page.canvas.clientHeight, 400);
});

test('a canvas with no size yet is not remembered as one with none asked: a zero is kept, and forgotten like any size', () => {
  const page = fakePage();
  page.width = 0;
  keepCanvasSize(page.canvas, page.view);
  assert.equal(page.canvas.clientWidth, 0);
  assert.equal(page.canvas.clientWidth, 0);
  assert.equal(page.reads, 1);
  page.width = 640;
  page.observers[0].notice();
  assert.equal(page.canvas.clientWidth, 640);
});

test('a page that cannot tell of a new size keeps the browser\'s own reading (mutant: a size kept for good)', () => {
  const page = fakePage();
  assert.equal(keepCanvasSize(page.canvas, { ...page.view, ResizeObserver: undefined }), false);
  assert.equal(page.canvas.clientWidth, 800);
  page.width = 900;
  assert.equal(page.canvas.clientWidth, 900);
  const plain = { clientWidth: 5, clientHeight: 6 };
  assert.equal(keepCanvasSize(plain, page.view), false, 'a stand-in canvas with a size of its own');
  assert.deepEqual(plain, { clientWidth: 5, clientHeight: 6 });
  assert.equal(keepCanvasSize(null, page.view), false);
});

test('the page keeps the size of its canvas before anything reads it', () => {
  const main = read('src/main.js');
  const kept = main.indexOf('keepCanvasSize(canvas);');
  assert.ok(kept > main.indexOf("const canvas = document.getElementById('c');"));
  assert.ok(kept < main.indexOf('new Renderer(canvas)'));
});
