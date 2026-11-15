// Last fire: the fire a player stood by, and where an online death in the dungeon wakes them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { Collider } from '../../../src/player/collider.js';
import { fireAt, LAST_FIRE_PREF, LAST_FIRE_HOLD_S, LAST_FIRE_REACH_M, LAST_FIRE_WAKE_M, LAST_FIRE_TEXT } from '../../../src/systems/dungeon/lastFireLaw.js';
import { lastFirePart } from '../../../src/scenes/dungeon/lastFirePart.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { FEATURES } from '../../../src/systems/features.js';

const rd = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');
const FIRES = [[0, 0, 0], [30, 0, 0], [30, 9, 0]];

test('the fire a player stands by: the nearest within reach on their floor', () => {
  assert.equal(fireAt(FIRES, [1, 0, 1]), 0);
  assert.equal(fireAt(FIRES, [29, 0, 0]), 1);
  assert.equal(fireAt(FIRES, [29, 9, 0]), 2, 'the fire on the floor above, for a player up there');
  assert.equal(fireAt(FIRES, [LAST_FIRE_REACH_M + 0.5, 0, 0]), -1);
  assert.equal(fireAt([], [0, 0, 0]), -1);
  assert.equal(fireAt(null, [0, 0, 0]), -1);
});

/** A room with a floor and two of the dungeon's fires. */
function room() {
  const collider = new Collider(() => -100);
  collider.addMesh('dungeon', new Float32Array([-20, 0, -20, 60, 0, -20, 60, 0, 20, -20, 0, 20]), new Uint32Array([0, 1, 2, 0, 2, 3]), [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
  const said = [];
  const fires = [[0, 0, 0], [30, 0, 0]];
  const part = lastFirePart({ ctx: { api: { collider }, fires, hud: { add: (t) => said.push(t) } } });
  return { part, said, fires };
}

test('a fire becomes the player\'s last when they stand by it a while; a death wakes them beside it, on its floor', () => {
  setPref(LAST_FIRE_PREF, true);
  const r = room();
  assert.equal(r.part.wakeSpot(), null, 'no fire stood by: the door');
  r.part.frame(1, [1, 0, 0]);
  r.part.frame(1, [10, 0, 0]);
  r.part.frame(LAST_FIRE_HOLD_S, [10, 0, 0]);
  assert.equal(r.part.wakeSpot(), null, 'walking past is not standing by');
  for (let t = 0; t <= LAST_FIRE_HOLD_S; t++) r.part.frame(1, [29, 0, 1]);
  assert.deepEqual(r.said, [LAST_FIRE_TEXT.claimed()]);
  const at = r.part.wakeSpot();
  assert.ok(Math.abs(Math.hypot(at[0] - 30, at[2]) - LAST_FIRE_WAKE_M) < 1e-6, 'beside the fire, never in it');
  assert.ok(Math.abs(at[1]) < 0.01, 'on the floor');
  assert.equal(r.said.at(-1), LAST_FIRE_TEXT.woke());
  // standing by it again says nothing more; another fire takes over
  for (let t = 0; t <= LAST_FIRE_HOLD_S; t++) r.part.frame(1, [29, 0, 1]);
  assert.equal(r.said.filter((s) => s === LAST_FIRE_TEXT.claimed()).length, 1);
  for (let t = 0; t <= LAST_FIRE_HOLD_S; t++) r.part.frame(1, [1, 0, 1]);
  assert.ok(Math.hypot(r.part.wakeSpot()[0], r.part.wakeSpot()[2]) < 2, 'the newer fire');
  // a fire put out (the Abyss drowns them) is no fire
  assert.deepEqual(r.part.snapshot(), { fire: 0 });
  r.fires.length = 0;
  assert.equal(r.part.wakeSpot(), null);
});

test('the save keeps the last fire; a fire this dungeon does not have is none; switched off, the door', () => {
  setPref(LAST_FIRE_PREF, true);
  const r = room();
  r.part.restore({ fire: 1 });
  assert.ok(r.part.wakeSpot());
  r.part.restore({ fire: 9 });
  assert.equal(r.part.wakeSpot(), null);
  assert.equal(r.part.snapshot(), null, 'and the save does not carry it on');
  r.part.restore({ fire: 1 });
  setPref(LAST_FIRE_PREF, false);
  assert.equal(r.part.wakeSpot(), null);
  setPref(LAST_FIRE_PREF, true);
  assert.equal(lastFirePart({ ctx: { fires: null } }), null);
});

test('last fire: the Features row, and the mode machine wakes an online dungeon death at the engine\'s spot', () => {
  const f = FEATURES.find((x) => x.id === 'dungeon-last-fire');
  assert.deepEqual({ ...f.control }, { store: 'prefs', key: LAST_FIRE_PREF, initial: true, online: true });
  assert.match(rd('src/scenes/dungeon/dungeonParts.js'), /\blastFirePart\b/);
  assert.match(rd('src/scenes/dungeonContext.js'), /wakeSpot: \(\) => dungeonEngine\.wakeSpot\(\),/);
  const wm = rd('src/scenes/worldModes.js');
  assert.match(wm, /const spawn = isPrivateersHold && \(online \|\| legacyRise\) \? ctx\.startSpawn\(\{ preferEnterMarker: true \}\) : online && !legacyRise \? ctx\.wakeSpot\?\.\(\) \?\? null : null;/);
});
