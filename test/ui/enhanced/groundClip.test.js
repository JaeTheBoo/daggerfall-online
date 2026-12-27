// @ts-check
// The drifting ground is larger than the window it fills. A window that only hides what is past its edge can still be
// scrolled by a script: a button that scrolls to a section then moves the whole window up, with no way back.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ENHANCED_CSS } from '../../../src/ui/enhanced/enhancedStyle.js';

test('the ground is larger than the window, and whatever window it is in clips it, over the style on its element', () => {
  assert.match(ENHANCED_CSS, /\.px-ground \{ position: absolute; left: -25%; top: -25%; width: 150%; height: 150%;/);
  assert.match(ENHANCED_CSS, /^:has\(> \.px-ground\) \{ overflow: clip !important; \}$/m);
});
