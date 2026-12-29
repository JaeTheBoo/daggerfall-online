// The one reader of an upload no door has decided to trust yet (src/net/bodyUpTo.js): a body past the most its door
// takes is let go as it arrives, whatever length it announced or did not, and one within it comes back whole.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { bodyUpTo } from '../../src/net/bodyUpTo.js';
import { chunked, chunkedPost, CHUNK_BYTES } from '../chunkedBody.mjs';

const URL_ = 'https://door.invalid/';
const MOST = 200 * 1024;

test('body: one within the most comes back whole in a buffer of its own size, however it was cut', async () => {
  for (const [total, chunkBytes] of [
    [0, 1],
    [1, 1],
    [5000, 1],
    [MOST - 1, CHUNK_BYTES],
    [MOST, CHUNK_BYTES],
    [MOST, 777],
  ]) {
    const { body } = chunked(total, chunkBytes);
    const read = await bodyUpTo(new Request(URL_, { method: 'POST', body, duplex: 'half' }), MOST);
    assert.deepEqual([read?.byteLength, read?.buffer.byteLength], [total, total], `${total} by ${chunkBytes}`);
    assert.ok(read?.every((byte) => byte === 0x20), `${total} by ${chunkBytes}: each chunk was copied as it came`);
  }
  assert.equal((await bodyUpTo(new Request(URL_, { method: 'POST' }), MOST))?.byteLength, 0, 'no body at all');
  const said = await bodyUpTo(new Request(URL_, { method: 'POST', body: '{"a":1}', headers: { 'content-length': '7' } }), MOST);
  assert.equal(new TextDecoder().decode(said ?? undefined), '{"a":1}');
});

test('body: one past the most is let go as it passes it, and never read to its end', async () => {
  const endless = chunkedPost(URL_, Infinity);
  assert.equal(await bodyUpTo(endless.request, MOST), null);
  assert.ok(endless.stats.pulled <= MOST + CHUNK_BYTES, `took ${endless.stats.pulled} bytes`);
  assert.equal(endless.stats.letGo, true);
  const over = chunkedPost(URL_, MOST + 1);
  assert.equal(await bodyUpTo(over.request, MOST), null, 'by one byte');
});

test('body: an announced length past the most is refused unread, and one that lies is held to what arrives', async () => {
  const announced = chunkedPost(URL_, Infinity, { 'content-length': String(MOST + 1) });
  assert.equal(await bodyUpTo(announced.request, MOST), null);
  assert.equal(announced.stats.pulled, 0);
  for (const length of ['10', '-1', 'many']) {
    const lie = chunkedPost(URL_, Infinity, { 'content-length': length });
    assert.equal(await bodyUpTo(lie.request, MOST), null, length);
    assert.ok(lie.stats.pulled <= MOST + CHUNK_BYTES, length);
  }
});

test('body: a sender that is gone when its body is let go is no fault of the door’s', async () => {
  const body = new ReadableStream({
    pull: (controller) => controller.enqueue(new Uint8Array(CHUNK_BYTES)),
    cancel: () => Promise.reject(new Error('gone')),
  });
  assert.equal(await bodyUpTo(new Request(URL_, { method: 'POST', body, duplex: 'half' }), 10), null);
});
