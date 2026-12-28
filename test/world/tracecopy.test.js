// The land's trace copied for a worker (src/world/tamriel/traceCopy.js): the copy's arrays are its own, each in the
// transfer list once, and the page's stay whole.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { traceCopy } from '../../src/world/tamriel/traceCopy.js';

test('the copy holds every field and moves its own arrays (mutants: the page\'s buffer moved; an array left to the clone)', () => {
  const all = Uint8Array.from([9, 1, 0, 1, 9]);
  const trace = { w: 3, h: 1, land: all.subarray(1, 4), dist: Float32Array.of(0.5, 0, 0.5), relief: null, cacheKey: 'key' };
  const { trace: copy, buffers } = traceCopy(trace);
  assert.deepEqual(copy, { ...trace, land: Uint8Array.of(1, 0, 1) });
  assert.deepEqual(buffers, [copy.land.buffer, copy.dist.buffer]);
  assert.equal(copy.land.buffer.byteLength, 3, "the array's own bytes, not the buffer it is a view of");
  structuredClone(copy, { transfer: buffers });
  assert.deepEqual([...trace.land, ...trace.dist], [1, 0, 1, 0.5, 0, 0.5], "the page's arrays are still its own");
});

test('no trace is no copy and nothing to move', () => {
  assert.deepEqual(traceCopy(null), { trace: null, buffers: [] });
  assert.deepEqual(traceCopy(undefined), { trace: null, buffers: [] });
});
