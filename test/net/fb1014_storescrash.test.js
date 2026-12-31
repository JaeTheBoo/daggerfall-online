// A browser's Element.children is an HTMLCollection, which has none of Array's methods, while the stand-in document's are
// arrays: a page that calls one passes every other test and throws in the game. Every station's page is drawn here on
// nodes whose children are shaped as the browser makes them.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { xpForRank, trackOf } from '../../src/net/professionLaw.js';
import { drawStoresBar, setProfessionsPages, resetProfPages } from '../../src/ui/professions/profPages.js';
import { drawStationPages } from '../craftStation.mjs';

// A browser's Element.children: indexed, iterable, a length - and none of Array's methods. The fake's own append and
// prepend still push through it.
const KEPT = new Set(['length', 'constructor', 'push', 'unshift']);
const ARRAY_ONLY = new Set(Object.getOwnPropertyNames(Array.prototype).filter((k) => !KEPT.has(k)));
const asCollection = (arr) => new Proxy(arr, { get: (t, k, r) => (ARRAY_ONLY.has(/** @type {string} */ (k)) ? undefined : Reflect.get(t, k, r)) });
const el = (tag, cls, text) => {
  const n = document.createElement(tag);
  let kids = n.children;
  Object.defineProperty(n, 'children', { get: () => asCollection(kids), set: (v) => { kids = v; }, configurable: true });
  if (cls) n.className = cls;
  if (text != null) n.textContent = text;
  return n;
};
const kit = { el, divider: (w) => el('h3', null, w), meter: () => el('div') };
function stubPages() {
  resetProfPages();
  const tracks = new Map([['carpentry', { profession: 'carpentry', xp: xpForRank(0), rank: 0, specs: { 50: null, 100: null } }]]);
  const book = {
    state: { open: true, day: 1, character: 'c', account: 'a', readAt: Date.now(), stores: new Map(), tracks, today: {}, caps: {}, hunt: { hides: 0, high: 0 } }, stale: () => false, refresh: async () => ({ ok: true }),
    held: () => 0, store: (k) => ({ material: k, own: 0, bought: 0 }), track: (p) => tracks.get(trackOf(p)) ?? { profession: trackOf(p), xp: 0, rank: 0, specs: { 50: null, 100: null } }, pendingWithdrawals: 0, pendingCrafts: 0, choose: async () => ({ ok: true }),
  };
  setProfessionsPages({
    book, name: (k) => k, withdraw: async () => ({ ok: true, text: '' }), purse: () => 1000,
    craft: async () => ({ ok: true, text: '' }), smelt: async () => ({ ok: true, text: '' }),
    workbench: () => ({ kind: 'shop', fee: 5, who: 'carpenter' }), forge: () => null,   // at the Joinery's bench, no forge
    alchemy: () => null, brew: async () => ({ ok: true, text: '' }),
    enchanter: () => null, disenchantable: () => [], disenchant: async () => ({ ok: true, text: '' }),
  });
}

test('STORES-CRASH: every station, and the doors over it, draw on children shaped as the browser makes them, the one worked here and the ones away (mutant: a page that asks children.some)', () => {
  stubPages();
  const root = el('div');
  document.body.append(root);
  try {
    drawStationPages(root, () => {}, kit);
    const drawn = [...root.children].map((section) => section.getAttribute('data-station'));
    assert.deepEqual(drawn, ['forge', 'anvil', 'workbench', 'enchant']);
    for (const section of root.children) assert.ok(section.children.length > 0, `${section.getAttribute('data-station')}: a page`);
    const above = el('div');
    drawStoresBar(above, () => {}, { ...kit, go: () => {} });
    assert.equal(above.children.length, 1, 'the row of doors');
  } finally {
    root.remove();
    setProfessionsPages(null);
  }
});
