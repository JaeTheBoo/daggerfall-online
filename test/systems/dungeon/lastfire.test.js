// Last fire: the fire a player stood by, and where an online death in the dungeon wakes them - on the fire's own floor,
// online alone, never in a made level, the arena or an Abyss Hollow; and the world host's respawn asks it first.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { Collider } from '../../../src/player/collider.js';
import { fireAt, LAST_FIRE_PREF, LAST_FIRE_HOLD_S, LAST_FIRE_REACH_M, LAST_FIRE_WAKE_M, LAST_FIRE_TEXT } from '../../../src/systems/dungeon/lastFireLaw.js';
import { lastFirePart, wakeAtLastFire } from '../../../src/scenes/dungeon/lastFirePart.js';
import { arenaFloorLocation } from '../../../src/world/arena/arenaFloor.js';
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

/** A room with a floor and the dungeon's fires: two on it, and one on a ledge 2 m over it with no floor of its own. */
function room({ online = true, location = { hasDungeon: true } } = {}) {
  const collider = new Collider(() => -100);
  collider.addMesh('dungeon', new Float32Array([-20, 0, -20, 60, 0, -20, 60, 0, 20, -20, 0, 20]), new Uint32Array([0, 2, 1, 0, 3, 2]), [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
  const said = [];
  const room = { online };
  const fires = [[0, 0, 0], [30, 0, 0], [50, 2, 0]];
  const part = lastFirePart({ ctx: { api: { collider }, fires, location, online: () => room.online, hud: { add: (t) => said.push(t) } } });
  return { part, said, fires, room };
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
  r.part.restore({ fire: 2 });
  assert.equal(r.part.wakeSpot(), null, 'a fire on a ledge with no floor beside it at its own level wakes no one');
  r.part.restore({ fire: 9 });
  assert.equal(r.part.wakeSpot(), null);
  assert.equal(r.part.snapshot(), null, 'and the save does not carry it on');
  r.part.restore({ fire: 1 });
  setPref(LAST_FIRE_PREF, false);
  assert.equal(r.part.wakeSpot(), null);
  setPref(LAST_FIRE_PREF, true);
  assert.equal(lastFirePart({ ctx: { fires: null } }), null);
});

test('offline the part keeps nothing and wakes no one; a made level, the arena and an Abyss Hollow have no part', () => {
  setPref(LAST_FIRE_PREF, true);
  const r = room({ online: false });
  for (let t = 0; t <= LAST_FIRE_HOLD_S; t++) r.part.frame(1, [29, 0, 1]);
  assert.deepEqual(r.said, [], 'offline, standing by a fire claims nothing');
  assert.equal(r.part.snapshot(), null);
  r.part.restore({ fire: 1 });
  assert.equal(r.part.wakeSpot(), null, 'and a saved fire wakes no one offline');
  r.room.online = true;
  assert.ok(r.part.wakeSpot(), 'online again, it does');
  const court = { gate: 1, dungeon: { recordElement: { header: { locationId: 0 } } } };
  assert.equal(lastFirePart({ ctx: { fires: [], location: arenaFloorLocation() } }), null, 'the arena');
  assert.equal(lastFirePart({ ctx: { fires: [], location: { hasDungeon: true, superTier: true } } }), null, 'an Abyss Hollow');
  assert.ok(lastFirePart({ ctx: { fires: [], location: court } }), 'a gate number alone is no made level');
});

test('the wake: the player stood at the spot, the death screen down, the respawn\'s lines said; no spot, nothing done', () => {
  const stood = [],
    said = [];
  let cleared = 0;
  const player = { spawn: (...at) => stood.push(at) };
  const ctx = { wakeSpot: () => [1, 2, 3], clearDeathOverlay: () => cleared++ };
  assert.equal(wakeAtLastFire(player, ctx, ['', 'Death claimed 5 gold from your purse.', undefined], (t) => said.push(t)), true);
  assert.deepEqual(stood, [[1, 2, 3]]);
  assert.equal(cleared, 1);
  assert.deepEqual(said, ['Death claimed 5 gold from your purse.'], 'an empty line is not said');
  assert.equal(wakeAtLastFire(player, { wakeSpot: () => null, clearDeathOverlay: () => cleared++ }, ['x'], (t) => said.push(t)), false);
  assert.equal(wakeAtLastFire(player, null, ['x'], (t) => said.push(t)), false);
  assert.deepEqual([stood.length, cleared, said.length], [1, 1, 1], 'no wake: the world host sends the player out');
});

test('last fire: the Features row; the world host\'s respawn asks the mode machine\'s wake after its resets, the Hold keeps its own', () => {
  const f = FEATURES.find((x) => x.id === 'dungeon-last-fire');
  assert.deepEqual({ ...f.control }, { store: 'prefs', key: LAST_FIRE_PREF, initial: true, online: true });
  assert.match(rd('src/scenes/dungeon/dungeonParts.js'), /\blastFirePart\b/);
  assert.match(rd('src/scenes/dungeonContext.js'), /wakeSpot: \(\) => dungeonEngine\.wakeSpot\(\),/);
  const wm = rd('src/scenes/worldModes.js');
  assert.match(wm, /const spawn = isPrivateersHold && \(online \|\| legacyRise\) \? ctx\.startSpawn\(\{ preferEnterMarker: true \}\) : null;/, 'the Hold rises at its start');
  assert.match(wm, /dungeonWake: \(lines\) => mode === 'dungeon' && !!dungeonCtx && wakeAtLastFire\(player, dungeonCtx, lines, say\),/);
  const w = rd('src/scenes/world.js');
  const rise = w.slice(w.indexOf('function respawnOnlinePlayer()'));
  const wake = rise.indexOf('if (wasInDungeon && !wildRise && !ohReturn && modes?.dungeonWake?.([deathPenaltyText(goldLost), took?.line])) { ohAbyss?.onRespawnerComplete(); return; }');
  assert.ok(wake > 0, 'the wake, asked in the respawn');
  for (const reset of ['reviveForPlay(playerEntity, { force: true });', 'applyDeathPenalty(playerEntity)', 'setCrimeCommitted(playerEntity, CRIMES.None);', 'endPlayerFights();', 'revenantTakes(playerEntity, { online: true })'])
    assert.ok(rise.indexOf(reset) > 0 && rise.indexOf(reset) < wake, `after ${reset}`);
  assert.ok(rise.indexOf('modes?.forceExitToExterior()') > wake, 'and before the player is sent out');
});
