// @ts-check
// The drifting ground is larger than the window it fills. Left uncut it makes the page itself taller, and a button that
// scrolls to a section then scrolls the page as well, with no way back.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ENHANCED_CSS } from '../../../src/ui/enhanced/enhancedStyle.js';

test('the ground is larger than the window, and the page cuts it off at its own edge', () => {
  assert.match(ENHANCED_CSS, /\.px-ground \{ position: absolute; left: -25%; top: -25%; width: 150%; height: 150%;/);
  // `clip`, not `hidden`: a hidden box still scrolls when a script asks it to
  assert.match(ENHANCED_CSS, /#app:has\(> \.px-ground\) \{ position: relative; overflow: clip; \}/);
});
