// The page's halves of two placement causes, wired: a staff pull is told to the game server before the relay is asked
// (src/scenes/staffPullHost.js, gsStaffPull.js), and the shadow host sends both a pull and a Recall's new anchor on its
// own socket (gsShadowHost.js, gsMarkTell.js). The server's halves are in test/server/gameserver_staffpull.test.js and
// test/server/settings_mark.test.js.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PlayerMotor } from '../../src/player/motor.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { createGsShadowHost } from '../../src/scenes/gsShadowHost.js';
import { createStaffPull } from '../../src/scenes/staffPullHost.js';
import { setGsPullSay, tellGsPull } from '../../src/scenes/gsStaffPull.js';

const DUNGEON = 'dungeon:m123';
const STATS = { speed: 50, running: 30, swimming: 30 };
const IDLE = { forward: 0, strafe: 0 };

const floor = () => colliderOfPlace({ v: 1, room: DUNGEON, buckets: [{ key: 'floor', tris: [-60, 0, -60, 60, 0, -60, 60, 0, 60, -60, 0, -60, 60, 0, 60, -60, 0, 60] }] });

class FakeSocket {
  static last = null;
  constructor(url) {
    this.url = url;
    this.sent = [];
    FakeSocket.last = this;
  }
  send(s) { this.sent.push(JSON.parse(s)); }
  close() {}
}

test('wire: a staff pull is told to the game server before the relay is asked, and a page with no socket still asks the relay', async (t) => {
  t.after(() => setGsPullSay(null));
  const order = [];
  setGsPullSay((f) => (order.push(['gs', f]), true));
  const deps = { client: () => ({ pull: async (target) => (order.push(['relay', target]), { name: 'Bran' }) }), here: () => ({ dest: { kind: 'dungeon' } }), glyphs: () => ['dev'] };
  await createStaffPull(/** @type {any} */ (deps)).pull({ name: 'Bran' });
  assert.deepEqual(order, [['gs', { t: 'pull', nm: 'Bran' }], ['relay', { name: 'Bran' }]]);
  setGsPullSay(null);
  order.length = 0;
  assert.equal(tellGsPull({ id: 7 }), false);
  await createStaffPull(/** @type {any} */ (deps)).pull({ id: 7 });
  assert.deepEqual(order, [['relay', { id: 7 }]]);
});

test('wire: the shadow host sends a pull and a Recall’s anchor laid where its body stands in a dungeon on its own socket, the anchor once', async (t) => {
  t.after(() => setGsPullSay(null));
  const motor = new PlayerMotor(floor(), STATS);
  motor.spawn(4, 0, 4);
  let clock = 0;
  const entity = { anchorPosition: null };
  const modes = { mode: 'dungeon', dungeonCtx: { actions: { collectSaveData: () => [], applyRemote() {} } } };
  createGsShadowHost(motor, () => ({ room: DUNGEON, mintToken: async () => 'tok' }), modes, { url: 'ws://gs:8790', WebSocketImpl: FakeSocket, now: () => clock, log() {}, entity });
  motor.update(1 / 60, IDLE, 0);
  await new Promise((r) => setImmediate(r));
  const sock = FakeSocket.last;
  sock.onopen();
  sock.onmessage({ data: JSON.stringify({ t: 'welcome', stats: STATS }) });
  const tick = () => {
    clock += 100;
    motor.update(1 / 60, IDLE, 0);
  };
  tick();
  const sent = (k) => sock.sent.filter((f) => f.t === k);
  assert.deepEqual(sent('mark'), [], 'no anchor, no word');
  entity.anchorPosition = { insideDungeon: true, local: Array.from(motor.pos) };
  tick();
  tick();
  assert.deepEqual(sent('mark'), [{ t: 'mark' }]);
  assert.equal(tellGsPull({ name: 'Pat' }), true);
  assert.deepEqual(sent('pull'), [{ t: 'pull', nm: 'Pat' }]);
});
