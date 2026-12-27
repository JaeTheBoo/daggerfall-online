// @ts-check
// Hue, saturation and value (src/formats/hsv.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { hsvToRgb, rgbToHsv } from '../../src/formats/hsv.js';

test('known colors, both ways', () => {
  /** @type {[[number, number, number], [number, number, number]][]} bytes, then hue, saturation and value */
  const known = [
    [
      [255, 0, 0],
      [0, 1, 1],
    ],
    [
      [255, 255, 0],
      [60, 1, 1],
    ],
    [
      [0, 255, 0],
      [120, 1, 1],
    ],
    [
      [0, 0, 255],
      [240, 1, 1],
    ],
    [
      [255, 0, 255],
      [300, 1, 1],
    ],
    [
      [255, 255, 255],
      [0, 0, 1],
    ],
    [
      [0, 0, 0],
      [0, 0, 0],
    ],
  ];
  for (const [bytes, hsv] of known) {
    assert.deepEqual(hsvToRgb(...hsv), bytes);
    assert.deepEqual(rgbToHsv(bytes[0] / 255, bytes[1] / 255, bytes[2] / 255), hsv);
  }
});

test('every color comes back as it went, and a hue is never under 0 or past 359', () => {
  const STEP = 15;
  for (let r = 0; r <= 255; r += STEP)
    for (let g = 0; g <= 255; g += STEP)
      for (let b = 0; b <= 255; b += STEP) {
        const hsv = rgbToHsv(r / 255, g / 255, b / 255);
        assert.ok(hsv[0] >= 0 && hsv[0] < 360, `${r} ${g} ${b}: hue ${hsv[0]}`);
        assert.deepEqual(hsvToRgb(...hsv), [r, g, b]);
      }
});
