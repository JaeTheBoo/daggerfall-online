// The held map's painting: cut once a page, on the map worker where one takes it, and on the page where none does.
import '../../modsOff.js';
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { setMapInkClient } from '../../../src/ui/ink/mapInkClient.js';
import { warmHeldParts, takeHeldParts } from '../../../src/ui/map/heldHands.js';

afterEach(() => setMapInkClient(null));

/** A map worker that answers the cuts it is asked for when told. */
function handsWorker() {
  const asks = [];
  setMapInkClient({
    onWorker: true,
    run: (kind, { href }) => new Promise((resolve, reject) => asks.push({ kind, href, resolve, reject })),
    dispose() {},
  });
  return asks;
}
const settled = () => new Promise((resolve) => setImmediate(resolve));
const parts = (name) => ({ sheet: { name }, thumbs: [] });

test('a painting warmed, then opened twice, is one cut, and an open after it is handed the parts at once', async () => {
  const asks = handsWorker();
  const picture = { src: 'http://page/held-map.png?warm' };
  const given = [];
  warmHeldParts(picture.src);
  takeHeldParts(picture, (cut) => given.push(cut));
  takeHeldParts(picture, (cut) => given.push(cut));
  assert.deepEqual([asks.map(({ kind, href }) => [kind, href]), given], [[['hands', picture.src]], []]);
  const cut = parts('held');
  asks[0].resolve(cut);
  await settled();
  assert.deepEqual(given, [cut, cut]);
  takeHeldParts(picture, (kept) => given.push(kept));
  assert.equal(given.length, 3, 'at once, in the same call');
  warmHeldParts(picture.src);
  assert.equal(asks.length, 1);
  takeHeldParts({ src: 'http://page/own-picture.png' }, () => {});
  assert.equal(asks.length, 2, "a player's own picture is a cut of its own");
});

test('a cut that fails off the page is made on it, and with no worker the page cuts at the ask', async () => {
  const asks = handsWorker();
  const cannotDraw = { createElement: () => ({ getContext: () => null }) };
  const had = globalThis.document;
  globalThis.document = cannotDraw;
  try {
    const given = [];
    takeHeldParts({ src: 'http://page/fails.png' }, (cut) => given.push(cut));
    asks[0].reject(new Error('no canvas on the worker'));
    await settled();
    assert.deepEqual(given, [null], 'asked of the page, which can cut nothing here');

    setMapInkClient({ onWorker: false, run: () => assert.fail('no job asked'), dispose() {} });
    warmHeldParts('http://page/none.png');
    takeHeldParts({ src: 'http://page/none.png' }, (cut) => given.push(cut));
    assert.deepEqual(given, [null, null]);
  } finally {
    globalThis.document = had;
  }
});
