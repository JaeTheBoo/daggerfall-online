// The peers' sprite art is decoded where my own body's is: in the decode workers (systems/vanillaEnhanced/
// vanillaEnhancedPack.js decodeServedPng), this thread's decode only where the page has no worker. Driven over the
// peers' art store (net/peer/peerRiders.js createEotbArt) with its own default decode, a fake worker and a counted fetch.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createEotbArt } from '../../../src/net/peer/peerRiders.js';
import { worldOrderColors } from '../../../src/player/eyeOfTheBeholder/eotbSprite.js';
import { _setVePackIoForTests } from '../../../src/systems/vanillaEnhanced/vanillaEnhancedPack.js';

const settle = () => new Promise((r) => setTimeout(r, 10));
/** A class sprite of the mod's own set, as spriteFor answers one. */
const SPRITE = Object.freeze({ archive: 112364, record: 0, frame: 0, mirror: false, key: '112364_0-0', rec: '0-0', view: 0 });
const URL_OF = 'http://peers.test/art/112364_0-0.png';
/** The picture a decode answers: 2 x 2, top row first, every byte its own. */
const RGBA = () => ({ width: 2, height: 2, data: Uint8Array.from({ length: 16 }, (_, i) => i * 13 + 7) });
const store = (uploads) => createEotbArt({ renderer: { uploadTexture: (archive, rec, img) => uploads.push({ archive, rec, img }) }, urlFor: () => URL_OF });

test('a peer\'s sprite is decoded in a decode worker - one ask, nothing fetched on this thread - and uploaded as this thread\'s decode of the same picture would be', async () => {
  const asked = [];
  const worker = () => {
    const w = {
      onmessage: null, onerror: null, terminate() {},
      postMessage(m) { asked.push(m); setTimeout(() => w.onmessage({ data: { id: m.id, ...RGBA() } }), 0); },
    };
    return w;
  };
  const realFetch = globalThis.fetch;
  let fetched = 0;
  globalThis.fetch = async () => { fetched++; return { ok: true, arrayBuffer: async () => new ArrayBuffer(4) }; };
  _setVePackIoForTests({ worker });
  try {
    const uploads = [];
    const art = store(uploads);
    assert.equal(art.ensure(SPRITE), null, 'asked: loading');
    await settle();
    assert.deepEqual(asked.map((m) => [m.url, m.maxSize]), [[URL_OF, Infinity]], 'one ask of the worker, the picture whole');
    assert.equal(fetched, 0, 'no fetch on this thread');
    assert.equal(uploads.length, 1, 'uploaded once');
    const want = worldOrderColors(RGBA(), { owned: true });
    assert.deepEqual([uploads[0].archive, uploads[0].rec, uploads[0].img.width, uploads[0].img.height], [112364, '0-0', 2, 2]);
    assert.deepEqual([...uploads[0].img.colors], [...want.colors], 'the same pixels');
    assert.deepEqual(art.ensure(SPRITE)?.w, 2, 'up: its size answered');
  } finally {
    globalThis.fetch = realFetch;
    _setVePackIoForTests();
  }
});

test('with no worker, a peer\'s sprite is fetched and decoded on this thread by the same decoder: the same pixels as that decoder\'s picture turned to the world\'s rows', async () => {
  const fetched = [];
  const decoded = [];
  const bytes = Uint8Array.from([9, 8, 7, 6]);
  _setVePackIoForTests({ fetch: async (u) => { fetched.push(u); return bytes; }, decode: async (b) => { decoded.push(b); return RGBA(); } });
  try {
    const uploads = [];
    const art = store(uploads);
    art.ensure(SPRITE);
    await settle();
    assert.deepEqual(fetched, [URL_OF], 'fetched by its url');
    assert.deepEqual(decoded, [bytes], 'decoded from the fetched bytes');
    assert.deepEqual([...uploads[0].img.colors], [...worldOrderColors(RGBA(), { owned: true }).colors], 'the same pixels');
  } finally {
    _setVePackIoForTests();
  }
});
