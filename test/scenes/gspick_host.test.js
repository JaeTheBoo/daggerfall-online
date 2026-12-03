// The page's half of a lock's count on the game server: a lock opened in its window names the picks that snapped on it
// (scenes/lockpickHost.js, systems/lockpick/lockpickHeard.js), and the shadow host sends that as a `pick` frame
// (scenes/gsShadowHost.js, net/gsWire.js) for a lock the server counts.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createLockpickHost } from '../../src/scenes/lockpickHost.js';
import { onLockOpened, lockOpened } from '../../src/systems/lockpick/lockpickHeard.js';
import { lockpicks } from '../../src/systems/lockpick/lockpickItem.js';
import { pickFrameOf, readGsPick, GS_PICK_SNAPS_MAX } from '../../src/net/gsWire.js';
import { createGsShadowHost } from '../../src/scenes/gsShadowHost.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { colliderOfPlace } from '../../game-server/src/places.js';

/** A lock host over a stand-in window, whose answers the test gives. */
function rig(picks = 3) {
  const player = { items: [lockpicks(picks)], level: 4, skills: new Array(35).fill(40), skillUses: new Array(35).fill(0), stats: {} };
  let deps = null;
  const host = createLockpickHost({
    player, mount: () => {}, say: () => {}, line: () => {}, changed: () => {}, audio: { playOneShot() {} }, gentle: () => false, reduced: () => false, rolls: () => 0.5,
    overlay: (d) => {
      deps = d;
      return { done: false, out() {}, dispose() {}, shut() {} };
    },
  });
  return { host, answer: (a) => deps.onAnswer(a) };
}

test('pick host: a lock opened names its key and the picks that snapped on it first; a lock left names nothing', () => {
  const heard = [];
  const stop = onLockOpened((o) => heard.push(o));
  const r = rig();
  r.host.inside({ lock: 6, key: 'door:12:act:3:44' });
  r.answer('break');
  r.answer('lift');
  r.answer('break');
  assert.deepEqual(heard, [], 'nothing until it opens');
  r.answer('open');
  assert.deepEqual(heard, [{ key: 'door:12:act:3:44', snaps: 2 }]);
  const left = rig();
  left.host.inside({ lock: 6, key: 'd12|3:7' });
  left.answer('break');
  assert.equal(heard.length, 1);
  stop();
  lockOpened({ key: 'x', snaps: 0 });
  assert.equal(heard.length, 1, 'an ear stopped hears no more');
});

test("pick wire: a door's and a dungeon chest's open go to the server; a front door, a zone hall's chest and a bad frame do not", () => {
  assert.deepEqual(pickFrameOf('door:12:act:3:44', 2), { t: 'pick', k: 'act:3:44', sn: 2 });
  assert.deepEqual(pickFrameOf('inner:9:door:4', 0), { t: 'pick', k: 'door:4', sn: 0 });
  assert.deepEqual(pickFrameOf('d12|3:7', 1), { t: 'pick', k: '3:7', sn: 1, b: 1 });
  assert.deepEqual(pickFrameOf('d12|3:7', 999).sn, GS_PICK_SNAPS_MAX);
  assert.deepEqual(pickFrameOf('d12|3:7', 1.9).sn, 1);
  for (const key of ['front:3:77', 'd12e4|3:7', 'd:Hall|3:7', 'door:12:act:decor:x', 'chest'])
    assert.equal(pickFrameOf(key, 1), null, key);
  assert.deepEqual(readGsPick({ t: 'pick', k: 'act:3:44', sn: 2 }), { k: 'act:3:44', sn: 2, b: false });
  assert.deepEqual(readGsPick({ t: 'pick', k: '3:7', sn: 0, b: 1 }), { k: '3:7', sn: 0, b: true });
  for (const bad of [{ k: '3:7', sn: 1 }, { k: 'act:3:44', sn: 1, b: 1 }, { k: 'act:3:44', sn: -1 }, { k: 'act:3:44', sn: GS_PICK_SNAPS_MAX + 1 }, { k: 'act:3:44', sn: 1.5 }, { k: 'act:3:44', sn: 1, b: true }, { k: 7, sn: 1 }, { k: 'act:3:44' }, null])
    assert.equal(readGsPick(bad), null, JSON.stringify(bad));
});

class FakeSocket {
  static last = null;
  constructor() {
    this.sent = [];
    FakeSocket.last = this;
  }
  send(s) {
    this.sent.push(JSON.parse(s));
  }
  close() {}
}

test('pick host: the shadow host sends a lock opened as a pick frame, once the server welcomed it', async () => {
  const floor = colliderOfPlace({ v: 1, room: 'dungeon:m12', buckets: [{ key: 'floor', tris: [-60, 0, -60, 60, 0, -60, 60, 0, 60, -60, 0, -60, 60, 0, 60, -60, 0, 60] }] });
  const motor = new PlayerMotor(floor, { speed: 50, running: 30, swimming: 30 });
  motor.spawn(0, 0, 0);
  const modes = { mode: 'dungeon', dungeonCtx: { actions: { collectSaveData: () => [], applyRemote() {} } } };
  createGsShadowHost(motor, () => ({ room: 'dungeon:m12', mintToken: async () => 'tok' }), modes, { url: 'ws://gs:8790', WebSocketImpl: FakeSocket, now: () => 0, log() {} });
  motor.update(1 / 60, { forward: 0, strafe: 0 }, 0);
  await new Promise((r) => setImmediate(r));
  const sock = FakeSocket.last;
  lockOpened({ key: 'door:12:act:3:44', snaps: 2 });
  sock.onopen();
  lockOpened({ key: 'door:12:act:3:44', snaps: 2 });
  assert.deepEqual(sock.sent.filter((f) => f.t === 'pick'), [], 'not yet welcomed');
  sock.onmessage({ data: JSON.stringify({ t: 'welcome', stats: { speed: 50, running: 30, swimming: 30 } }) });
  lockOpened({ key: 'door:12:act:3:44', snaps: 2 });
  lockOpened({ key: 'front:3:77', snaps: 1 });
  lockOpened({ key: 'd12|3:7', snaps: 0 });
  assert.deepEqual(sock.sent.filter((f) => f.t === 'pick'), [{ t: 'pick', k: 'act:3:44', sn: 2 }, { t: 'pick', k: '3:7', sn: 0, b: 1 }]);
});
