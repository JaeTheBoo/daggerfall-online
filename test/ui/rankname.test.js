// A rank title worn paints its wearer's name over their head (ui/nameLayer.js with playerBadge.js rankNamePaint): the
// tier's colour or gradient, Gold's moving light as a class held still for less motion, the party's green over it, and
// all of it cleared when another title is worn.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createNameLayer } from '../../src/ui/nameLayer.js';

function fakeNode(tag) {
  const n = {
    tagName: tag.toUpperCase(),
    children: [],
    parent: null,
    id: '',
    attrs: {},
    textContent: '',
    className: '',
    append(...cs) {
      for (const c of cs) {
        c.parent = n;
        n.children.push(c);
      }
    },
    setAttribute(k, v) {
      n.attrs[k] = v;
    },
    remove() {
      if (n.parent) n.parent.children.splice(n.parent.children.indexOf(n), 1);
      n.parent = null;
    },
  };
  n.style = {};
  return n;
}
function fakeDocument() {
  const doc = {};
  doc.createElement = (tag) => fakeNode(tag);
  doc.head = fakeNode('head');
  doc.body = fakeNode('body');
  doc.getElementById = () => null;
  return doc;
}
const sheetOf = (doc) => [...doc.head.children, ...doc.body.children].map((n) => n.textContent).join('\n');

test('RANK NAMES: a worn rank title paints the name in its tier; Gold moves, held still for less motion; the party\'s green outranks it; another title clears it', () => {
  const doc = fakeDocument();
  const layer = createNameLayer({ doc, now: () => 1000 });
  const point = (id, title) => ({ id, name: id, title, x: 100, y: 100, scale: 1, off: 0 });
  let points = [point('gold', 'livinglegend'), point('bronze', 'peddler'), point('plain', 'founder')];
  let party = null;
  const frame = () => layer.render({ points, viewport: 900, hudScale: 1, colorOf: (id) => (id === party ? [0.4, 0.9, 0.4, 1] : null) });
  frame();
  const gold = layer.tagFor('gold').name;
  assert.match(gold.style.backgroundImage, /^linear-gradient/);
  assert.equal(gold.style.webkitTextFillColor, 'transparent');
  assert.equal(gold.className, 'dfname-who dfname-shimmer');
  const bronze = layer.tagFor('bronze').name;
  assert.match(bronze.style.color, /^#/);
  assert.equal(bronze.style.backgroundImage, '');
  assert.equal(bronze.className, 'dfname-who');
  assert.equal(layer.tagFor('plain').name.style.color ?? '', '', 'a title that is not a rank\'s paints nothing');
  // in my party: the green, the gradient and the light gone
  party = 'gold';
  frame();
  assert.match(gold.style.color, /^#|^rgb/);
  assert.equal(gold.style.backgroundImage, '');
  assert.equal(gold.className, 'dfname-who');
  // out of it, and another title worn: cleared
  party = null;
  points = [point('gold', 'founder'), point('bronze', 'peddler'), point('plain', 'founder')];
  frame();
  assert.equal(gold.style.backgroundImage, '');
  assert.equal(gold.style.webkitTextFillColor, '');
  assert.equal(gold.className, 'dfname-who');
  const sheet = sheetOf(doc);
  assert.match(sheet, /\.dfname-who\.dfname-shimmer \{[^}]*animation: dfname-shimmer/);
  assert.match(sheet, /@media \(prefers-reduced-motion: reduce\) \{ \.dfname-who\.dfname-shimmer \{ animation: none; \} \}/);
});
