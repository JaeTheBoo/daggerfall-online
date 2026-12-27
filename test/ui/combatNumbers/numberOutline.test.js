// @ts-check
// The outline round a combat number (src/ui/combatNumbers/numberOutline.js): no gap in it, and none past its thickness.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { outlineShadows } from '../../../src/ui/combatNumbers/numberOutline.js';
import { NUMBER_OUTLINE_MAX } from '../../../src/ui/combatNumbers/numberStyles.js';

/** The narrowest stroke a letter is drawn with, in pixels: a copy covers this much of the ground round its place. */
const THIN_STROKE = 2;

/** Where the copies stand, off the letters' own place. @param {string} shadows */
const places = (shadows) =>
  [...shadows.matchAll(/calc\((-?[\d.]+)px \* var\(--hud-scale, 1\)\) calc\((-?[\d.]+)px/g)].map(([, x, y]) => ({
    x: Number(x),
    y: Number(y),
  }));

test('every thickness is as thick as asked all the way round, with no copy past it', () => {
  for (let pixels = 1; pixels <= NUMBER_OUTLINE_MAX; pixels++) {
    const distances = places(outlineShadows(pixels, '#ff0000')).map(({ x, y }) => Math.hypot(x, y));
    assert.ok(Math.abs(Math.max(...distances) - pixels) < 0.02, `${pixels}: ${Math.max(...distances)}`);
  }
});

test('no point of the outline is further from a copy than the thinnest letter covers', () => {
  for (let pixels = 1; pixels <= NUMBER_OUTLINE_MAX; pixels++) {
    const copies = [{ x: 0, y: 0 }, ...places(outlineShadows(pixels, '#ff0000'))];
    for (let turn = 0; turn < 360; turn += 3)
      for (let far = 0; far <= pixels; far += 0.25) {
        const [x, y] = [Math.cos((turn * Math.PI) / 180) * far, Math.sin((turn * Math.PI) / 180) * far];
        const nearest = Math.min(...copies.map((copy) => Math.hypot(copy.x - x, copy.y - y)));
        assert.ok(nearest <= THIN_STROKE / 2 + 0.2, `${pixels} px thick, ${far} out at ${turn} degrees: ${nearest}`);
      }
  }
});

test('it is the front of a shadow list, in its color; none is one clear shadow, which no number hands on', () => {
  const shadows = outlineShadows(1, '#12ab34');
  assert.equal(places(shadows).length, 8);
  assert.match(shadows, /^(calc\([^()]*\([^()]*\)\) calc\([^()]*\([^()]*\)\) 0 #12ab34, ?)+$/);
  assert.equal(outlineShadows(0, '#12ab34'), '0 0 0 transparent,');
});
