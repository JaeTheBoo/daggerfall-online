// An elite foe's look on a sprite frame (staff/app/bestiaryElite.js), as the game's shaders draw it: a padded quad, a
// blue outline two texels round the body, the body warmed on the pulse, embers only above it.
import test from 'node:test';
import assert from 'node:assert/strict';

import { eliteFrameOf, eliteFramePixels, elitePulse } from '../../staff/app/bestiaryElite.js';

const PAD = [0.08, 0.03, 0.08, 0.24];
/** A 10x10 frame with a 4x4 grey body in its middle. */
function bodyFrame() {
  const rgba = new Uint8ClampedArray(10 * 10 * 4);
  for (let y = 3; y < 7; y++) {
    for (let x = 3; x < 7; x++) rgba.set([100, 100, 100, 255], (y * 10 + x) * 4);
  }
  return { width: 10, height: 10, rgba };
}

test('the pulse runs from 0.55 to 1', () => {
  const values = Array.from({ length: 200 }, (_, step) => elitePulse(step / 20));
  assert.ok(Math.min(...values) >= 0.55 - 1e-9 && Math.max(...values) <= 1 + 1e-9);
});

test('the frame is padded, and the outline is the empty texels within two of the body', () => {
  const ready = eliteFrameOf(bodyFrame(), PAD);
  assert.deepEqual([ready.width, ready.height, ready.left, ready.top, ready.bottom], [14, 15, 2, 3, 2]);
  const at = (x, y) => y * ready.width + x;
  assert.equal(ready.body[at(5, 6)], 1, 'the body moved by the pad');
  assert.equal(ready.outline[at(4, 6)], 1, 'one texel out');
  assert.equal(ready.outline[at(3, 6)], 1, 'two texels out');
  assert.equal(ready.outline[at(2, 6)], 0, 'three texels out is no outline');
  assert.equal(ready.heightAbove[at(6, 3)], 3, 'an empty texel three above the body');
});

test('the body warms on the pulse and keeps its alpha; the far corners stay empty', () => {
  const ready = eliteFrameOf(bodyFrame(), PAD);
  const peak = Math.PI / 2 / 3.2;
  const pixels = eliteFramePixels(ready, peak);
  const bodyAt = ((6 * ready.width) + 6) * 4;
  assert.ok(pixels[bodyAt] > 100 && pixels[bodyAt + 2] < 100 && pixels[bodyAt + 3] === 255, 'warmer toward gold');
  const outlineAt = ((6 * ready.width) + 4) * 4;
  assert.ok(pixels[outlineAt + 2] > pixels[outlineAt], 'the outline is blue');
  assert.equal(pixels[3], 0, 'a corner far from the body is empty');
});
