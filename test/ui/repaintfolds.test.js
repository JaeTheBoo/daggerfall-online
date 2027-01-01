// @ts-check
// A repaint never asks for the scroll of what a closed fold hides (src/ui/domRepaint.js). A browser lays hidden content
// out again for each element asked, so the Enchanting Station's closed odds stopped the game for seconds at each press.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { repaintKeepingScroll } from '../../src/ui/domRepaint.js';

/** The closed fold `node` is or stands in, as a browser's `closest('details:not([open])')` answers. @param {any} node */
function closedFoldOf(node) {
  for (let at = node; at; at = at.parentNode) if (at.tagName === 'DETAILS' && !at.hasAttribute('open')) return at;
  return null;
}

/**
 * A page of one pane in each of three places: on the page itself, in an open fold and in a closed one.
 * @param {string[]} asked takes the name of each pane whose scroll is read
 */
function foldedPage(asked) {
  const host = /** @type {any} */ (document.createElement('div'));
  /** @type {Record<string, any>} */
  const panes = {};
  const paint = () => {
    const openFold = document.createElement('details');
    openFold.setAttribute('open', '');
    const closedFold = document.createElement('details');
    for (const [name, parent] of Object.entries({ plain: host, open: openFold, closed: closedFold })) {
      const pane = /** @type {any} */ (document.createElement('div'));
      let scrollTop = 0;
      Object.defineProperty(pane, 'scrollTop', {
        get: () => {
          asked.push(name);
          return scrollTop;
        },
        set: (top) => {
          scrollTop = top;
        },
      });
      panes[name] = pane;
      if (parent !== host) parent.append(pane);
    }
    host.replaceChildren(panes.plain, openFold, closedFold);
    for (const node of [host, ...host.querySelectorAll('*')]) node.closest = () => closedFoldOf(node);
  };
  paint();
  return { host, panes, paint };
}

test('a repaint leaves what a closed fold hides unasked, and keeps the scroll of every pane on the page', () => {
  /** @type {string[]} */
  const asked = [];
  const { host, panes, paint } = foldedPage(asked);
  panes.plain.scrollTop = 120;
  panes.open.scrollTop = 45;
  repaintKeepingScroll(host, paint);
  assert.ok(!asked.includes('closed'), `asked: ${asked}`);
  assert.equal(panes.plain.scrollTop, 120);
  assert.equal(panes.open.scrollTop, 45, 'an open fold is on the page');
});
