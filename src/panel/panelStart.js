// @ts-check
// The game's panel page's entry: the panel, drawn into the page's #app. The website starts it from its own entry.

import { startPanel } from './panelMain.js';

// The tree's module checks import this file in Node; only a page starts it.
if (typeof document !== 'undefined') startPanel();
