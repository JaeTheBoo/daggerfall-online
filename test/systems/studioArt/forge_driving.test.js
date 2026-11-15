// The forge's driver on a bench wagon's bench (tools/sprite-forge/driving.py):
//
//   DR1  two moves, stopped (1 frame) and rolling (4), registered with the forge's poses as the rider's are, each
//        fist closed on the reins
//   DR2  every layer draws them but what is held: no weapon, bow, staff, gun, torch or shield in hand while driving,
//        and what is worn sheathed (a hip's or a back's piece, the quiver, a slung shield) stays on the body
//
// Reads the forge's own sources: no game data.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const source = (name) => readFileSync(new URL(`../../../tools/sprite-forge/${name}`, import.meta.url), 'utf8');

test('DR1: the driver\'s two moves, stopped and rolling, registered with closed fists', () => {
  const driving = source('driving.py');
  assert.match(driving, /^DRIVE = \{'benchidle': 1, 'benchdrive': 4\}$/m, 'stopped 1 frame, rolling 4');
  assert.match(driving, /^poses\.ANIMS\.update\(ANIMS\)$/m, 'the forge plays them');
  assert.match(driving, /^poses\.FISTS\.update\(\{a: 'LR' for a in ANIMS\}\)$/m, 'both fists closed on the reins');
  assert.match(driving, /return p, \{'fist': \{'L': True, 'R': True\}\}/, 'no gear in hand');
});

test('DR2: every layer draws the driver but what is held; what is worn sheathed stays on', () => {
  const layers = source('layers.py');
  assert.match(layers, /^import driving {2}# noqa: E402$/m);
  assert.match(layers, /\*\*riding\.RIDE, \*\*driving\.DRIVE,/, 'the moves are drawn');
  assert.match(layers, /and a not in driving\.DRIVE {3}# and a driver's/, 'a held weapon is not');
  const sheaths = source('sheaths.py');
  assert.match(sheaths, /^STRUCK = \([^)]*\*riding\.RIDE, \*driving\.DRIVE,/m, 'a worn weapon is sheathed while driving');
  assert.match(sheaths, /\(\*riding\.RIDE, \*driving\.DRIVE, \*SHOT\) if layer\.startswith\('sheath_'\)/, 'the left hip\'s too');
  assert.match(sheaths, /NOCKED \+ \('spell', 'cast', \*riding\.RIDE, \*driving\.DRIVE,/, 'and the quiver');
});
