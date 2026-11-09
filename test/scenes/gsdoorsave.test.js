// A page that enters a dungeon the game server shadows asks for a checkpoint (scenes/gsShadowHost.js, through
// systems/online/onlineCheckpointClock.js askCheckpoint), so the record the server reads carries what the page did at
// the door, such as a Comprehend Languages cast there. A building asks none: its rooms read no tongue.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGsShadowHost } from '../../src/scenes/gsShadowHost.js';
import { createOnlineCheckpointClock } from '../../src/systems/online/onlineCheckpointClock.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { colliderOfPlace } from '../../game-server/src/places.js';

const floor = () => colliderOfPlace({ v: 1, room: 'dungeon:m1', buckets: [{ key: 'floor', tris: [-60, 0, -60, 60, 0, -60, 60, 0, 60, -60, 0, -60, 60, 0, 60, -60, 0, 60] }] });
class FakeSocket {
  send() {}
  close() {}
}

/**
 * The page's checkpoint clock, counting the checkpoints it runs, with any ask an earlier test left spent. Each run moves
 * the time of the last, as the page's gate does when it lets one through, even within the same millisecond.
 */
function clockOf() {
  const run = { n: 0, at: Date.now() };
  const checkpoint = () => {
    run.n++;
    run.at = Math.max(Date.now(), run.at + 1);
  };
  const clock = createOnlineCheckpointClock({ session: { lost: false, savedAt: Date.now() }, checkpoint, lastAt: () => run.at, say() {} });
  clock.frame(Date.now());
  run.n = 0;
  return { clock, run };
}

/** A shadow host whose page stands in `room`, stepped once so it opens. */
async function enter(room) {
  const motor = new PlayerMotor(floor(), { speed: 50, running: 30, swimming: 30 });
  motor.spawn(0, 0, 0);
  const modes = { mode: 'dungeon', dungeonCtx: { foes: [], weaponRig: () => ({ playerWeapon: { sheathed: false } }), actions: { collectSaveData: () => [] } }, setDungeonAuthority() {}, applyDungeonFoes: () => true };
  const session = { room, mintToken: async () => 'tok' };
  createGsShadowHost(motor, () => session, modes, { url: 'ws://gs:8790', WebSocketImpl: FakeSocket, now: () => 0, log() {} });
  motor.update(1 / 60, { forward: 0, strafe: 0 }, 0);
  await new Promise((r) => setImmediate(r));
}

test('door save: entering a dungeon the game server shadows asks one checkpoint on the next frame; entering a building asks none', async () => {
  const { clock, run } = clockOf();
  await enter('interior:m4242.1');
  clock.frame(Date.now());
  assert.equal(run.n, 0, 'a building');
  await enter('dungeon:m4242');
  clock.frame(Date.now());
  assert.equal(run.n, 1, 'a dungeon: the record the server reads carries the door');
  clock.frame(Date.now());
  assert.equal(run.n, 1, 'once');
});
