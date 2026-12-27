// Skip start video: a port pref (uiPrefs skipStartVideo, off) drawn under Settings > Interface on the main menu. The
// classic start reads it and skips the original game's intro video (ANIM0001), as ?novideo does for one visit. The main
// menu opens straight onto the title screen whatever it says.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { PREF_DEFAULTS } from '../../src/systems/uiPrefs.js';
import { ONLINE_PLAYERS_OWN_PREFS, ONLINE_FORCED_PREFS, onlineForcedPref } from '../../src/systems/online/onlineLane.js';

const read = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');

test('UXB1-A: the switch is a port pref, OFF by default, and the player\'s own online', () => {
  assert.equal(PREF_DEFAULTS.skipStartVideo, false, 'off by default: the classic start plays its video');
  assert.ok(ONLINE_PLAYERS_OWN_PREFS.includes('skipStartVideo'), 'nothing the room agrees on reads it');
  assert.ok(!('skipStartVideo' in ONLINE_FORCED_PREFS));
  assert.equal(onlineForcedPref('skipStartVideo', '?online=1'), undefined);
});

test('UXB1-A: main.js reads the pref at the classic splash beside the one-visit flag, and the front door never reads it', () => {
  const main = read('src/main.js');
  assert.match(main, /if \(!params\.has\('novideo'\) && !getPref\('skipStartVideo'\)\) \{/, 'ANIM0001, the classic splash');
  assert.equal(main.match(/getPref\('skipStartVideo'\)/g).length, 1, 'the title screen opens whatever the pref says');
  // no new boot key: the door keys are what the menu decides (MAC-N3), and a pref is not one of them
  assert.doesNotMatch(main, /params\.(set|delete)\('(nointro|novideo)'\)/);
});

test('UXB1-A: the row is under Settings > Interface on the main menu, over the pref', () => {
  const menu = read('src/ui/enhanced/enhancedMenu.js');
  const ui = menu.slice(menu.indexOf('function portRowsInterface('), menu.indexOf('\n}', menu.indexOf('function portRowsInterface(')));
  assert.match(ui, /if \(!pause\) out\.push\(prefRow\('skipStartVideo', skipStartVideoName\(\), skipStartVideoNote\(\)\)\);/,
    'the front door\'s alone: it is read at the classic start, and the pause\'s condensed settings carry only what takes effect in play');
  assert.match(menu, /export const SKIP_START_VIDEO_NAME = 'Skip start video';/);
});
